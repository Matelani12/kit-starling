//! Reconstrucción de una herramienta, como `ToolStack.rebuildStats` del original.
use super::data::{entries, Data, Slots, DATA};
use super::{formula::leveling, short};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Num { base: f32, add: f32, percent: f32, multiply: f32 }

pub const TIERS: [&str; 6] = ["minecraft:wood", "minecraft:gold", "minecraft:stone", "minecraft:iron", "minecraft:diamond", "minecraft:netherite"];

/// (nombre, valor por defecto, mínimo, máximo, entero)
const STATS: &[(&str, f32, f32, f32, bool)] = &[
    ("durability", 1.0, 1.0, 2147483647.0, true), ("use_item_speed", 0.2, 0.0, 1.0, false), ("attack_damage", 0.0, 0.0, 2048.0, false),
    ("attack_speed", 1.0, 0.0, 1024.0, false), ("mining_speed", 1.0, 0.1, 2048.0, false), ("armor", 0.0, 0.0, 30.0, false),
    ("armor_toughness", 0.0, 0.0, 20.0, false), ("knockback_resistance", 0.0, 0.0, 1.0, false), ("block_amount", 5.0, 0.0, 2048.0, false),
    ("block_angle", 120.0, 0.0, 180.0, false), ("draw_speed", 1.0, 0.0, 1024.0, false), ("velocity", 1.0, 0.0, 1024.0, false),
    ("accuracy", 0.75, 0.1, 1.0, false), ("projectile_damage", 2.0, 0.0, 1024.0, false), ("water_inertia", 0.6, 0.01, 0.99, false),
    ("sea_luck", 0.0, 0.0, 1024.0, true), ("lure", 0.0, 0.0, 5.0, true), ("overslime", 0.0, 0.0, 32767.0, true),
];
pub fn stat_default(name: &str) -> f32 {
    STATS.iter().find(|s| s.0 == short(name)).map_or(0.0, |s| s.1)
}

/// Etiquetas de objeto que admiten cada estadística (`supports`); vacío: cualquiera.
fn stat_tags(s: &str) -> &'static [&'static str] {
    match short(s) {
        "durability" | "overslime" => &["durability"],
        "use_item_speed" | "block_amount" | "block_angle" => &["held"],
        "attack_damage" => &["melee"],
        "attack_speed" => &["melee/weapon"],
        "mining_speed" => &["harvest"],
        "armor" | "armor_toughness" | "knockback_resistance" => &["armor"],
        "draw_speed" => &["ranged"],
        "velocity" | "accuracy" => &["ranged", "ammo"],
        "projectile_damage" => &["ranged/launcher", "ammo"],
        "sea_luck" | "lure" => &["fishing_rods"],
        _ => &[],
    }
}
pub fn supports(stat: &str, item: &str, tags: &dyn Tags) -> bool {
    let t = stat_tags(stat);
    t.is_empty() || t.iter().any(|t| tags.has(item, &format!("tconstruct:modifiable/{t}")))
}

#[derive(Default)]
struct Builder { num: BTreeMap<String, Num>, mult: BTreeMap<String, f32>, tier: usize }
impl Builder {
    fn at(&mut self, s: &str) -> &mut Num {
        let base = stat_default(s);
        self.num.entry(short(s).to_owned()).or_insert(Num { base, add: 0.0, percent: 0.0, multiply: 1.0 })
    }
    /// Suma y anula el valor base, como `FloatToolStat.update`.
    fn update(&mut self, s: &str, v: f32) { let n = self.at(s); n.add += v; n.base = 0.0; }
    fn add(&mut self, s: &str, v: f32) { self.at(s).add += v; }
    fn percent(&mut self, s: &str, v: f32) { self.at(s).percent += v; }
    fn multiply(&mut self, s: &str, v: f32) { self.at(s).multiply *= v; }
    fn conditional(&mut self, s: &str, v: f32) { *self.mult.entry(short(s).to_owned()).or_insert(1.0) *= v; }
    fn tier(&mut self, id: &str) { if let Some(i) = TIERS.iter().position(|t| *t == id) { self.tier = self.tier.max(i); } }
    fn get(&self, s: &str) -> f32 {
        let (_, def, min, max, int) = STATS.iter().copied().find(|t| t.0 == short(s)).unwrap_or(("", 0.0, 0.0, f32::MAX, false));
        let v = self.num.get(short(s)).map_or(def, |n| (n.base + n.add) * (1.0 + n.percent) * n.multiply).clamp(min, max);
        if int { v.trunc() } else { v }
    }
}

