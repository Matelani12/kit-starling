//! Recetas de las mesas: constructor de piezas, estación y yunque. Sin nada del juego: entra lo que hay en las
//! ranuras y sale qué se obtiene y cuánto se gasta.
use super::data::DATA;
use super::formula::{leveling, module_value};
use super::tool::{self, build, in_range, tool_predicate, Built, Tags, Tool};
use super::short;
use serde_json::Value;

/// Lo que las recetas ven de un objeto.
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub id: String,
    pub count: u32,
    /// Material de una pieza o kit.
    pub material: Option<String>,
    /// Modificador de un cristal.
    pub crystal: Option<String>,
    pub tool: Option<Tool>,
    pub damage: i64,
    pub max_damage: i64,
    /// Líquido dentro de un tanque o cubo.
    pub fluid: Option<super::smeltery::Fluid>,
    /// Tipo de poción de una botella.
    pub potion: Option<String>,
    /// Encantamientos puestos, o guardados si es un libro.
    pub enchants: Vec<(String, i64)>,
    pub enchantable: bool,
    /// Dibujos de un estandarte, «dibujo=color;…», sin su fondo.
    pub banner: Option<String>,
}

/// Un texto traducible con argumentos.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg { Num(i64), Modifier(String, f32), Slot(String) }
#[derive(Clone, Debug, PartialEq)]
pub struct Msg(pub String, pub Vec<Arg>);

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub tool: Tool,
    pub count: u32,
    pub damage: i64,
    /// Cuántas herramientas de la ranura central se gastan, y cuánto de cada entrada.
    pub take_tool: u32,
    pub take: Vec<u32>,
    pub give: Vec<(String, u32)>,
}
pub type Found = Result<Option<Outcome>, Msg>;

pub fn list(kind: &str) -> impl Iterator<Item = (&'static String, &'static Value)> {
    DATA.recipes.get(&format!("tconstruct:{kind}")).and_then(Value::as_object).into_iter().flatten()
}

/// Un ingrediente del original (los de Forge, Mantle y el mod).
pub fn matches(ing: &Value, item: &Item, tags: &dyn Tags) -> bool {
    if let Some(a) = ing.as_array() { return a.iter().any(|i| matches(i, item, tags)); }
    if let Some(i) = ing.get("ingredient") { return matches(i, item, tags); }
    match ing["type"].as_str().unwrap_or("") {
        "forge:intersection" => return ing["children"].as_array().is_some_and(|a| a.iter().all(|i| matches(i, item, tags))),
        "forge:or" => return ing["values"].as_array().or(ing["children"].as_array()).is_some_and(|a| a.iter().any(|i| matches(i, item, tags))),
        "forge:difference" => return matches(&ing["base"], item, tags) && !matches(&ing["subtracted"], item, tags),
        // recipiente con ese líquido: el que muestra la receta
        "mantle:fluid_container" => return matches(&ing["display"], item, tags),
        "tconstruct:no_container" if ing.get("match").is_some() => return matches(&ing["match"], item, tags),
        "tconstruct:material" if !item.material.as_deref().is_some_and(|m| material_predicate(&ing["material"], m)) => return false,
        _ => {}
    }
    match (ing["item"].as_str(), ing["tag"].as_str()) {
        (Some(i), _) => i == item.id,
        (_, Some(t)) => tags.has(&item.id, t),
        _ => false,
    }
}
pub fn needed(ing: &Value) -> u32 { ing["amount_needed"].as_u64().unwrap_or(1) as u32 }

/// Predicados sobre materiales.
pub fn material_predicate(p: &Value, m: &str) -> bool {
    let base = super::data::base_material(m);
    let full = format!("tconstruct:{}", short(base));
    // se consigue vertiendo metal, o bañando otra pieza
    if let Some(composite) = p.as_str().and_then(|s| match short(s) { "castable" => Some(false), "composite" => Some(true), _ => None }) {
        return list("material_fluid").any(|(_, r)| r.get("input").is_some() == composite && r["output"].as_str().is_some_and(|o| o == full || o == m));
    }
    if let Some(s) = p.as_str() { return s.ends_with("any") || s == full || s == m; }
    if p.is_null() { return true; }
    let all = |k: &str| p[k].as_array().cloned().unwrap_or_default();
    match p["type"].as_str().unwrap_or("") {
        "tconstruct:stat_type" => DATA.stats(base, p["stat_type"].as_str().unwrap_or("")).is_some(),
        "tconstruct:has_part" => DATA.stats(base, tool::part_stat(p["part"].as_str().unwrap_or(""))).is_some(),
        "tconstruct:material" => p["material"].as_str().is_some_and(|x| x == full || x == m),
        "mantle:tag" | "tconstruct:tag" => DATA.in_own_tag("materials", &full, p["tag"].as_str().unwrap_or("")),
        "mantle:and" => all("predicates").iter().all(|q| material_predicate(q, m)),
        "mantle:or" => all("predicates").iter().any(|q| material_predicate(q, m)),
        "mantle:inverted" => {
            let mut q = p.clone();
            q["type"] = p.get("inverted_type").cloned().unwrap_or(Value::Null);
            !material_predicate(&q, m)
        }
        _ => true,
    }
}

