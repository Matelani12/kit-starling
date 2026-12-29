//! La fundición en el servidor: fundidoras, controladores, aleadora, moldes, grifos, canales, desagües y tanques.
//! Los líquidos viven en la lista `tank` de cada bloque; las cuentas están en `core::smeltery`.
use crate::core::{recipes::Item, smeltery::{self as sm, Cast, Fluid, Made, Melt, Rate, Role, Site, Structure, Tank, Vessel}};
use crate::{nbt::{self, Get}, stack::{self, HostTags, TANK}, tables::output_stack};
use mod_api::{
    AnalogOutputEvent, BlockClick, BlockEntityPart, BlockEntityRef, BlockEntityScope, BlockEntityTickEvent, BlockEntityUpdateTagEvent, BlockKey, BlockPart, BlockState, BlockUpdateFlags, CanPlaceItemEvent, CanTakeItemThroughFaceEvent, Compound, Direction,
    Host, HostBlockStates, HostSide, HostTransaction, Identifier, InteractionResult, ItemStack, LevelRandomHost, LevelRef, LevelSide, MenuButtonEvent, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, PlacementSource, PlayerRef, Registrar, ServerHost,
    SetPlacedByEvent, SoundSource, StateForPlacementEvent, Tag, TagKey, Text, UseItemOnEvent, UseWithoutItemEvent,
};
use std::{collections::HashMap, ops::ControlFlow, sync::{Arc, LazyLock, Mutex, MutexGuard}};

pub type Pos = [i32; 3];
/// Ranuras de fundir como mucho: el contenedor de un bloque llega a 256 y dos son para el cubo.
pub const SLOTS: usize = 250;
pub const BUCKET: usize = SLOTS;
/// Datos del menú antes de las ranuras: fuego, fuego entero, temperatura, ranuras, modo del cubo.
pub const HEAD: usize = 5;
pub const BIG: [&str; 2] = ["tconstruct:smeltery", "tconstruct:foundry"];
pub const MELTER: &str = "tconstruct:melter";
pub const ALLOYER: &str = "tconstruct:alloyer";
pub const HEATER: &str = "tconstruct:heater";
pub const DUCT: &str = "tconstruct:duct";
/// Estado de una ranura en el menú; de 0 a 100 es el avance.
pub const NO_HEAT: i32 = -1;
pub const NO_SPACE: i32 = -2;
pub const NO_RECIPE: i32 = -3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Melter, Alloyer, Smeltery, Foundry, Heater, Tank(i64), CastingTank, Cast { table: bool, need: bool }, Faucet, Channel, Drain, Duct, Chute }
pub const KINDS: &[(&str, Kind)] = &[
    ("seared_melter", Kind::Melter), ("scorched_alloyer", Kind::Alloyer), ("smeltery_controller", Kind::Smeltery), ("foundry_controller", Kind::Foundry), ("seared_heater", Kind::Heater),
    ("seared_fuel_tank", Kind::Tank(4000)), ("seared_fuel_gauge", Kind::Tank(4000)), ("seared_ingot_tank", Kind::Tank(4320)), ("seared_ingot_gauge", Kind::Tank(4320)), ("seared_lantern", Kind::Tank(50)),
    ("scorched_fuel_tank", Kind::Tank(4000)), ("scorched_fuel_gauge", Kind::Tank(4000)), ("scorched_ingot_tank", Kind::Tank(4320)), ("scorched_ingot_gauge", Kind::Tank(4320)), ("scorched_lantern", Kind::Tank(50)),
    ("seared_casting_tank", Kind::CastingTank),
    ("seared_table", Kind::Cast { table: true, need: false }), ("seared_basin", Kind::Cast { table: false, need: false }), ("scorched_table", Kind::Cast { table: true, need: true }), ("scorched_basin", Kind::Cast { table: false, need: true }),
    ("seared_faucet", Kind::Faucet), ("scorched_faucet", Kind::Faucet), ("seared_channel", Kind::Channel), ("scorched_channel", Kind::Channel),
    ("seared_drain", Kind::Drain), ("scorched_drain", Kind::Drain), ("seared_duct", Kind::Duct), ("scorched_duct", Kind::Duct), ("seared_chute", Kind::Chute), ("scorched_chute", Kind::Chute),
];
pub fn kind_of(id: &str) -> Option<Kind> { let id = id.strip_prefix("tconstruct:")?; KINDS.iter().find(|k| k.0 == id).map(|k| k.1) }
impl Kind {
    /// Lo que cabe; en moldes y controladores depende de lo guardado (`cap`).
    pub fn capacity(self, c: &Compound) -> i64 {
        match self { Kind::Melter => 24 * sm::INGOT, Kind::Alloyer => 48 * sm::INGOT, Kind::Tank(n) => n, Kind::CastingTank => 4000, Kind::Channel => 40, Kind::Faucet => 90, _ => c.int("cap") }
    }
    pub fn slots(self) -> usize { match self { Kind::Melter => 4, Kind::Smeltery | Kind::Foundry => SLOTS + 2, Kind::CastingTank | Kind::Cast { .. } => 2, Kind::Heater | Kind::Duct | Kind::Chute => 1, _ => 0 } }
    fn rate(self) -> Rate { match self { Kind::Foundry => sm::FOUNDRY, Kind::Smeltery => sm::SMELTERY, _ => sm::MELTER } }
    fn menu(self) -> Option<&'static str> {
        Some(match self { Kind::Melter => MELTER, Kind::Alloyer => ALLOYER, Kind::Smeltery => BIG[0], Kind::Foundry => BIG[1], Kind::Heater => HEATER, Kind::Duct => DUCT, _ => return None })
    }
}

// ------------------------------------------------------------- mundo

pub const SIDES: [(Direction, Pos, &str); 6] = [
    (Direction::Down, [0, -1, 0], "down"), (Direction::Up, [0, 1, 0], "up"), (Direction::North, [0, 0, -1], "north"), (Direction::South, [0, 0, 1], "south"), (Direction::West, [-1, 0, 0], "west"), (Direction::East, [1, 0, 0], "east"),
];
/// Índice de la cara contraria en `SIDES`.
pub const fn back(side: usize) -> usize { side ^ 1 }
pub fn side_named(n: &str) -> usize { SIDES.iter().position(|s| s.2 == n).unwrap_or(2) }
pub fn step(p: Pos, side: usize) -> Pos { std::array::from_fn(|i| p[i] + SIDES[side].1[i]) }
fn middle(p: Pos) -> [f64; 3] { p.map(|v| f64::from(v) + 0.5) }
pub fn prop(host: &dyn Host, s: BlockState, k: &str) -> String { let m = host.block_states(); s.property(&m, k).ok().flatten().map(str::to_owned).unwrap_or_default() }
fn with(host: &dyn Host, s: BlockState, k: &str, v: &str) -> BlockState { let m = host.block_states(); s.with(&m, k, v).unwrap_or(s) }
/// Cambia propiedades de un bloque si alguna es distinta.
fn put(host: &mut dyn ServerHost, level: LevelRef, p: Pos, set: &[(&str, &str)]) {
    let Some(old) = level.block_state(host, p) else { return };
    let new = set.iter().filter(|(k, _)| !prop(host, old, k).is_empty()).fold(old, |s, (k, v)| with(host, s, k, v));
    if new != old && let Err(e) = level.set_block(host, p, new, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) { log::error!("bloque {p:?}: {e:?}"); }
}
fn tag(host: &dyn Host, id: &str) -> Option<TagKey<BlockKey>> { Some(host.tags().key(&Identifier::parse(id).ok()?)?.typed()) }
fn tagged(host: &dyn Host, level: LevelRef, p: Pos, t: Option<TagKey<BlockKey>>) -> bool {
    t.zip(level.block_state(host, p)).is_some_and(|(t, s)| host.tags().block_in_tag(s.block(), t).unwrap_or(false))
}
fn sound(host: &mut dyn ServerHost, level: LevelRef, p: Pos, id: &str, volume: f32, pitch: f32) { level.play_sound(host, id, middle(p), SoundSource::Blocks, volume, pitch, None); }
fn random() -> u32 {
    static SEED: Mutex<u32> = Mutex::new(0x9E37_79B9);
    let mut s = SEED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *s ^= *s << 13; *s ^= *s >> 17; *s ^= *s << 5;
    *s
}

// ------------------------------------------------------------- líquidos entre bloques

