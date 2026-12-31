//! Fogón: se enciende y se apaga con herramientas, cuece varias cosas a la vez, cada una en su sitio, con las recetas de
//! hoguera que tenga el juego, se enfría apagado, quema al pisarlo y suelta todo si le ponen encima un bloque.
//!
//! Portado de `AbstractStoveBlock`, `StoveBlock`, `AbstractStoveBlockEntity` y `AbstractStoveRenderer` de Farmer's Delight
//! (vectorwing, licencia MIT); posiciones, daño y sonidos de cada mod los saca fogones.py.
use mod_api::{
    BlockEntityPart, BlockEntityRef, BlockMetadata, BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityUpdateTagEvent,
    BlockPart, BlockState, BlockUpdateFlags, ClientHost, Compound, DamageTypeKey, AnimateTickEvent, EntityWrite,
    EquipmentSlot, Hand, Host, HostBlockStates, HostSide, HostTransaction, Identifier, InteractionResult, ItemDisplayContext,
    ItemIdLookup, ItemKey, ItemStack, LevelHost, LightLayer, LevelRandomHost, LevelRandomSide, LevelRef, LevelSide, StateForPlacementEvent, LightEmissionEvent,
    ModContainer, ParticleKey, ParticleOptions, PlayerRef, RecipeInput, Registrar, ServerHost, SoundSource, StepOnEvent,
    Tag, UseItemOnEvent,
};

pub struct Fogon {
    pub bloque: &'static str,
    /// Dónde va cada hueco en la parrilla (x, y en bloques, antes de tumbarlo).
    pub sitios: &'static [[f32; 2]],
    pub alto: f32,
    pub escala: f32,
    /// Caja de la parrilla, en bloques: lo que quema y lo que no puede tapar el de arriba.
    pub parrilla: [f64; 6],
    pub dano: f32,
    pub tipo_dano: &'static str,
    /// Tics que se enfría cada cosa por tic apagado.
    pub enfria: i32,
    pub luz: u8,
    pub mechero: &'static str,
    pub carga: &'static str,
    pub pala: bool,
    pub cubo: &'static str,
    pub apaga: &'static str,
    pub deja: (&'static str, f32),
    pub crepita: &'static str,
}

/// Estados encendidos vistos por el tic: en `step_on` el juego no deja leer propiedades.
static ENCENDIDOS: std::sync::Mutex<Vec<BlockState>> = std::sync::Mutex::new(Vec::new());
fn encendidos() -> std::sync::MutexGuard<'static, Vec<BlockState>> {
    ENCENDIDOS.lock().unwrap_or_else(|e| e.into_inner())
}