/// Cuánto material vale un objeto: `value` por cada `needed` objetos.
#[derive(Clone, Debug, PartialEq)]
pub struct Worth { pub material: String, pub value: i64, pub needed: i64, pub leftover: Option<(Value, i64)> }
impl Worth {
    pub fn items_used(&self, cost: i64) -> i64 { (cost * self.needed + self.value - 1) / self.value }
    pub fn remainder(&self, cost: i64) -> i64 { (self.value - cost * self.needed).rem_euclid(self.value) }
}
pub fn worth(item: &Item, tags: &dyn Tags) -> Option<Worth> {
    list("material").find(|(_, r)| matches(&r["ingredient"], item, tags)).map(|(_, r)| {
        let value = r["value"].as_i64().unwrap_or(1);
        Worth {
            material: r["material"].as_str().unwrap_or("").to_owned(),
            value,
            needed: r["needed"].as_i64().unwrap_or(1),
            leftover: r.get("leftover").filter(|_| value > 1).map(|l| (l.clone(), l["count"].as_i64().unwrap_or(1))),
        }
    })
}
/// Objeto de una salida: `id`, `{item}` o `{tag}` (la resuelve quien llama).
pub fn output(v: &Value) -> Option<(&str, bool, u32)> {
    let n = v["count"].as_u64().unwrap_or(1) as u32;
    v.as_str().or(v["item"].as_str()).map(|i| (i, false, n)).or_else(|| v["tag"].as_str().map(|t| (t, true, n)))
}

// ------------------------------------------------------------- constructor de piezas

