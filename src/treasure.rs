//! Botín del mod en cofres, pesca, regalos y trueques: se añade a las tablas del juego al cargarlas.
use crate::{core::{data::DATA, short, tool::{self, Tags}}, effects::{self, Facts, Gear, interact, lock, random, random_int}, stack, nbt::Get};
use mod_api::{Identifier, InventoryTickEvent, ItemPlace, ServerHost};
use serde_json::{Value, json};
use std::{collections::HashSet, sync::{LazyLock, Mutex, atomic::{AtomicU32, Ordering}}};

static LIST: LazyLock<Vec<Value>> = LazyLock::new(|| serde_json::from_str(include_str!("gen/loot_injectors.json")).unwrap_or_default());
/// Marca de una herramienta recién salida de un cofre: le falta calcular sus componentes. Guarda su desgaste.
pub const NEW: &str = "tc_new";
/// Combinaciones de materiales que se sortean por entrada cada vez que se cargan las tablas.
const VARIANTS: usize = 24;

fn first(stat: &str) -> String {
    DATA.materials.iter().filter(|(m, v)| v["def"]["hidden"] != true && DATA.stats(m, stat).is_some()).min_by_key(|(_, v)| (v["def"]["tier"].as_i64().unwrap_or(0), v["def"]["sortOrder"].as_i64().unwrap_or(0))).map_or_else(|| "tconstruct:wood".into(), |(m, _)| format!("tconstruct:{}", short(m)))
}
fn material(kind: &Value, stat: &str) -> String {
    let all = kind["type"] == "tconstruct:ancient";
    if !all && kind["type"] != "tconstruct:random" { return kind["material"].as_str().map_or_else(|| first(stat), str::to_owned); }
    let (min, max) = (kind["tier"]["min"].as_i64().unwrap_or(0), kind["tier"]["max"].as_i64().unwrap_or(i64::MAX));
    let (not, tag) = match &kind["material"] { p if p["type"] == "mantle:inverted" => (true, p["tag"].as_str().unwrap_or("")), p => (false, p["tag"].as_str().unwrap_or("")) };
    let (not, tag) = if all { (true, "tconstruct:exclude_from_loot") } else { (not, tag) };
    let l: Vec<String> = DATA.materials.iter().filter(|(m, v)| {
        let id = format!("tconstruct:{}", short(m));
        let tier = v["def"]["tier"].as_i64().unwrap_or(0);
        (min..=max).contains(&tier) && (all || kind["allow_hidden"] == true || v["def"]["hidden"] != true)
            && (tag.is_empty() || DATA.in_own_tag("materials", &id, tag) != not) && DATA.stats(m, stat).is_some()
    }).map(|(m, _)| format!("tconstruct:{}", short(m))).collect();
    if l.is_empty() { first(stat) } else { l[random_int(l.len() as i64) as usize].clone() }
}
fn components(data: Value) -> Value { json!({ "type": "minecraft:set_components", "components": { "minecraft:custom_data": data } }) }