struct Pieza {
    f: &'static Fogon,
    dano: DamageTypeKey,
    humo: ParticleKey,
    llama: ParticleKey,
}
struct Vista(&'static Fogon);

pub fn registrar(r: &mut dyn Registrar, f: &'static Fogon) {
    let tipo = r.block_entity_type(f.bloque).blocks(&[f.bloque]).build();
    let bloque = r.block_key(f.bloque);
    let n = f.sitios.len();
    // Sin caras: el original no deja meter ni sacar con tolvas. El hueco guarda y suelta al romper.
    r.block_container(&bloque, ModContainer { slots: n, faces: std::array::from_fn(|_| Vec::new()), inputs: vec![], outputs: vec![], insert_rules: vec![], menu: None });
    let pieza = Pieza { f, dano: r.damage_type_key(f.tipo_dano), humo: r.particle_key("minecraft:smoke"), llama: r.particle_key("minecraft:flame") };
    r.block_part(bloque, pieza);
    r.block_entity_part(&tipo, Vista(f));
}

fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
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
fn es(h: &dyn Host, item: ItemKey, id: &str) -> bool {
    !id.is_empty() && Identifier::parse(id).ok().and_then(|i| h.item_key_of(&i)) == Some(item)
}
fn encendido(m: mod_api::BlockStates<'_>, s: BlockState) -> bool {
    m.property(s, "lit").ok().flatten().as_deref() == Some("true")
}
fn azar(h: &mut dyn ServerHost, nivel: LevelRef) -> f32 {
    nivel.with_random(h, |a| a.next_float()).unwrap_or(0.5)
}
fn suena(h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], s: &str, volumen: f32, tono: f32) {
    if !s.is_empty() {
        nivel.play_sound(h, s, centro(p), SoundSource::Blocks, volumen, tono, None);
    }
}
fn hueco(h: &dyn Host, e: BlockEntityRef, i: usize) -> Option<ItemStack> {
    e.item_slot(h, i as u32).ok().flatten().filter(|s| s.count() > 0)
}
fn pon_hueco(h: &mut dyn ServerHost, e: BlockEntityRef, i: usize, pila: Option<ItemStack>) -> bool {
    let bien = h.transaction(|h, tx| e.set_item_slot(h, tx, i as u32, pila)).is_ok();
    let _ = e.set_changed(h);
    bien
}
/// Lo que ve quien mira: una lista con una entrada por hueco (vacía si no hay nada).
/// Con ella va la luz de encima (`Luz`): la del propio bloque, opaco, dejaría la comida a oscuras.
fn apunta(h: &mut dyn ServerHost, e: BlockEntityRef, n: usize, nivel: LevelRef, p: [i32; 3]) {
    let lista = (0..n).map(|i| Tag::Compound(hueco(h, e, i).and_then(|p| p.to_nbt(h)).unwrap_or_else(Compound::new))).collect();
    let mut t = Compound::new();
    t.insert("Ver".into(), Tag::List(lista));
    let luz = [LightLayer::Sky, LightLayer::Block].map(|c| nivel.brightness(h, c, [p[0], p[1] + 1, p[2]]).unwrap_or(0));
    t.insert("Luz".into(), Tag::Int(luz[0] * 16 | (luz[1] * 16) << 8));
    let antes = e.data(h).unwrap_or_default();
    if ["Ver", "Luz"].iter().any(|k| antes.get(&(*k).into()) != t.get(&(*k).into())) {
        let _ = e.merge_data(h, t);
        let _ = e.sync(h);
    }
}
fn tiempos(h: &dyn Host, e: BlockEntityRef, clave: &str, n: usize) -> Vec<i32> {
    let mut v = match e.data(h).unwrap_or_default().get(&clave.into()) {
        Some(Tag::IntArray(v)) => v.clone(),
        _ => Vec::new(),
    };
    v.resize(n, 0);
    v
}
fn pon_tiempos(h: &mut dyn ServerHost, e: BlockEntityRef, t: Vec<i32>, total: Vec<i32>) {
    let mut c = Compound::new();
    c.insert("T".into(), Tag::IntArray(t));
    c.insert("TT".into(), Tag::IntArray(total));
    let _ = e.merge_data(h, c);
    let _ = e.set_changed(h);
}
/// La receta de hoguera de `pila`, preguntada al juego: (lo que sale, tics).
fn receta(h: &dyn Host, nivel: LevelRef, pila: &ItemStack) -> Option<(ItemStack, u32)> {
    let kind = Identifier::parse("minecraft:campfire_cooking").ok()?;
    let mut una = pila.clone();
    una.set_count(1).ok()?;
    let m = nivel.recipe_for(h, &kind, &RecipeInput::Single(una)).ok().flatten()?;
    Some((m.output, m.processing_time))
}
/// Si alguna receta de hoguera la admite (también vale en el cliente, que no siempre puede pedir la receta entera).
fn cocinable(h: &dyn Host, pila: &ItemStack) -> bool {
    h.recipes_of_type("minecraft:campfire_cooking").iter().any(|r| r.ingredients.iter().any(|i| i.test(h, pila)))
}
/// Si el bloque de encima tapa la parrilla.
fn tapado(h: &dyn Host, f: &Fogon, nivel: LevelRef, p: [i32; 3]) -> bool {
    let Some(s) = nivel.block_state(h, [p[0], p[1] + 1, p[2]]) else { return false };
    let estados = h.block_states();
    let c = &f.parrilla;
    s.outline(&estados).is_some_and(|cajas| cajas.iter().any(|b| (0..3).all(|k| b[k] < c[k + 3] - 1e-7 && b[k + 3] > c[k] + 1e-7)))
}
fn deja_mano(h: &mut dyn ServerHost, j: PlayerRef, mano: Hand, pila: Option<ItemStack>) {
    if let Some(vivo) = h.living(j.entity()) {
        let _ = vivo.set_hand_item(h, mano, pila);
    }
}
fn gasta(h: &mut dyn ServerHost, j: PlayerRef, mano: Hand) {
    let ranura = if mano == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
    if let Some(vivo) = h.living(j.entity()) {
        let _ = vivo.hurt_and_break(h, ranura, 1);
    }
}

