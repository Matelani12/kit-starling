//! Flecha y arco propios de un mod. La flecha es una entidad del mod con la física de las de Minecraft (`AbstractArrow`): cae,
//! frena en el agua, se clava, se recoge y desaparece al minuto. Lo que hace al dar a alguien lo traduce traduce.py
//! (`onHitEntity`). El arco se tensa como el normal (`BowItem`) y solo dispara sus flechas.
//!
//! Los datos los saca arcos.py de las clases del mod.
use std::sync::Arc;

use mod_api::{
    AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, AttachmentSyncCodec, BlockEntityDrawContext, ClipBlock, ClipFluid,
    ClipOutcome, CodecContext, CollisionContext, Compound, EntityPart, EntityRef, EntityRenderState, EntityRenderer, EntityRenderers,
    EntitySpawn, EquipmentSlot, GeneralEntityCategory, GeneralEntityTickEvent, GeneralSavePolicy, Hand, Holder, Host, HostSide,
    InteractionResult, ItemKey, ItemPart, ItemPlace, ItemStack, LevelRef, ParticleOptions, PlayerRef, Registrar, ReleaseUsingEvent, ServerHost, SoundSource,
    SpawnBody, StatType, Tag, UseAnimation, UseAnimationEvent, UseDurationEvent, UseItemEvent,
};

/// Lo que hace la flecha al dar en alguien, antes o en vez de lo normal.
pub trait AlDar: Send + Sync + 'static {
    fn da(&self, host: &mut dyn ServerHost, g: &Golpe);
}
pub struct Flecha {
    pub id: &'static str,
    /// Lo que se recoge del suelo.
    pub objeto: &'static str,
    pub ancho: f64,
    pub alto: f64,
    pub al_dar: Option<Box<dyn AlDar>>,
}
pub struct Arco {
    /// Qué objetos dispara, y qué entidad sale.
    pub balas: Vec<ItemKey>,
    pub flecha: &'static str,
    pub fuerza: f64,
    pub desvio: f64,
    pub datos: AttachmentKey<Vuelo>,
}

/// Lo que guarda cada flecha. `sacude` es lo único que necesita quien la dibuja.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vuelo {
    edad: i32,
    vida: i32,
    sacude: i32,
    clavada: Option<([i32; 3], String)>,
    critica: bool,
    dano: f64,
    empuje: i32,
    fuego: bool,
    /// 0 no se recoge, 1 sí, 2 solo en creativo.
    recoge: i32,
    pila: Compound,
}
pub struct Golpe {
    pub nivel: LevelRef,
    pub bala: EntityRef,
    pub quien: EntityRef,
    pub edad: i32,
    /// Se apunta antes: el mod puede borrar la flecha y luego pedir el golpe normal.
    dueno: Option<EntityRef>,
    v: Vuelo,
    va: [f64; 3],
}