pub fn tank_of(kind: Kind, c: &Compound) -> Tank { Tank { fluids: stack::fluids(Some(c)), capacity: kind.capacity(c), single: !matches!(kind, Kind::Smeltery | Kind::Foundry) } }
/// Un bloque que guarda líquido visto desde fuera.
pub struct Hold { pub at: BlockEntityRef, pub kind: Kind, pub data: Compound, pub tank: Tank }
fn machine(host: &dyn Host, level: LevelRef, p: Pos) -> Option<(BlockEntityRef, Kind)> {
    let e = host.block_entity(level, p)?;
    Some((e, kind_of(e.kind(host)?.id(host)?)?))
}
fn point(c: &Compound, k: &str) -> Option<Pos> { let l = nbt::list(c.at(k)); (l.len() == 3).then(|| std::array::from_fn(|i| nbt::num(&l[i]).unwrap_or(0.0) as i32)) }
fn point_tag(p: Pos) -> Tag { Tag::List(p.iter().map(|v| Tag::Int(*v)).collect()) }
/// El controlador de una pieza, si sigue formado y la contiene.
fn master(host: &dyn Host, level: LevelRef, c: &Compound) -> Option<(BlockEntityRef, Kind, Pos)> {
    let p = point(c, "master")?;
    let (e, k) = machine(host, level, p)?;
    (matches!(k, Kind::Smeltery | Kind::Foundry) && prop(host, level.block_state(host, p)?, "in_structure") == "true").then_some((e, k, p))
}
/// El depósito que se alcanza en `p` por la cara `side`.
pub fn hold(host: &dyn Host, level: LevelRef, p: Pos, side: usize) -> Option<Hold> {
    let (mut at, mut kind) = machine(host, level, p)?;
    let mut data = at.data(host)?;
    match kind {
        Kind::Drain | Kind::Duct => {
            let (e, k, _) = master(host, level, &data)?;
            let filter = if kind == Kind::Duct { Some(at.item_slot(host, 0).ok().flatten().and_then(|s| stack::item(host, &s)).and_then(|i| sm::drain_item(&i, i64::MAX, &HostTags(host))).map(|(f, _)| f)?) } else { None };
            (at, kind) = (e, k);
            data = at.data(host)?;
            let mut tank = tank_of(kind, &data);
            // el conducto solo ve su líquido, pero el sitio es el de todos
            if let Some(f) = &filter { let others = tank.fluids.iter().filter(|x| !x.same(f)).map(|x| x.amount).sum::<i64>(); tank.fluids.retain(|x| x.same(f)); tank.capacity -= others; tank.single = true; if tank.fluids.is_empty() { tank.fluids.push(f.with(0)); } }
            return Some(Hold { at, kind, data, tank });
        }
        Kind::Tank(_) | Kind::Melter | Kind::Alloyer | Kind::CastingTank | Kind::Cast { .. } => {}
        Kind::Channel => { if side != 1 && prop(host, level.block_state(host, p)?, SIDES.get(side)?.2) != "in" { return None; } }
        _ => return None,
    }
    let tank = tank_of(kind, &data);
    Some(Hold { at, kind, data, tank })
}
pub fn holds(host: &dyn Host, level: LevelRef, p: Pos) -> bool { machine(host, level, p).is_some_and(|(_, k)| !matches!(k, Kind::Faucet | Kind::Heater | Kind::Chute | Kind::Smeltery | Kind::Foundry)) }
fn save(host: &mut dyn ServerHost, h: &Hold, more: &[(&str, Tag)]) {
    // se guarda sobre el depósito entero: `tank` puede ser la vista filtrada de un conducto
    let mut c = h.data.clone();
    for (k, v) in more { c.insert((*k).into(), v.clone()); }
    if let Err(e) = h.at.replace_data_quiet(host, c) { log::error!("depósito: {e:?}"); }
    let _ = h.at.sync(host);
}
/// Mete líquido por una cara; con `real` falso solo dice cuánto entraría.
pub fn fill(host: &mut dyn ServerHost, level: LevelRef, p: Pos, side: usize, f: &Fluid, real: bool) -> i64 {
    let Some(h) = hold(host, level, p, side) else { return 0 };
    if let Kind::Cast { table, need } = h.kind && h.tank.fluids.is_empty() {
        let Some((cast, input, moved)) = begin(host, &h, table, need, f) else { return 0 };
        let n = f.amount.min(cast.amount);
        if real && n > 0 {
            if moved {
                let e = h.at;
                let _ = host.transaction(|h, tx| { let _ = e.set_item_slot(h, tx, 0, input.clone()); e.set_item_slot(h, tx, 1, None) });
            }
            let shown = made(host, &cast.made, input.as_ref(), f).and_then(|s| s.to_nbt(host)).unwrap_or_default();
            let Some(data) = h.at.data(host) else { return 0 };
            save(host, &Hold { data, ..h }, &[(TANK, stack::fluids_tag(&[f.with(n)])), ("cap", Tag::Int(cast.amount as i32)), ("cool", Tag::Int(cast.time as i32)), ("timer", Tag::Int(0)), ("out", Tag::Compound(shown))]);
        }
        return n;
    }
    if h.tank.fits(f) == 0 { return 0; }
    let mut whole = tank_of(h.kind, &h.data);
    let n = whole.fill(&f.with(f.amount.min(h.tank.fits(f))));
    if real && n > 0 {
        let lock = h.data.int("lock") as i32 + if h.kind == Kind::Channel { n as i32 } else { 0 };
        save(host, &h, &[(TANK, stack::fluids_tag(&whole.fluids)), ("lock", Tag::Int(lock))]);
    }
    n
}
/// Lo que se puede sacar por esa cara: el líquido de abajo del todo.
pub fn peek(host: &dyn Host, level: LevelRef, p: Pos, side: usize, max: i64) -> Option<Fluid> {
    let h = hold(host, level, p, side)?;
    if matches!(h.kind, Kind::Channel | Kind::Cast { .. }) { return None; }
    h.tank.fluids.first().filter(|f| f.amount > 0).map(|f| f.with(f.amount.min(max)))
}
pub fn drain(host: &mut dyn ServerHost, level: LevelRef, p: Pos, side: usize, f: &Fluid) -> i64 {
    let Some(h) = hold(host, level, p, side) else { return 0 };
    let mut whole = tank_of(h.kind, &h.data);
    let n = whole.drain(f);
    if n > 0 { save(host, &h, &[(TANK, stack::fluids_tag(&whole.fluids))]); }
    n
}

// ------------------------------------------------------------- recipientes en la mano