impl Pieza {
    fn pon_lit(&self, h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], s: BlockState, on: bool) {
        let Ok(nuevo) = h.block_states().with(s, "lit", if on { "true" } else { "false" }) else { return };
        let _ = nivel.set_block(h, p, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let f = self.f;
        let c = event.click;
        let mano = c.stack.filter(|s| s.count() > 0)?.clone();
        let h = mira(&host);
        let j = h.player(c.player)?;
        let nivel = j.level(h)?;
        let lit = encendido(h.block_states(), event.state);
        let gratis = j.has_infinite_materials(h) == Some(true);
        let item = mano.item();
        if lit {
            if f.pala && en_etiqueta(h, item, "minecraft:shovels") {
                if let HostSide::Server(host) = host {
                    nivel.level_event(host, 1009, c.pos, 0);
                    self.pon_lit(host, nivel, c.pos, event.state, false);
                    gasta(host, j, c.hand);
                }
                return Some(InteractionResult::Success);
            }
            if !f.cubo.is_empty() && en_etiqueta(h, item, f.cubo) {
                if let HostSide::Server(host) = host {
                    suena(host, nivel, c.pos, f.apaga, 1.0, 1.0);
                    self.pon_lit(host, nivel, c.pos, event.state, false);
                    let vacio = Identifier::parse("minecraft:bucket").ok().and_then(|i| host.item_key_of(&i)).and_then(|k| ItemStack::new(k, 1));
                    if !gratis {
                        deja_mano(host, j, c.hand, vacio);
                    }
                }
                return Some(InteractionResult::Success);
            }
        } else {
            let pedernal = es(h, item, "minecraft:flint_and_steel") && !f.mechero.is_empty();
            if pedernal || (es(h, item, "minecraft:fire_charge") && !f.carga.is_empty()) {
                if let HostSide::Server(host) = host {
                    let (a, b) = (azar(host, nivel), azar(host, nivel));
                    if pedernal {
                        suena(host, nivel, c.pos, f.mechero, 1.0, a * 0.4 + 0.8);
                    } else {
                        suena(host, nivel, c.pos, f.carga, 1.0, (a - b) * 0.2 + 1.0);
                    }
                    self.pon_lit(host, nivel, c.pos, event.state, true);
                    if pedernal {
                        gasta(host, j, c.hand);
                    } else if !gratis {
                        deja_mano(host, j, c.hand, mano.clone().shrink(1));
                    }
                }
                return Some(InteractionResult::Success);
            }
        }
        if tapado(h, f, nivel, c.pos) || !cocinable(h, &mano) {
            return None;
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };
        let e = host.block_entity(nivel, c.pos)?;
        let n = f.sitios.len();
        let Some(i) = (0..n).find(|i| hueco(host, e, *i).is_none()) else { return Some(InteractionResult::Consume) };
        let (_, tics) = receta(host, nivel, &mano)?;
        let una = mano.clone().split(1).taken?;
        let (mut t, mut tt) = (tiempos(host, e, "T", n), tiempos(host, e, "TT", n));
        (t[i], tt[i]) = (0, tics as i32);
        if !pon_hueco(host, e, i, Some(una)) {
            return Some(InteractionResult::Consume);
        }
        pon_tiempos(host, e, t, tt);
        apunta(host, e, n, nivel, c.pos);
        if !gratis {
            deja_mano(host, j, c.hand, mano.clone().shrink(1));
        }
        suena(host, nivel, c.pos, f.deja.0, f.deja.1, 1.0);
        Some(InteractionResult::Success)
    }

    /// Se coloca encendido.
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        Some(Some(l.block_states().with(event.state, "lit", "true").ok()?))
    }

    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        Some(if encendido(host.block_states(), event.state) { self.f.luz } else { 0 })
    }

    fn step_on(&self, level: LevelRandomSide, event: &mut StepOnEvent<'_>) {
        let LevelRandomSide::Server(l) = level else { return };
        if event.stepping_carefully || !encendidos().contains(&event.state) || l.entity_type_is_living(event.kind) != Some(true) {
            return;
        }
        let p = [event.pos.x, event.pos.y + 1, event.pos.z];
        let c = &self.f.parrilla;
        if (0..3).all(|k| event.bounds[0][k] < f64::from(p[k]) + c[k + 3] && event.bounds[1][k] > f64::from(p[k]) + c[k]) {
            event.write_entity(EntityWrite::Hurt { damage_type: self.dano, amount: self.f.dano });
        }
    }

    fn animate_tick(&self, host: &mut dyn ClientHost, event: &mut AnimateTickEvent<'_>) {
        if !encendido(host.block_states(), event.state) {
            return;
        }
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let (dx, dz): (f64, f64) = match host.block_states().property(event.state, "facing").ok().flatten().as_deref() {
            Some("north") => (0.0, -1.0),
            Some("south") => (0.0, 1.0),
            Some("west") => (-1.0, 0.0),
            _ => (1.0, 0.0),
        };
        let lado = f64::from(event.random.next_float()) * 0.6 - 0.3;
        let alto = f64::from(event.random.next_float()) * 6.0 / 16.0;
        let en = [
            f64::from(p[0]) + 0.5 + if dx == 0.0 { lado } else { dx * 0.52 },
            f64::from(p[1]) + alto,
            f64::from(p[2]) + 0.5 + if dz == 0.0 { lado } else { dz * 0.52 },
        ];
        host.add_particle(&ParticleOptions::simple(self.humo), en, [0.0; 3]);
        host.add_particle(&ParticleOptions::simple(self.llama), en, [0.0; 3]);
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Vista {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Vista {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let f = self.0;
        let n = f.sitios.len();
        let tic = &mut event.subject;
        let Some((nivel, p, estado, e, ocupados)) = tic.with_view(|v| (v.level(), v.position(), v.state(), v.handle(), (0..n).any(|i| v.item_slot(i as u32).is_some_and(|s| s.count() > 0)))) else { return };
        let h = tic.host();
        let lit = encendido(h.block_states(), estado);
        if lit && !encendidos().contains(&estado) {
            encendidos().push(estado);
        }
        if lit && !f.crepita.is_empty() && azar(h, nivel) < 0.004 {
            suena(h, nivel, p, f.crepita, 1.0, 1.0);
        }
        if !ocupados {
            return;
        }
        if tapado(&*h, f, nivel, p) {
            for i in 0..n {
                if let Some(pila) = hueco(h, e, i) {
                    pon_hueco(h, e, i, None);
                    let c = centro(p);
                    let _ = nivel.spawn_item_with_motion(h, c[0], c[1], c[2], pila, [0.0, 0.1, 0.0], 10);
                }
            }
            apunta(h, e, n, nivel, p);
            return;
        }
        let (antes, tt) = (tiempos(h, e, "T", n), tiempos(h, e, "TT", n));
        let mut t = antes.clone();
        for i in 0..n {
            if !lit {
                t[i] = (t[i] - f.enfria).clamp(0, tt[i].max(0));
                continue;
            }
            let Some(pila) = hueco(h, e, i) else { continue };
            t[i] += 1;
            if t[i] < tt[i] {
                continue;
            }
            let hecho = receta(h, nivel, &pila).map_or(pila, |r| r.0);
            pon_hueco(h, e, i, None);
            let empuje = [f64::from(azar(h, nivel) - 0.5) * 0.02, 0.1, f64::from(azar(h, nivel) - 0.5) * 0.02];
            let _ = nivel.spawn_item_with_motion(h, f64::from(p[0]) + 0.5, f64::from(p[1]) + 1.0, f64::from(p[2]) + 0.5, hecho, empuje, 10);
        }
        if t != antes {
            pon_tiempos(h, e, t, tt);
        }
        // Cada tic: también cambia la luz de encima (al encender o apagar); solo escribe si algo cambia.
        apunta(h, e, n, nivel, p);
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut t = Compound::new();
        t.insert("Ver".into(), event.entity.nbt().get(&"Ver".into()).cloned().unwrap_or(Tag::List(Vec::new())));
        if let Some(luz) = event.entity.nbt().get(&"Luz".into()) {
            t.insert("Luz".into(), luz.clone());
        }
        Some(t)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::List(x)) = event.entity.nbt().get(&"Ver".into()) else { return };
        // Se mira al revés que el bloque, como en el original (`toYRot`).
        let giro: f32 = match host.block_states().property(event.state, "facing").ok().flatten().as_deref() {
            Some("north") => 0.0,
            Some("east") => 90.0,
            Some("south") => 180.0,
            _ => 270.0,
        };
        for (i, (sitio, x)) in self.0.sitios.iter().zip(x).enumerate() {
            let Tag::Compound(x) = x else { continue };
            let Some(pila) = ItemStack::from_nbt(host, x) else { continue };
            let d = &mut event.draw;
            if let Some(Tag::Int(luz)) = event.entity.nbt().get(&"Luz".into()) {
                d.set_light(*luz as u32);
            }
            d.push();
            d.translate([0.5, self.0.alto, 0.5]);
            d.rotate_about([0.0, 1.0, 0.0], -giro, [0.0; 3]);
            d.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
            d.translate([sitio[0], sitio[1], 0.0]);
            d.scale([self.0.escala; 3]);
            d.item(&pila, ItemDisplayContext::Fixed, None, i as i32);
            d.pop();
        }
    }
}
