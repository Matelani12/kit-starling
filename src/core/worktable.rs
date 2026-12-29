//! Mesa de modificadores: quitar, extraer, ordenar, alternar y convertir encantamientos.
use super::{data::DATA, recipes::{list, matches, needed, assign, validate, Item, Msg}, short, tool::{build, in_range, Tags, Tool}};
use serde_json::Value;
use std::{collections::HashSet, sync::LazyLock};

pub const INK: &str = "tconstruct:invisible_modifiers";
pub const LEFT: &str = "tconstruct:left_click";
type Mod = (String, f32);

#[derive(Debug, Clone)]
pub enum Made { Tool(Tool), Crystal(String, u32) }
#[derive(Debug, Clone)]
pub struct Work { pub made: Made, pub take_tool: u32, pub take: Vec<u32>, pub give: Vec<(String, u32)>, pub crystal: Option<String>, /** encantamientos que le quedan al objeto que se devuelve */ pub rest: Option<Vec<(String, i64)>> }
pub struct Found { pub kind: &'static str, pub recipe: &'static Value, pub title: String, pub text: Result<String, String>, pub options: Vec<Mod> }

/// (ranura, modificador) de todas las recetas; la ranura vacía son los que no gastan ninguna.
static SLOTS: LazyLock<HashSet<(String, String)>> = LazyLock::new(|| {
    let mut out = HashSet::new();
    for kind in ["modifier", "swappable_modifier", "multilevel_modifier", "incremental_modifier", "multilevel_incremental_modifier", "overslime_modifier", "banner_modifier", "armor_dyeing_modifier", "armor_trim_modifier"] {
        for (_, r) in list(kind) {
            let Some(id) = r["result"].as_str().or(r["result"]["name"].as_str()).or(r["modifier"].as_str()) else { continue };
            let mut add = |v: &Value| match v.as_object().filter(|o| !o.is_empty()) { Some(o) => for k in o.keys() { out.insert((k.clone(), id.to_owned())); }, None => { out.insert((String::new(), id.to_owned())); } };
            match r["levels"].as_array() { Some(l) => for v in l { add(&v["slots"]); }, None => add(&r["slots"]) }
        }
    }
    out
});
pub fn allowed(p: &Value, id: &str) -> bool {
    if p.is_null() { return true; }
    let kind = p.as_str().or(p["type"].as_str()).unwrap_or("");
    let all = || p["predicates"].as_array().map_or(&[][..], |a| &a[..]);
    match kind.rsplit(':').next().unwrap_or("") {
        "slot_type" => SLOTS.contains(&(p["slot"].as_str().unwrap_or("").to_owned(), id.to_owned())),
        "tag" => DATA.in_own_tag("modifiers", id, p["tag"].as_str().unwrap_or("")),
        "and" => all().iter().all(|q| allowed(q, id)),
        "or" => all().iter().any(|q| allowed(q, id)),
        "inverted" => { let mut q = p.clone(); q["type"] = p["inverted_type"].clone(); !allowed(&q, id) }
        "single" | "modifier" => p["modifier"].as_str() == Some(id),
        _ => true,
    }
}
fn set(t: &Tool, key: &str) -> Vec<String> { t.data.get(key).map_or(vec![], |s| s.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect()) }
fn put(t: &mut Tool, key: &str, v: &[String]) { if v.is_empty() { t.data.remove(key); } else { t.data.insert(key.to_owned(), v.join(",")); } }
/// El jugador pasó este modificador al clic izquierdo.
pub fn on_attack(t: &Tool, id: &str) -> bool { t.data.get(LEFT).is_some_and(|s| s.split(',').any(|m| short(m) == short(id))) }