#[derive(Clone, Copy, PartialEq)]
pub enum Way { Auto, Empty, Fill }
/// Pasa líquido entre un recipiente y un tanque: el recipiente que queda, lo movido y su sonido.
fn transfer(host: &dyn Host, one: &ItemStack, tank: &mut Tank, way: Way, want: Option<&Fluid>) -> Option<(ItemStack, &'static str)> {
    let item = Item { count: 1, ..stack::item(host, one)? };
    if way != Way::Fill && let Some((all, _)) = sm::drain_item(&item, i64::MAX, &HostTags(host)) {
        let room = tank.fits(&all);
        if let Some((f, v)) = sm::drain_item(&item, room, &HostTags(host)) {
            let left = stack::vessel(host, one, &v, &f)?;
            tank.fill(&f);
            return Some((left, if f.id == "minecraft:lava" { "minecraft:item.bucket.empty_lava" } else { "minecraft:item.bucket.empty" }));
        }
    }
    if way == Way::Empty { return None; }
    let f = want.cloned().or_else(|| tank.fluids.first().cloned()).filter(|f| f.amount > 0)?;
    let (n, v) = sm::fill_item(&item, &f, &HostTags(host))?;
    let left = stack::vessel(host, one, &v, &f)?;
    tank.drain(&f.with(n));
    Some((left, if f.id == "minecraft:lava" { "minecraft:item.bucket.fill_lava" } else { "minecraft:item.bucket.fill" }))
}
fn player_of(host: &dyn Host, c: &BlockClick<'_>) -> Option<(PlayerRef, LevelRef)> { let p = host.player(c.player)?; Some((p, p.level(host)?)) }
fn give(host: &mut dyn ServerHost, p: PlayerRef, s: ItemStack) { if let Ok(Some(rest)) = p.give_stack(host, s) { let _ = p.drop_stack(host, rest, false); } }
fn hand(host: &mut dyn ServerHost, p: PlayerRef, c: &BlockClick<'_>, s: Option<ItemStack>) { if let Some(l) = host.living(p.into()) { let _ = l.set_hand_item(host, c.hand, s); } }
/// Cambia uno de los objetos de la mano por `left`.
fn swap_held(host: &mut dyn ServerHost, p: PlayerRef, c: &BlockClick<'_>, held: &ItemStack, left: Option<ItemStack>) {
    if p.is_creative(host) == Some(true) { return; }
    let rest = held.clone().shrink(1);
    match (rest, left) {
        (None, left) => { let _ = hand(host, p, c, left); }
        (rest, left) => { let _ = hand(host, p, c, rest); if let Some(l) = left { give(host, p, l); } }
    }
}
/// Cubo, lata o tanque en la mano contra el depósito de `at`. `None` si ese objeto no guarda líquido.
fn by_hand(host: &mut dyn ServerHost, c: &BlockClick<'_>, side: usize) -> Option<bool> {
    let held = c.stack?;
    let (p, level) = player_of(host, c)?;
    let item = stack::item(host, held)?;
    if sm::room_of(&item, &HostTags(host)).is_none() && sm::filled(&item.id).is_none() && item.id != "minecraft:potion" { return None; }
    let Some(h) = hold(host, level, c.pos, side) else { return Some(false) };
    if let Kind::Cast { .. } = h.kind {
        // un molde solo admite el líquido entero que pide
        let (all, _) = sm::drain_item(&item, i64::MAX, &HostTags(host))?;
        let n = fill(host, level, c.pos, side, &all, false);
        let (f, v) = sm::drain_item(&item, n, &HostTags(host))?;
        let left = stack::vessel(host, held, &v, &f)?;
        fill(host, level, c.pos, side, &f, true);
        sound(host, level, c.pos, "minecraft:item.bucket.empty", 1.0, 1.0);
        swap_held(host, p, c, held, Some(left));
        return Some(true);
    }
    let mut view = h.tank.clone();
    let Some((left, snd)) = transfer(host, held, &mut view, Way::Auto, None) else { return Some(false) };
    // la diferencia se aplica al depósito entero
    let mut whole = tank_of(h.kind, &h.data);
    for f in &view.fluids { let was = h.tank.fluids.iter().find(|x| x.same(f)).map_or(0, |x| x.amount); if f.amount > was { whole.fill(&f.with(f.amount - was)); } }
    for f in &h.tank.fluids { let now = view.fluids.iter().find(|x| x.same(f)).map_or(0, |x| x.amount); if now < f.amount { whole.drain(&f.with(f.amount - now)); } }
    save(host, &h, &[(TANK, stack::fluids_tag(&whole.fluids))]);
    sound(host, level, c.pos, snd, 1.0, 1.0);
    swap_held(host, p, c, held, Some(left));
    Some(true)
}

// ------------------------------------------------------------- fundir

/// Recetas ya buscadas de objetos sin datos propios.
static MELTS: LazyLock<Mutex<HashMap<(i64, String), Option<Arc<Melt>>>>> = LazyLock::new(Default::default);
fn melts() -> MutexGuard<'static, HashMap<(i64, String), Option<Arc<Melt>>>> { MELTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
/// Fuerza de comparador de cada depósito, por dimensión y posición.
static SIGNAL: LazyLock<Mutex<HashMap<(String, Pos), i32>>> = LazyLock::new(Default::default);
fn signals() -> MutexGuard<'static, HashMap<(String, Pos), i32>> { SIGNAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
pub fn forget() { melts().clear(); signals().clear(); }
pub fn forget_melts() { melts().clear(); }
fn melt(host: &dyn Host, s: &ItemStack, rate: Rate) -> Option<Arc<Melt>> {
    let i = stack::item(host, s)?;
    let plain = i.tool.is_none() && i.material.is_none() && i.damage == 0 && i.fluid.is_none();
    let key = (rate.0, i.id.clone());
    if plain && let Some(m) = melts().get(&key) { return m.clone(); }
    let m = sm::melt(&i, rate, &HostTags(host)).map(Arc::new);
    if plain { melts().insert(key, m.clone()); }
    m
}
/// Lo que una máquina recuerda de un pulso a otro.
#[derive(Clone, Default, PartialEq)]
struct Heat { fuel: i64, full: i64, temp: i64, rate: i64, slots: Vec<(i32, i32)> }
impl Heat {
    fn read(c: &Compound, n: usize) -> Self {
        let l = nbt::list(c.at("heat"));
        let at = |i: usize| l.get(i).and_then(nbt::num).unwrap_or(0.0) as i32;
        Heat { fuel: c.int("fuel"), full: c.int("full"), temp: c.int("temp"), rate: c.int("rate"), slots: (0..n).map(|i| (at(i * 2), at(i * 2 + 1))).collect() }
    }
    fn write(&self, c: &mut Vec<(&'static str, Tag)>) {
        for (k, v) in [("fuel", self.fuel), ("full", self.full), ("temp", self.temp), ("rate", self.rate)] { c.push((k, Tag::Int(v as i32))); }
        // la cola de ranuras vacías no se guarda
        let n = self.slots.iter().rposition(|s| s.0 != 0).map_or(0, |i| i + 1);
        c.push(("heat", Tag::List(self.slots[..n].iter().flat_map(|s| [Tag::Int(s.0), Tag::Int(s.1)]).collect())));
    }
    fn burn(&mut self, f: sm::Fuel) { self.fuel += f.duration; self.full = f.duration; self.temp = f.temperature; self.rate = f.rate; }
}
fn mark(host: &dyn Host, s: &ItemStack) -> i32 {
    // distingue un objeto de otro para reiniciar el calor al cambiarlo
    s.item().id(host).unwrap_or("").bytes().fold(0x811C_9DC5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)) as i32 | 1
}
struct Work<'a> { items: &'a mut Vec<Option<ItemStack>>, heat: &'a mut Heat, tank: &'a mut Tank, rate: Rate }
impl Work<'_> {
    fn refresh(&mut self, host: &dyn Host) {
        self.heat.slots.resize(self.items.len(), (0, 0));
        for (s, i) in self.heat.slots.iter_mut().zip(self.items.iter()) { let m = i.as_ref().map_or(0, |i| mark(host, i)); if s.0 != m { *s = (m, 0); } }
    }
    /// ¿Algo que se pueda fundir a esa temperatura?
    fn wants(&self, host: &dyn Host, temp: i64) -> bool { self.items.iter().zip(&self.heat.slots).any(|(i, s)| s.1 >= 0 && i.as_ref().and_then(|i| melt(host, i, self.rate)).is_some_and(|m| temp >= m.temperature)) }
    fn heat(&mut self, host: &dyn Host) -> bool {
        let mut melted = false;
        for i in 0..self.items.len() {
            let Some(m) = self.items[i].as_ref().and_then(|s| melt(host, s, self.rate)) else { continue };
            let need = m.time as i32 * 10;
            let now = self.heat.slots[i].1;
            if now >= 0 && self.heat.temp < m.temperature { continue; }
            if now < 0 || now >= need {
                // sale entero o no sale
                if self.tank.fits(&m.output) == m.output.amount {
                    self.tank.fill(&m.output);
                    for b in &m.byproducts { self.tank.fill(b); }
                    self.items[i] = self.items[i].take().and_then(|s| s.shrink(1));
                    self.heat.slots[i] = (0, 0);
                    melted = true;
                } else { self.heat.slots[i].1 = -1; }
            } else { self.heat.slots[i].1 += self.heat.rate as i32; }
        }
        melted
    }
    fn cool(&mut self) { for s in &mut self.heat.slots { if s.1 > 0 { s.1 = (s.1 - 5).max(0); } } }
    fn codes(&self, host: &dyn Host) -> Vec<i32> {
        self.items.iter().zip(&self.heat.slots).map(|(i, s)| {
            let Some(i) = i else { return 0 };
            match melt(host, i, self.rate) {
                None => NO_RECIPE,
                Some(m) if m.temperature > self.heat.temp => NO_HEAT,
                Some(_) if s.1 < 0 => NO_SPACE,
                Some(m) => (i64::from(s.1) * 100 / (m.time * 10).max(1)).clamp(0, 100) as i32,
            }
        }).collect()
    }
}
/// Busca combustible en un tanque o calentador; con `real` lo gasta.
fn fuel_at(host: &mut dyn ServerHost, level: LevelRef, p: Pos, real: bool) -> Option<sm::Fuel> {
    let (e, kind) = machine(host, level, p)?;
    if kind == Kind::Heater {
        let s = e.item_slot(host, 0).ok()??;
        let f = sm::solid_fuel(i64::from(host.item_burn_time(s.item())?))?;
        if real {
            let left = if s.item().id(host) == Some("minecraft:lava_bucket") { stack::vessel(host, &s, &Vessel::Item("minecraft:bucket".into()), &Fluid::new("minecraft:lava", 0)) } else { s.shrink(1) };
            let _ = host.transaction(|h, tx| e.set_item_slot(h, tx, 0, left));
        }
        return Some(f);
    }
    let have = peek(host, level, p, 1, i64::MAX)?;
    let f = sm::fuel(&have.id, &HostTags(host)).filter(|f| have.amount >= f.amount)?;
    if real { drain(host, level, p, 1, &have.with(f.amount)); }
    Some(f)
}

struct Now { pos: Pos, level: LevelRef, state: BlockState, me: BlockEntityRef, data: Compound, items: Vec<Option<ItemStack>> }
fn now(s: &mut BlockEntityScope<'_>, n: usize) -> Option<Now> {
    s.with_view(|v| Now { pos: v.position(), level: v.level(), state: v.state(), me: v.handle(), data: v.nbt().clone(), items: (0..n as u32).map(|i| v.item_slot(i).and_then(|s| s.to_owned())).collect() })
}
/// Guarda lo cambiado; dice si algo cambió.
fn keep(s: &mut BlockEntityScope<'_>, set: Vec<(&'static str, Tag)>) -> bool { s.with_view(|mut v| set.into_iter().fold(false, |c, (k, t)| v.set_nbt(k.into(), Some(t)) || c)).unwrap_or(false) }
fn store(s: &mut BlockEntityScope<'_>, old: &[Option<ItemStack>], new: Vec<Option<ItemStack>>) -> bool {
    s.with_view(|mut v| { let mut any = false; for (i, x) in new.into_iter().enumerate() { if x != old[i] { any = true; if let Err(e) = v.set_item_slot(i as u32, x) { log::error!("fundición, ranura {i}: {e:?}"); } } } any }).unwrap_or(false)
}
fn flag(b: bool) -> &'static str { if b { "true" } else { "false" } }

