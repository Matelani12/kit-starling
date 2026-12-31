//! Criaturas propias: variante y trofeo al nacer (guardados en la entidad y enviados al cliente), tamaño, huevo, cubo y,
//! en las que nadan, moverse por el agua y ahogarse fuera. Las tablas las escribe `criaturas.py` del código del mod.
use mod_api::{
    BlockMetadata, MobSpawnPositionCheckEvent, SpawnCheck,
    AttachmentCodec, AttachmentDescriptor, AttachmentKey, AttachmentSyncCodec, BlockPos, BlockUpdateFlags, CodecContext, Compound,
    EntityInteractEvent, EntityJoinLevelEvent, EntityPart, EntityRef, EntitySizeEvent, EntityTypeKey, EquipmentSlot, Flow, Goal, GoalContext,
    GoalFlags, Hand, Heightmap, Holder, Host, HostBlockStates, HostSide, InteractionResult, ItemPart, ItemStack, LevelRef, LivingBreatheEvent,
    LivingEntityUseItemStartEvent, PlayerRef, RegisterGoalsEvent, Registrar, ServerHost, SpawnPlacementContext, SpawnPlacementOperation,
    SpawnPlacementType, SpawnReason, Tag, UseOnEvent,
};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub struct Variante {
    pub id: &'static str,
    /// (prioridad, condiciones «dia;noche;cielo;lluvia;azar(x);»). Vacío: no sale sola.
    pub sale: &'static [(i32, &'static str)],
}
pub struct Criatura {
    pub id: &'static str,
    pub nada: bool,
    pub tam: [f32; 2],
    pub tam_trofeo: [f32; 2],
    pub prob_trofeo: f32,
    pub vida_trofeo: f32,
    pub huevo: &'static str,
    pub cubo: &'static str,
    pub atributos: &'static [(&'static str, f64)],
    pub variantes: &'static [Variante],
}

#[derive(Clone, Default)]
pub struct Estado {
    pub variante: String,
    pub trofeo: bool,
    pub de_cubo: bool,
}
fn guarda(v: &Estado, _: &CodecContext) -> Result<Option<Compound>, mod_api::AttachmentError> {
    let mut c = Compound::new();
    c.insert("Variante".into(), Tag::String(v.variante.as_str().into()));
    c.insert("Trofeo".into(), Tag::Byte(v.trofeo.into()));
    c.insert("DeCubo".into(), Tag::Byte(v.de_cubo.into()));
    Ok(Some(c))
}
fn abre(c: &Compound, _: &CodecContext) -> Result<Estado, mod_api::AttachmentError> {
    Ok(leer(c))
}
fn manda(v: &Estado, x: &CodecContext, _: bool) -> Result<Option<Compound>, mod_api::AttachmentError> {
    guarda(v, x)
}
fn leer(c: &Compound) -> Estado {
    let si = |k: &str| matches!(c.get(&k.into()), Some(Tag::Byte(1)));
    let variante = match c.get(&"Variante".into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    };
    Estado { variante, trofeo: si("Trofeo"), de_cubo: si("DeCubo") }
}

static DATOS: OnceLock<AttachmentKey<Estado>> = OnceLock::new();
static TODAS: OnceLock<&'static [Criatura]> = OnceLock::new();
/// Las que se están soltando de un cubo: al entrar no se les sortea nada.
static SUELTAS: Mutex<Option<Estado>> = Mutex::new(None);