/// Un botón del constructor de piezas.
#[derive(Clone, Debug)]
pub struct Pattern { pub id: &'static str, pub cost: i64, pub kind: &'static str, pub recipe: &'static Value }

pub struct PartOutcome { pub output: Value, pub count: u32, pub material: Option<String>, pub take: u32, pub leftover: Option<(Value, u32)>, pub take_pattern: bool }

fn no_upgrades(i: &Item) -> bool { i.tool.as_ref().is_none_or(|t| t.upgrades.is_empty()) }

/// Botones para ese patrón y ese objeto, en el orden del original: por coste y nombre.
pub fn patterns(pattern: &Item, input: Option<&Item>, tags: &dyn Tags) -> Vec<Pattern> {
    if pattern.count == 0 { return vec![]; }
    let value = input.and_then(|i| worth(i, tags));
    let mut out: Vec<Pattern> = vec![];
    let mut push = |p: Pattern| if !out.iter().any(|o| o.id == p.id) { out.push(p); };
    let mut all: Vec<(&String, &'static str, &Value)> = ["part_builder", "item_part_builder", "part_builder_recycling", "part_builder_tool_recycling"].into_iter().flat_map(|k| list(k).map(move |(id, r)| (id, k, r))).collect();
    all.sort_by_key(|e| e.0);
    for (_, kind, r) in all {
        let cost = r["cost"].as_i64().unwrap_or(0);
        match kind {
            "part_builder" => {
                if !matches(&r["pattern_item"], pattern, tags) { continue; }
                if let Some(i) = input {
                    let _ = i;
                    let part = r["result"]["item"].as_str().unwrap_or("");
                    let ok = value.as_ref().is_some_and(|w| (r["allow_uncraftable"] == true || DATA.material(&w.material).is_some_and(|m| m["def"]["craftable"] == true)) && DATA.stats(&w.material, tool::part_stat(part)).is_some());
                    if !ok { continue; }
                }
            }
            "item_part_builder" => {
                if !matches(&r["pattern_item"], pattern, tags) { continue; }
                if input.is_some() && !(r["material"].as_str().is_some() && value.as_ref().is_some_and(|w| r["material"] == w.material.as_str())) { continue; }
            }
            "part_builder_recycling" => {
                let Some(i) = input else { continue };
                if !matches(&r["pattern"], pattern, tags) || !matches(&r["tool"], i, tags) || !no_upgrades(i) { continue; }
                for k in r["results"].as_object().into_iter().flatten().map(|e| e.0) { push(Pattern { id: k, cost, kind, recipe: r }); }
                continue;
            }
            _ => {
                let Some(i) = input else { continue };
                if !matches(&r["pattern"], pattern, tags) || !matches(&r["tools"], i, tags) || i.count < needed(&r["tools"]) || !no_upgrades(i) || i.tool.is_none() { continue; }
                for p in recycled(r, i) { push(Pattern { id: p, cost, kind, recipe: r }); }
                continue;
            }
        }
        push(Pattern { id: r["pattern"].as_str().unwrap_or(""), cost, kind, recipe: r });
    }
    out.sort_by(|a, b| (a.cost, a.id).cmp(&(b.cost, b.id)));
    out
}
/// Piezas de una herramienta, según su definición.
pub fn tool_parts(id: &str) -> Vec<&'static str> {
    let parts = |k: &'static str| DATA.tool_modules(id, k).find_map(|m| m["parts"].as_array()).map(|a| a.iter().filter_map(|e| e.as_str().or(e["item"].as_str())).collect::<Vec<_>>());
    parts("tool_parts").or_else(|| parts("part_stats")).unwrap_or_default()
}
fn recycled(r: &'static Value, i: &Item) -> Vec<&'static str> {
    match r["parts"].as_array() {
        Some(a) => a.iter().filter_map(Value::as_str).collect(),
        None => { let mut p = tool_parts(&i.id); p.dedup(); p }
    }
}
/// Resultado del patrón elegido, si alcanza.
pub fn build_part(p: &Pattern, input: Option<&Item>, pattern: &Item, tags: &dyn Tags) -> Option<PartOutcome> {
    let r = p.recipe;
    let keep = tags.has(&pattern.id, "tconstruct:patterns/reusable");
    let value = input.and_then(|i| worth(i, tags));
    let base = r["result"]["count"].as_i64().unwrap_or(1);
    match p.kind {
        "part_builder" | "item_part_builder" => {
            if p.kind == "item_part_builder" && r["material"].as_str().is_none() {
                return input.is_none().then(|| PartOutcome { output: r["result"].clone(), count: base as u32, material: None, take: 0, leftover: None, take_pattern: !keep });
            }
            let (w, i) = (value?, input?);
            let used = w.items_used(p.cost);
            if i64::from(i.count) < used { return None; }
            // sin sobras que devolver, salen más piezas
            let count = if w.leftover.is_none() && w.value > p.cost { base * w.value / p.cost } else { base };
            let rest = w.remainder(p.cost);
            let leftover = w.leftover.as_ref().filter(|_| rest > 0).map(|(v, n)| (v.clone(), (n * rest / w.needed) as u32)).filter(|l| l.1 > 0);
            Some(PartOutcome { output: r["result"].clone(), count: count as u32, material: (p.kind == "part_builder").then_some(w.material), take: used as u32, leftover, take_pattern: !keep })
        }
        "part_builder_recycling" => {
            let max = input.map(|_| r["results"].as_object().into_iter().flatten().map(|(_, v)| v["count"].as_i64().unwrap_or(1)).sum::<i64>())?;
            let v = &r["results"][p.id];
            Some(PartOutcome { output: v.clone(), count: v["count"].as_i64().unwrap_or(1).min(max) as u32, material: None, take: 1, leftover: None, take_pattern: !keep })
        }
        _ => {
            let i = input?;
            let t = i.tool.as_ref()?;
            let stats = tool::material_slots(&DATA, &t.id);
            let want = tool::part_stat(p.id);
            let at = tool_parts(&i.id).iter().position(|x| *x == p.id).or_else(|| stats.iter().position(|s| s.0 == want)).unwrap_or(0);
            Some(PartOutcome { output: serde_json::json!({ "item": p.id }), count: 1, material: t.materials.get(at).cloned(), take: needed(&r["tools"]), leftover: None, take_pattern: !keep })
        }
    }
}

// ------------------------------------------------------------- estación

/// Nivel entero de un modificador a medias: los incrementales guardan «nivel − 1 + parte».
fn whole(l: f32) -> i64 { l.ceil() as i64 }
fn upgrade(t: &Tool, id: &str) -> f32 { t.upgrades.iter().find(|u| u.0 == id).map_or(0.0, |u| u.1) }
fn set_upgrade(t: &mut Tool, id: &str, l: f32) {
    match t.upgrades.iter_mut().find(|u| u.0 == id) { Some(u) => u.1 = l, None => t.upgrades.push((id.to_owned(), l)) }
}

pub fn validate(t: &Tool, tags: &dyn Tags) -> Result<Built, Msg> {
    let b = build(t, tags);
    if let Some((s, _)) = b.slots.iter().find(|s| *s.1 < 0) { return Err(Msg("recipe.tconstruct.modifier.validate_slots".into(), vec![Arg::Slot(s.clone())])); }
    let item = format!("tconstruct:{}", short(&t.id));
    for (id, _) in &b.modifiers {
        for m in DATA.modules(id).iter().filter(|m| m["type"] == "tconstruct:requirements") {
            if !tool_predicate(&m["requirement"], &item, &b.modifiers, tags) { return Err(Msg(m["translation_key"].as_str().unwrap_or("").to_owned(), vec![])); }
        }
    }
    // lo guardado dentro tiene que seguir cabiendo
    for (key, used) in &t.stored {
        let room: f32 = b.modifiers.iter().flat_map(|(id, level)| DATA.modules(id).iter().filter(|m| matches!(short(m["type"].as_str().unwrap_or("")), "inventory" | "quiver_inventory" | "smelting") && (m["key"].as_str().unwrap_or(id) == key || m["type"] == "tconstruct:smelting" && key == "tconstruct:smelting_output") && tool::applies(m, &item, *level, &b.modifiers, tags)).map(|m| super::formula::leveling(&m["slots"], *level))).sum();
        if *used as f32 > room { return Err(Msg("modifier.tconstruct.inventory_cannot_remove".into(), vec![])); }
    }
    Ok(b)
}

/// Cuántas salen de una vez: «Barato» y «Económico» lo cambian, solo en lo que se apila.
fn craft_count(b: &Built, count: u32) -> u32 {
    if count <= 1 { return count; }
    let n = b.modifiers.iter().flat_map(|(id, l)| DATA.modules(id).iter().filter(|m| m["type"] == "tconstruct:craft_count").map(move |m| super::formula::leveling(&m["multiplier"], *l))).fold(count as f32, |n, k| n * k);
    (n as u32).clamp(1, 64)
}

/// Durabilidad que repara un material en una herramienta, y si sirve.
pub fn repair_amount(t: &Tool, b: &Built, material: &str) -> Option<f32> {
    let base = short(super::data::base_material(material));
    let mut best: Option<f32> = None;
    let mut hit = |v: f32| best = Some(best.unwrap_or(0.0).max(v));
    for ((stat, _), m) in tool::material_slots(&DATA, &t.id).iter().zip(&t.materials) {
        if short(super::data::base_material(m)) != base { continue; }
        let s = short(stat);
        if matches!(s, "head" | "limb" | "skull" | "slime") || s.starts_with("plating_") {
            hit(DATA.stats(m, stat).and_then(|v| v["durability"].as_f64()).unwrap_or(0.0) as f32);
        }
    }
    for m in DATA.tool_modules(&t.id, "statless_part_repair") {
        let i = m["part_index"].as_u64().unwrap_or(0) as usize;
        if t.materials.get(i).is_some_and(|x| short(super::data::base_material(x)) == base) { hit(m["repair_amount"].as_f64().unwrap_or(0.0) as f32); }
    }
    let own = |m: &Value| m["material"].as_str().map(short) == Some(base);
    let fixed = |m: &Value| m["durability"].as_f64().or_else(|| DATA.stats(base, m["stat_type"].as_str()?)?["durability"].as_f64()).unwrap_or(0.0) as f32;
    for m in DATA.tool_modules(&t.id, "material_repair").filter(|m| own(m)) { hit(fixed(m)); }
    for (id, _) in &b.modifiers { for m in DATA.modules(id).iter().filter(|m| m["type"] == "tconstruct:material_repair" && own(m)) { hit(fixed(m)); } }
    best
}
/// Lo que los modificadores cambian de una reparación (`RepairModule`).
pub fn repair_factor(b: &Built, mut v: f32) -> f32 {
    for (id, l) in &b.modifiers {
        for m in DATA.modules(id).iter().filter(|m| m["type"] == "tconstruct:repair" && m.get("modifier_level").is_none_or(|r| in_range(Some(r), *l, 0.0))) {
            v = if m.get("formula").is_some() { module_value(m, *l, v, 1.0, "factor", &|_| None) } else { v * (1.0 + leveling(m, *l)) };
        }
    }
    v
}

fn check_slots(b: &Built, slots: &Value) -> Result<(), Msg> {
    for (s, n) in slots.as_object().into_iter().flatten() {
        let n = n.as_i64().unwrap_or(0);
        if b.slots.get(s).copied().unwrap_or(0) < n {
            let (k, a) = if n == 1 { ("not_enough_slot", vec![Arg::Slot(s.clone())]) } else { ("not_enough_slots", vec![Arg::Num(n), Arg::Slot(s.clone())]) };
            return Err(Msg(format!("recipe.tconstruct.modifier.{k}"), a));
        }
    }
    Ok(())
}
fn spend(t: &mut Tool, slots: &Value) { for (s, n) in slots.as_object().into_iter().flatten() { *t.extra_slots.entry(s.clone()).or_default() -= n.as_i64().unwrap_or(0); } }
fn check_level(r: &Value, id: &str, l: i64) -> Result<(), Msg> {
    let traits = if r["check_trait_level"] == true { ".traits" } else { "" };
    let (min, max) = match r.get("level") {
        None => (1, i64::MAX),
        Some(n) if n.is_number() => (n.as_i64().unwrap(), n.as_i64().unwrap()),
        Some(o) => (o["min"].as_i64().unwrap_or(1), o["max"].as_i64().unwrap_or(i64::MAX)),
    };
    if l < min { return Err(Msg(format!("recipe.tconstruct.modifier.min_level{traits}"), vec![Arg::Modifier(id.into(), (min - 1) as f32)])); }
    if l > max { return Err(Msg(format!("recipe.tconstruct.modifier.max_level{traits}"), vec![Arg::Modifier(id.into(), 0.0), Arg::Num(max)])); }
    Ok(())
}

/// Reparte los ingredientes entre las ranuras; `None` si falta o sobra algo.
pub(super) fn assign(ings: &[Value], inputs: &[Option<Item>], used: Option<usize>, tags: &dyn Tags) -> Option<Vec<u32>> {
    let mut take = vec![0; inputs.len()];
    let mut done: Vec<bool> = (0..inputs.len()).map(|i| used == Some(i)).collect();
    for ing in ings {
        let i = inputs.iter().enumerate().position(|(i, s)| !done[i] && s.as_ref().is_some_and(|s| s.count >= needed(ing) && matches(ing, s, tags)))?;
        done[i] = true;
        take[i] = needed(ing);
    }
    inputs.iter().enumerate().all(|(i, s)| done[i] || s.is_none()).then_some(take)
}
fn only<'a>(inputs: &'a [Option<Item>], ing: &Value, tags: &dyn Tags) -> Option<Vec<&'a Item>> {
    let v: Vec<&Item> = inputs.iter().flatten().collect();
    (!v.is_empty() && v.iter().all(|i| matches(ing, i, tags))).then_some(v)
}
/// Gasta `n` objetos de las ranuras, en orden.
fn drain(inputs: &[Option<Item>], mut n: u32) -> Vec<u32> {
    inputs.iter().map(|i| { let t = i.as_ref().map_or(0, |i| i.count).min(n); n -= t; t }).collect()
}
fn crystal(inputs: &[Option<Item>], r: &Value, id: &str) -> Option<Vec<u32>> {
    if r["allow_crystal"] != true { return None; }
    let mut full = inputs.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s)));
    let (at, s) = full.next()?;
    (full.next().is_none() && s.crystal.as_deref() == Some(id)).then(|| (0..inputs.len()).map(|i| u32::from(i == at)).collect())
}

