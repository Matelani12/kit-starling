//! Lo que hacen las herramientas y armaduras en el juego: pegar, picar, proteger, gastarse y transformar.
//!
//! Durante un golpe el juego solo deja leer unos pocos datos y no deja escribir (`HitHost`). Por eso se guarda
//! lo que hará falta (el equipo y las condiciones de cada jugador) y lo que hay que cambiar en el mundo pasa a
//! una cola que se vacía al acabar ese mismo tick.
pub mod armor;
pub mod extra;
pub mod fluids;
pub mod worn;
pub mod interact;
pub mod loot;
pub mod melee;
pub mod mining;
pub mod more;
pub mod potions;
pub mod ranged;
pub mod wear;

use crate::core::{data::{Obj, DATA}, formula, short, tool::{self, Built, Tags, Tool}};
use crate::stack;
pub use mod_api::{HostBlockStates, HostTransaction};
use mod_api::{ActiveEffect, Compound, EffectKey, EntityRef, EntityTypeKey, EquipmentSlot, Host, Identifier, ItemComponentEditor, ItemPlace, ItemStack, LevelRef, LightLayer, LivingRef, LivingView, PlayerRef, ServerHost, SoundSource, TagMembers, Tag};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc, Mutex, MutexGuard, RwLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }

// ------------------------------------------------------------------ azar propio (el original usa `Modifier.RANDOM`)
static SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
pub fn random() -> f32 {
    let mut z = SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}
pub fn random_int(n: i64) -> i64 { ((random() * n as f32) as i64).clamp(0, (n - 1).max(0)) }
pub fn chance(p: f32) -> bool { p >= 1.0 || p > 0.0 && random() < p }

// ------------------------------------------------------------------ etiquetas del juego, legibles durante un golpe
#[derive(Default)]
pub struct Facts {
    items: HashMap<String, HashSet<String>>,
    blocks: HashMap<String, HashSet<String>>,
    entities: HashMap<String, HashSet<EntityTypeKey>>,
    kinds: HashMap<String, EntityTypeKey>,
    damage: HashMap<String, HashSet<String>>,
    effects: HashMap<String, EffectKey>,
}
static FACTS: RwLock<Option<Arc<Facts>>> = RwLock::new(None);
/// Las etiquetas han cambiado: se vuelven a leer cuando haga falta.
pub fn forget_facts() { if let Ok(mut f) = FACTS.write() { *f = None; } }
pub fn known_facts() -> Option<Arc<Facts>> { FACTS.read().ok()?.clone() }
pub fn facts(host: &dyn Host) -> Arc<Facts> {
    if let Some(f) = known_facts() { return f; }
    let f = Arc::new(Facts::read(host));
    if let Ok(mut w) = FACTS.write() { *w = Some(f.clone()); }
    f
}
const DAMAGE_TAGS: &[&str] = &["minecraft:bypasses_enchantments", "minecraft:bypasses_effects", "minecraft:bypasses_invulnerability", "minecraft:bypasses_armor", "minecraft:is_projectile", "minecraft:is_fire", "tconstruct:protection/fire", "tconstruct:protection/magic", "tconstruct:protection/fall", "tconstruct:protection/melee"];
const ENTITY_TAGS: &[&str] = &["minecraft:undead", "minecraft:arthropod", "minecraft:aquatic", "minecraft:illager", "tconstruct:necrotic_blacklist", "tconstruct:rare_mobs"];
fn collect(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(o) => for (k, x) in o { if k == "tag" || k == "held_tag" { if let Some(t) = x.as_str() { out.insert(t.to_owned()); } } collect(x, out); },
        Value::Array(a) => a.iter().for_each(|x| collect(x, out)),
        _ => {}
    }
}
fn all_tags(o: &Obj, out: &mut HashSet<String>) { o.values().for_each(|v| collect(v, out)); }
/// Nombre de etiqueta en 26.3 (`forge:` es `c:`).
pub fn tag_name(t: &str) -> String { match t.strip_prefix("forge:") { Some(x) => format!("c:{x}"), None => t.to_owned() } }