fn num(c: &Compound, k: &str) -> f64 {
    match c.get(&k.into()) {
        Some(Tag::Int(x)) => f64::from(*x),
        Some(Tag::Double(x)) => f64::from_bits(*x),
        _ => 0.0,
    }
}
fn guarda(v: &Vuelo, _: &CodecContext) -> Result<Option<Compound>, AttachmentError> {
    let mut c = Compound::new();
    for (k, x) in [("edad", v.edad), ("vida", v.vida), ("sacude", v.sacude), ("critica", v.critica.into()), ("empuje", v.empuje), ("fuego", v.fuego.into()), ("recoge", v.recoge)] {
        c.insert(k.into(), Tag::Int(x));
    }
    c.insert("dano".into(), Tag::Double(v.dano.to_bits()));
    c.insert("pila".into(), Tag::Compound(v.pila.clone()));
    if let Some((p, s)) = &v.clavada {
        c.insert("clavada".into(), Tag::String(s.as_str().into()));
        for (k, x) in ["x", "y", "z"].iter().zip(p) {
            c.insert((*k).into(), Tag::Int(*x));
        }
    }
    Ok(Some(c))
}
fn abre(c: &Compound, _: &CodecContext) -> Result<Vuelo, AttachmentError> {
    let n = |k: &str| num(c, k) as i32;
    Ok(Vuelo {
        edad: n("edad"),
        vida: n("vida"),
        sacude: n("sacude"),
        critica: n("critica") != 0,
        empuje: n("empuje"),
        fuego: n("fuego") != 0,
        recoge: n("recoge"),
        dano: num(c, "dano"),
        pila: match c.get(&"pila".into()) {
            Some(Tag::Compound(x)) => x.clone(),
            _ => Compound::new(),
        },
        clavada: match c.get(&"clavada".into()) {
            Some(Tag::String(s)) => Some(([n("x"), n("y"), n("z")], s.to_string_lossy().to_string())),
            _ => None,
        },
    })
}
fn manda(v: &Vuelo, _: &CodecContext, _: bool) -> Result<Option<Compound>, AttachmentError> {
    let mut c = Compound::new();
    c.insert("sacude".into(), Tag::Int(v.sacude));
    Ok(Some(c))
}

static DATOS: std::sync::OnceLock<AttachmentKey<Vuelo>> = std::sync::OnceLock::new();
pub fn registrar(r: &mut dyn Registrar, clave: &'static str, todas: Vec<Flecha>) -> Option<AttachmentKey<Vuelo>> {
    let datos = r
        .register_attachment_type(AttachmentDescriptor::new(clave, Vuelo::default).serialize(AttachmentCodec::new(guarda, abre)).sync(AttachmentSyncCodec::new(manda, abre)))
        .ok()?;
    for f in todas {
        let objeto = r.item_key(f.objeto);
        let brillo = r.particle_key("minecraft:crit");
        // Cada tic se manda dónde está: aquí quien juega no calcula el vuelo por su cuenta, como en Java.
        let hecha = r.declare_general_entity(f.id, GeneralEntityCategory::Misc, f.ancho, f.alto, None, GeneralSavePolicy::Save, true, false, false, None, 4, 1, 1, &[]);
        if hecha.is_ok() {
            r.entity_part(f.id, Vuela { datos: datos.clone(), objeto, brillo: Some(ParticleOptions::simple(brillo)), medio: f.ancho / 2.0, alto: f.alto, al_dar: f.al_dar });
        }
    }
    let _ = DATOS.set(datos.clone());
    Some(datos)
}

struct Vuela {
    datos: AttachmentKey<Vuelo>,
    objeto: ItemKey,
    brillo: Option<ParticleOptions>,
    medio: f64,
    alto: f64,
    al_dar: Option<Box<dyn AlDar>>,
}

