//! Tabla de cortar: guarda una pila; con la herramienta de una receta se corta de una en una. Con la mano vacía se recoge;
//! agachado y con una herramienta, queda clavada. La pila va en un hueco de contenedor (tolvas, comparador y caída al
//! romperla los pone Starling).
//!
//! Portado de `CuttingBoardBlock`, `CuttingBoardBlockEntity` y `CuttingBoardRenderer` de Farmer's Delight (vectorwing,
//! licencia MIT); las recetas, sonidos y textos de cada mod los saca tablas.py.
use std::sync::OnceLock;

use mod_api::{
    AnalogOutputEvent, BlockEntityPart, BlockEntityRef, BlockEntitySubmitEvent, BlockEntityUpdateTagEvent, BlockKey, BlockPart,
    BlockState, BlockUpdateFlags, CanSurviveEvent, ClientHost, Compound, ContentsChangedEvent, Direction, Hand, HasAnalogOutputEvent,
    Host, HostSide, Identifier, InteractionResult, ItemDisplayContext, ItemKey, ItemStack, LevelHost, LevelRandomHost, LevelRef,
    LevelSide, LevelTicksHost, ModContainer, ParticleOptions, PlayerRef, Registrar, RightClickBlockEvent, ServerHost, SoundSource,
    SupportType, LevelDimension, Tag, Text, UpdateShapeEvent, UseItemOnEvent, BlockFace, HostTransaction, StateForPlacementEvent, BlockMetadata,
    EquipmentSlot, Flow, HostBlockStates, ItemIdLookup, ParticleKey,
};