pub fn cual(id: &str) -> Option<&'static Criatura> {
    TODAS.get()?.iter().find(|c| c.id == id)
}
/// Variante y trofeo de una criatura, del lado del cliente (para dibujarla).
#[allow(dead_code)]
pub fn variante(host: &mut dyn mod_api::ClientHost, entidad: u32) -> Option<String> {
    DATOS.get()?.get(host, Holder::Entity(entidad), |v| v.variante.clone()).ok().filter(|v| !v.is_empty())
}
/// El trofeo se marca con una pizca de `scale`: se guarda y llega al cliente solo, y vuelve a pedir el tamaño.
const MARCA: f64 = 1.0001;
fn marcada(host: &dyn Host, e: EntityRef) -> bool {
    host.living(e).and_then(|v| v.attribute_value(host, "minecraft:scale")).is_some_and(|x| x > 1.000_01)
}
#[allow(dead_code)]
pub fn trofeo(host: &mut dyn mod_api::ClientHost, entidad: u32) -> bool {
    DATOS.get().and_then(|d| d.get(host, Holder::Entity(entidad), |v| v.trofeo).ok()).unwrap_or(false)
}

pub fn registrar(r: &mut dyn Registrar, todas: &'static [Criatura]) {
    let Ok(datos) = r.register_attachment_type(
        AttachmentDescriptor::new("criatura:estado", Estado::default).serialize(AttachmentCodec::new(guarda, abre)).sync(AttachmentSyncCodec::new(manda, abre)),
    ) else {
        return;
    };
    let _ = DATOS.set(datos);
    let _ = TODAS.set(todas);
    for c in todas {
        // La plantilla puede no traer `scale`: hace falta para marcar al trofeo y que se vuelva a pedir su tamaño.
        // Solo admite añadidos un tipo con juego de atributos declarado en código.
        if c.nada && r.declare_entity_attributes(c.id, "minecraft:wandering_trader", c.atributos.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()).is_ok() {
            let _ = r.modify_entity_attributes(c.id, vec![("minecraft:scale".to_owned(), Some(1.0))]);
        }
        if c.nada {
            r.entity_part(c.id, Cuerpo);
            let clave = r.entity_type_key(c.id);
            let _ = r.register_spawn_placement(
                clave,
                Some(SpawnPlacementType::InWater),
                Some(Heightmap::OceanFloor),
                Arc::new(en_agua),
                SpawnPlacementOperation::Replace,
            );
        }
        if !c.huevo.is_empty() {
            let k = r.item_key(c.huevo);
            r.item_part(k, Huevo(c.id));
        }
        if !c.cubo.is_empty() {
            let k = r.item_key(c.cubo);
            r.item_part(k, Cubo(c.id));
        }
    }
}

fn en_agua(_: EntityTypeKey, cx: &mut dyn SpawnPlacementContext, motivo: SpawnReason, p: BlockPos) -> bool {
    motivo != SpawnReason::Natural && motivo != SpawnReason::ChunkGeneration
        || cx.level().block_name(p) == "minecraft:water" && cx.level().block_name(BlockPos { y: p.y + 1, ..p }) == "minecraft:water"
}

/// La comprobación de `Mob` rechaza nacer dentro de un líquido; los peces de Minecraft la cambian, y estas también.
pub fn sitio(event: &mut MobSpawnPositionCheckEvent<'_>) {
    if cual(event.kind).is_some_and(|c| c.nada) {
        *event.result = SpawnCheck::Succeed;
    }
}

struct Cuerpo;
#[mod_api::sunrise_part]
impl EntityPart for Cuerpo {
    fn register_goals(&self, _: &mut dyn ServerHost, event: &mut RegisterGoalsEvent<'_, '_>) {
        // Por delante de todas las del vendedor, y ocupando piernas y vista: no le queda ninguna otra.
        event.goals.add_goal(-10, Nadar { rumbo: [0.0; 3], quedan: 0 });
    }
}