/// Fundidora y aleadora: un ciclo de cuatro pulsos con el combustible de debajo.
fn tick_small(s: &mut BlockEntityScope<'_>, kind: Kind) {
    let melter = kind == Kind::Melter;
    let Some(n) = now(s, if melter { 3 } else { 0 }) else { return };
    let formed = prop(s.host(), n.state, "in_structure") == "true";
    let below = step(n.pos, 0);
    let (mut items, mut heat, mut tank) = (n.items.clone(), Heat::read(&n.data, n.items.len()), tank_of(kind, &n.data));
    let tick = n.data.int("tick");
    let mut w = Work { items: &mut items, heat: &mut heat, tank: &mut tank, rate: kind.rate() };
    w.refresh(s.host());
    let host = s.host();
    match tick {
        // el estado de debajo se mira aquí: poner o quitar el tanque se nota enseguida
        1 => { let t = tag(host, "tconstruct:fuel_tanks"); let ok = tagged(host, n.level, below, t); if ok != formed { put(host, n.level, n.pos, &[("in_structure", flag(ok)), ("active", "false")]); } }
        0 if formed && w.heat.fuel <= 0 => {
            if let Some(f) = fuel_at(host, n.level, below, false) {
                let useful = if melter { w.wants(host, f.temperature) } else { alloyer(host, n.level, n.pos, w.tank, f.temperature, false) };
                if useful && let Some(f) = fuel_at(host, n.level, below, true) { w.heat.burn(f); }
            }
        }
        2 => {
            let lit = w.heat.fuel > 0;
            if formed {
                put(host, n.level, n.pos, &[("active", flag(lit))]);
                put(host, n.level, below, &[("active", flag(lit))]);
            }
            if lit {
                if formed { if melter { w.heat(host); } else { alloyer(host, n.level, n.pos, w.tank, w.heat.temp, true); } }
                w.heat.fuel -= 1;
            } else { w.cool(); }
        }
        _ => {}
    }
    let codes = w.codes(host);
    let mut set = vec![("tick", Tag::Int(((tick + 1) % 4) as i32))];
    heat.write(&mut set);
    let new = stack::fluids_tag(&tank.fluids);
    let poured = n.data.at(TANK) != Some(&new) && !(n.data.at(TANK).is_none() && tank.fluids.is_empty());
    set.push((TANK, new));
    keep(s, set);
    let mut moved = store(s, &n.items, items);
    if melter && tick == 0 { moved |= show(s, 0..3); }
    head(s, &heat, codes.len(), 0, &codes);
    if poured { level_signal(s, n.level, n.pos, &tank); }
    if poured || moved { let h = s.host(); let _ = n.me.set_changed(h); let _ = n.me.sync(h); }
}
/// Una aleación con los tanques de alrededor. Sin `real` solo mira si hay alguna posible.
fn alloyer(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, tank: &mut Tank, temp: i64, real: bool) -> bool {
    let t = tag(host, "tconstruct:alloyer_tanks");
    let around: Vec<(usize, Fluid)> = (1..6).filter(|i| tagged(host, level, step(pos, *i), t)).filter_map(|i| Some((i, peek(host, level, step(pos, i), back(i), i64::MAX)?))).collect();
    let have: Vec<Fluid> = around.iter().map(|a| a.1.clone()).collect();
    let list = sm::alloys(&HostTags(host));
    let from = random() as usize;
    for i in 0..list.len() {
        let a = &list[(i + from) % list.len()];
        if tank.fits(&a.output) != a.output.amount { continue; }
        let Some(u) = a.uses(&have, temp, &HostTags(host)) else { continue };
        if real {
            for (k, n) in u { drain(host, level, step(pos, around[k].0), back(around[k].0), &have[k].with(n)); }
            tank.fill(&a.output);
        }
        return true;
    }
    false
}
/// Datos del menú.
fn head(s: &mut BlockEntityScope<'_>, h: &Heat, slots: usize, mode: i32, codes: &[i32]) {
    let small = |v: i64| v.clamp(-32768, 32767) as i32;
    // el combustible puede durar más que un entero corto: se manda en proporción
    let (fuel, full) = if h.full > 30000 { (h.fuel * 1000 / h.full, 1000) } else { (h.fuel, h.full) };
    let mut all = vec![small(fuel), small(full), small(h.temp), slots as i32, mode];
    all.extend(codes);
    // un hueco ausente no se crea solo, y el vector nace vacío: se manda entero
    s.with_view(|mut v| { let n = all.len().max(v.data_slots().len()); all.resize(n, 0); v.set_data_slots(&all); });
}
/// Copia en `show` los objetos que el cliente dibuja (sus ranuras no viajan solas).
fn show(s: &mut BlockEntityScope<'_>, r: std::ops::Range<u32>) -> bool {
    let Some(l) = s.with_view(|v| r.map(|i| v.item_slot(i).and_then(|s| s.to_owned())).collect::<Vec<_>>()) else { return false };
    let t = Tag::List(l.iter().map(|i| Tag::Compound(i.as_ref().and_then(|i| i.clone().with_count(1).to_nbt(s.host())).unwrap_or_default())).collect());
    keep(s, vec![("show", t)])
}
trait One { fn with_count(self, n: u32) -> Self; }
impl One for ItemStack { fn with_count(mut self, n: u32) -> Self { let _ = self.set_count(n); self } }
fn level_signal(s: &mut BlockEntityScope<'_>, level: LevelRef, p: Pos, t: &Tank) { signal(s.host(), level, p, if t.used() > 0 { 1 + (14 * t.used() / t.capacity.max(1)) as i32 } else { 0 }); }
fn world_name(host: &dyn Host, level: LevelRef) -> String { match level.dimension().id(host) { Some("minecraft:overworld") => "Overworld", Some("minecraft:the_nether") => "Nether", Some("minecraft:the_end") => "End", _ => "Custom" }.to_owned() }
fn signal(host: &dyn Host, level: LevelRef, p: Pos, n: i32) { signals().insert((world_name(host, level), p), n); }

// ------------------------------------------------------------- fundición y horno de fundición

struct World<'a> { host: &'a dyn Host, level: LevelRef, me: Pos, air: Option<TagKey<BlockKey>>, floor: Option<TagKey<BlockKey>>, wall: Option<TagKey<BlockKey>>, tanks: Option<TagKey<BlockKey>> }
impl World<'_> {
    fn new(host: &dyn Host, level: LevelRef, me: Pos, foundry: bool) -> World<'_> {
        let n = if foundry { "foundry" } else { "smeltery" };
        let t = |k: &str| tag(host, &format!("tconstruct:{n}/{k}"));
        World { host, level, me, air: tag(host, "tconstruct:structure_air"), floor: t("floor"), wall: t("wall"), tanks: t("tanks") }
    }
}
impl Site for World<'_> {
    fn inner(&self, p: Pos) -> bool { self.level.block_state(self.host, p).is_some_and(|s| self.host.block_states().is_air(s) == Some(true)) || tagged(self.host, self.level, p, self.air) }
    fn part(&self, p: Pos, role: Role) -> Option<bool> {
        if p == self.me { return Some(false); }
        if tagged(self.host, self.level, p, self.tanks) { return (role == Role::Wall || tagged(self.host, self.level, p, self.floor)).then_some(true); }
        if !tagged(self.host, self.level, p, if role == Role::Floor { self.floor } else { self.wall }) { return None; }
        // una pieza de otro controlador en marcha no se comparte
        if let Some((e, Kind::Drain | Kind::Duct | Kind::Chute)) = machine(self.host, self.level, p) && let Some((_, _, m)) = e.data(self.host).and_then(|c| master(self.host, self.level, &c)) && m != self.me { return None; }
        Some(false)
    }
}
fn check(host: &dyn Host, level: LevelRef, pos: Pos, state: BlockState, kind: Kind) -> Result<Structure, sm::Fault> {
    let f = SIDES[side_named(&prop(host, state, "facing"))].1;
    let foundry = kind == Kind::Foundry;
    sm::detect(&World::new(host, level, pos, foundry), pos, (f[0], f[2]), foundry).map(|r| r.0)
}
/// Las piezas con memoria de la estructura apuntan a su controlador.
fn claim(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, st: &Structure, formed: bool) {
    let Some(list) = level.block_entities(host, st.min, st.max.map(|v| v + 1)) else { return };
    for b in list {
        let Some((e, k)) = machine(host, level, b.pos) else { continue };
        if !matches!(k, Kind::Drain | Kind::Duct | Kind::Chute) { continue; }
        let Some(mut c) = e.data(host) else { continue };
        if formed == (point(&c, "master") == Some(pos)) { put(host, level, b.pos, &[("in_structure", flag(formed))]); continue; }
        if formed { c.insert("master".into(), point_tag(pos)); } else { c.remove(&mod_api::JavaString::from("master")); }
        let _ = e.replace_data_quiet(host, c);
        put(host, level, b.pos, &[("in_structure", flag(formed))]);
    }
}
fn tick_big(s: &mut BlockEntityScope<'_>, kind: Kind) {
    let foundry = kind == Kind::Foundry;
    let Some(n) = now(s, SLOTS + 2) else { return };
    let tick = n.data.int("tick");
    let mut formed = prop(s.host(), n.state, "in_structure") == "true";
    let mut set = vec![("tick", Tag::Int(((tick + 1) % 20) as i32))];
    let mut st = Structure { min: point(&n.data, "min").unwrap_or(n.pos), max: point(&n.data, "max").unwrap_or(n.pos), tanks: nbt::list(n.data.at("tanks")).chunks(3).filter(|c| c.len() == 3).map(|c| std::array::from_fn(|i| nbt::num(&c[i]).unwrap_or(0.0) as i32)).collect() };
    let mut size = (n.data.int("slots") as usize, n.data.int("cap"), n.data.int("burn"));
    let mut items = n.items.clone();
    let mut changed = false;
    if tick == 0 {
        match check(s.host(), n.level, n.pos, n.state, kind) {
            Ok(new) => {
                let m = sm::measure(&new, foundry);
                if new != st || !formed {
                    if formed { claim(s.host(), n.level, n.pos, &st, false); }
                    (st, size, changed) = (new, (m.0.min(SLOTS), m.1, m.2), true);
                    set.extend([("min", point_tag(st.min)), ("max", point_tag(st.max)), ("tanks", Tag::List(st.tanks.iter().flatten().map(|v| Tag::Int(*v)).collect())), ("slots", Tag::Int(size.0 as i32)), ("cap", Tag::Int(size.1 as i32)), ("burn", Tag::Int(size.2 as i32))]);
                }
                claim(s.host(), n.level, n.pos, &st, true);
                if !formed { put(s.host(), n.level, n.pos, &[("in_structure", "true")]); formed = true; }
            }
            Err(_) if formed => { claim(s.host(), n.level, n.pos, &st, false); put(s.host(), n.level, n.pos, &[("in_structure", "false"), ("active", "false")]); formed = false; changed = true; }
            Err(_) => {}
        }
        // lo que ya no cabe cae delante
        for i in items[size.0..SLOTS].iter_mut() { if let Some(x) = i.take() { let at = step(n.pos, side_named(&prop(s.host(), n.state, "facing"))); let _ = n.level.pop_resource(s.host(), at, x); } }
    }
    let mut heat = Heat::read(&n.data, size.0);
    let mut tank = tank_of(kind, &n.data);
    tank.capacity = size.1;
    let old = tank.clone();
    let mut inner: Vec<_> = items[..size.0].to_vec();
    let mut w = Work { items: &mut inner, heat: &mut heat, tank: &mut tank, rate: kind.rate() };
    let host = s.host();
    w.refresh(host);
    let runs = formed && !st.tanks.is_empty();
    match tick % 4 {
        0 if runs && w.heat.fuel <= 0 => {
            // empieza por el último tanque usado
            let last = point(&n.data, "at");
            let mut order: Vec<Pos> = last.into_iter().filter(|p| st.tanks.contains(p)).collect();
            order.extend(st.tanks.iter().copied().filter(|p| Some(*p) != last));
            if let Some((p, f)) = order.into_iter().find_map(|p| Some((p, fuel_at(host, n.level, p, false)?))) {
                let mix = !foundry && { let t = HostTags(host); sm::alloys(&t).iter().any(|a| a.uses(&w.tank.fluids, f.temperature, &t).is_some()) };
                if (mix || w.wants(host, f.temperature)) && let Some(f) = fuel_at(host, n.level, p, true) { w.heat.burn(f); }
                if last != Some(p) { set.push(("at", point_tag(p))); changed = true; }
            }
        }
        1 => { if runs && w.heat.fuel > 0 { w.heat(host); } else { w.cool(); } }
        2 if runs && w.heat.fuel > 0 && !foundry => {
            let t = HostTags(host);
            let list = sm::alloys(&t);
            let mut order: Vec<usize> = (0..list.len()).collect();
            for i in (1..order.len()).rev() { order.swap(i, random() as usize % (i + 1)); }
            sm::alloy_tank(w.tank, &list, &order, w.heat.temp, &t);
        }
        3 => {
            if formed { put(host, n.level, n.pos, &[("active", flag(w.heat.fuel > 0))]); }
            w.heat.fuel = (w.heat.fuel - size.2.max(1)).max(0);
        }
        _ => {}
    }
    if tick == 12 && formed { swallow(host, n.level, &st, &mut w); }
    let codes = w.codes(host);
    items[..size.0].clone_from_slice(&inner);
    // el cubo de la pantalla
    let mode = n.data.int("mode") as i32;
    if items[BUCKET + 1].is_none() && let Some(b) = items[BUCKET].clone() {
        let one = b.clone().with_count(1);
        if let Some((left, snd)) = transfer(s.host(), &one, &mut tank, [Way::Auto, Way::Empty, Way::Fill][mode.clamp(0, 2) as usize], None) {
            items[BUCKET] = b.shrink(1);
            items[BUCKET + 1] = Some(left);
            sound(s.host(), n.level, n.pos, snd, 1.0, 1.0);
        }
    }
    heat.write(&mut set);
    let poured = tank.fluids != old.fluids;
    if poured || tick == 0 { set.push((TANK, stack::fluids_tag(&tank.fluids))); }
    keep(s, set);
    let stored = store(s, &n.items, items);
    if tick % 4 == 0 { changed |= show(s, 0..size.0 as u32); }
    head(s, &heat, size.0, mode, &codes);
    if poured { level_signal(s, n.level, n.pos, &tank); }
    if poured || changed { let _ = n.me.sync(s.host()); }
    if poured || changed || stored { let _ = n.me.set_changed(s.host()); }
}
/// Lo que cae dentro: los objetos van a las ranuras y las criaturas se funden.
fn swallow(host: &mut dyn ServerHost, level: LevelRef, st: &Structure, w: &mut Work<'_>) {
    let lo = [st.min[0] + 1, st.min[1] + 1, st.min[2] + 1].map(f64::from);
    let hi = [st.max[0], st.max[1] + 1, st.max[2]].map(f64::from);
    let mut found = vec![];
    let _ = level.visit_entities_in(host, lo, hi, &mut |e| { found.push(e); ControlFlow::Continue(()) });
    let mut hot = w.tank.used() > 0 || w.heat.fuel > 0;
    hot &= w.heat.temp > 0;
    for e in found {
        if e.is_alive(host) != Some(true) { continue; }
        if let Some(it) = host.item_entity(e) {
            let Some(mut s) = it.with_stack(host, |v| v.project()).flatten() else { continue };
            if melt(host, &s, w.rate).is_none() { continue; }
            let mut left = s.count();
            for i in w.items.iter_mut().filter(|i| i.is_none()) { if left == 0 { break; } *i = Some(s.clone().with_count(1)); left -= 1; }
            if left == s.count() { continue; }
            if left == 0 { e.discard(host); } else { let _ = s.set_count(left); let _ = it.set_stack(host, Some(s)); }
        } else if hot && let Some(l) = host.living(e) {
            let Some(id) = e.kind(host).and_then(|k| k.id(host).map(|i| i.to_string())) else { continue };
            if host.entity_type_in_tag(&id, "tconstruct:melting/blacklist") { continue; }
            if { let u = e.uuid(host); u.and_then(|u| host.player(u)) }.is_some_and(|p| p.is_creative(host) == Some(true) || p.is_spectator(host) == Some(true)) { continue; }
            let immune = e.fire_immune(host) == Some(true);
            if !immune && host.effect_key("minecraft:fire_resistance").is_some_and(|k| l.effect(host, k).is_some()) { continue; }
            let (f, hurt) = sm::entity(&|t: &str, tag: bool| if tag { host.entity_type_in_tag(&id, t) } else { t == &id[..] }, &HostTags(host));
            if e.hurt(host, if immune { "tconstruct:smeltery_magic" } else { "tconstruct:smeltery_heat" }, hurt, None, None) == Some(true) { w.tank.fill(&f); }
        }
    }
    w.refresh(host);
}