pub struct Station<'a> { pub tool: Option<&'a Item>, pub inputs: &'a [Option<Item>] }

pub fn station(inv: &Station<'_>, tags: &dyn Tags) -> Found {
    if inv.inputs.iter().all(Option::is_none) { return Ok(None); }
    let Some(item) = inv.tool else { return Ok(match building(inv, tags)? { Some(o) => Some(o), None => tipped(inv, tags)? }) };
    let Some(t) = &item.tool else { return Ok(None) };
    let done = |tool: Tool, take: Vec<u32>, max: u32| {
        let n = item.count.min(max);
        Ok(Some(Outcome { tool, count: n, damage: item.damage, take_tool: n, take, give: vec![] }))
    };
    for kind in ["modifier", "swappable_modifier", "multilevel_modifier", "incremental_modifier", "multilevel_incremental_modifier"] {
        for (_, r) in list(kind) {
            let id = r["result"].as_str().or(r["result"]["name"].as_str()).unwrap_or("");
            let steps = kind.ends_with("incremental_modifier");
            let gem = crystal(inv.inputs, r, id);
            let take = match &gem {
                Some(c) => c.clone(),
                None if steps => match only(inv.inputs, &r["input"], tags) { Some(_) => vec![], None => continue },
                None => match r["inputs"].as_array().filter(|a| !a.is_empty()).and_then(|a| assign(a, inv.inputs, None, tags)) { Some(t) => t, None => continue },
            };
            if !matches(&r["tools"], item, tags) { continue; }
            let b = build(t, tags);
            let per_tool = r["max_tool_size"].as_u64().unwrap_or(16) as u32;
            let mut new = t.clone();
            let have = if r["check_trait_level"] == true { b.level(id) } else { upgrade(t, id) };
            if kind == "swappable_modifier" {
                let v = r["result"]["value"].as_str().unwrap_or("");
                if upgrade(t, id) == 0.0 { check_slots(&b, &r["slots"])?; spend(&mut new, &r["slots"]); set_upgrade(&mut new, id, 1.0); }
                else if t.data.get(id).map(String::as_str) == Some(v) { return Err(Msg("recipe.tconstruct.swappable.already_present".into(), vec![Arg::Modifier(id.into(), 1.0)])); }
                new.data.insert(id.to_owned(), v.to_owned());
                validate(&new, tags)?;
                return done(new, take, per_tool);
            }
            let fresh = !steps || gem.is_some() || have.fract() == 0.0;
            let level = whole(have) + i64::from(fresh);
            // los de varios niveles piden ranuras distintas según el nivel
            let slots = match r["levels"].as_array() {
                Some(ls) => match ls.iter().find(|l| in_range(Some(&l["level"]), level as f32, 1.0)) {
                    Some(l) => &l["slots"],
                    None => return Err(Msg("recipe.tconstruct.modifier.max_level".into(), vec![Arg::Modifier(id.into(), 0.0), Arg::Num(level - 1)])),
                },
                None => { check_level(r, id, level)?; &r["slots"] }
            };
            if fresh { check_slots(&b, slots)?; spend(&mut new, slots); }
            if !steps || gem.is_some() {
                let up = upgrade(t, id);
                set_upgrade(&mut new, id, up + 1.0);
                validate(&new, tags)?;
                return done(new, take, per_tool);
            }
            // por cantidad: llena el nivel en curso y no pasa de él
            let need = r["needed_per_level"].as_i64().unwrap_or(1);
            let per = r["amount_per_item"].as_i64().unwrap_or(1);
            let up = upgrade(t, id);
            let start = (up.fract() * need as f32).round() as i64;
            let total: i64 = inv.inputs.iter().flatten().map(|i| i64::from(i.count) * per).sum();
            let end = (start + total).min(need);
            set_upgrade(&mut new, id, if end == need { up.floor() + 1.0 } else { up.floor() + end as f32 / need as f32 });
            validate(&new, tags)?;
            let spent = end - start;
            let items = (spent + per - 1) / per;
            let mut give = vec![];
            if let Some((l, _, n)) = output(&r["leftover"]) { let rest = (items * per - spent) as u32; if rest > 0 { give.push((l.to_owned(), rest * n)); } }
            let Ok(Some(mut o)) = done(new, drain(inv.inputs, items as u32), per_tool) else { unreachable!() };
            o.give = give;
            return Ok(Some(o));
        }
    }
    if let Some((new, take)) = cosmetics(inv.inputs, item, t, tags)? { return done(new, take, 16); }
    if let Some(o) = overslime(inv, item, t, tags)? { return Ok(Some(o)); }
    if let Some(o) = swapping(inv, item, t, tags)? { return Ok(Some(o)); }
    repair(inv, item, t, tags)
}