impl Facts {
    fn read(host: &dyn Host) -> Self {
        let mut names = HashSet::new();
        all_tags(&DATA.modifiers, &mut names);
        all_tags(&DATA.tools, &mut names);
        names.extend(DAMAGE_TAGS.iter().chain(ENTITY_TAGS).map(|s| (*s).to_owned()));
        for t in ["", "/durability", "/held", "/melee", "/melee/weapon", "/melee/primary", "/melee/unarmed", "/harvest", "/harvest/primary", "/armor", "/armor/worn", "/armor/held", "/ranged", "/ranged/launcher", "/ranged/bows", "/ranged/longbows", "/ranged/crossbows", "/ranged/ballistas", "/shields", "/ammo", "/ammo/thrown", "/broad", "/aoe", "/fishing_rods", "/ballista_ammo", "/interactable/right", "/interactable/left"] { names.insert(format!("tconstruct:modifiable{t}")); }
        names.extend(["tconstruct:autosmelt_blacklist", "tconstruct:autosmelt_plus_blacklist", "tconstruct:stoneshields", "c:heads", "minecraft:skulls", "minecraft:fire", "minecraft:logs", "tconstruct:tree_logs", "tconstruct:chrysophilite_ores", "c:ores/iron", "c:ores/gold", "c:ores/copper", "c:ores/cobalt", "c:ores/netherite_scrap"].map(str::to_owned));
        let tags = host.tags();
        let mut f = Facts::default();
        let mut damage_types = vec![];
        let _ = host.visit_registry_entries("minecraft:damage_type", &mut |e| { damage_types.push(e.to_string()); std::ops::ControlFlow::Continue(()) });
        for k in host.entity_type_keys() { if let Some(id) = k.id(host) { f.kinds.insert(id.to_string(), k); } }
        for n in names {
            let Some(t) = Identifier::parse(&tag_name(&n)).ok().and_then(|i| tags.key(&i)) else { continue };
            if let TagMembers::Members(v) = tags.items(t.typed()) { f.items.insert(n.clone(), v.iter().filter_map(|k| k.id(host).map(str::to_owned)).collect()); }
            if let TagMembers::Members(v) = tags.blocks(t.typed()) { f.blocks.insert(n.clone(), v.iter().filter_map(|k| k.id(host).map(str::to_owned)).collect()); }
            if let TagMembers::Members(v) = tags.entity_types(t.typed()) { f.entities.insert(n.clone(), v.iter().copied().collect()); }
            let d: HashSet<String> = damage_types.iter().filter(|d| tags.damage_type_in_tag(d, t.typed()).unwrap_or(false)).cloned().collect();
            if !d.is_empty() { f.damage.insert(n, d); }
        }
        let mut effects = HashSet::new();
        for m in DATA.modifiers.values() { effect_names(m, &mut effects); }
        effects.extend(["minecraft:fire_resistance", "minecraft:regeneration", "minecraft:strength"].map(str::to_owned));
        effects.extend(["enderference", "conductive", "venom", "bleeding", "self_destructing", "calcified", "momentum_harvest", "momentum_ranged", "momentum_armor", "insatiable_melee", "insatiable_ranged", "pierce", "magnetic"].map(|e| format!("tconstruct:{e}")));
        for e in effects { if let Some(k) = host.effect_key(&e) { f.effects.insert(e, k); } }
        f
    }
    pub fn entity(&self, kind: EntityTypeKey, tag: &str) -> bool { self.entities.get(tag).is_some_and(|s| s.contains(&kind)) }
    pub fn block(&self, id: &str, tag: &str) -> bool { self.blocks.get(tag).is_some_and(|s| s.contains(id)) }
    pub fn damage(&self, ty: &str, tag: &str) -> bool { self.damage.get(tag).is_some_and(|s| s.contains(ty)) }
    pub fn effect(&self, id: &str) -> Option<EffectKey> { self.effects.get(id).copied() }
    pub fn kind(&self, id: &str) -> Option<EntityTypeKey> { self.kinds.get(id).copied() }
}
impl Tags for Facts { fn has(&self, item: &str, tag: &str) -> bool { self.items.get(tag).is_some_and(|s| s.contains(item)) } }
fn effect_names(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(o) => for (k, x) in o { if k == "effect" { if let Some(t) = x.as_str() { out.insert(t.to_owned()); } } effect_names(x, out); },
        Value::Array(a) => a.iter().for_each(|x| effect_names(x, out)),
        _ => {}
    }
}