// ------------------------------------------------------------- moldes

fn made(host: &dyn Host, m: &Made, mold: Option<&ItemStack>, f: &Fluid) -> Option<ItemStack> {
    let of = |id: &str| Some(ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?));
    match m {
        Made::Item(v, _) => output_stack(host, v, crate::core::recipes::output(v)?.2),
        Made::Part { id, material } => { let mut s = of(id)?; stack::part(&mut s, material); Some(s) }
        Made::Tool { tool, damage } => { let mut s = mold?.clone().with_count(1); stack::write(host, &mut s, tool); s.set_damage((*damage).max(0) as u32); Some(s) }
        Made::Copy => Some(mold?.clone().with_count(1)),
        Made::Filled(v) => stack::vessel(host, mold?, v, f),
        Made::Id(id) => of(id),
        Made::Potion(id) => { let mut s = of(id)?; if let Some(p) = &f.potion { stack::set_potion(&mut s, p); } Some(s) }
    }
}
/// La receta que empieza con ese líquido; si el molde estaba en la salida, pasa a la entrada.
fn begin(host: &dyn Host, h: &Hold, table: bool, need: bool, f: &Fluid) -> Option<(Cast, Option<ItemStack>, bool)> {
    let slot = |i| h.at.item_slot(host, i).ok().flatten();
    let (a, b) = (slot(0), slot(1));
    let moved = a.is_none() && b.is_some();
    if a.is_some() && b.is_some() { return None; }
    let input = a.or(b);
    if input.is_none() && need { return None; }
    let i = input.as_ref().and_then(|s| stack::item(host, s));
    let c = sm::cast(table, i.as_ref(), f, &HostTags(host)).filter(|c| c.amount > 0)?;
    Some((c, input, moved))
}
fn tick_cast(s: &mut BlockEntityScope<'_>, table: bool) {
    let Some(n) = now(s, 2) else { return };
    let tank = tank_of(Kind::Cast { table, need: false }, &n.data);
    let powered = n.level.has_neighbor_signal(s.host(), n.pos);
    let mut set = vec![("pow", nbt::b(powered))];
    let mut wait = n.data.int("wait");
    if powered && n.data.int("pow") == 0 { wait = 3; }
    let mut items = n.items.clone();
    let mut changed = false;
    if wait > 0 {
        wait -= 1;
        if wait == 0 && tank.fluids.is_empty() { items.swap(0, 1); sound(s.host(), n.level, n.pos, "tconstruct:casting_clicks", 1.0, 1.0); }
        set.push(("wait", Tag::Int(wait as i32)));
    }
    if let Some(f) = tank.fluids.first().filter(|f| f.amount >= tank.capacity) {
        let (timer, cool) = (n.data.int("timer") + 1, n.data.int("cool"));
        if timer >= cool {
            let i = items[0].as_ref().and_then(|x| stack::item(s.host(), x));
            let c = sm::cast(table, i.as_ref(), f, &HostTags(s.host()));
            if let Some(c) = &c && let Some(out) = made(s.host(), &c.made, items[0].as_ref(), f) {
                // con redstone se invierte dónde queda cada cosa
                if c.switch != powered { if !c.consumed { items[1] = items[0].take(); } items[0] = Some(out); }
                else { if c.consumed { items[0] = None; } items[1] = Some(out); }
                sound(s.host(), n.level, n.pos, "tconstruct:casting_cools", 0.5, 4.0);
            }
            set.extend([(TANK, Tag::List(vec![])), ("cap", Tag::Int(0)), ("timer", Tag::Int(0)), ("cool", Tag::Int(0)), ("out", Tag::Compound(Compound::new()))]);
            changed = true;
        } else {
            set.push(("timer", Tag::Int(timer as i32)));
            if timer % 4 == 1 { changed = true; }
        }
    }
    changed |= store(s, &n.items, items.clone());
    keep(s, set);
    changed |= show(s, 0..2);
    let code = if items[1].is_some() { 15 } else if n.data.int("timer") > 0 { 11 + (n.data.int("timer") * 4 / n.data.int("cool").max(1)) as i32 } else if tank.used() > 0 { 2 + (tank.used() * 9 / tank.capacity.max(1)) as i32 } else { i32::from(items[0].is_some()) };
    if changed {
        signal(s.host(), n.level, n.pos, code);
        put(s.host(), n.level, n.pos, &[("has_item", flag(items.iter().any(Option::is_some)))]);
        let h = s.host();
        let _ = n.me.set_changed(h);
        let _ = n.me.sync(h);
    }
}
/// Clic en una mesa o pila: moldear, dejar o recoger.
fn use_cast(host: &mut dyn ServerHost, c: &BlockClick<'_>, table: bool) -> Option<()> {
    let (p, level) = player_of(host, c)?;
    let e = host.block_entity(level, c.pos)?;
    if !stack::fluids(e.data(host).as_ref()).is_empty() { return Some(()); }
    let slot = |h: &dyn Host, i| e.item_slot(h, i).ok().flatten();
    let (a, b) = (slot(host, 0), slot(host, 1));
    let set = |h: &mut dyn ServerHost, i: u32, x: Option<ItemStack>| { let _ = h.transaction(|h, tx| e.set_item_slot(h, tx, i, x)); };
    let item = |h: &dyn Host, x: &Option<ItemStack>| x.as_ref().and_then(|x| stack::item(h, x));
    // moldear: lo de la mesa es el material y lo de la mano el patrón, o al revés
    if b.is_none() && let Some(input) = item(host, &a) {
        let held = c.stack.cloned();
        let h = item(host, &held);
        for swapped in [false, true] {
            if swapped && h.is_none() { break; }
            let (mat, pat) = if swapped { (h.as_ref()?, Some(&input)) } else { (&input, h.as_ref()) };
            let Some((v, used)) = sm::molding(table, mat, pat, &HostTags(host)) else { continue };
            let Some(out) = output_stack(host, v, crate::core::recipes::output(v)?.2) else { continue };
            let held = held.as_ref();
            if swapped {
                // el material estaba en la mano; el patrón vuelve a ella si no se gasta
                set(host, 0, Some(out));
                if let Some(x) = held { swap_held(host, p, c, x, if used { None } else { a }); }
            } else {
                match held { None => { set(host, 0, None); give(host, p, out); } Some(x) => { set(host, 0, Some(out)); if used { swap_held(host, p, c, x, None); } } }
            }
            sound(host, level, c.pos, "tconstruct:casting_clicks", 1.0, 1.0);
            return Some(());
        }
    }
    if a.is_none() && b.is_none() {
        if let Some(x) = c.stack { set(host, 0, Some(x.clone().with_count(1))); swap_held(host, p, c, x, None); if p.is_creative(host) == Some(true) { return Some(()); } }
    } else {
        let i = u32::from(b.is_some());
        if let Some(x) = if i == 1 { b } else { a } { set(host, i, None); give(host, p, x); }
        sound(host, level, c.pos, "minecraft:entity.item.pickup", 0.2, 2.0);
    }
    Some(())
}