pub const DYED: &str = "tconstruct:dyed";
pub const TRIM: &str = "tconstruct:trim";
pub const BANNER: &str = "tconstruct:banner";
/// Los colores de vanilla: (nombre, tono).
pub const DYES: [(&str, u32); 16] = [("white", 0xF9FFFE), ("orange", 0xF9801D), ("magenta", 0xC74EBD), ("light_blue", 0x3AB3DA), ("yellow", 0xFED83D), ("lime", 0x80C71F), ("pink", 0xF38BAA), ("gray", 0x474F52),
    ("light_gray", 0x9D9D97), ("cyan", 0x169C9C), ("purple", 0x8932B8), ("blue", 0x3C44AA), ("brown", 0x835432), ("green", 0x5E7C16), ("red", 0xB02E26), ("black", 0x1D1D21)];
pub fn dye(id: &str) -> Option<u32> { let n = id.strip_prefix("minecraft:")?.strip_suffix("_dye")?; DYES.iter().find(|d| d.0 == n).map(|d| d.1) }
const TRIMS: [(&str, &str); 11] = [("iron_ingot", "iron"), ("copper_ingot", "copper"), ("gold_ingot", "gold"), ("lapis_lazuli", "lapis"), ("emerald", "emerald"), ("diamond", "diamond"), ("netherite_ingot", "netherite"),
    ("redstone", "redstone"), ("amethyst_shard", "amethyst"), ("quartz", "quartz"), ("resin_brick", "resin")];