// ------------------------------------------------------------------ una herramienta en uso
#[derive(Clone)]
pub struct Gear { pub item: String, pub tool: Tool, pub built: Arc<Built>, pub damage: i64, pub max: i64 }
type BuiltKey = (String, Vec<String>, Vec<(String, u32)>, Vec<(String, String)>);
static BUILT: Mutex<Option<HashMap<BuiltKey, Arc<Built>>>> = Mutex::new(None);

impl Gear {
    /// `None` si no es una herramienta del mod o está rota.
    pub fn of(host: &dyn Host, stack: &ItemStack) -> Option<Gear> {
        let id = stack.item().id(host)?;
        if !id.starts_with("tconstruct:") || stack::is_broken(stack) { return None; }
        let id = id.to_owned();
        Self::read(&id, stack, &*facts(host))
    }
    pub fn read(id: &str, stack: &ItemStack, f: &Facts) -> Option<Gear> {
        let tool = stack::read(id, stack)?;
        // las reservas cambian a cada golpe y no afectan a lo construido
        let key = (tool.id.clone(), tool.materials.clone(), tool.upgrades.iter().map(|u| (u.0.clone(), u.1.to_bits())).collect(), tool.data.iter().filter(|(_, v)| v.parse::<f64>().is_err()).map(|(k, v)| (k.clone(), v.clone())).collect());
        let mut cache = lock(&BUILT);
        let cache = cache.get_or_insert_with(HashMap::new);
        if cache.len() > 512 { cache.clear(); }
        let built = cache.entry(key).or_insert_with(|| Arc::new(tool::build(&tool, f))).clone();
        Some(Gear { item: id.to_owned(), damage: i64::from(stack.damage()), max: stack::max_damage(stack).unwrap_or(0), tool, built })
    }
    /// Los módulos de cada modificador que valen para esta herramienta, por prioridad.
    pub fn modules<'a>(&'a self, f: &'a Facts) -> impl Iterator<Item = Module<'a>> + 'a {
        self.built.modifiers.iter().flat_map(move |(id, level)| {
            DATA.modules(id).iter().filter(move |m| tool::applies(m, &self.item, *level, &self.built.modifiers, f))
                .map(move |m| Module { id, level: *level, kind: short(m["type"].as_str().unwrap_or("")), json: m })
        })
    }
    pub fn of_kind<'a>(&'a self, f: &'a Facts, kind: &'a str) -> impl Iterator<Item = Module<'a>> + 'a { self.modules(f).filter(move |m| m.kind == kind) }
    pub fn has(&self, f: &Facts, tag: &str) -> bool { f.has(&self.item, &format!("tconstruct:modifiable/{tag}")) }
    pub fn level(&self, m: &str) -> f32 { self.built.level(m) }
    pub fn stored(&self, id: &str) -> i64 { self.tool.data.get(id).and_then(|v| v.parse().ok()).unwrap_or(0) }
    pub fn durability(&self) -> i64 { (self.max - 1).max(0) }
    /// Cuánto cabe en la reserva de un modificador.
    pub fn capacity(&self, id: &str) -> i64 {
        if short(id) == "overslime" { return (self.built.stat("overslime") * self.built.multiplier("overslime")) as i64; }
        let level = self.level(id);
        DATA.modules(id).iter().find(|m| m["type"] == "tconstruct:capacity_bar").map_or(0, |m| {
            let mult = m["multiplier"].as_str().map_or(1.0, |s| self.built.multiplier(s));
            ((formula::leveling(m, level) as i64) as f32 * mult) as i64
        })
    }
}
#[derive(Clone, Copy)]
pub struct Module<'a> { pub id: &'a str, pub level: f32, pub kind: &'a str, pub json: &'a Value }
impl Module<'_> {
    /// Un valor por nivel (`{flat, each_level}`), en un campo o en el propio módulo.
    pub fn leveled(&self, field: &str, level: f32, default: f32) -> f32 { self.json.get(field).map_or(default, |v| v.as_f64().map_or_else(|| formula::leveling(v, level), |n| n as f32)) }
    pub fn text(&self, field: &str) -> &str { self.json[field].as_str().unwrap_or("") }
}