struct Nadar {
    rumbo: [f64; 3],
    quedan: i32,
}
impl Goal for Nadar {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK).union(GoalFlags::JUMP)
    }
    fn can_use(&mut self, _: &mut GoalContext<'_>) -> bool {
        true
    }
    fn is_interruptable(&self) -> bool {
        false
    }
    fn requires_update_every_tick(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "nadar"
    }
    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let e = cx.mob().entity();
        let v = cx.delta_movement();
        if e.is_in_water(cx.host()) != Some(true) {
            // Fuera del agua da coletazos, como los peces.
            if v[1].abs() < 0.08 && cx.random().next_int_bound(8) == 0 {
                let (x, z) = (cx.random().next_float() - 0.5, cx.random().next_float() - 0.5);
                cx.set_delta_movement([f64::from(x) * 0.1, 0.35, f64::from(z) * 0.1]);
            }
            return;
        }
        let Some(p) = e.position(cx.host()) else { return };
        let mut huye = None;
        if let Some(nivel) = e.level(cx.host()) {
            let _ = nivel.visit_online_players(cx.host(), &mut |j| match j.entity().position(cx.host()) {
                Some(q) if (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>() < 16.0 => {
                    huye = Some(q);
                    core::ops::ControlFlow::Break(())
                }
                _ => core::ops::ControlFlow::Continue(()),
            });
        }
        self.quedan -= 1;
        if let Some(q) = huye {
            let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.1);
            self.rumbo = [d[0] / l * 0.14, d[1] / l * 0.04, d[2] / l * 0.14];
            self.quedan = 10;
        } else if self.quedan <= 0 {
            let r = cx.random();
            let (a, y) = (r.next_float() * std::f32::consts::TAU, r.next_float() - 0.5);
            self.rumbo = [f64::from(a.cos()) * 0.05, f64::from(y) * 0.03, f64::from(a.sin()) * 0.05];
            self.quedan = 40 + r.next_int_bound(60);
        }
        let w = self.rumbo;
        cx.look_at([p[0] + w[0] * 20.0, p[1] + w[1] * 20.0, p[2] + w[2] * 20.0]);
        cx.set_delta_movement([v[0] * 0.6 + w[0] * 0.4, v[1] * 0.5 + w[1] * 0.5 + 0.005, v[2] * 0.6 + w[2] * 0.4]);
    }
}

fn azar(host: &mut dyn ServerHost, nivel: LevelRef) -> f32 {
    nivel.with_random(host, |r| r.next_float()).unwrap_or(0.5)
}
fn vale(host: &mut dyn ServerHost, nivel: LevelRef, pos: [i32; 3], condiciones: &str) -> bool {
    condiciones.split(';').filter(|c| !c.is_empty()).all(|c| match c {
        "dia" => nivel.day_time(host).is_some_and(|t| !(13000..23000).contains(&t.rem_euclid(24000))),
        "noche" => nivel.day_time(host).is_some_and(|t| (13000..23000).contains(&t.rem_euclid(24000))),
        "cielo" => nivel.can_see_sky(host, pos) == Some(true),
        "lluvia" => nivel.is_raining(host) == Some(true),
        x => x.strip_prefix("azar(").and_then(|x| x.strip_suffix(')')).and_then(|x| x.parse::<f32>().ok()).is_some_and(|p| azar(host, nivel) < p),
    })
}
/// Como `PriorityProvider`: de las que cumplen, las de mayor prioridad, y entre ellas a suertes.
fn sortea(host: &mut dyn ServerHost, nivel: LevelRef, pos: [i32; 3], c: &Criatura) -> String {
    let (mut mejor, mut hay) = (i32::MIN, Vec::new());
    for v in c.variantes {
        for &(pr, cnd) in v.sale {
            if pr >= mejor && vale(host, nivel, pos, cnd) {
                if pr > mejor {
                    hay.clear();
                    mejor = pr;
                }
                hay.push(v.id);
                break;
            }
        }
    }
    if hay.is_empty() {
        return c.variantes.first().map_or_else(String::new, |v| v.id.to_owned());
    }
    let n = nivel.with_random(host, |r| r.next_int_bound(hay.len() as i32)).unwrap_or(0);
    hay[n as usize].to_owned()
}