/// La entrada del original, ya con la forma de las tablas de ahora.
fn entry(e: &Value) -> Option<Value> {
    let weight = e["weight"].as_i64().unwrap_or(1);
    let pool = |l: Vec<Value>| json!({ "type": "minecraft:loot_table", "weight": weight, "value": { "type": "minecraft:generic", "pools": [{ "rolls": 1, "entries": l }] } });
    if e["type"] == "tconstruct:tool_part" {
        let parts: Vec<&str> = DATA.ui["bartered"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        return Some(pool(parts.iter().flat_map(|p| (0..4).map(move |_| p)).map(|p| json!({ "type": "minecraft:item", "name": p, "modifier": components(json!({ "tc_materials": [material(&e["material"], &tool::part_stat(short(p)))] })) })).collect()));
    }
    let name = e["name"].as_str()?;
    let (mut data, mut mats, mut rest) = (serde_json::Map::new(), None, vec![]);
    for f in e["functions"].as_array().into_iter().flatten() {
        match f["function"].as_str().unwrap_or("") {
            "tconstruct:add_tool_data" => { data.insert(NEW.into(), json!(0)); mats = Some(f["materials"].as_array().cloned().unwrap_or_default()); }
            "minecraft:set_damage" => { data.insert(NEW.into(), json!(1)); }
            "mantle:set_fluid" => { data.insert(stack::TANK.into(), json!([{ "id": f["fluid"]["fluid"], "amount": f["fluid"]["amount"] }])); }
            "minecraft:set_count" => { let mut f = f.clone(); let o = f.as_object_mut()?; o.remove("function"); o.remove("add"); o.insert("type".into(), json!("minecraft:set_count")); rest.push(f); }
            _ => {}
        }
    }
    let one = |data: &serde_json::Map<String, Value>| {
        let mut m = rest.clone();
        if !data.is_empty() { m.push(components(Value::Object(data.clone()))); }
        let mut v = json!({ "type": "minecraft:item", "name": name });
        if !m.is_empty() { v["modifier"] = Value::Array(m); }
        v
    };
    let Some(mats) = mats else { let mut v = one(&data); v["weight"] = json!(weight); return Some(v) };
    let slots = tool::material_slots(&DATA, short(name));
    Some(pool((0..if slots.is_empty() { 1 } else { VARIANTS }).map(|_| {
        let l: Vec<String> = slots.iter().enumerate().map(|(i, (stat, _))| mats.get(i).map_or_else(|| first(stat), |k| material(k, stat))).collect();
        data.insert("tc_materials".into(), json!(l));
        one(&data)
    }).collect()))
}

pub fn load(id: &str, table: &mut mod_api::serde_json::Value) {
    // el juego lleva su propia copia de `serde_json`: se cruza como texto
    let ours = |v: &Value| mod_api::serde_json::from_str(&v.to_string()).ok();
    for t in LIST.iter().filter(|t| t["name"] == id) {
        for p in t["pools"].as_array().into_iter().flatten() {
            let name = p["name"].as_str().unwrap_or("main");
            let at = name.strip_prefix("pool").and_then(|n| n.parse().ok()).unwrap_or(0usize);
            let Some(l) = table["pools"].get_mut(at).and_then(|p| p["entries"].as_array_mut()) else { log::warn!("{id}: no hay grupo {name}"); continue };
            l.extend(p["entries"].as_array().into_iter().flatten().filter_map(entry).filter_map(|v| ours(&v)));
        }
    }
}

/// Termina una herramienta de cofre cuando alguien la lleva encima.
pub fn tick(id: &str, host: &mut dyn ServerHost, event: &InventoryTickEvent<'_>) {
    goals(id, host, event);
    let ItemPlace::PlayerSlot { player, slot } = event.place else { return };
    let new = |s: &mod_api::ItemStack| stack::custom(s).and_then(|c| c.get(&mod_api::JavaString::from(NEW)).map(|_| c.int(NEW)));
    let Some(Some((worn, mut s))) = event.place.with_stack(host, |s| { let s = s.project()?; new(&s).map(|w| (w, s)) }) else { return };
    let Some(t) = stack::read(id, &s) else { return };
    stack::set_custom(&mut s, |c| { c.remove(&mod_api::JavaString::from(NEW)); });
    let built = stack::write(host, &mut s, &t);
    if worn > 0 { let max = built.stat("durability"); let _ = s.set_damage((max * (0.1 + 0.8 * random())) as u32); }
    if let Some(p) = host.player(*player) { let _ = p.set_inventory_slot(host, *slot as u32, Some(s)); }
}

// ------------------------------------------------------------------ logros
struct Goal { advancement: Identifier, criterion: Option<String>, items: Vec<Value> }
static GOALS: LazyLock<Vec<Goal>> = LazyLock::new(|| serde_json::from_str::<Vec<Value>>(include_str!("gen/advancements.json")).unwrap_or_default().into_iter().filter_map(|g| Some(Goal {
    advancement: Identifier::parse(g["a"].as_str()?).ok()?, criterion: g["c"].as_str().map(str::to_owned), items: g["i"].as_array()?.clone(),
})).collect());
/// Lo ya visto de cada jugador: objetivo y objeto suyo que se cumplió.
static SEEN: Mutex<Option<HashSet<(u128, usize, usize)>>> = Mutex::new(None);
static CLOCK: AtomicU32 = AtomicU32::new(0);
pub fn stopped() { *lock(&SEEN) = None; }
pub fn server_tick() { CLOCK.fetch_add(1, Ordering::Relaxed); }

fn fits(p: &Value, g: &Gear, f: &Facts) -> bool {
    match short(p["type"].as_str().unwrap_or("")) {
        "mantle:and" => p["predicates"].as_array().is_some_and(|a| a.iter().all(|q| fits(q, g, f))),
        "has_volatile_key" => g.built.flags.contains_key(p["key"].as_str().unwrap_or("")),
        "has_material" => {
            let want = p["material"].as_str().unwrap_or("");
            let same = |m: &String| m == want || !want.contains('#') && m.split('#').next() == Some(want);
            match p["index"].as_u64() { Some(i) => g.tool.materials.get(i as usize).is_some_and(same), None => g.tool.materials.iter().any(same) }
        }
        "has_modifier" if p["check"] == "upgrades" => p["modifier"]["modifier"].as_str().is_some_and(|m| g.tool.upgrades.iter().any(|u| u.0 == m)),
        "stat_in_range" => tool::in_range(Some(&json!({ "min": p["min"], "max": p["max"] })), g.built.stat(p["stat"].as_str().unwrap_or("")), 0.0),
        "stat_in_set" => p["values"].as_array().is_some_and(|a| a.iter().any(|v| v.as_str().is_some_and(|v| tool::TIERS.get(g.built.tier).is_some_and(|t| *t == v)))),
        "tool_action" => match p["action"].as_str().unwrap_or("") {
            "pickaxe_dig" => f.has(&g.item, "minecraft:pickaxes"),
            "till" => f.has(&g.item, "minecraft:hoes") || interact::ability(g, f, "till"),
            a => interact::ability(g, f, a),
        },
        _ => tool::tool_predicate(p, &g.item, &g.built.modifiers, f),
    }
}
/// Mira una vez por segundo si la herramienta de esa casilla cumple algún logro.
fn goals(id: &str, host: &mut dyn ServerHost, event: &InventoryTickEvent<'_>) {
    let ItemPlace::PlayerSlot { player, slot } = event.place else { return };
    if (CLOCK.load(Ordering::Relaxed) + *slot as u32 * 7) % 20 != 0 { return; }
    let f = effects::facts(host);
    let Some(g) = event.place.with_stack(host, |s| s.project()).flatten().and_then(|s| Gear::read(&format!("tconstruct:{id}"), &s, &f)) else { return };
    let mut done = vec![];
    {
        let mut seen = lock(&SEEN);
        let seen = seen.get_or_insert_with(HashSet::new);
        for (n, goal) in GOALS.iter().enumerate() {
            let mut new = false;
            for (i, p) in goal.items.iter().enumerate() { if !seen.contains(&(*player, n, i)) && fits(p, &g, &f) { seen.insert((*player, n, i)); new = true; } }
            if new && (0..goal.items.len()).all(|i| seen.contains(&(*player, n, i))) { done.push(n); }
        }
    }
    let Some(p) = host.player(*player) else { return };
    for n in done { let goal = &GOALS[n]; if let Err(e) = p.award_advancement(host, &goal.advancement, goal.criterion.as_deref()) { log::warn!("logro {}: {e:?}", goal.advancement); } }
}
/// Abrir el controlador de una estructura completa.
pub fn opened(host: &mut dyn ServerHost, p: mod_api::PlayerRef, block: &str) {
    let (a, c) = match block { "tconstruct:smeltery_controller" => ("tconstruct:smeltery/structure", "open_smeltery"), "tconstruct:foundry_controller" => ("tconstruct:foundry/structure", "open_foundry"), _ => return };
    if let Ok(a) = Identifier::parse(a) && let Err(e) = p.award_advancement(host, &a, Some(c)) { log::warn!("logro {a}: {e:?}"); }
}