// ------------------------------------------------------------------ una criatura en un momento dado
#[derive(Clone, Debug, Default)]
pub struct Snap {
    pub id: u32, pub kind: Option<EntityTypeKey>,
    pub ground: bool, pub climbing: bool, pub riding: bool, pub sprint: bool, pub crouch: bool, pub glide: bool,
    pub in_water: bool, pub eyes_water: bool, pub rain: bool, pub fire_ticks: i32, pub fire_immune: bool,
    pub health: f32, pub max_health: f32, pub coverage: f32, pub hands: f32, pub effects: Vec<(EffectKey, i32)>,
    pub temperature: f32, pub block_light: f32, pub sky_light: f32, pub pos: [f64; 3], pub yaw: f32,
    pub blocking: Option<EquipmentSlot>,
}
pub const ARMOR: [EquipmentSlot; 4] = [EquipmentSlot::Feet, EquipmentSlot::Legs, EquipmentSlot::Chest, EquipmentSlot::Head];
pub const SLOTS: [EquipmentSlot; 6] = [EquipmentSlot::MainHand, EquipmentSlot::OffHand, EquipmentSlot::Feet, EquipmentSlot::Legs, EquipmentSlot::Chest, EquipmentSlot::Head];
pub fn temperature(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> f32 {
    level.biome_at(host, pos).and_then(|b| level.biome_properties(host, &b)).map_or(0.8, |b| b.temperature)
}
pub fn light(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> (f32, f32) {
    let sky = level.brightness(host, LightLayer::Sky, pos).unwrap_or(0) - level.get_sky_darken(host).unwrap_or(0);
    (level.brightness(host, LightLayer::Block, pos).unwrap_or(0) as f32, sky.max(0) as f32)
}
impl Snap {
    pub fn of(host: &dyn Host, l: LivingRef) -> Option<Snap> {
        let e = l.entity();
        let pos = e.position(host)?;
        let at = pos.map(|v| v.floor() as i32);
        let mut s = Snap {
            id: e.id(), kind: e.kind(host), pos,
            ground: e.on_ground(host).unwrap_or(true), climbing: l.is_climbing(host).unwrap_or(false), riding: e.is_passenger(host).unwrap_or(false),
            sprint: e.is_sprinting(host).unwrap_or(false), crouch: e.is_crouching(host).unwrap_or(false), glide: l.is_gliding(host).unwrap_or(false),
            in_water: e.is_in_water(host).unwrap_or(false), eyes_water: e.is_under_water(host).unwrap_or(false),
            fire_ticks: e.fire_ticks(host).unwrap_or(0), fire_immune: e.fire_immune(host).unwrap_or(false),
            health: l.health(host).unwrap_or(0.0), max_health: l.max_health(host).unwrap_or(20.0),
            yaw: e.rotation(host).map_or(0.0, |r| r[0]), ..Default::default()
        };
        if let Some(level) = e.level(host) {
            s.rain = level.is_raining_at(host, at).unwrap_or(false);
            s.temperature = temperature(host, level, at);
            (s.block_light, s.sky_light) = light(host, level, at);
        }
        let held = |slot| l.with_equipment(host, slot, |_| ()).is_some();
        s.coverage = ARMOR.iter().filter(|x| held(**x)).count() as f32 / 4.0;
        s.hands = [EquipmentSlot::MainHand, EquipmentSlot::OffHand].iter().filter(|x| held(**x)).count() as f32;
        let _ = l.visit_effects(host, &mut |e: ActiveEffect| { s.effects.push((e.id, e.amplifier)); std::ops::ControlFlow::Continue(()) });
        if l.is_blocking(host).unwrap_or(false) { s.blocking = l.used_item_hand(host).map(hand_slot); }
        Some(s)
    }
    /// Lo que se puede saber durante un golpe, sobre lo guardado este tick si lo hay.
    pub fn during(base: Option<Snap>, v: LivingView<'_>) -> Snap {
        let mut s = base.unwrap_or_default();
        s.id = v.id();
        s.kind = v.kind().or(s.kind);
        s.health = v.health().unwrap_or(s.health);
        s.max_health = v.max_health().unwrap_or(s.max_health);
        if let Some(e) = v.effects() { s.effects = e.iter().map(|e| (e.id, e.amplifier)).collect(); }
        s
    }
    /// Nivel de un efecto: 0 sin él.
    pub fn effect(&self, f: &Facts, id: &str) -> i32 { f.effect(id).and_then(|k| self.effects.iter().find(|e| e.0 == k)).map_or(0, |e| e.1 + 1) }
    pub fn airborne(&self) -> bool { !self.ground && !self.climbing && !self.in_water && !self.riding }
}
pub fn hand_slot(h: mod_api::Hand) -> EquipmentSlot { if h == mod_api::Hand::Off { EquipmentSlot::OffHand } else { EquipmentSlot::MainHand } }

// ------------------------------------------------------------------ predicados y variables de los módulos
fn inner(p: &Value) -> Value {
    let mut q = p.clone();
    q["type"] = p.get("inverted_type").cloned().unwrap_or(Value::Null);
    if q["type"].is_null() && let Some(v) = p.get("inverted") { return v.clone(); }
    q
}
fn list<'a>(p: &'a Value, k: &str) -> &'a [Value] { p[k].as_array().map_or(&[], Vec::as_slice) }

pub fn entity_is(p: Option<&Value>, s: Option<&Snap>, f: &Facts) -> bool {
    let Some(p) = p else { return true };
    let ty = p.as_str().or_else(|| p["type"].as_str()).unwrap_or("mantle:any");
    if ty == "mantle:any" { return true; }
    let Some(s) = s else { return false };
    match ty.split(':').next_back().unwrap_or("") {
        "and" => list(p, "predicates").iter().all(|q| entity_is(Some(q), Some(s), f)),
        "or" => list(p, "predicates").iter().any(|q| entity_is(Some(q), Some(s), f)),
        "inverted" => !entity_is(Some(&inner(p)), Some(s), f),
        "tag" => s.kind.is_some_and(|k| f.entity(k, p["tag"].as_str().unwrap_or(""))),
        "mob_type" => s.kind.is_some_and(|k| f.entity(k, match p["mobs"].as_str().map(short).unwrap_or("") { "minecraft:undead" => "minecraft:undead", "minecraft:arthropod" => "minecraft:arthropod", "minecraft:water" => "minecraft:aquatic", _ => "minecraft:illager" })),
        "set" => list(p, "entities").iter().filter_map(Value::as_str).any(|e| f.kind(e).is_some() && f.kind(e) == s.kind),
        "on_ground" => s.ground,
        "airborne" => s.airborne(),
        "sprinting" => s.sprint,
        "crouching" => s.crouch,
        "elytra_flying" => s.glide,
        "underwater" | "eyes_in_water" => s.eyes_water,
        "feet_in_water" => s.in_water,
        "raining_at" | "raining" => s.rain,
        "on_fire" => s.fire_ticks > 0,
        "fire_immune" => s.fire_immune,
        "full_health" => s.health.ceil() >= s.max_health,
        "has_effect" => s.effect(f, p["effect"].as_str().unwrap_or("")) > 0,
        // solo se usa con `aqua_affinity`: el efecto que ya da el atributo de vanilla
        "has_enchantment" => false,
        "variable_range" => {
            let v = entity_value(&p["variable"], Some(s), f, 0.0);
            p["min"].as_f64().is_none_or(|m| v >= m as f32) && p["max"].as_f64().is_none_or(|m| v < m as f32)
        }
        _ => true,
    }
}
/// Una variable sobre una criatura (`entity_type` o `type`).
fn entity_value(v: &Value, s: Option<&Snap>, f: &Facts, fallback: f32) -> f32 {
    if let Some(n) = v.as_f64() { return n as f32; }
    let Some(s) = s else { return fallback };
    let ty = v["entity_type"].as_str().or_else(|| v["type"].as_str()).or_else(|| v.as_str()).unwrap_or("");
    let n = |k: &str| v.get(k).map_or(0.0, |x| entity_value(x, Some(s), f, 0.0));
    match short(ty) {
        "conditional" => {
            let mut c = v.clone();
            c["type"] = v["condition_type"].clone();
            if entity_is(Some(&c), Some(s), f) { n("if_true") } else { n("if_false") }
        }
        "health" => s.health,
        "effect_level" => s.effect(f, v["effect"].as_str().unwrap_or("")) as f32,
        "biome_temperature" => s.temperature,
        "water" => if s.in_water || s.eyes_water { 2.0 } else if s.rain { 1.0 } else { 0.0 },
        "armor_coverage" => s.coverage,
        "equipment_count" => s.hands,
        "light" => match v["light_layer"].as_str() { Some("block") => s.block_light, Some("sky") => s.sky_light, _ => s.block_light.max(s.sky_light) },
        "attribute" => if v["attribute"].as_str().is_some_and(|a| a.contains("max_health")) { s.max_health } else { fallback },
        _ => fallback,
    }
}

#[derive(Clone, Default)]
pub struct Block { pub id: String, pub hardness: f32, pub resistance: f32, pub needs_tool: bool, pub light: f32, pub temperature: f32, pub melts: bool }
/// Todo lo que puede consultar un módulo.
#[derive(Clone, Copy)]
pub struct Cx<'a> { pub gear: &'a Gear, pub f: &'a Facts, pub holder: Option<&'a Snap>, pub attacker: Option<&'a Snap>, pub target: Option<&'a Snap>, pub block: Option<&'a Block> }
impl Cx<'_> {
    pub fn var(&self, v: &Value) -> f32 {
        let fallback = v["fallback"].as_f64().unwrap_or(0.0) as f32;
        let ty = v.as_str().or_else(|| v["type"].as_str()).unwrap_or("");
        match short(ty) {
            "entity" => entity_value(v, match v["which"].as_str() { Some("attacker") => self.attacker, Some("target") => self.target, _ => self.holder }, self.f, fallback),
            "block" => self.block.map_or(fallback, |b| if v["block_type"] == "tconstruct:blast_resistance" { b.resistance } else { b.hardness }),
            "block_light" => self.block.map_or(fallback, |b| b.light),
            "biome_temperature" => self.block.map_or(fallback, |b| b.temperature),
            "stat_multiplier" => self.gear.built.multiplier(v["stat"].as_str().unwrap_or("")),
            "tool_stat" => self.gear.built.stat(v["stat"].as_str().unwrap_or("")),
            "tool_lost_durability" => self.gear.damage as f32,
            "tool_durability" => (self.gear.durability() - self.gear.damage).max(0) as f32,
            "mod_data" | "persistent_data" => self.gear.stored(v["key"].as_str().unwrap_or("")) as f32,
            _ => fallback,
        }
    }
    /// El valor de la fórmula del módulo aplicada a `base`; `name` es cómo la llama la fórmula.
    pub fn value(&self, m: &Module<'_>, base: f32, stat: &str, name: &str) -> f32 {
        formula::module_value(m.json, m.level, base, self.gear.built.multiplier(stat), name, &|n| Some(self.var(m.json["variables"].get(n)?)))
    }
}