/// Lo que se guarda en el objeto: el resto se calcula.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tool {
    pub id: String,
    pub materials: Vec<String>,
    /// Modificadores puestos por el jugador.
    pub upgrades: Vec<(String, f32)>,
    /// Ranuras ganadas (ranuras extra de `persistent data`).
    pub extra_slots: Slots,
    /// Datos sueltos de los modificadores: variante elegida, reservas.
    pub data: BTreeMap<String, String>,
    /// Cuántas casillas ocupa lo guardado dentro, por clave.
    pub stored: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Built {
    pub stats: BTreeMap<String, f32>,
    pub multipliers: BTreeMap<String, f32>,
    pub tier: usize,
    /// Todos los modificadores, rasgos incluidos, por prioridad.
    pub modifiers: Vec<(String, f32)>,
    pub slots: Slots,
    pub flags: BTreeMap<String, i64>,
}
impl Built {
    pub fn stat(&self, s: &str) -> f32 { self.stats.get(short(s)).copied().unwrap_or_else(|| stat_default(s)) }
    pub fn level(&self, m: &str) -> f32 { self.modifiers.iter().find(|e| short(&e.0) == short(m)).map_or(0.0, |e| e.1) }
    pub fn multiplier(&self, s: &str) -> f32 { self.multipliers.get(short(s)).copied().unwrap_or(1.0) }
}

/// Pertenencia de objetos a etiquetas: la responde el juego, o una tabla en las pruebas.
pub trait Tags {
    fn has(&self, item: &str, tag: &str) -> bool;
    /// El fluido `id` está en la etiqueta de fluidos.
    fn fluid(&self, _id: &str, _tag: &str) -> bool { false }
    /// El fluido que representa a una etiqueta (ver `represent`).
    fn fluid_of(&self, _tag: &str) -> Option<String> { None }
    /// El objeto que representa a una etiqueta.
    fn item_of(&self, _tag: &str) -> Option<String> { None }
}

pub fn part_stat(part: &str) -> &'static str {
    match short(part) {
        "repair_kit" => "tconstruct:repair_kit",
        "tool_handle" | "tough_handle" => "tconstruct:handle",
        "tool_binding" | "tough_binding" => "tconstruct:binding",
        "bow_limb" => "tconstruct:limb", "bow_grip" => "tconstruct:grip", "bowstring" => "tconstruct:bowstring",
        "maille" => "tconstruct:maille", "shield_core" => "tconstruct:shield_core",
        "helmet_plating" => "tconstruct:plating_helmet", "chestplate_plating" => "tconstruct:plating_chestplate",
        "leggings_plating" => "tconstruct:plating_leggings", "boots_plating" => "tconstruct:plating_boots",
        "arrow_head" => "tconstruct:arrow_head", "arrow_shaft" => "tconstruct:arrow_shaft", "fletching" => "tconstruct:fletching",
        "laces" => "tconstruct:laces", "ribcage" => "tconstruct:ribcage", "shell" => "tconstruct:shell",
        _ => "tconstruct:head",
    }
}

/// (tipo de estadística, escala) de cada material de la herramienta, en orden.
pub fn material_slots(d: &Data, tool: &str) -> Vec<(String, f32)> {
    let mut out = vec![];
    for (kind, field) in [("part_stats", "parts"), ("material_stats", "stat_types")] {
        for m in d.tool_modules(tool, kind) {
            for e in m[field].as_array().into_iter().flatten() {
                let id = e.as_str().or_else(|| e["item"].as_str()).or_else(|| e["stat"].as_str()).or_else(|| e["type"].as_str()).unwrap_or("");
                let scale = e["scale"].as_f64().unwrap_or(1.0) as f32;
                let stat = if kind == "part_stats" { e["stat"].as_str().unwrap_or(part_stat(id)) } else { id };
                out.push((stat.to_owned(), scale));
            }
        }
    }
    out
}