pub struct Receta {
    /// Objetos o `#etiquetas`.
    pub entra: &'static [&'static str],
    pub util: &'static [&'static str],
    /// Objeto, cuántos y probabilidad de cada uno.
    pub sale: &'static [(&'static str, u32, f32)],
    pub sonido: &'static str,
}
/// Sonido, volumen y tono.
type Son = (&'static str, f32, f32);

pub struct Tabla {
    pub bloque: &'static str,
    pub poner: Son,
    pub quitar: Son,
    pub tallar: Option<Son>,
    /// Sonido al cortar según la etiqueta de la herramienta, si la receta no trae el suyo.
    pub corta: &'static [(&'static str, &'static str, f32, f32)],
    /// Etiqueta de lo que se ve tumbado aunque sea un bloque.
    pub planos: &'static str,
    pub fortuna: f64,
    pub no_sirve: &'static str,
    pub quedan: &'static str,
    pub recetas: &'static [Receta],
}

/// Tablas sin apoyo, que se rompen al final del tic.
static CAEN: std::sync::Mutex<Vec<(LevelDimension, [i32; 3])>> = std::sync::Mutex::new(Vec::new());
static AIRE: OnceLock<BlockKey> = OnceLock::new();
static MIGAS: OnceLock<ParticleKey> = OnceLock::new();
static TABLAS: OnceLock<std::sync::Mutex<Vec<(BlockKey, &'static Tabla)>>> = OnceLock::new();
struct Pieza(&'static Tabla);
struct Vista(&'static Tabla);

fn todas() -> std::sync::MutexGuard<'static, Vec<(BlockKey, &'static Tabla)>> {
    TABLAS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn registrar(r: &mut dyn Registrar, t: &'static Tabla) {
    let tipo = r.block_entity_type(t.bloque).blocks(&[t.bloque]).build();
    let bloque = r.block_key(t.bloque);
    let _ = AIRE.set(r.block_key("minecraft:air"));
    let _ = MIGAS.set(r.particle_key("minecraft:item"));
    r.block_container(&bloque, ModContainer { slots: 1, faces: std::array::from_fn(|_| vec![0]), inputs: vec![0], outputs: vec![0], insert_rules: vec![], menu: None });
    r.block_part(bloque, Pieza(t));
    r.block_entity_part(&tipo, Vista(t));
    todas().push((bloque, t));
}

fn mira<'a>(h: &'a HostSide<'_>) -> &'a dyn Host {
    match h {
        HostSide::Server(h) => &**h,
        HostSide::Client(h) => &**h,
    }
}
fn en_etiqueta(h: &dyn Host, item: ItemKey, etiqueta: &str) -> bool {
    let k = Identifier::parse(etiqueta).ok().and_then(|i| h.tags().key(&i));
    k.is_some_and(|k| h.tags().is_in_tag(item, k.typed()) == Some(true))
}
fn es(h: &dyn Host, item: ItemKey, lista: &[&str]) -> bool {
    lista.iter().any(|x| match x.strip_prefix('#') {
        Some(e) => en_etiqueta(h, item, e),
        None => Identifier::parse(x).ok().and_then(|i| h.item_key_of(&i)) == Some(item),
    })
}
fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
}
fn suena(h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], s: Son) {
    nivel.play_sound(h, s.0, centro(p), SoundSource::Blocks, s.1, s.2, None);
}
fn guardado(h: &dyn Host, e: BlockEntityRef) -> Option<ItemStack> {
    e.item_slot(h, 0).ok().flatten().filter(|s| s.count() > 0)
}
fn pon_hueco(h: &mut dyn ServerHost, e: BlockEntityRef, pila: Option<ItemStack>) -> bool {
    let bien = h.transaction(|h, tx| e.set_item_slot(h, tx, 0, pila)).is_ok();
    let _ = e.set_changed(h);
    bien
}
fn tallado(h: &dyn Host, e: BlockEntityRef) -> bool {
    matches!(e.data(h).unwrap_or_default().get(&"Carved".into()), Some(Tag::Byte(1)))
}
/// Lo que guarda la entidad para quien mira: la pila escrita y si está clavada.
fn apunta(h: &mut dyn ServerHost, e: BlockEntityRef, clavada: Option<bool>) {
    let pila = guardado(h, e);
    let clavada = pila.is_some() && clavada.unwrap_or_else(|| tallado(h, e));
    let mut t = Compound::new();
    // En una lista: `merge_data` mezcla los compuestos, pero las listas las cambia enteras.
    t.insert("Item".into(), Tag::List(pila.and_then(|p| p.to_nbt(h)).map(Tag::Compound).into_iter().collect()));
    t.insert("Carved".into(), Tag::Byte(i8::from(clavada)));
    let antes = e.data(h).unwrap_or_default();
    if t.iter().any(|(k, v)| antes.get(k) != Some(v)) {
        let _ = e.merge_data(h, t);
        let _ = e.sync(h);
    }
}
/// Cuánto de `mano` cabe en la tabla; 0 si nada.
fn cabe(h: &dyn Host, e: BlockEntityRef, mano: &ItemStack) -> u32 {
    let tope = h.max_stack_size(mano.item()).unwrap_or(64).min(64);
    let dentro = match guardado(h, e) {
        None => 0,
        Some(x) => {
            let sin = |p: &ItemStack| {
                let mut t = p.to_nbt(h)?;
                t.remove(&"count".into());
                Some(t)
            };
            if x.item() != mano.item() || sin(&x) != sin(mano) {
                return 0;
            }
            x.count()
        }
    };
    tope.saturating_sub(dentro).min(mano.count())
}
/// Mete lo que quepa y devuelve cuánto.
fn mete(h: &mut dyn ServerHost, e: BlockEntityRef, mano: &ItemStack) -> u32 {
    let n = cabe(h, e, mano);
    if n == 0 {
        return 0;
    }
    let ya = guardado(h, e).map_or(0, |x| x.count());
    let Some(nueva) = mano.clone().split(n).taken else { return 0 };
    if {
        let mut nueva = nueva;
        nueva.set_count(ya + n).is_ok() && pon_hueco(h, e, Some(nueva))
    } { n } else { 0 }
}
fn con(p: &ItemStack, cuantos: u32) -> Option<ItemStack> {
    let mut p = p.clone();
    p.set_count(cuantos).ok()?;
    Some(p)
}
fn deja_mano(h: &mut dyn ServerHost, j: PlayerRef, pila: Option<ItemStack>) {
    if let Some(vivo) = h.living(j.entity()) {
        let _ = vivo.set_hand_item(h, Hand::Main, pila);
    }
}
fn fortuna(h: &dyn Host, p: &ItemStack) -> f64 {
    let Some(c) = p.to_nbt(h) else { return 0.0 };
    let Some(Tag::Compound(c)) = c.get(&"components".into()) else { return 0.0 };
    let Some(Tag::Compound(e)) = c.get(&"minecraft:enchantments".into()) else { return 0.0 };
    match e.get(&"minecraft:fortune".into()) {
        Some(Tag::Int(n)) => f64::from(*n),
        _ => 0.0,
    }
}

impl Tabla {
    fn corta_con(&self, h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], e: BlockEntityRef, j: PlayerRef, mano: &ItemStack, lado: [i32; 2]) -> bool {
        if tallado(h, e) {
            return false;
        }
        let Some(dentro) = guardado(h, e) else { return false };
        let Some(r) = self.recetas.iter().find(|r| es(h, dentro.item(), r.entra) && es(h, mano.item(), r.util)) else {
            if !self.no_sirve.is_empty() {
                let _ = j.action_bar(h, Text::translate(self.no_sirve, vec![]));
            }
            return false;
        };
        let suerte = self.fortuna * fortuna(h, mano);
        for (objeto, cuantos, prob) in r.sale {
            let mut n = *cuantos;
            for _ in 0..*cuantos {
                let x = nivel.with_random(h, |a| a.next_float()).unwrap_or(0.0);
                if f64::from(x) > f64::from(*prob) + suerte {
                    n -= 1;
                }
            }
            let Some(clave) = Identifier::parse(objeto).ok().and_then(|i| h.item_key_of(&i)) else { continue };
            if let Some(pila) = ItemStack::new(clave, n) {
                let (dx, dz) = (f64::from(lado[0]), f64::from(lado[1]));
                let en = [f64::from(p[0]) + 0.5 + dx * 0.2, f64::from(p[1]) + 0.2, f64::from(p[2]) + 0.5 + dz * 0.2];
                let empuje = [f64::from(lado[0] as f32 * 0.2), 0.0, f64::from(lado[1] as f32 * 0.2)];
                let _ = nivel.spawn_item_with_motion(h, en[0], en[1], en[2], pila, empuje, 0);
            }
        }
        if let Some(vivo) = h.living(j.entity()) {
            let _ = vivo.hurt_and_break(h, EquipmentSlot::MainHand, 1);
        }
        // Migas del objeto y sonido: el de la receta o el de la herramienta.
        if let Some(tipo) = MIGAS.get() {
            let mut migas = ParticleOptions::item(*tipo, vec![]);
            migas.item_stack = Some(dentro.clone());
            nivel.send_particles(h, &migas, None, [f64::from(p[0]) + 0.5, f64::from(p[1]) + 0.2, f64::from(p[2]) + 0.5], [0.1; 3], 0.05, 5);
        }
        let sonido = if !r.sonido.is_empty() {
            (r.sonido, 1.0, 1.0)
        } else if let Some((_, s, v, t)) = self.corta.iter().find(|(e, ..)| !e.is_empty() && en_etiqueta(h, mano.item(), e)) {
            (*s, *v, *t)
        } else {
            ("minecraft:block.wood.break", 1.0, 0.8)
        };
        suena(h, nivel, p, sonido);
        let resto = dentro.count() - 1;
        pon_hueco(h, e, con(&dentro, resto).filter(|_| resto > 0));
        apunta(h, e, None);
        if !self.quedan.is_empty() {
            let texto = if resto > 0 { Text::translate(self.quedan, vec![Text::literal(resto.to_string())]) } else { Text::literal("") };
            let _ = j.action_bar(h, texto);
        }
        true
    }
}

/// Hacia dónde salen los trozos: a la izquierda de quien la puso (`facing` girado en sentido antihorario).
fn izquierda(h: &(impl mod_api::HostBlockStates + ?Sized), s: BlockState) -> [i32; 2] {
    match h.block_states().property(s, "facing").ok().flatten().as_deref() {
        Some("north") => [-1, 0],
        Some("south") => [1, 0],
        Some("west") => [0, 1],
        _ => [0, -1],
    }
}
fn apoyo(l: &(impl LevelHost + ?Sized), p: [i32; 3]) -> Option<bool> {
    let bajo = [p[0], p[1] - 1, p[2]];
    Some(l.block_face_sturdy(bajo, BlockFace::Up, SupportType::Rigid)? || l.block_face_sturdy(bajo, BlockFace::Up, SupportType::Center)?)
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        if c.hand != Hand::Main {
            return Some(InteractionResult::Pass);
        }
        let h = mira(&host);
        let j = h.player(c.player)?;
        let nivel = j.level(h)?;
        let e = h.block_entity(nivel, c.pos)?;
        let gratis = j.has_infinite_materials(h) == Some(true);
        let lado = izquierda(h, event.state);
        // Como el original, solo cuenta la mano principal.
        let Some(mano) = c.stack.filter(|p| p.count() > 0).cloned() else {
            if guardado(h, e).is_none() {
                return Some(InteractionResult::Consume);
            }
            if let HostSide::Server(host) = host {
                let dentro = guardado(host, e)?;
                pon_hueco(host, e, None);
                apunta(host, e, Some(false));
                if !gratis {
                    let _ = j.give_stack(host, dentro);
                }
                suena(host, nivel, c.pos, self.0.quitar);
            }
            return Some(InteractionResult::Success);
        };
        let puede = !tallado(h, e) && cabe(h, e, &mano) > 0;
        let HostSide::Server(host) = host else {
            let sirve = self.0.recetas.iter().any(|r| guardado(h, e).is_some_and(|d| es(h, d.item(), r.entra))) && self.0.recetas.iter().any(|r| es(h, mano.item(), r.util));
            return Some(if !puede && sirve { InteractionResult::Success } else { InteractionResult::Consume });
        };
        if puede {
            let n = mete(host, e, &mano);
            apunta(host, e, Some(false));
            if !gratis && n > 0 {
                deja_mano(host, j, mano.clone().shrink(n));
            }
            suena(host, nivel, c.pos, self.0.poner);
            return Some(InteractionResult::Success);
        }
        let hecho = self.0.corta_con(host, nivel, c.pos, e, j, &mano, lado);
        Some(if hecho { InteractionResult::Success } else { InteractionResult::Consume })
    }

    /// Las tolvas cambian el hueco sin pasar por aquí: quien mira tiene que enterarse.
    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        if event.observer.is_none()
            && let Some(e) = host.block_entity(event.level, [event.pos.x, event.pos.y, event.pos.z])
        {
            apunta(host, e, None);
        }
    }

    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let agua = Identifier::parse("minecraft:water").ok().and_then(|i| l.tags().key(&i));
        let en_agua = event.fluid.is_source() && agua.is_some_and(|k| event.fluid.is_in_tag(l.tags(), k.typed()) == Some(true));
        let s = l.block_states().with(event.state, "waterlogged", if en_agua { "true" } else { "false" }).ok()?;
        Some(Some(s))
    }

    fn can_survive(&self, level: LevelSide<'_>, event: &mut CanSurviveEvent) -> Option<bool> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        apoyo(l, [event.pos.x, event.pos.y, event.pos.z])
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if level.block_states().property(event.state, "waterlogged").ok().flatten().as_deref() == Some("true") {
            level.schedule_fluid_tick(p, "minecraft:water", 5);
        }
        // Devolver aire aquí perdería lo guardado: se rompe como se rompe un bloque, al acabar el tic.
        if event.direction == Direction::Down && apoyo(&*level, p) == Some(false) {
            CAEN.lock().unwrap_or_else(|e| e.into_inner()).push((event.dimension, p));
        }
        None
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    /// La misma cuenta que un cofre de un hueco, que es la del original.
    fn analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent) {
        if let Some(n) = level.container_signal([event.pos.x, event.pos.y, event.pos.z]) {
            event.output = n;
        }
    }
}