/// De dónde viene un golpe.
#[derive(Clone)]
pub struct Source { pub ty: String, pub causing: i32, pub direct: i32 }
impl Source {
    pub fn can_protect(&self, f: &Facts) -> bool { !["minecraft:bypasses_enchantments", "minecraft:bypasses_effects", "minecraft:bypasses_invulnerability"].iter().any(|t| f.damage(&self.ty, t)) }
    pub fn is(&self, p: Option<&Value>, f: &Facts, causing: Option<&Snap>) -> bool {
        let Some(p) = p else { return true };
        let ty = p.as_str().or_else(|| p["type"].as_str()).unwrap_or("mantle:any");
        match ty.split(':').next_back().unwrap_or("") {
            "and" => list(p, "predicates").iter().all(|q| self.is(Some(q), f, causing)),
            "or" => list(p, "predicates").iter().any(|q| self.is(Some(q), f, causing)),
            "inverted" => !self.is(Some(&inner(p)), f, causing),
            "can_protect" => self.can_protect(f),
            "tag" => f.damage(&self.ty, p["tag"].as_str().unwrap_or("")),
            "damage_type" => p["name"].as_str() == Some(self.ty.as_str()),
            "is_indirect" => self.causing != self.direct,
            "has_entity" => self.causing != 0,
            "attacker" => self.causing != 0 && entity_is(p.get("entity_type").filter(|v| *v != "mantle:any"), causing, f),
            _ => true,
        }
    }
}