pub fn trim_material(id: &str) -> Option<String> {
    let Some(n) = id.strip_prefix("minecraft:") else { let n = short(id); return n.strip_suffix("_ingot").map(str::to_owned).or_else(|| n.strip_suffix("_slime_crystal").map(|k| format!("{k}slime"))).map(|n| format!("tconstruct:{n}")); };
    TRIMS.iter().find(|t| t.0 == n).map(|t| format!("minecraft:{}", t.1))
}
pub fn trim_pattern(id: &str) -> Option<&str> { id.strip_suffix("_armor_trim_smithing_template") }
/// La mezcla del cuero de vanilla; el color que ya tiene cuenta como un tinte más.
pub fn mix(colors: impl Iterator<Item = u32>) -> Option<u32> {
    let (mut sum, mut bright, mut n) = ([0u32; 3], 0, 0);
    for c in colors {
        let c = [c >> 16 & 255, c >> 8 & 255, c & 255];
        bright += c.iter().max()?; n += 1;
        for i in 0..3 { sum[i] += c[i]; }
    }
    if n == 0 { return None; }
    let avg = sum.map(|v| v / n);
    let f = bright as f32 / n as f32 / (*avg.iter().max()?).max(1) as f32;
    let [r, g, b] = avg.map(|v| (v as f32 * f) as u32);
    Some(r << 16 | g << 8 | b)
}
/// Tintes, adornos y estandartes: no gastan ranuras.
fn cosmetics(inputs: &[Option<Item>], item: &Item, t: &Tool, tags: &dyn Tags) -> Result<Option<(Tool, Vec<u32>)>, Msg> {
    let given: Vec<&Item> = inputs.iter().flatten().collect();
    let take: Vec<u32> = inputs.iter().map(|i| u32::from(i.is_some())).collect();
    let is = |t: &str| tags.has(&item.id, &format!("tconstruct:modifiable/{t}"));
    let mut new = t.clone();
    let mut add = |id: &str, data: Vec<(String, String)>| {
        if upgrade(&new, id) == 0.0 { set_upgrade(&mut new, id, 1.0); }
        new.data.extend(data);
        Ok(Some((new.clone(), take.clone())))
    };
    if is("dyeable") && let Some(l) = given.iter().map(|i| dye(&i.id)).collect::<Option<Vec<u32>>>() {
        let old = t.data.get(DYED).and_then(|c| c.parse().ok());
        let Some(c) = mix(old.into_iter().chain(l)) else { return Ok(None) };
        return add(DYED, vec![(DYED.into(), c.to_string())]);
    }
    if is("armor/trim") && given.len() == 2 {
        for (a, b) in [(0, 1), (1, 0)] {
            let (Some(p), true) = (trim_pattern(&given[a].id), tags.has(&given[b].id, "minecraft:trim_materials")) else { continue };
            let Some(m) = trim_material(&given[b].id) else { return Err(Msg("recipe.tconstruct.modifier.armor_trim.invalid_material".into(), vec![])) };
            let mut data = vec![(format!("{TRIM}_material"), m)];
            if !is("armor/trim/no_pattern") { data.push((format!("{TRIM}_pattern"), p.to_owned())); }
            return add(TRIM, data);
        }
    }
    if is("banner") {
        let clear = |i: &Item| list("banner_modifier").any(|(_, r)| matches(&r["clear_input"], i, tags));
        let (wipe, rest): (Vec<&Item>, Vec<&Item>) = given.into_iter().partition(|i| clear(i));
        if let [b] = rest[..] && wipe.len() < 2 && let Some(c) = b.id.strip_prefix("minecraft:").and_then(|i| i.strip_suffix("_banner")) {
            let own = b.banner.clone().unwrap_or_default();
            if !wipe.is_empty() && own.is_empty() { return Err(Msg("recipe.tconstruct.banner.clear.no_patterns".into(), vec![])); }
            let l: Vec<String> = wipe.is_empty().then(|| format!("base={c}")).into_iter().chain((!own.is_empty()).then_some(own)).collect();
            return add(BANNER, vec![(format!("{BANNER}_patterns"), l.join(";"))]);
        }
    }
    Ok(None)
}
/// La flecha con poción de vanilla se vuelve una de las propias.
fn tipped(inv: &Station<'_>, tags: &dyn Tags) -> Found {
    let mut given = inv.inputs.iter().flatten();
    let (Some(i), None) = (given.next(), given.next()) else { return Ok(None) };
    for (_, r) in list("tipped_tool_transform").filter(|(_, r)| matches(&r["input"], i, tags)) {
        let id = r["modifier"].as_str().unwrap_or("");
        let materials = r["materials"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let tool = Tool { id: short(r["result"].as_str().unwrap_or("")).to_owned(), materials, data: i.potion.iter().map(|p| (id.to_owned(), p.clone())).collect(), ..Default::default() };
        validate(&tool, tags)?;
        return Ok(Some(Outcome { tool, count: 1, damage: 0, take_tool: 0, take: inv.inputs.iter().map(|i| u32::from(i.is_some())).collect(), give: vec![] }));
    }
    Ok(None)
}

fn overslime(inv: &Station<'_>, item: &Item, t: &Tool, tags: &dyn Tags) -> Found {
    const ID: &str = "tconstruct:overslime";
    for (_, r) in list("overslime_modifier") {
        if !matches(&r["tools"], item, tags) || only(inv.inputs, &r["ingredient"], tags).is_none() { continue; }
        let mut new = t.clone();
        if upgrade(&new, ID) == 0.0 { set_upgrade(&mut new, ID, 1.0); }
        let cap = build(&new, tags).stat("overslime") as i64;
        let now: i64 = t.data.get(ID).and_then(|v| v.parse().ok()).unwrap_or(0);
        if now >= cap { return Err(Msg("recipe.tconstruct.overslime.at_capacity".into(), vec![])); }
        let per = r["restore_amount"].as_i64().unwrap_or(1);
        let total: i64 = inv.inputs.iter().flatten().map(|i| i64::from(i.count) * per).sum();
        let end = (now + total).min(cap);
        new.data.insert(ID.into(), end.to_string());
        return Ok(Some(Outcome { tool: new, count: 1, damage: item.damage, take_tool: 1, take: drain(inv.inputs, ((end - now + per - 1) / per) as u32), give: vec![] }));
    }
    Ok(None)
}

/// Cambia una pieza por otra; si el material es nuevo, también repara.
fn swapping(inv: &Station<'_>, item: &Item, t: &Tool, tags: &dyn Tags) -> Found {
    let full: Vec<(usize, &Item)> = inv.inputs.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s))).collect();
    let [(at, piece)] = full[..] else { return Ok(None) };
    let mut plan: Option<(usize, String, f32, u32)> = None;
    let parts = tool_parts(&item.id);
    if let Some(m) = &piece.material && let Some(i) = parts.get(at).filter(|p| **p == piece.id).map(|_| at).or_else(|| parts.iter().position(|p| *p == piece.id)) {
        let Some((_, r)) = list("tinker_station_part_swapping").find(|(_, r)| matches(&r["tools"], item, tags)) else { return Ok(None) };
        let cost = list("part_builder").find(|(_, p)| p["result"]["item"] == piece.id.as_str()).map_or(0.0, |(_, p)| p["cost"].as_f64().unwrap_or(0.0) as f32);
        plan = Some((i, m.clone(), cost, r["max_stack_size"].as_u64().unwrap_or(1) as u32));
    } else if let Some((_, r)) = list("fixed_material_swapping").find(|(_, r)| matches(&r["tools"], item, tags) && matches(&r["ingredient"], piece, tags)) {
        plan = Some((r["index"].as_u64().unwrap_or(0) as usize, r["material"].as_str().unwrap_or("").to_owned(), r["repair_value"].as_f64().unwrap_or(0.0) as f32, r["max_stack_size"].as_u64().unwrap_or(16) as u32));
    }
    let mut take = 1;
    if plan.is_none() && let Some(w) = worth(piece, tags) {
        if let Some((_, r)) = list("material_value_swapping").find(|(_, r)| matches(&r["tools"], item, tags) && material_predicate(&r["material"], &w.material)) {
            let cost = r["cost"].as_i64().unwrap_or(1);
            take = w.items_used(cost) as u32;
            if take <= piece.count { plan = Some((r["index"].as_u64().unwrap_or(0) as usize, w.material, 0.0, r["max_stack_size"].as_u64().unwrap_or(16) as u32)); }
        }
    }
    let Some((i, material, value, max)) = plan else { return Ok(None) };
    let slots = tool::material_slots(&DATA, &t.id);
    let (Some((stat, _)), Some(old)) = (slots.get(i), t.materials.get(i)) else { return Ok(None) };
    if DATA.stats(&material, stat).is_none() { return Ok(None); }
    let same = *old == material;
    let per = DATA.stats(&material, stat).and_then(|v| v["durability"].as_f64()).filter(|_| { let s = short(stat); matches!(s, "head" | "limb" | "skull" | "slime") || s.starts_with("plating_") }).unwrap_or(0.0) as f32;
    let mut fix = value * per / 3.0;
    if same && (item.damage == 0 || fix <= 0.0) { return Ok(None); }
    let mut new = t.clone();
    new.materials[i] = material;
    let b = validate(&new, tags)?;
    if fix > 0.0 { fix = repair_factor(&b, fix); }
    let n = item.count.min(max);
    let mut spent = vec![0; inv.inputs.len()];
    spent[at] = take;
    let limit = b.stat("durability") as i64;
    Ok(Some(Outcome { tool: new, count: n, damage: (item.damage - fix.max(0.0) as i64).clamp(0, limit), take_tool: n, take: spent, give: vec![] }))
}