/// Pone lo que se sabe de ella: datos guardados, etiquetas (para el botín), vida y tamaño.
fn poner(host: &mut dyn ServerHost, e: EntityRef, c: &Criatura, v: Estado) {
    if v.trofeo
        && let Some(vivo) = host.living(e)
    {
        vivo.set_attribute_base(host, "minecraft:max_health", f64::from(c.vida_trofeo));
        vivo.set_health(host, c.vida_trofeo);
        vivo.set_attribute_base(host, "minecraft:scale", MARCA);
    }
    if v.trofeo {
        e.add_tag(host, "trofeo");
    }
    if !v.variante.is_empty() {
        e.add_tag(host, &format!("v.{}", v.variante.replace(':', ".")));
    }
    if let Some(d) = DATOS.get() {
        let _ = d.set(host, Holder::Entity(e.id()), v);
    }
}

pub fn llega(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    let Some(c) = cual(event.kind) else { return Flow::Continue };
    let e = event.subject;
    let suelta = SUELTAS.lock().unwrap_or_else(PoisonError::into_inner).take();
    let ya = DATOS.get().and_then(|d| d.get_existing(host, Holder::Entity(e.id()), |x| x.is_some()).ok()).unwrap_or(false);
    if event.loaded_from_disk || ya {
        return Flow::Continue;
    }
    let v = match suelta {
        Some(v) => v,
        None => {
            let Some(nivel) = e.level(host) else { return Flow::Continue };
            let pos = event.pos.map(|x| x.floor() as i32);
            let variante = sortea(host, nivel, pos, c);
            let trofeo = c.prob_trofeo > 0.0 && azar(host, nivel) < c.prob_trofeo;
            Estado { variante, trofeo, de_cubo: false }
        }
    };
    poner(host, e, c, v);
    Flow::Continue
}

pub fn medida(host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
    let Some(c) = event.entity.kind(host).and_then(|k| k.id(host)).and_then(|k| cual(k.as_str())) else { return };
    let grande = marcada(host, event.entity);
    let t = if grande { c.tam_trofeo } else { c.tam };
    let ojos = if event.size[1] > 0.0 { event.size[2] / event.size[1] } else { 0.65 };
    *event.size = [t[0], t[1], t[1] * ojos];
}

pub fn respira(host: &mut dyn ServerHost, event: &mut LivingBreatheEvent) {
    let e = event.entity.entity();
    let Some(c) = e.kind(host).and_then(|k| k.id(host)).and_then(|k| cual(k.as_str())) else { return };
    if !c.nada {
        return;
    }
    let agua = e.is_in_water(host) == Some(true);
    event.can_breathe = agua;
    event.consume = 1;
    event.refill = 300;
}