fn apply_material(b: &mut Builder, stat: &str, v: &Value, scale: f32) {
    let n = |k: &str, d: f32| v.get(k).and_then(Value::as_f64).map_or(d, |x| x as f32) * scale;
    match short(stat) {
        "head" => {
            b.update("durability", n("durability", 1.0));
            b.update("attack_damage", n("melee_attack", 1.0));
            b.update("mining_speed", n("mining_speed", 1.0));
            b.tier(v["mining_tier"].as_str().unwrap_or(TIERS[0]));
        }
        "handle" => {
            b.percent("durability", n("durability", 0.0));
            b.percent("attack_damage", n("melee_damage", 0.0));
            b.percent("attack_speed", n("melee_speed", 0.0));
            b.percent("mining_speed", n("mining_speed", 0.0));
        }
        "limb" => {
            b.update("durability", n("durability", 1.0));
            b.add("draw_speed", n("draw_speed", 0.0));
            b.add("velocity", n("velocity", 0.0));
            b.add("accuracy", n("accuracy", 0.0));
        }
        "grip" => {
            b.percent("durability", n("durability", 0.0));
            b.add("accuracy", n("accuracy", 0.0));
            b.update("attack_damage", n("melee_damage", 0.0));
        }
        // la durabilidad del cráneo solo cuenta para reparar
        "skull" => b.update("armor", n("armor", 0.0)),
        "slime" => {
            b.update("durability", n("durability", 1.0));
            // el original suma aquí la durabilidad, no `overslime_capacity`
            b.add("overslime", n("durability", 1.0));
        }
        s if s.starts_with("plating_") => {
            b.update("durability", n("durability", 1.0));
            b.update("armor", n("armor", 0.0));
            b.update("armor_toughness", n("toughness", 0.0));
            b.update("knockback_resistance", n("knockback_resistance", 0.0));
        }
        _ => {}
    }
}

fn merge(into: &mut Vec<(String, f32)>, id: &str, level: f32) {
    match into.iter_mut().find(|e| e.0 == id) {
        Some(e) => e.1 += level,
        None => into.push((id.to_owned(), level)),
    }
}

/// Predicados de herramienta (`tool` de los módulos y `requirement`).
pub fn tool_predicate(p: &Value, item: &str, mods: &[(String, f32)], tags: &dyn Tags) -> bool {
    if let Some(s) = p.as_str() { return short(s) == "any" || s == "mantle:any" || s == item; }
    let all = |k: &str| p[k].as_array().cloned().unwrap_or_default();
    match short(p["type"].as_str().unwrap_or("")) {
        "mantle:tag" => tags.has(item, p["tag"].as_str().unwrap_or("")),
        "mantle:set" => all("items").iter().any(|i| i.as_str() == Some(item)),
        "mantle:and" => all("predicates").iter().all(|q| tool_predicate(q, item, mods, tags)),
        "mantle:or" => all("predicates").iter().any(|q| tool_predicate(q, item, mods, tags)),
        "mantle:inverted" => {
            let mut q = p.clone();
            q["type"] = p.get("inverted_type").cloned().unwrap_or_else(|| p["inverted"]["type"].clone());
            !tool_predicate(&q, item, mods, tags)
        }
        "has_modifier" => {
            let m = &p["modifier"];
            let hit = |id: &str| match short(m["type"].as_str().unwrap_or("single")) {
                "tag" => DATA.in_own_tag("modifiers", id, m["tag"].as_str().unwrap_or("")),
                _ => m["modifier"].as_str().or(m.as_str()) == Some(id),
            };
            let level: f32 = mods.iter().filter(|e| hit(&e.0)).map(|e| e.1).sum();
            in_range(p.get("level"), level, 1.0)
        }
        "has_hook" => p["match"].as_str().or(p["hook"].as_str()).is_some_and(|h| DATA.tool_modules(short(item), "material_traits").any(|m| hooked(m, short(h), false))),
        _ => true,
    }
}

/// Un `IntRange` del original: número, o `{min, max}`; sin nada, `min_default` o más.
pub fn in_range(r: Option<&Value>, v: f32, min_default: f32) -> bool {
    match r {
        None => v >= min_default,
        Some(n) if n.is_number() => v == n.as_f64().unwrap() as f32,
        Some(o) => o["min"].as_f64().is_none_or(|m| v >= m as f32) && o["max"].as_f64().is_none_or(|m| v <= m as f32),
    }
}