// ------------------------------------------------------------- grifo y canal

fn tick_faucet(s: &mut BlockEntityScope<'_>) {
    let Some(n) = now(s, 0) else { return };
    let (level, pos) = (n.level, n.pos);
    let host = s.host();
    let facing = side_named(&prop(host, n.state, "facing"));
    // el que mira abajo cuelga del techo: entra por arriba
    let from = if facing == 0 { 1 } else { back(facing) };
    let (src, dst) = (step(pos, from), step(pos, 0));
    let powered = level.has_neighbor_signal(host, pos);
    let (mut on, mut stop, mut wait) = (n.data.int("on") != 0, n.data.int("stop") != 0, n.data.int("wait"));
    if powered != (n.data.int("pow") != 0) { if powered { wait = 3; } }
    let mut start = false;
    if wait > 0 { wait -= 1; start = wait == 0 && !on; }
    match n.data.int("click") { 0 => {} _ if on => stop = true, _ => { start = true; stop = false; } }
    // mientras tenga señal lo sigue intentando
    if powered && !on && wait == 0 && level.game_time(host).unwrap_or(0) % 4 == 0 { start = true; }
    let mut packet = stack::fluids(Some(&n.data)).into_iter().next();
    let take = |host: &mut dyn ServerHost| -> Option<Fluid> {
        let f = peek(host, level, src, back(from), 90)?;
        let n = fill(host, level, dst, 1, &f, false);
        if n <= 0 { return None; }
        let got = drain(host, level, src, back(from), &f.with(n));
        (got > 0).then(|| f.with(got))
    };
    if start && packet.is_none() { packet = take(host); on = packet.is_some(); stop = false; }
    if on {
        match &mut packet {
            Some(f) => {
                let give = f.with(f.amount.min(10));
                if fill(host, level, dst, 1, &give, false) == give.amount { f.amount -= fill(host, level, dst, 1, &give, true); }
                if f.amount <= 0 { packet = if stop { None } else { take(host) }; }
            }
            None => packet = if stop { None } else { take(host) },
        }
        if packet.is_none() { on = false; stop = false; }
    }
    let shown = packet.as_ref().map(|f| f.id.clone()).unwrap_or_default();
    let bottom = if on { pour_bottom(host, level, dst) } else { 0 };
    let changed = shown != n.data.str("seen").unwrap_or_default() || on != (n.data.int("on") != 0) || bottom != n.data.int("end");
    let set = vec![("on", nbt::b(on)), ("stop", nbt::b(stop)), ("pow", nbt::b(powered)), ("wait", Tag::Int(wait as i32)), ("click", nbt::b(false)), ("seen", nbt::s(&shown)), ("end", Tag::Int(bottom as i32)), (TANK, stack::fluids_tag(packet.as_slice()))];
    if keep(s, set) { let _ = n.me.set_changed(s.host()); }
    if changed { let _ = n.me.sync(s.host()); }
}
/// Hasta dónde baja el chorro en el bloque de abajo, en dieciseisavos; 16 si no entra.
fn pour_bottom(host: &dyn Host, level: LevelRef, p: Pos) -> i64 { match machine(host, level, p) { Some((_, Kind::Cast { table: true, .. })) => 15, Some((_, Kind::Cast { .. })) => 4, Some((_, Kind::Channel)) => 8, _ => 16 } }
fn tick_channel(s: &mut BlockEntityScope<'_>) {
    let Some(n) = now(s, 0) else { return };
    let host = s.host();
    let (level, pos) = (n.level, n.pos);
    let way: Vec<String> = SIDES.iter().map(|d| prop(host, n.state, d.2)).collect();
    // la señal abre la salida de abajo
    let powered = level.has_neighbor_signal(host, pos);
    if powered != (n.data.int("pow") != 0) { let open = powered && holds(host, level, step(pos, 0)); put(host, level, pos, &[("down", flag(open))]); }
    for i in 0..6 { if i != 1 && !matches!(way[i].as_str(), "" | "none" | "false") && level.block_state(host, step(pos, i)).is_some_and(|s| host.block_states().is_air(s) == Some(true)) { put(host, level, pos, &[(SIDES[i].2, if i == 0 { "false" } else { "none" })]); } }
    let old = nbt::list(n.data.at("flow"));
    let mut flow: Vec<i32> = (0..6).map(|i| (old.get(i).and_then(nbt::num).unwrap_or(0.0) as i32 - 1).max(0)).collect();
    let mut f = stack::fluids(Some(&n.data)).into_iter().next();
    let mut free = f.as_ref().map_or(0, |f| f.amount) - n.data.int("lock");
    if let Some(f) = &mut f && free > 0 {
        let mut send = |host: &mut dyn ServerHost, f: &mut Fluid, i: usize, max: i64| -> i64 { let k = fill(host, level, step(pos, i), back(i), &f.with(max), true); if k > 0 { f.amount -= k; flow[i] = 2; } k };
        if way[0] == "true" { free -= send(host, f, 0, free.min(10)); }
        let outs: Vec<usize> = (2..6).filter(|i| way[*i] == "out").collect();
        if !outs.is_empty() && free > 0 {
            let each = (free / outs.len() as i64).clamp(1, 10);
            for i in outs { if free <= 0 { break; } free -= send(host, f, i, each.min(free)); }
        }
    }
    let f = f.filter(|f| f.amount > 0);
    // también corre por donde entra
    if n.data.int("lock") > 0 { for i in 2..6 { if way[i] == "in" { flow[i] = 2; } } }
    let seen = f.as_ref().map(|f| f.id.clone()).unwrap_or_default();
    let runs: i32 = flow.iter().enumerate().map(|(i, v)| if *v > 0 { 1 << i } else { 0 }).sum();
    let end = pour_bottom(host, level, step(pos, 0));
    let changed = seen != n.data.str("seen").unwrap_or_default() || i64::from(runs) != n.data.int("runs") || end != n.data.int("end");
    let set = vec![("pow", nbt::b(powered)), ("lock", Tag::Int(0)), ("flow", Tag::List(flow.into_iter().map(Tag::Int).collect())), ("seen", nbt::s(&seen)), ("runs", Tag::Int(runs)), ("end", Tag::Int(end as i32)), (TANK, stack::fluids_tag(f.as_slice()))];
    if keep(s, set) { let _ = n.me.set_changed(s.host()); }
    if changed { let _ = n.me.sync(s.host()); }
}
fn is_channel(host: &dyn Host, level: LevelRef, p: Pos) -> bool { machine(host, level, p).is_some_and(|m| m.1 == Kind::Channel) }
/// Pone la conexión de un lado y la contraria en el canal vecino.
fn connect(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, side: usize, to: &str) {
    put(host, level, pos, &[(SIDES[side].2, to)]);
    let near = step(pos, side);
    if side > 1 && is_channel(host, level, near) { put(host, level, near, &[(SIDES[back(side)].2, match to { "in" => "out", "out" => "in", _ => "none" })]); }
}
fn use_channel(host: &mut dyn ServerHost, c: &BlockClick<'_>, state: BlockState) -> Option<()> {
    let (p, level) = player_of(host, c)?;
    let sneak = p.is_secondary_use_active(host) == Some(true);
    let mut side = SIDES.iter().position(|s| s.1 == c.hit.face)?;
    if side == 1 { side = 0; }
    if sneak && side != 0 { side = back(side); }
    let h: [f64; 3] = std::array::from_fn(|i| c.hit.point[i] - f64::from(c.pos[i]));
    if h[2] < 0.25 { side = 2; } else if h[2] > 0.75 { side = 3; } else if h[0] < 0.25 { side = 4; } else if h[0] > 0.75 { side = 5; }
    let near = step(c.pos, side);
    let was = prop(host, state, SIDES[side].2);
    let (to, key) = if side == 0 {
        if was == "true" { ("false", "down.none") } else if holds(host, level, near) { ("true", "down.out") } else { return None; }
    } else {
        let next = |w: &str| match (w, sneak) { ("none", false) | ("out", true) => "in", ("in", false) | ("none", true) => "out", _ => "none" };
        let mut to = next(&was);
        if to == "out" && !holds(host, level, near) { to = next(to); }
        (to, match to { "in" => "side.in", "out" => "side.out", _ => "side.none" })
    };
    connect(host, level, c.pos, side, to);
    let _ = p.action_bar(host, Text::translate(format!("block.tconstruct.channel.{key}"), vec![]));
    Some(())
}