/// Ni comercia ni bebe lo del vendedor.
pub fn no_bebe(host: HostSide<'_>, event: &mut LivingEntityUseItemStartEvent) -> Flow {
    let HostSide::Server(host) = host else { return Flow::Continue };
    let kind = event.entity.and_then(|e| host.entity(u32::try_from(e).ok()?)?.kind(host)?.id(host));
    if kind.and_then(|k| cual(k.as_str())).is_some_and(|c| c.nada) {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

fn en_mano(host: &mut dyn ServerHost, j: PlayerRef, mano: Hand, s: Option<ItemStack>) {
    if let Some(vivo) = host.living(j.entity()) {
        let hueco = if mano == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
        let _ = vivo.set_equipment(host, hueco, s);
    }
}
/// Gasta uno de lo que lleva en la mano y le da `lleno`.
fn cambia(host: &mut dyn ServerHost, j: PlayerRef, mano: Hand, habia: &ItemStack, lleno: Option<ItemStack>) {
    if j.has_infinite_materials(host) == Some(true) {
        if let Some(l) = lleno {
            let _ = j.give_stack(host, l);
        }
    } else if let Some(resto) = habia.clone().shrink(1) {
        en_mano(host, j, mano, Some(resto));
        if let Some(l) = lleno {
            let _ = j.give_stack(host, l);
        }
    } else {
        en_mano(host, j, mano, lleno);
    }
}

/// Clic sobre ella: con un cubo de agua se la lleva; lo demás que haría el vendedor, no.
pub fn tocar(host: HostSide<'_>, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let c = cual(event.kind)?;
    if !c.nada {
        return None;
    }
    let agua = event.stack.is_some_and(|s| mod_api::Identifier::parse("minecraft:water_bucket").ok().and_then(|i| match &host { HostSide::Server(h) => h.item_key(&i), HostSide::Client(h) => h.item_key(&i) }) == Some(s.item()));
    if c.cubo.is_empty() || !agua {
        return Some(InteractionResult::Pass);
    }
    let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
    let e = host.entity(u32::try_from(event.entity).ok()?)?;
    let j = host.players().acting_player()?;
    let v = DATOS.get()?.get(host, Holder::Entity(e.id()), |v| v.clone()).unwrap_or_default();
    let mut c2 = Compound::new();
    if let Ok(Some(d)) = guarda(&v, &CodecContext::default()) {
        c2.insert("minecraft:custom_data".into(), Tag::Compound(d));
    }
    let mut lleno = ItemStack::new(host.item_key(&mod_api::Identifier::parse(c.cubo).ok()?)?, 1)?;
    let _ = lleno.set_components(c2);
    e.play_sound(host, "minecraft:item.bucket.fill_fish", 1.0, 1.0);
    e.discard(host);
    cambia(host, j, event.hand, event.stack?, Some(lleno));
    Some(InteractionResult::Success)
}

struct Huevo(&'static str);
#[mod_api::sunrise_part]
impl ItemPart for Huevo {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let j = host.player(event.player)?;
        let nivel = j.entity().level(host)?;
        let p: [i32; 3] = std::array::from_fn(|i| (event.hit.point[i] + f64::from(event.hit.face[i]) * 0.5).floor() as i32);
        nivel.spawn_mob(host, self.0, [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5], SpawnReason::SpawnItemUse)?;
        cambia(host, j, event.hand, event.stack, None);
        Some(InteractionResult::Success)
    }
}

/// El cubo lleno: al echarlo sobre un bloque pone agua en la casilla de al lado y suelta a la que llevaba.
struct Cubo(&'static str);
#[mod_api::sunrise_part]
impl ItemPart for Cubo {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let j = host.player(event.player)?;
        let nivel = j.entity().level(host)?;
        let p: [i32; 3] = std::array::from_fn(|i| (event.hit.point[i] + f64::from(event.hit.face[i]) * 0.5).floor() as i32);
        if nivel.block_state(host, p).and_then(|e| host.block_states().replaceable(e)) != Some(true) {
            return Some(InteractionResult::Fail);
        }
        let agua = {
            let m = host.block_states();
            m.key("minecraft:water").and_then(|b| m.default_state(b).ok())
        }?;
        nivel.set_block(host, p, agua, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).ok()?;
        soltar(host, nivel, p, self.0, event.stack);
        let vacio = host.item_key(&mod_api::Identifier::parse("minecraft:bucket").ok()?)?;
        if j.has_infinite_materials(host) != Some(true) {
            en_mano(host, j, event.hand, ItemStack::new(vacio, 1));
        }
        Some(InteractionResult::Success)
    }
}
fn soltar(host: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], id: &str, cubo: &ItemStack) {
    let Some(c) = cual(id) else { return };
    let guardado = cubo.components().and_then(|x| match x.as_nbt().get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(d)) => Some(leer(d)),
        _ => None,
    });
    let mut v = guardado.unwrap_or_default();
    if v.variante.is_empty() {
        v.variante = sortea(host, nivel, p, c);
    }
    v.de_cubo = true;
    *SUELTAS.lock().unwrap_or_else(PoisonError::into_inner) = Some(v);
    let at = [f64::from(p[0]) + 0.5, f64::from(p[1]) + 0.2, f64::from(p[2]) + 0.5];
    if let Some(e) = nivel.spawn_mob(host, c.id, at, SpawnReason::Bucket) {
        e.play_sound(host, "minecraft:item.bucket.empty_fish", 1.0, 1.0);
    }
}