/// Añade un modificador y, en profundidad, los rasgos que trae (`TraitBuilder` del original).
struct Traits<'a> { d: &'a Data, item: &'a str, before: &'a [(String, f32)], tags: &'a dyn Tags, out: Vec<(String, f32)>, seen: Vec<String>, stack: Vec<String> }
impl Traits<'_> {
    fn add(&mut self, id: &str, level: f32) {
        merge(&mut self.out, id, level);
        if self.stack.iter().any(|s| s == id) { return; }
        let first = !self.seen.iter().any(|s| s == id);
        self.stack.push(id.to_owned());
        let d = self.d;
        for m in d.modules(id).iter().filter(|m| m["type"] == "tconstruct:trait") {
            if !applies(m, self.item, level, self.before, self.tags) { continue; }
            let own = m["level"].as_f64().unwrap_or(1.0) as f32;
            let Some(n) = m["name"].as_str() else { continue };
            if !m["fixed_level"].as_bool().unwrap_or(false) { self.add(n, own * level); } else if first { self.add(n, own); }
        }
        if first { self.seen.push(id.to_owned()); }
        self.stack.pop();
    }
}

pub fn applies(m: &Value, item: &str, level: f32, mods: &[(String, f32)], tags: &dyn Tags) -> bool {
    m.get("modifier_level").is_none_or(|r| in_range(Some(r), level, 0.0)) && m.get("tool").is_none_or(|p| tool_predicate(p, item, mods, tags))
}

fn hooked(m: &Value, hook: &str, default: bool) -> bool { m["hooks"].as_array().map_or(default, |h| h.iter().any(|x| x.as_str().map(short) == Some(hook))) }
/// Rasgos de un material de la herramienta como si fuera otra pieza.
fn piece(d: &Data, tool: &Tool, m: &Value) -> Vec<(String, f32)> {
    let i = m["material_index"].as_u64().unwrap_or(0) as usize;
    tool.materials.get(i).zip(m["stat_type"].as_str()).map(|(mat, stat)| d.traits(mat, stat).into_iter().collect()).unwrap_or_default()
}