fn repair(inv: &Station<'_>, item: &Item, t: &Tool, tags: &dyn Tags) -> Found {
    let b = build(t, tags);
    let base = |i: &Item| -> Option<(String, f32)> {
        // un kit vale dos lingotes
        if i.id == "tconstruct:repair_kit" { return i.material.clone().map(|m| (m, 2.0 / 3.0)); }
        worth(i, tags).map(|w| (w.material, w.value as f32 / 3.0 / w.needed as f32))
    };
    // comida del rasgo «sabroso»: repara sin ser material
    if item.damage > 0 && let Some((_, r)) = list("modifier_repair").find(|(_, r)| b.level(r["modifier"].as_str().unwrap_or("")) > 0.0 && only(inv.inputs, &r["ingredient"], tags).is_some()) {
        let per = repair_factor(&b, r["repair_amount"].as_f64().unwrap_or(0.0) as f32 * b.level(r["modifier"].as_str().unwrap_or("")));
        return Ok(fix(inv, item, t, |_| Some(per)));
    }
    if let Some((_, r)) = list("tinker_station_damaging").find(|(_, r)| only(inv.inputs, &r["ingredient"], tags).is_some()) {
        let max = b.stat("durability") as i64;
        if item.damage >= max || !tags.has(&item.id, "tconstruct:modifiable/durability") { return Err(Msg("recipe.tconstruct.damaging.broken".into(), vec![])); }
        return Ok(Some(Outcome { tool: t.clone(), count: 1, damage: (item.damage + r["damage_amount"].as_i64().unwrap_or(1)).min(max), take_tool: 1, take: drain(inv.inputs, 1), give: vec![] }));
    }
    let mats: Option<Vec<_>> = inv.inputs.iter().flatten().map(base).collect();
    let Some(mats) = mats else { return Ok(None) };
    let first = short(super::data::base_material(&mats[0].0)).to_owned();
    if mats.iter().any(|m| short(super::data::base_material(&m.0)) != first) { return Ok(None); }
    let Some(amount) = repair_amount(t, &b, &first) else { return Ok(None) };
    if item.damage == 0 { return Err(Msg("recipe.tconstruct.tool_repair.fully_repaired".into(), vec![])); }
    Ok(fix(inv, item, t, |i| base(i).map(|(_, s)| repair_factor(&b, amount * s))))
}
fn fix(inv: &Station<'_>, item: &Item, t: &Tool, per: impl Fn(&Item) -> Option<f32>) -> Option<Outcome> {
    let mut left = item.damage;
    let mut take = vec![0; inv.inputs.len()];
    for (i, s) in inv.inputs.iter().enumerate() {
        let Some(s) = s else { continue };
        let Some(p) = per(s).filter(|p| *p > 0.0) else { continue };
        if left <= 0 { break; }
        let n = i64::from(s.count).min((left as f32 / p).ceil() as i64);
        left -= (n as f32 * p) as i64;
        take[i] = n as u32;
    }
    (left < item.damage).then(|| Outcome { tool: t.clone(), count: 1, damage: left.max(0), take_tool: 1, take, give: vec![] })
}