// ------------------------------------------------------------- piezas menores

fn tick_casting_tank(s: &mut BlockEntityScope<'_>) {
    let Some(n) = now(s, 2) else { return };
    let mut items = n.items.clone();
    let mut tank = tank_of(Kind::CastingTank, &n.data);
    let powered = n.level.has_neighbor_signal(s.host(), n.pos);
    let mut wait = n.data.int("wait");
    if powered && n.data.int("pow") == 0 { wait = 3; }
    if wait > 0 { wait -= 1; if wait == 0 { items.swap(0, 1); sound(s.host(), n.level, n.pos, "tconstruct:casting_clicks", 1.0, 1.0); } }
    if items[1].is_none() && let Some(x) = items[0].clone() && let Some((left, snd)) = transfer(s.host(), &x, &mut tank, Way::Auto, None) {
        items = vec![None, Some(left)];
        sound(s.host(), n.level, n.pos, snd, 1.0, 1.0);
    }
    let mut changed = store(s, &n.items, items);
    let t = stack::fluids_tag(&tank.fluids);
    if stack::fluids(Some(&n.data)) != tank.fluids { keep(s, vec![(TANK, t)]); changed = true; level_signal(s, n.level, n.pos, &tank); }
    keep(s, vec![("pow", nbt::b(powered)), ("wait", Tag::Int(wait as i32))]);
    changed |= show(s, 0..2);
    if changed { let h = s.host(); let _ = n.me.set_changed(h); let _ = n.me.sync(h); }
}
fn use_casting_tank(host: &mut dyn ServerHost, c: &BlockClick<'_>) -> Option<()> {
    let (p, level) = player_of(host, c)?;
    let e = host.block_entity(level, c.pos)?;
    let slot = |h: &dyn Host, i| e.item_slot(h, i).ok().flatten();
    for i in [1, 0] { if let Some(x) = slot(host, i) { let _ = host.transaction(|h, tx| e.set_item_slot(h, tx, i, None)); give(host, p, x); return Some(()); } }
    let x = c.stack.filter(|x| stack::item(host, x).is_some_and(|i| sm::container(&i.id).is_some() || sm::filled(&i.id).is_some()))?;
    let one = x.clone().with_count(1);
    let _ = host.transaction(|h, tx| e.set_item_slot(h, tx, 0, Some(one)));
    swap_held(host, p, c, x, None);
    Some(())
}
/// La tolva de la pared pasa lo que recibe a la primera ranura libre del controlador.
fn tick_chute(s: &mut BlockEntityScope<'_>) {
    let Some(n) = now(s, 1) else { return };
    let Some(x) = n.items[0].clone() else { return };
    let host = s.host();
    let Some((e, k, _)) = master(host, n.level, &n.data) else { return };
    if melt(host, &x, k.rate()).is_none() { return; }
    let size = e.data(host).map_or(0, |c| c.int("slots")) as u32;
    let Some(i) = (0..size).find(|i| matches!(e.item_slot(host, *i), Ok(None))) else { return };
    if host.transaction(|h, tx| e.set_item_slot(h, tx, i, Some(x.clone().with_count(1)))).is_ok() { s.with_view(|mut v| { let _ = v.set_item_slot(0, x.shrink(1)); }); let _ = n.me.set_changed(s.host()); }
}
/// Un tanque quieto solo avisa a su comparador.
fn tick_tank(s: &mut BlockEntityScope<'_>, kind: Kind) {
    let Some((pos, level, used, was)) = s.with_view(|v| (v.position(), v.level(), tank_of(kind, v.nbt()), v.nbt().int("lvl"))) else { return };
    let now = if used.used() > 0 { 1 + 14 * used.used() / used.capacity.max(1) } else { 0 };
    if now != was || !signals().contains_key(&(world_name(s.host(), level), pos)) {
        signal(s.host(), level, pos, now as i32);
        keep(s, vec![("lvl", Tag::Int(now as i32))]);
        if now != was && let Some(e) = s.with_view(|v| v.handle()) { let _ = e.set_changed(s.host()); }
    }
}

// ------------------------------------------------------------- piezas