pub fn build(tool: &Tool, tags: &dyn Tags) -> Built {
    let d = &*DATA;
    let item = format!("tconstruct:{}", short(&tool.id));
    let slots = material_slots(d, &tool.id);

    // 1. modificadores: mejoras, rasgos de la herramienta, rasgos de los materiales
    let mut list: Vec<(String, f32)> = vec![];
    for (m, l) in &tool.upgrades { merge(&mut list, m, *l); }
    for m in d.tool_modules(&tool.id, "traits").filter(|m| hooked(m, "tool_traits", true)) { for (id, l) in entries(m.get("traits")) { merge(&mut list, &id, l); } }
    for ((stat, _), mat) in slots.iter().zip(&tool.materials) { for (id, l) in d.traits(mat, stat) { merge(&mut list, &id, l); } }
    for m in d.tool_modules(&tool.id, "material_traits") {
        // los que solo declaran otro gancho (adornos) no dan el rasgo a la herramienta
        if hooked(m, "tool_traits", true) { for (id, l) in piece(d, tool, m) { merge(&mut list, &id, l); } }
    }
    // «Reequilibrado» y los adornos encienden los rasgos que la herramienta reserva a ese gancho
    let mut more = vec![];
    for (id, level) in &list {
        for m in d.modules(id).iter().filter(|m| m["type"] == "tconstruct:swappable_tool_traits" && applies(m, &item, *level, &list, tags)) {
            if m["match"].as_str().is_some_and(|x| tool.data.get(id).map(String::as_str) != Some(x)) { continue; }
            let hook = short(m["hook"].as_str().unwrap_or(""));
            for t in d.tool_modules(&tool.id, "traits").filter(|t| hooked(t, hook, false)) { more.extend(entries(t.get("traits"))); }
            for t in d.tool_modules(&tool.id, "material_traits").filter(|t| hooked(t, hook, false)) { more.extend(piece(d, tool, t)); }
        }
    }
    for (id, l) in more { merge(&mut list, &id, l); }
    // rasgos que traen los propios modificadores
    list.sort_by_key(|e| -d.priority(&e.0));
    let before = list;
    let mut t = Traits { d, item: &item, before: &before, tags, out: vec![], seen: vec![], stack: vec![] };
    for (id, l) in &before { t.add(id, *l); }
    let mut list = t.out;
    list.sort_by_key(|e| -d.priority(&e.0));

    // 2. datos volátiles: ranuras e indicadores
    let mut out = Built { slots: tool.extra_slots.clone(), ..Default::default() };
    for m in d.tool_modules(&tool.id, "modifier_slots") {
        for (k, v) in m["slots"].as_object().into_iter().flatten() { *out.slots.entry(k.clone()).or_default() += v.as_i64().unwrap_or(0); }
    }
    for (id, level) in &list {
        for m in d.modules(id).iter().filter(|m| applies(m, &item, *level, &list, tags)) {
            match m["type"].as_str().map(short) {
                Some("modifier_slot") => *out.slots.entry(m["name"].as_str().unwrap_or("").to_owned()).or_default() += leveling(m, *level) as i64,
                // ranura extra del tipo que el jugador eligió, y su compensación
                Some("swappable_slot") => if let Some(t) = tool.data.get(id) { *out.slots.entry(t.clone()).or_default() += m["slots"].as_i64().unwrap_or(1); },
                Some("swappable_bonus_slot") => if tool.data.get(id).map(String::as_str) == m["match"].as_str() {
                    *out.slots.entry(m["bonus"].as_str().unwrap_or("").to_owned()).or_default() += m["slots"].as_i64().unwrap_or(-1);
                },
                Some("volatile_flag") => { out.flags.insert(m["flag"].as_str().unwrap_or("").to_owned(), 1); }
                Some("volatile_int") => *out.flags.entry(m["flag"].as_str().unwrap_or("").to_owned()).or_default() += leveling(m, *level) as i64,
                _ => {}
            }
        }
    }

    // 3. estadísticas
    let mut b = Builder::default();
    for m in d.tools.get(short(&tool.id)).and_then(|t| t["modules"].as_array()).into_iter().flatten() {
        match m["type"].as_str().map(short) {
            Some("part_stats" | "material_stats") => for ((stat, scale), mat) in slots.iter().zip(&tool.materials) {
                if let Some(v) = d.stats(mat, stat) { apply_material(&mut b, stat, v, *scale); }
            },
            Some("base_stats") => for (k, v) in m["stats"].as_object().into_iter().flatten() {
                match v.as_str() { Some(t) => b.tier(t), None => b.update(k, v.as_f64().unwrap_or(0.0) as f32) }
            },
            Some("multiply_stats") => for (k, v) in m["multipliers"].as_object().into_iter().flatten() {
                let f = v.as_f64().unwrap_or(1.0) as f32;
                b.multiply(k, f);
                b.conditional(k, f);
            },
            _ => {}
        }
    }
    for (id, level) in &list {
        for m in d.modules(id).iter().filter(|m| applies(m, &item, *level, &list, tags)) {
            let stat = m["stat"].as_str().unwrap_or("");
            match m["type"].as_str().map(short) {
                Some("stat_boost" | "set_stat") if !supports(stat, &item, tags) => {}
                Some("stat_boost") => {
                    let v = leveling(m, *level);
                    match m["operation"].as_str().unwrap_or("") {
                        "add" => b.add(stat, v),
                        "percent" => b.percent(stat, v),
                        "multiply_base" => b.multiply(stat, 1.0 + v),
                        "multiply_conditional" => b.conditional(stat, 1.0 + v),
                        "multiply_all" => { b.multiply(stat, 1.0 + v); b.conditional(stat, 1.0 + v); }
                        _ => {}
                    }
                }
                Some("set_stat") => match m["value"].as_str() { Some(t) => b.tier(t), None => b.update(stat, m["value"].as_f64().unwrap_or(0.0) as f32) },
                Some("stat_copy") => {
                    let v = b.get(m["source"].as_str().unwrap_or("")) * leveling(m, *level) / b.mult.get(short(m["source"].as_str().unwrap_or(""))).copied().unwrap_or(1.0);
                    b.add(m["target"].as_str().unwrap_or(""), v);
                }
                _ => {}
            }
        }
    }
    for k in b.num.keys() { out.stats.insert(k.clone(), b.get(k)); }
    out.multipliers = b.mult.clone();
    out.tier = b.tier;
    out.modifiers = list;
    out
}