/// Rompe, con lo que sueltan, las tablas que se han quedado sin apoyo.
pub fn caen(host: &mut dyn ServerHost) {
    let hay = std::mem::take(&mut *CAEN.lock().unwrap_or_else(|e| e.into_inner()));
    for (dimension, p) in hay {
        let Some(nivel) = host.level(&dimension.key().to_string()) else { continue };
        let hueco = nivel.block(host, [p[0], p[1] - 1, p[2]]) == AIRE.get().copied();   // debajo solo queda aire
        if hueco && nivel.block(host, p).is_some_and(|b| todas().iter().any(|(x, _)| *x == b)) {
            let _ = nivel.destroy_block(host, p, true, None, None, false);
        }
    }
}
/// Agachado y con una herramienta, se clava en la tabla (`ToolCarvingEvent`).
pub fn talla(host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
    if let HostSide::Server(host) = host
        && clava(host, event).is_some()
    {
        return Flow::Cancel;
    }
    Flow::Continue
}
fn clava(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) -> Option<()> {
    let c = event.click;
    let j = host.player(c.player)?;
    if j.is_spectator(host) == Some(true) || j.entity().is_shift_key_down(host) != Some(true) {
        return None;
    }
    let nivel = j.level(host)?;
    let bloque = nivel.block(host, c.pos)?;
    let t = todas().iter().find(|(b, _)| *b == bloque)?.1;
    let son = t.tallar?;
    if c.hand != Hand::Main {
        return None;
    }
    let mano = c.stack.filter(|p| p.count() > 0)?.clone();
    let otra = |x: &str| Identifier::parse(x).ok().and_then(|i| host.item_key_of(&i)) == Some(mano.item());
    if host.item_default_component(mano.item(), "minecraft:tool").is_none() && !otra("minecraft:shears") && !otra("minecraft:trident") {
        return None;
    }
    let e = host.block_entity(nivel, c.pos)?;
    // Solo si cabe entera (una herramienta, en la tabla vacía).
    if tallado(host, e) || cabe(host, e, &mano) != mano.count() {
        return None;
    }
    mete(host, e, &mano);
    apunta(host, e, Some(true));
    if j.has_infinite_materials(host) != Some(true) {
        deja_mano(host, j, mano.clone().shrink(1));
    }
    suena(host, nivel, c.pos, son);
    *event.cancellation_result = InteractionResult::Success;
    Some(())
}