#[derive(Clone, Copy)]
pub struct Smelt(pub Kind);
#[mod_api::sunrise_part]
impl BlockPart for Smelt {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let m = l.block_states();
        let look = match event.context.source { PlacementSource::Player { yaw, .. } => [3, 4, 2, 5][((f64::from(yaw) / 90.0 + 0.5).floor() as i32).rem_euclid(4) as usize], _ => 3 };
        let face = event.context.face as usize;
        let side = match self.0 { Kind::Faucet => if face == 1 { 0 } else { face }, Kind::Tank(50) => return Some(Some(event.state.with(&m, "hanging", flag(face == 0)).ok()?)), Kind::Tank(_) | Kind::Channel => return None, _ => back(look) };
        let mut s = event.state.with(&m, "facing", SIDES[side].2).ok()?;
        if let Kind::Melter | Kind::Alloyer = self.0 {
            let p = event.context.pos;
            let fuel = l.block_entity([p.x, p.y - 1, p.z]).is_some();
            s = s.with(&m, "in_structure", flag(fuel)).ok()?;
        }
        Some(Some(s))
    }
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let (level, pos) = (event.level, event.pos);
        if let Some(c) = event.stack.and_then(stack::custom) && let f @ [_, ..] = &stack::fluids(Some(c))[..] && let Some(e) = host.block_entity(level, pos) {
            let _ = e.merge_data(host, nbt::comp([(TANK, stack::fluids_tag(f))]));
        }
        if self.0 != Kind::Channel { return; }
        // el canal se une al que se tocó al ponerlo: se busca por hacia dónde mira quien lo pone
        let sneak = event.placer.and_then(|e| e.is_shift_key_down(host)) == Some(true);
        for i in 2..6 {
            let near = step(pos, i);
            if is_channel(host, level, near) { connect(host, level, pos, i, if sneak { "out" } else { "in" }); return; }
        }
        if let Some(i) = (2..6).find(|i| holds(host, level, step(pos, *i))) { connect(host, level, pos, i, "out"); return; }
        if holds(host, level, step(pos, 0)) { connect(host, level, pos, 0, "true"); }
    }
    fn use_item_on(&self, mut host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let holder = c.stack.is_some_and(|s| { let h: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h }; stack::item(h, s).is_some_and(|i| sm::container(&i.id).is_some() || sm::filled(&i.id).is_some()) });
        let side = SIDES.iter().position(|s| s.1 == c.hit.face).unwrap_or(1);
        let inside = |s: usize| { let h: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h }; back(side_named(&prop(h, event.state, "facing"))) == s };
        let fits = match self.0 { Kind::Tank(_) | Kind::Melter | Kind::Alloyer | Kind::Cast { .. } => holder, Kind::Drain | Kind::Duct => holder && !inside(side), Kind::CastingTank => holder && side != 1, _ => false };
        match &mut host {
            HostSide::Server(h) => {
                if fits && let Some(ok) = by_hand(&mut **h, c, if matches!(self.0, Kind::Channel) { 1 } else { side }) && (ok || !matches!(self.0, Kind::Cast { .. })) { return Some(InteractionResult::Success); }
                match self.0 { Kind::Cast { table, .. } => use_cast(&mut **h, c, table).map(|()| InteractionResult::Success), Kind::CastingTank => use_casting_tank(&mut **h, c).map(|()| InteractionResult::Success), _ => None }
            }
            HostSide::Client(_) => (fits || matches!(self.0, Kind::Cast { .. } | Kind::CastingTank)).then_some(InteractionResult::Success),
        }
    }
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let formed = { let h: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h }; prop(h, event.state, "in_structure") != "false" };
        let machine = matches!(self.0, Kind::Melter | Kind::Alloyer | Kind::Smeltery | Kind::Foundry);
        if machine && formed || matches!(self.0, Kind::Duct | Kind::Heater) { return crate::tables::open(host, c); }
        if !(machine || matches!(self.0, Kind::Faucet | Kind::Channel | Kind::Cast { .. } | Kind::CastingTank)) { return None; }
        if let HostSide::Server(h) = host {
            let h = &mut *h;
            let (p, level) = player_of(h, c)?;
            match self.0 {
                Kind::Melter | Kind::Alloyer => { let _ = p.action_bar(h, Text::translate("multiblock.tconstruct.tiny.no_fuel_tank", vec![])); }
                Kind::Smeltery | Kind::Foundry => if let Err(f) = check(h, level, c.pos, event.state, self.0) {
                    let n = |v: i32| Text::literal(v.to_string());
                    let mut t = Text::translate(format!("multiblock.tconstruct.generic.{}", f.key), f.size.map(|(x, z)| vec![n(x), n(z), n(14), n(14)]).unwrap_or_default());
                    if let Some(p) = f.at { t = t.append(Text::literal(format!(" ({}, {}, {})", p[0], p[1], p[2]))); }
                    let _ = p.action_bar(h, t);
                },
                Kind::Faucet => if p.is_secondary_use_active(h) != Some(true) && let Some(e) = host_entity(h, level, c.pos) { let _ = e.merge_data_quiet(h, nbt::comp([("click", nbt::b(true))])); },
                Kind::Channel => { use_channel(h, c, event.state); }
                Kind::Cast { table, .. } => { use_cast(h, c, table); }
                Kind::CastingTank => { use_casting_tank(h, c); }
                _ => {}
            }
        }
        Some(InteractionResult::Success)
    }
    fn analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent) {
        let _ = level;
        let p = event.pos;
        event.output = signals().get(&(format!("{:?}", event.dimension).split('(').next().unwrap_or("").to_owned(), [p.x, p.y, p.z])).copied().unwrap_or(0);
    }
}
fn host_entity(h: &dyn Host, level: LevelRef, p: Pos) -> Option<BlockEntityRef> { h.block_entity(level, p) }
#[mod_api::sunrise_part]
impl BlockEntityPart for Smelt {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let s = &mut event.subject;
        match self.0 {
            Kind::Melter | Kind::Alloyer => tick_small(s, self.0),
            Kind::Smeltery | Kind::Foundry => tick_big(s, self.0),
            Kind::Cast { table, .. } => tick_cast(s, table),
            Kind::Faucet => tick_faucet(s),
            Kind::Channel => tick_channel(s),
            Kind::CastingTank => tick_casting_tank(s),
            Kind::Chute => tick_chute(s),
            Kind::Tank(_) => tick_tank(s, self.0),
            Kind::Heater | Kind::Drain | Kind::Duct => {}
        }
    }
    fn block_entity_submit(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::BlockEntitySubmitEvent<'_>) { crate::smeltery_client::submit(self.0, host, event); }
    fn block_entity_render_bounding_box(&self, _host: &dyn mod_api::ClientHost, event: &mut mod_api::BlockEntityRenderBoundingBoxEvent<'_>) { crate::smeltery_client::bounding(self.0, event); }
    /// Lo que el cliente necesita para dibujar el bloque y su pantalla.
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let c = event.entity.nbt();
        let mut out = nbt::comp([(TANK, c.at(TANK).cloned().unwrap_or(Tag::List(vec![])))]);
        for k in ["cap", "cool", "timer", "out", "show", "min", "max", "at", "on", "end", "runs", "slots"] { if let Some(v) = c.at(k) { out.insert(k.into(), v.clone()); } }
        Some(out)
    }
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let empty = |i: usize| event.entity.items.get(i).is_none_or(Option::is_none);
        match self.0 {
            Kind::Cast { .. } => Some(event.slot == 0 && empty(0) && empty(1) && stack::fluids(Some(&event.entity.nbt)).is_empty()),
            Kind::CastingTank => Some(event.slot == 0 && empty(0) && empty(1)),
            Kind::Melter => Some(event.slot < 3 && empty(event.slot as usize)),
            _ => None,
        }
    }
    fn can_take_item_through_face(&self, _host: &dyn Host, event: &mut CanTakeItemThroughFaceEvent<'_>) -> Option<bool> {
        match self.0 {
            Kind::Cast { .. } => Some(event.slot == 1 && stack::fluids(Some(&event.entity.nbt)).is_empty()),
            Kind::CastingTank => Some(event.slot == 1),
            _ => None,
        }
    }
}

struct Screen(Kind);
impl Screen {
    fn pos(host: &dyn Host, player: Option<u128>, pos: Option<Pos>) -> Option<(LevelRef, Pos, BlockEntityRef)> { let l = host.player(player?)?.level(host)?; let p = pos?; Some((l, p, host.block_entity(l, p)?)) }
}
#[mod_api::sunrise_part]
impl MenuPart for Screen {
    /// `Cancel` lo acepta; sin eso el botón no llega a `menu_button`.
    fn menu_button_valid(&self, _: &dyn Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow { if event.id >= 0 { mod_api::Flow::Cancel } else { mod_api::Flow::Continue } }
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main { return; }
        let item = || stack::item(host, event.stack);
        let vessel = || item().is_some_and(|i| sm::container(&i.id).is_some() || sm::filled(&i.id).is_some());
        match self.0 {
            Kind::Melter if event.slot < 3 => { event.max_stack = 1; event.may_place = melt(host, event.stack, sm::MELTER).is_some(); }
            Kind::Melter | Kind::Heater => event.may_place = host.item_burn_time(event.stack.item()).is_some_and(|b| sm::solid_fuel(i64::from(b)).is_some()),
            Kind::Smeltery | Kind::Foundry => {
                if event.slot >= BUCKET { event.may_place = event.slot == BUCKET && vessel(); return; }
                event.max_stack = 1;
                let n = Self::pos(host, event.context.player, event.context.pos).and_then(|(_, _, e)| e.data(host)).map_or(0, |c| c.int("slots")) as usize;
                event.may_place = event.slot < n;
            }
            Kind::Duct => { event.max_stack = 1; event.may_place = item().is_some_and(|i| sm::drain_item(&i, i64::MAX, &HostTags(host)).is_some()); }
            _ => {}
        }
    }
    /// 0 cambia el modo del cubo; 1 y 2 llenan y vacían el objeto del ratón en el combustible; 3 lo vacía en el tanque; 4+ es un líquido.
    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) {
        let id = event.context.id;
        let Some(n) = now(&mut event.subject, 0) else { return };
        let big = matches!(self.0, Kind::Smeltery | Kind::Foundry);
        if id == 0 && big { keep(&mut event.subject, vec![("mode", Tag::Int(((n.data.int("mode") + 1) % 3) as i32))]); return; }
        if !(1..=300).contains(&id) { return; }
        let fuel = id <= 2;
        let at = if fuel { if big { let Some(p) = point(&n.data, "at") else { return }; p } else { step(n.pos, 0) } } else { n.pos };
        let host = event.subject.host();
        let hold_fuel = if fuel { hold(host, n.level, at, 1) } else { None };
        if fuel && hold_fuel.is_none() { return; }
        let mut tank = hold_fuel.as_ref().map_or_else(|| tank_of(self.0, &n.data), |h| h.tank.clone());
        let want = (id >= 4).then(|| tank.fluids.get(id as usize - 4).cloned()).flatten();
        match event.carried.clone() {
            None => { if let Some(f) = want && big { let i = id as usize - 4; tank.fluids.remove(i); tank.fluids.insert(0, f); } else { return; } }
            Some(held) => {
                let one = held.clone().with_count(1);
                let way = if id == 2 || id == 3 { Way::Empty } else { Way::Fill };
                let Some((left, snd)) = transfer(host, &one, &mut tank, way, want.as_ref()) else { return };
                *event.carried = held.shrink(1);
                if event.carried.is_none() { *event.carried = Some(left); } else if let Some(p) = host.player(event.context.player) { give(host, p, left); }
                sound(host, n.level, n.pos, snd, 1.0, 1.0);
            }
        }
        let t = stack::fluids_tag(&tank.fluids);
        match hold_fuel { Some(h) => save(host, &h, &[(TANK, t)]), None => { keep(&mut event.subject, vec![(TANK, t)]); let _ = n.me.sync(event.subject.host()); } }
    }
}
/// La fundidora enseña también el hueco del calentador de debajo.
pub fn links(host: &mut dyn ServerHost, event: &mut mod_api::MenuLinksEvent<'_>) {
    if event.menu != MELTER { return; }
    let Some(level) = host.player(event.player).and_then(|p| p.level(host)) else { return };
    let p = step(event.pos, 0);
    if machine(host, level, p).is_some_and(|m| m.1 == Kind::Heater) { event.links.push(p); }
}
pub fn register(r: &mut dyn Registrar) {
    for &(id, kind) in KINDS {
        let block = r.block_key(&format!("tconstruct:{id}"));
        let n = kind.slots();
        if n > 0 {
            let open: Vec<usize> = match kind { Kind::Melter => vec![0, 1, 2], Kind::Smeltery | Kind::Foundry => vec![], _ => (0..n).collect() };
            r.block_container(&block, ModContainer { slots: n, faces: std::array::from_fn(|_| open.clone()), inputs: open.clone(), outputs: open, insert_rules: vec![], menu: kind.menu().map(str::to_owned) });
        } else if let Some(m) = kind.menu() {
            r.block_container(&block, ModContainer { slots: 0, faces: std::array::from_fn(|_| vec![]), inputs: vec![], outputs: vec![], insert_rules: vec![], menu: Some(m.to_owned()) });
        }
        let key = r.block_entity_type(id).blocks(&[id]).build();
        if let Err(e) = r.block_entity_part(&key, Smelt(kind)) { log::error!("fundición {id}: {e:?}"); }
        if let Some(m) = kind.menu() && !id.starts_with("scorched_duct") { r.menu_part(m, Screen(kind)); }
    }
}