pub fn ings(r: &'static Value) -> &'static [Value] { r["inputs"].as_array().map_or_else(|| std::slice::from_ref(&r["inputs"]), |a| &a[..]) }
/// El modificador que equivale a un encantamiento.
fn like(enchant: &str) -> Option<&'static str> { DATA.ui["enchants"][enchant].as_str() }

pub fn find(tool: &Item, inputs: &[Option<Item>], tags: &dyn Tags) -> Option<Found> {
    for kind in ["enchantment_converting", "extract_modifier", "modifier_set_worktable", "modifier_sorting", "remove_modifier", "toggle_interaction"] {
        for (_, r) in list(kind) {
            if inputs.iter().all(Option::is_none) || assign(ings(r), inputs, None, tags).is_none() { continue; }
            let ok = if kind == "enchantment_converting" { if r["match_book"] == true { tool.id == "minecraft:enchanted_book" } else { tool.id != "minecraft:enchanted_book" && tool.enchantable } }
                else if tool.tool.is_none() { false }
                else if kind == "modifier_sorting" { tags.has(&tool.id, "tconstruct:modifiable") }
                else { matches(&r["tools"], tool, tags) && tool.count >= needed(&r["tools"]) };
            if !ok { continue; }
            return Some(describe(kind, r, tool, inputs, tags));
        }
    }
    None
}
fn describe(kind: &'static str, r: &'static Value, item: &Item, inputs: &[Option<Item>], tags: &dyn Tags) -> Found {
    let p = &r["modifier_predicate"];
    let base = format!("recipe.tconstruct.{kind}");
    let ups: Vec<Mod> = item.tool.as_ref().map(|t| t.upgrades.clone()).unwrap_or_default();
    let name = r["name"].as_str().unwrap_or("modifiers");
    let pick = |v: Vec<Mod>| v.into_iter().filter(|m| allowed(p, &m.0)).collect::<Vec<_>>();
    let (title, text, options) = match kind {
        "enchantment_converting" => {
            let keep = r["return_unenchanted"] == true;
            let mut o: Vec<Mod> = vec![];
            for (e, l) in &item.enchants { if let Some(m) = like(e).filter(|m| allowed(p, m)) && !o.iter().any(|x| x.0 == m) { o.push((m.to_owned(), if keep { 1.0 } else { *l as f32 })); } }
            let t = if o.is_empty() { Err(format!("{base}.no_enchantments")) } else { Ok(format!("{base}.description.{}", if keep { "keep" } else { "lost" })) };
            (format!("recipe.tconstruct.extract_modifier.{name}"), t, o)
        }
        "extract_modifier" | "remove_modifier" => {
            let mut o = pick(ups);
            if kind == "extract_modifier" { o.retain(|m| m.1 >= 1.0); }
            let t = if o.is_empty() { Err(format!("{base}.no_modifiers")) } else { Ok(format!("{base}.description")) };
            (format!("{base}.{name}"), t, o)
        }
        "modifier_set_worktable" => {
            let add = r["add_to_set"] == true;
            let key = r["data_key"].as_str().unwrap_or("");
            let root = format!("recipe.tconstruct.{}.{}", short(key), if add { "adding" } else { "removing" });
            let o = pick(ups);
            let t = if o.is_empty() { Err(format!("{base}.empty")) } else { Ok(format!("{root}.description")) };
            let have = item.tool.as_ref().map(|t| set(t, key)).unwrap_or_default();
            (format!("{root}.title"), t, o.into_iter().filter(|m| have.contains(&m.0) != add).collect())
        }
        "modifier_sorting" => {
            let few = ups.len() < 2;
            let t = if few { Err(format!("{base}.not_enough_modifiers")) } else { Ok(format!("{base}.description.{}", if inputs[0].is_none() { "reversed" } else { "forward" })) };
            (format!("{base}.title"), t, if few { vec![] } else { ups })
        }
        _ => {
            let o: Vec<Mod> = item.tool.as_ref().map(|t| build(t, tags).modifiers).unwrap_or_default().into_iter().filter(|m| DATA.in_own_tag("modifiers", &m.0, "tconstruct:dual_interaction")).collect();
            (format!("{base}.title"), if o.is_empty() { Err("recipe.tconstruct.modifier_set_worktable.empty".into()) } else { Ok(format!("{base}.description")) }, o)
        }
    };
    Found { kind, recipe: r, title, text, options }
}

pub fn result(f: &Found, item: &Item, inputs: &[Option<Item>], id: &str, tags: &dyn Tags) -> Result<Option<Work>, Msg> {
    let Some((_, level)) = f.options.iter().find(|m| m.0 == id).cloned() else { return Ok(None) };
    let take = assign(ings(f.recipe), inputs, None, tags).unwrap_or_default();
    let mut w = Work { made: Made::Crystal(id.to_owned(), 1), take_tool: item.count, take, give: vec![], crystal: None, rest: None };
    if f.kind == "enchantment_converting" {
        let n = level as u32;
        for (i, t) in w.take.iter_mut().enumerate() { *t *= n; if *t > inputs[i].as_ref().map_or(0, |s| s.count) { return Err(Msg("recipe.tconstruct.enchantment_converting.too_few".into(), vec![])); } }
        w.take_tool = 1;
        w.made = Made::Crystal(id.to_owned(), n);
        if f.recipe["return_unenchanted"] == true {
            let mut done = false;
            w.rest = Some(item.enchants.iter().filter_map(|(e, l)| { let hit = !done && like(e) == Some(id); done |= hit; let l = l - i64::from(hit); (l > 0).then(|| (e.clone(), l)) }).collect());
        }
        return Ok(Some(w));
    }
    let Some(old) = &item.tool else { return Ok(None) };
    let mut t = old.clone();
    match f.kind {
        "modifier_sorting" => {
            w.take.fill(0);
            let n = t.upgrades.len();
            let Some(at) = t.upgrades.iter().position(|u| u.0 == id) else { return Ok(None) };
            t.upgrades.swap(at, if inputs[0].is_none() { (at + n - 1) % n } else { (at + 1) % n });
        }
        "modifier_set_worktable" => {
            let key = f.recipe["data_key"].as_str().unwrap_or("");
            let mut s = set(&t, key);
            if f.recipe["add_to_set"] == true { s.push(id.to_owned()); } else { s.retain(|m| m != id); }
            put(&mut t, key, &s);
        }
        "toggle_interaction" => {
            let mut s = set(&t, LEFT);
            if s.iter().any(|m| m == id) { s.retain(|m| m != id); } else { s.push(id.to_owned()); }
            put(&mut t, LEFT, &s);
        }
        _ => {
            remove(&mut t, item, id, level, tags)?;
            for l in f.recipe["leftovers"].as_array().into_iter().flatten() { if let Some((i, _, n)) = super::recipes::output(l) { w.give.push((i.to_owned(), n)); } }
            if f.kind == "extract_modifier" { w.crystal = Some(id.to_owned()); }
        }
    }
    w.made = Made::Tool(t);
    Ok(Some(w))
}
/// Quita un nivel, devuelve sus ranuras y comprueba que lo que queda siga siendo válido.
pub fn remove(t: &mut Tool, item: &Item, id: &str, level: f32, tags: &dyn Tags) -> Result<(), Msg> {
    let whole = level.ceil();
    if let Some((_, r)) = list("modifier_salvage").find(|(_, r)| r["modifier"] == id && in_range(r.get("level"), whole, 1.0) && matches(&r["tools"], item, tags)) {
        for (s, n) in r["slots"].as_object().into_iter().flatten() { *t.extra_slots.entry(s.clone()).or_default() += n.as_i64().unwrap_or(0); }
        t.extra_slots.retain(|_, n| *n != 0);
    }
    let Some(at) = t.upgrades.iter().position(|u| u.0 == id) else { return Ok(()) };
    t.upgrades[at].1 -= 1.0;
    if t.upgrades[at].1 <= 0.0 {
        t.upgrades.remove(at);
        for k in [id.to_owned(), format!("{id}_pattern"), format!("{id}_material"), format!("{id}_patterns")] { t.data.remove(&k); }
        for k in [INK, LEFT] { let mut s = set(t, k); s.retain(|m| m != id); put(t, k, &s); }
    }
    let b = validate(t, tags)?;
    // la reserva no puede quedar por encima de lo que cabe
    if let Some(v) = t.data.get("tconstruct:overslime").and_then(|v| v.parse::<i64>().ok()) { let cap = b.stat("overslime") as i64; if v > cap { t.data.insert("tconstruct:overslime".into(), cap.max(0).to_string()); } }
    Ok(())
}