fn largo(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
fn suma(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn azar(host: &mut dyn ServerHost, nivel: LevelRef) -> f32 {
    nivel.with_random(host, |r| r.next_float()).unwrap_or(0.5)
}
fn hacia(v: [f64; 3]) -> (f32, f32) {
    (v[0].atan2(v[2]).to_degrees() as f32, v[1].atan2(v[0].hypot(v[2])).to_degrees() as f32)
}
fn es_jugador(host: &mut dyn ServerHost, e: EntityRef) -> Option<PlayerRef> {
    let quien = e.uuid(host)?;
    host.player(quien)
}

/// Lo que hace cualquier flecha al dar (`AbstractArrow.onHitEntity`).
pub fn golpe(host: &mut dyn ServerHost, g: &Golpe) {
    let mut n = (largo(g.va) * g.v.dano).clamp(0.0, 2_147_483_647.0).ceil() as i32;
    if g.v.critica {
        n += g.nivel.with_random(host, |r| r.next_int_bound(n / 2 + 2)).unwrap_or(0);
    }
    let ardia = g.quien.fire_ticks(host).unwrap_or(0);
    if g.v.fuego {
        let _ = g.quien.set_remaining_fire_ticks(host, ardia.max(100));
    }
    if g.quien.hurt(host, "minecraft:arrow", n as f32, Some(g.bala), g.dueno.or(Some(g.bala))) == Some(true) {
        if let Some(vivo) = host.living(g.quien) {
            let van = vivo.arrow_count(host).unwrap_or(0);
            let _ = vivo.set_arrow_count(host, van + 1);
            if g.v.empuje > 0 {
                let _ = vivo.knockback(host, f64::from(g.v.empuje) * 0.6, [-g.va[0], -g.va[2]]);
            }
        }
        let en = g.bala.position(host);
        suena(host, g.nivel, "minecraft:entity.arrow.hit", en);
        let _ = g.bala.discard(host);
    } else {
        let _ = g.quien.set_remaining_fire_ticks(host, ardia);
        rebota(host, g.bala, g.va);
    }
}
fn rebota(host: &mut dyn ServerHost, bala: EntityRef, va: [f64; 3]) {
    let _ = bala.set_delta_movement(host, va.map(|x| x * -0.1));
}
fn suena(host: &mut dyn ServerHost, nivel: LevelRef, que: &str, en: Option<[f64; 3]>) {
    let tono = 1.2 / (azar(host, nivel) * 0.2 + 0.9);
    if let Some(en) = en {
        let _ = nivel.play_sound(host, que, en, SoundSource::Neutral, 1.0, tono, None);
    }
}

impl Vuela {
    fn recogida(&self, host: &mut dyn ServerHost, nivel: LevelRef, bala: EntityRef, p: [f64; 3], v: &Vuelo) -> bool {
        let (a, b) = (self.medio + 1.0, 0.5);
        let mut cerca = Vec::new();
        let _ = nivel.visit_entities_in(host, [p[0] - a, p[1] - b, p[2] - a], [p[0] + a, p[1] + self.alto + b, p[2] + a], &mut |e| {
            cerca.push(e);
            std::ops::ControlFlow::Continue(())
        });
        for e in cerca {
            let Some(j) = es_jugador(host, e) else { continue };
            if j.is_spectator(host) != Some(false) {
                continue;
            }
            let gratis = j.has_infinite_materials(host) == Some(true);
            let cogida = match v.recoge {
                1 => {
                    let pila = ItemStack::from_nbt(host, &v.pila).unwrap_or_else(|| ItemStack::of(self.objeto));
                    matches!(j.give_stack(host, pila), Ok(None))
                }
                2 => gratis,
                _ => false,
            };
            if cogida {
                if v.recoge == 2 {
                    let _ = nivel.play_sound(host, "minecraft:entity.item.pickup", p, SoundSource::Players, 0.2, 2.0, None);
                }
                let _ = bala.discard(host);
                return true;
            }
        }
        false
    }

    fn avanza(&self, host: &mut dyn ServerHost, nivel: LevelRef, bala: EntityRef, p: [f64; 3], mut va: [f64; 3], giro: [f32; 2], v: &mut Vuelo) {
        v.edad += 1;
        v.sacude = (v.sacude - 1).max(0);
        if let Some((donde, era)) = &v.clavada {
            let sigue = nivel.block_state(host, *donde).and_then(|s| host.block_state_string(s)).is_none_or(|s| s == *era);
            if sigue {
                v.vida += 1;
                if v.vida >= 1200 {
                    let _ = bala.discard(host);
                } else if v.sacude == 0 {
                    self.recogida(host, nivel, bala, p, v);
                }
                return;
            }
            v.clavada = None;
            v.vida = 0;
        }
        let moja = bala.is_in_water(host) == Some(true);
        let fin = suma(p, va);
        let (mut hasta, mut da) = (fin, None);
        if let Ok(ClipOutcome::Hit(h)) = nivel.clip(host, p, fin, ClipBlock::Collider, ClipFluid::None, CollisionContext::Empty) {
            if !h.miss {
                hasta = h.location;
                da = Some(h.block);
            }
        }
        // Quien la tira no se da a sí mismo al salir.
        let dueno = bala.owner(host).filter(|_| v.edad < 5);
        let margen = (f64::from(v.edad - 2) / 20.0).clamp(0.0, 0.3);
        let hay = nivel.ray_trace_entities(host, p, hasta, margen, Some(bala)).unwrap_or_default();
        let toca = hay.into_iter().filter(|h| Some(h.entity) != dueno).filter(|h| pega(host, h.entity)).min_by(|a, b| a.distance.total_cmp(&b.distance));
        if v.critica {
            if let Some(brillo) = &self.brillo {
                let _ = nivel.send_particles(host, brillo, None, suma(p, va.map(|x| x * 0.5)), [0.1; 3], 0.0, 2);
            }
        }
        if let Some(h) = toca {
            let _ = bala.teleport_to(host, h.location, None);
            let g = Golpe { nivel, dueno: bala.owner(host), bala, quien: h.entity, edad: v.edad, v: v.clone(), va };
            match &self.al_dar {
                Some(x) => x.da(host, &g),
                None => golpe(host, &g),
            }
            return;
        }
        if let Some(bloque) = da {
            let atras = va.map(|x| if x == 0.0 { 0.0 } else { x.signum() * -0.05 });
            let (y, x) = hacia(va);
            let _ = bala.teleport_to(host, suma(hasta, atras), Some([y, x]));
            let _ = bala.set_delta_movement(host, [0.0; 3]);
            suena(host, nivel, "minecraft:entity.arrow.hit", Some(hasta));
            v.clavada = nivel.block_state(host, bloque).and_then(|s| host.block_state_string(s)).map(|s| (bloque, s));
            v.sacude = 7;
            v.critica = false;
            return;
        }
        let (y, x) = hacia(va);
        let gira = |de: f32, a: f32| de + ((a - de + 540.0).rem_euclid(360.0) - 180.0) * 0.2;
        let mira = if v.edad == 1 { [y, x] } else { [gira(giro[0], y), gira(giro[1], x)] };
        let _ = bala.teleport_to(host, fin, Some(mira));
        va = va.map(|x| x * if moja { 0.6 } else { 0.99 });
        va[1] -= 0.05;
        let _ = bala.set_delta_movement(host, va);
    }
}
fn pega(host: &mut dyn ServerHost, e: EntityRef) -> bool {
    match es_jugador(host, e) {
        Some(j) => j.is_spectator(host) == Some(false),
        None => host.living(e).is_some() && e.is_alive(host) != Some(false) || host.minecart(e).is_some(),
    }
}

#[mod_api::sunrise_part]
impl EntityPart for Vuela {
    fn general_entity_tick(&self, event: &mut GeneralEntityTickEvent<'_>) {
        let s = &mut event.subject;
        let Some((bala, p, va, giro)) = s.with_view(|v| (v.handle(), v.position(), v.delta_movement(), v.rotation())) else { return };
        let host = s.host();
        let Some(nivel) = bala.level(host) else { return };
        let en = Holder::Entity(bala.id());
        // La que sale con /summon no trae nada: daño normal y se puede recoger.
        let antes = self.datos.get_existing(host, en, |x| x.cloned()).ok().flatten();
        let mut v = antes.clone().unwrap_or(Vuelo { dano: 2.0, recoge: 1, ..Vuelo::default() });
        self.avanza(host, nivel, bala, p, va, giro, &mut v);
        if bala.position(host).is_some() {
            let _ = self.datos.set(host, en, v);
        }
    }
}

const TOPE: i32 = 72_000;
fn nivel_de(host: &dyn Host, pila: &ItemStack, cual: &str) -> i32 {
    let Some(c) = pila.to_nbt(host) else { return 0 };
    let Some(Tag::Compound(c)) = c.get(&"components".into()) else { return 0 };
    let Some(Tag::Compound(c)) = c.get(&"minecraft:enchantments".into()) else { return 0 };
    num(c, cual) as i32
}

impl Arco {
    /// La primera flecha que sirva: manos y luego la mochila, como `Player.getProjectile`.
    fn bala(&self, host: &mut dyn ServerHost, j: PlayerRef) -> Option<(ItemPlace, ItemStack)> {
        let player = j.uuid();
        let manos = [Hand::Off, Hand::Main].map(|hand| ItemPlace::PlayerHand { player, hand });
        manos.into_iter().chain((0..36).map(|slot| ItemPlace::PlayerSlot { player, slot })).find_map(|p| {
            let s = p.with_stack(host, |s| s.project()).flatten()?;
            self.balas.contains(&s.item()).then_some((p, s))
        })
    }
    fn dispara(&self, host: &mut dyn ServerHost, arco: &ItemStack, llevaba: i32) -> Option<()> {
        let j = host.players().acting_player()?;
        let (yo, nivel) = (j.entity(), j.level(host)?);
        let vivo = host.living(yo)?;
        let gratis = j.has_infinite_materials(host) == Some(true);
        let hay = self.bala(host, j);
        if hay.is_none() && !gratis {
            return None;
        }
        let f = llevaba as f32 / 20.0;
        let f = ((f * f + f * 2.0) / 3.0).min(1.0);
        if f < 0.1 {
            return None;
        }
        let infinita = gratis || nivel_de(host, arco, "minecraft:infinity") > 0;
        let una = hay.as_ref().and_then(|(_, s)| s.clone().split(1).taken).or_else(|| Some(ItemStack::of(*self.balas.first()?)))?;
        match hay {
            Some((ItemPlace::PlayerSlot { slot, .. }, pila)) if !infinita => {
                let _ = j.set_inventory_slot(host, slot as u32, pila.shrink(1));
            }
            Some((ItemPlace::PlayerHand { hand, .. }, pila)) if !infinita => {
                let _ = vivo.set_hand_item(host, hand, pila.shrink(1));
            }
            _ => {}
        }
        let ojos = yo.eye_position(host)?;
        let [giro, sube] = yo.rotation(host)?.map(|x| f64::from(x).to_radians());
        let mut va = [-giro.sin() * sube.cos(), -sube.sin(), giro.cos() * sube.cos()];
        let l = largo(va);
        for x in &mut va {
            let t = nivel.with_random(host, |r| r.next_double() - r.next_double()).unwrap_or(0.0);
            *x = (*x / l + 0.0172275 * self.desvio * t) * f64::from(f) * self.fuerza;
        }
        let m = yo.delta_movement(host).unwrap_or_default();
        let salta = if yo.on_ground(host) == Some(true) { 0.0 } else { m[1] };
        va = suma(va, [m[0], salta, m[2]]);
        let mut sale = EntitySpawn::new(SpawnBody::General);
        sale.velocity = va;
        let (y, x) = hacia(va);
        sale.rotation = Some([y, x]);
        sale.owner = Some(yo);
        let poder = nivel_de(host, arco, "minecraft:power");
        let vuelo = Vuelo {
            critica: f >= 1.0,
            dano: if poder > 0 { 2.5 + 0.5 * f64::from(poder) } else { 2.0 },
            empuje: nivel_de(host, arco, "minecraft:punch"),
            fuego: nivel_de(host, arco, "minecraft:flame") > 0,
            recoge: if infinita { 2 } else { 1 },
            pila: una.to_nbt(host).unwrap_or_default(),
            ..Vuelo::default()
        };
        let mano = if vivo.with_equipment(host, EquipmentSlot::MainHand, |s| s.item() == arco.item()) == Some(true) { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
        if let Some(bala) = nivel.spawn_entity(host, self.flecha, [ojos[0], ojos[1] - 0.1, ojos[2]], &sale) {
            let _ = self.datos.set(host, Holder::Entity(bala.id()), vuelo);
        }
        let _ = vivo.hurt_and_break(host, mano, 1);
        let tono = 1.0 / (azar(host, nivel) * 0.4 + 1.2) + f * 0.5;
        let en = yo.position(host)?;
        let _ = nivel.play_sound(host, "minecraft:entity.arrow.shoot", en, SoundSource::Players, 1.0, tono, None);
        if let Some(n) = arco.item().id(host).map(|x| x.to_string()) {
            let _ = j.award_stat(host, StatType::Used, &n, 1);
        }
        Some(())
    }
}

#[mod_api::sunrise_part]
impl ItemPart for Arco {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        // Tensar lo hace el propio juego (el objeto se «usa» como si se comiera, sin acabar nunca): aquí solo se niega.
        let HostSide::Server(host) = host else { return None };
        let j = host.player(event.player)?;
        (j.has_infinite_materials(host) != Some(true) && self.bala(host, j).is_none()).then_some(InteractionResult::Fail)
    }
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = TOPE;
    }
    fn use_animation(&self, _: &dyn Host, event: &mut UseAnimationEvent<'_>) {
        *event.animation = UseAnimation::Bow;
    }
    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        if let HostSide::Server(host) = host {
            event.used = self.dispara(host, event.stack, TOPE - event.time_left).is_some();
        }
    }
}