// ------------------------------------------------------------------ equipo de cada criatura
pub type Worn = Vec<(EquipmentSlot, Gear)>;
static WORN: Mutex<Option<HashMap<u32, Worn>>> = Mutex::new(None);
pub fn worn(id: u32) -> Worn { lock(&WORN).as_ref().and_then(|m| m.get(&id).cloned()).unwrap_or_default() }
pub fn set_worn(id: u32, slot: EquipmentSlot, gear: Option<Gear>) {
    let mut m = lock(&WORN);
    let m = m.get_or_insert_with(HashMap::new);
    let l = m.entry(id).or_default();
    l.retain(|e| e.0 != slot);
    if let Some(g) = gear { l.push((slot, g)); l.sort_by_key(|e| SLOTS.iter().position(|s| *s == e.0)); }
    if l.is_empty() { m.remove(&id); }
}
pub fn drop_worn(id: u32) { if let Some(m) = lock(&WORN).as_mut() { m.remove(&id); } }
pub fn gear(host: &dyn Host, l: LivingRef, slot: EquipmentSlot) -> Option<Gear> { Gear::of(host, &l.with_equipment(host, slot, |v| v.project()).flatten()?) }

// ------------------------------------------------------------------ cola de cambios
type Job = Box<dyn FnOnce(&mut dyn ServerHost) + Send>;
static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());
pub fn later(job: impl FnOnce(&mut dyn ServerHost) + Send + 'static) { lock(&JOBS).push(Box::new(job)); }
static BUSY: AtomicBool = AtomicBool::new(false);
pub fn flush(host: &mut dyn ServerHost) {
    if BUSY.swap(true, Ordering::Relaxed) { return; }
    // un trabajo puede dejar otros (un golpe de vuelta): se siguen hasta un límite
    for _ in 0..8 {
        let jobs = std::mem::take(&mut *lock(&JOBS));
        if jobs.is_empty() { break; }
        for j in jobs { j(host); }
    }
    BUSY.store(false, Ordering::Relaxed);
    wear::flush(host);
}
pub fn stopped() {
    more::stopped();
    *lock(&WORN) = None;
    *lock(&BUILT) = None;
    lock(&JOBS).clear();
    BUSY.store(false, Ordering::Relaxed);
    forget_facts();
    wear::stopped();
    melee::stopped();
    mining::stopped();
    armor::stopped();
    potions::stopped();
    ranged::stopped(); extra::stopped();
    fluids::stopped();
    crate::inventory::stopped();
}

// ------------------------------------------------------------------ escribir en un objeto equipado
struct Custom;
impl mod_api::Component for Custom {
    type Value = Compound;
    fn id(&self) -> &str { stack::DATA_KEY }
    fn decode(&self, v: &Tag) -> Option<Compound> { match v { Tag::Compound(c) => Some(c.clone()), _ => None } }
    fn encode(&self, v: Compound) -> Tag { Tag::Compound(v) }
}
/// Cambia los datos sueltos del objeto de una ranura, sin sonido de equipar.
pub fn edit_data(host: &mut dyn ServerHost, entity: u32, slot: EquipmentSlot, edit: impl FnOnce(&mut BTreeMap<String, String>)) -> bool {
    edit_custom(host, entity, slot, |c| { let mut data = stack::data_of(c); edit(&mut data); stack::set_data(c, &data); })
}
/// Lo mismo con todo `custom_data`.
pub fn edit_custom(host: &mut dyn ServerHost, entity: u32, slot: EquipmentSlot, edit: impl FnOnce(&mut Compound)) -> bool {
    // los jugadores no usan `Equipment`: van por su mano o por su casilla
    let who = host.entity(entity).filter(|&e| host.living(e).is_some_and(|l| l.player(host).is_some())).and_then(|e| e.uuid(host));
    let place = match (who, slot) {
        (None, _) => ItemPlace::Equipment { entity, slot },
        (Some(player), EquipmentSlot::MainHand) => ItemPlace::PlayerHand { player, hand: mod_api::Hand::Main },
        (Some(player), EquipmentSlot::OffHand) => ItemPlace::PlayerHand { player, hand: mod_api::Hand::Off },
        (Some(player), EquipmentSlot::Feet) => ItemPlace::PlayerSlot { player, slot: 100 },
        (Some(player), EquipmentSlot::Legs) => ItemPlace::PlayerSlot { player, slot: 101 },
        (Some(player), EquipmentSlot::Chest) => ItemPlace::PlayerSlot { player, slot: 102 },
        (Some(player), EquipmentSlot::Head) => ItemPlace::PlayerSlot { player, slot: 103 },
        _ => return false,
    };
    edit_place(host, place, edit)
}
pub fn edit_place(host: &mut dyn ServerHost, place: ItemPlace, edit: impl FnOnce(&mut Compound)) -> bool {
    let r = host.transaction(|h, tx| place.edit(h, tx, |e: &mut ItemComponentEditor<'_>| {
        let mut c = e.get(&Custom).unwrap_or_default();
        edit(&mut c);
        e.set(&Custom, c);
    }));
    if let Err(e) = &r { log::warn!("datos sin guardar en {place:?}: {e:?}"); }
    r.is_ok()
}