#[mod_api::sunrise_part]
impl BlockPart for Vista {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Vista {
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut t = Compound::new();
        t.insert("Item".into(), event.entity.nbt().get(&"Item".into()).cloned().unwrap_or(Tag::List(Vec::new())));
        t.insert("Carved".into(), event.entity.nbt().get(&"Carved".into()).cloned().unwrap_or(Tag::Byte(0)));
        Some(t)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::List(x)) = event.entity.nbt().get(&"Item".into()) else { return };
        let Some(Tag::Compound(x)) = x.first() else { return };
        let Some(pila) = ItemStack::from_nbt(host, x) else { return };
        let clavada = matches!(event.entity.nbt().get(&"Carved".into()), Some(Tag::Byte(1)));
        // `toYRot` de la dirección contraria a la que mira.
        let giro: f32 = match host.block_states().property(event.state, "facing").ok().flatten().as_deref() {
            Some("north") => 0.0,
            Some("east") => 90.0,
            Some("south") => 180.0,
            _ => 270.0,
        };
        let item = pila.item();
        let tope = host.max_stack_size(item).unwrap_or(64).max(1);
        let copias = if pila.count() > 1 { 1 + (pila.count() * 4).div_ceil(tope) } else { 1 };
        let bloque = host.item_uses_block_light(&pila, ItemDisplayContext::Fixed) && !en_etiqueta(host, item, self.0.planos);
        // Desorden fijo por objeto (el original usa la semilla de `java.util.Random`).
        let mut semilla = pila.to_nbt(host).map_or(1, |t| t.get(&"id".into()).map_or(1, |i| format!("{i:?}").bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()))));
        let mut azar = move || {
            semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((semilla >> 16) as f32 / 32768.0 - 1.0) * 0.15 * 0.5
        };
        for i in 0..copias {
            let (dx, dz) = if copias == 1 { (0.0, 0.0) } else { (azar(), azar()) };
            let d = &mut event.draw;
            d.push();
            if clavada {
                d.translate([0.5, 0.23, 0.5]);
                d.rotate_about([0.0, 1.0, 0.0], 180.0 - giro, [0.0; 3]);
                let z = if en_etiqueta(host, item, "minecraft:pickaxes") || en_etiqueta(host, item, "minecraft:hoes") {
                    225.0
                } else if es(host, item, &["minecraft:trident"]) {
                    135.0
                } else {
                    180.0
                };
                d.rotate_about([0.0, 0.0, 1.0], z, [0.0; 3]);
                d.scale([0.6; 3]);
            } else {
                let alto = if bloque { 0.27 } else { 0.08 };
                d.translate([0.5 + dx, alto + 0.03 * (i + 1) as f32, 0.5 + dz]);
                d.rotate_about([0.0, 1.0, 0.0], -giro, [0.0; 3]);
                if !bloque {
                    d.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
                }
                d.scale([if bloque { 0.8 } else { 0.6 }; 3]);
            }
            d.item(&pila, ItemDisplayContext::Fixed, None, i as i32);
            d.pop();
        }
    }
}