/// Montaje: las piezas en el orden de la herramienta y luego los extras.
fn building(inv: &Station<'_>, tags: &dyn Tags) -> Found {
    for (_, r) in list("tool_building") {
        let id = r["result"].as_str().unwrap_or("");
        let parts: Vec<&str> = r["parts_override"].as_array().map_or_else(|| tool_parts(id), |a| a.iter().filter_map(Value::as_str).collect());
        let extra = r["extra_requirements"].as_array().cloned().unwrap_or_default();
        let n = parts.len() + extra.len();
        if n == 0 || n > inv.inputs.len() { continue; }
        let mut materials = vec![];
        let ok = inv.inputs.iter().enumerate().all(|(i, s)| match (parts.get(i), extra.get(i.wrapping_sub(parts.len()))) {
            (Some(p), _) => s.as_ref().is_some_and(|s| s.id == *p && { materials.extend(s.material.clone()); true }),
            (_, Some(e)) => s.as_ref().is_some_and(|s| matches(e, s, tags)),
            _ => s.is_none(),
        });
        if !ok || materials.len() != parts.len() { continue; }
        let stats = tool::material_slots(&DATA, id);
        if stats.iter().zip(&materials).any(|((s, _), m)| DATA.stats(m, s).is_none()) { continue; }
        materials.extend(r["extra_materials"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).take(stats.len().saturating_sub(parts.len())));
        let tool = Tool { id: short(id).to_owned(), materials, ..Default::default() };
        let built = validate(&tool, tags)?;
        let take = (0..inv.inputs.len()).map(|i| u32::from(i < n)).collect();
        return Ok(Some(Outcome { tool, count: craft_count(&built, r["result_count"].as_u64().unwrap_or(1) as u32), damage: 0, take_tool: 0, take, give: vec![] }));
    }
    Ok(None)
}