/// El dibujo: el modelo de la flecha de Minecraft (`ArrowModel`) con la textura del mod.
pub struct Dibujo {
    pub textura: &'static str,
    pub datos: AttachmentKey<Vuelo>,
}
pub fn dibujar(todas: &mut dyn EntityRenderers, cuales: &[(&'static str, &'static str)]) {
    let Some(datos) = DATOS.get() else { return };
    for (id, textura) in cuales {
        todas.register((*id).to_owned(), Arc::new(Dibujo { textura, datos: datos.clone() }));
    }
}
impl EntityRenderer for Dibujo {
    fn submit(&self, e: &EntityRenderState, d: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let sacude = e.attachments.as_ref().and_then(|a| a.get(&self.datos).ok().flatten()).map_or(0, |v| v.sacude) as f32 - d.partial();
        let tiembla = if sacude > 0.0 { -(sacude * 3.0).sin() * sacude } else { 0.0 };
        d.push();
        d.rotate_about([0.0, 1.0, 0.0], e.yaw - 90.0, [0.0; 3]);
        d.rotate_about([0.0, 0.0, 1.0], e.pitch + tiembla, [0.0; 3]);
        d.scale([0.9 / 16.0; 3]);
        let cara = |d: &mut dyn BlockEntityDrawContext, c: [[f32; 3]; 4], [a, b, x, y]: [f32; 4]| {
            d.quad(self.textura, c, [a, b, x, y], 0xFF_FFFF);
            d.quad(self.textura, [c[3], c[2], c[1], c[0]], [x, b, a, y], 0xFF_FFFF);
        };
        d.push();
        d.translate([-11.0, 0.0, 0.0]);
        d.rotate_about([1.0, 0.0, 0.0], 45.0, [0.0; 3]);
        d.scale([0.8; 3]);
        cara(d, [[0.0, -2.5, -2.5], [0.0, 2.5, -2.5], [0.0, 2.5, 2.5], [0.0, -2.5, 2.5]], [0.0, 2.5, 2.5, 5.0]);
        d.pop();
        for g in [45.0, 135.0] {
            d.push();
            d.rotate_about([1.0, 0.0, 0.0], g, [0.0; 3]);
            cara(d, [[-12.0, -2.0, 0.0], [-12.0, 2.0, 0.0], [4.0, 2.0, 0.0], [4.0, -2.0, 0.0]], [0.0, 0.0, 8.0, 2.5]);
            d.pop();
        }
        d.pop();
        Ok(())
    }
}