// ------------------------------------------------------------------ atajos del mundo
pub fn body(host: &dyn Host, p: PlayerRef) -> Option<LivingRef> { host.living(p.entity()) }
pub trait Count { fn times(self, n: u32) -> ItemStack; }
impl Count for ItemStack { fn times(mut self, n: u32) -> ItemStack { let _ = self.set_count(n.max(1)); self } }
pub fn give_effect(host: &mut dyn ServerHost, l: LivingRef, id: &str, ticks: i32, amplifier: i32) -> bool {
    let Some(k) = facts(host).effect(id).or_else(|| host.effect_key(id)) else { return false };
    ticks > 0 && l.add_effect(host, &ActiveEffect::new(k, ticks, amplifier, false, true, true))
}
pub fn sound(host: &mut dyn ServerHost, e: EntityRef, id: &str, pitch: f32) {
    if let (Some(l), Some(p)) = (e.level(host), e.position(host)) { l.play_sound(host, id, p, SoundSource::Players, 1.0, pitch, None); }
}
/// Daño aparte del golpe: no espera a la invulnerabilidad ni la gasta.
pub fn hurt_secondary(host: &mut dyn ServerHost, target: EntityRef, ty: &str, amount: f32, by: Option<EntityRef>) -> bool {
    let last = target.damage_cooldown_time(host);
    target.set_damage_cooldown_time(host, 0);
    let hit = target.hurt(host, ty, amount, by, by) == Some(true);
    if let Some(t) = last { target.set_damage_cooldown_time(host, t); }
    hit
}
/// Teletransporte al azar, como el fruto de coro.
pub fn random_teleport(host: &mut dyn ServerHost, l: LivingRef, diameter: i64, tries: i32) -> bool {
    let e = l.entity();
    let (Some(p), Some(level)) = (e.position(host), e.level(host)) else { return false };
    let (lo, hi) = level.height(host).unwrap_or((-64, 384));
    let top = f64::from(lo + level.logical_height(host).unwrap_or(hi) - 1);
    for _ in 0..tries {
        let d = diameter as f64;
        let at = [p[0] + (f64::from(random()) - 0.5) * d, (p[1] + (random_int(diameter) - 8) as f64).clamp(f64::from(lo), top), p[2] + (f64::from(random()) - 0.5) * d];
        if e.is_passenger(host).unwrap_or(false) { e.stop_riding(host); }
        if l.random_teleport(host, at, None) {
            level.play_sound(host, "tconstruct:slime_teleport", p, SoundSource::Players, 1.0, 1.0, None);
            sound(host, e, "tconstruct:slime_teleport", 1.0);
            return true;
        }
    }
    false
}
/// Efecto de un módulo (`ModifierMobEffect.applyEffect`): nivel y tiempo pueden llevar una parte al azar.
pub fn module_effect(host: &mut dyn ServerHost, m: &Module<'_>, f: &Facts, level: f32, on: LivingRef) {
    if !entity_is(m.json.get("target"), Snap::of(host, on).as_ref(), f) { return; }
    let n = |k: &str| { let v = &m.json[k]; let g = |x: &str| v[x].as_f64().unwrap_or(0.0) as f32; let r = g("random"); g("flat") + g("per_level") * level + if r > 0.0 { random() * r } else { 0.0 } };
    let amplifier = n("level").round() as i32 - 1;
    if amplifier >= 0 { give_effect(host, on, m.text("effect"), n("time") as i32, amplifier); }
}
pub fn knock(host: &mut dyn ServerHost, l: LivingRef, strength: f32, yaw: f32, away: bool) {
    let a = yaw.to_radians();
    let s = if away { 1.0 } else { -1.0 };
    l.knockback(host, f64::from(strength), [f64::from(s * a.sin()), f64::from(-s * a.cos())]);
    let _ = l.entity().sync_velocity(host);
}
pub fn nearby(host: &dyn Host, level: LevelRef, min: [f64; 3], max: [f64; 3]) -> Vec<EntityRef> {
    let mut out = vec![];
    let _ = level.visit_entities_in(host, min, max, &mut |e| { out.push(e); std::ops::ControlFlow::Continue(()) });
    out
}
pub fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 { (0..3).map(|i| (a[i] - b[i]).powi(2)).sum() }
