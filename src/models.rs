//! Dibujo de herramientas y piezas: una capa por parte, según el material guardado en el objeto.
use crate::core::{data::DATA, recipes, short};
use crate::stack;
use mod_api::{Identifier, ItemModelChildren, ItemModelLayer, ItemStack, ItemTransformMode, RegisterItemModelsEvent, RegisterItemTintSourcesEvent, Tag};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize, Default)]
struct PartNode { #[serde(default = "none")] index: i64, #[serde(default)] mats: HashMap<String, String> }
fn none() -> i64 { -1 }
#[derive(Deserialize, Default)]
struct Node { #[serde(default)] parts: Vec<PartNode>, #[serde(default)] mods: HashMap<String, String>, #[serde(default)] tinted: serde_json::Map<String, serde_json::Value>, #[serde(default)] draw: Draw }

/// Un dibujo encima de las piezas: `k` fijo, o uno de `m` según lo que diga `pick`.
#[derive(Deserialize, Default, Clone)]
struct Over { #[serde(default)] k: String, #[serde(default)] pick: String, #[serde(default)] m: HashMap<String, String>, #[serde(default)] tank: String, #[serde(default, rename = "if")] when: Option<(Vec<String>, usize, bool)> }
#[derive(Deserialize, Default, Clone)]
struct First { #[serde(default)] r#mod: String, l: Vec<Over> }
#[derive(Deserialize, Default, Clone)]
struct Draw { #[serde(default)] first: Vec<First>, #[serde(default)] mods: HashMap<String, Vec<Over>> }

struct Bound { draw: Draw, parts: Vec<(i64, HashSet<String>, HashSet<String>)>, mods: HashSet<String> }

/// Textura de un material en un nombre de archivo: `copper#oxidized` -> `copper_oxidized`.
fn suffix(material: &str) -> String { short(material).replace(['#', '/'], "_") }

fn bind(n: &Node, children: &mut dyn ItemModelChildren) -> Result<Bound, String> {
    let id = |s: &str| Identifier::parse(s).map_err(|e| format!("{s}: {e:?}"));
    let mut parts = vec![];
    for (i, p) in n.parts.iter().enumerate() {
        for (mat, model) in &p.mats { children.add_model(&format!("{i}:{mat}"), id(model)?)?; }
        let tinted = n.tinted.keys().filter_map(|k| k.strip_prefix(&format!("{i}/")).map(str::to_owned)).collect();
        parts.push((p.index, p.mats.keys().cloned().collect(), tinted));
    }
    for (m, model) in &n.mods { children.add_model(&format!("mod:{m}"), id(model)?)?; }
    Ok(Bound { draw: n.draw.clone(), parts, mods: n.mods.keys().cloned().collect() })
}

fn layers(b: &Bound, stack: &ItemStack, out: &mut Vec<String>) {
    let mats = stack::materials(stack);
    for (i, (index, own, tinted)) in b.parts.iter().enumerate() {
        let mat = usize::try_from(*index).ok().and_then(|k| mats.get(k));
        let render = mat.and_then(|m| DATA.render(m));
        // la textura propia (o la que presta otro material), luego las de reserva teñidas, luego la base
        let own_name = render.and_then(|r| r["texture"].as_str().map(str::to_owned)).or_else(|| mat.map(|m| suffix(m)));
        if let Some(name) = own_name.filter(|n| own.contains(n)) { out.push(format!("{i}:{name}")); continue; }
        let fall = render.and_then(|r| r["fallbacks"].as_array()).into_iter().flatten().filter_map(|v| v.as_str()).find(|f| tinted.contains(*f));
        if tinted.contains(fall.unwrap_or("")) { out.push(format!("{i}/{}", fall.unwrap_or(""))); }
        // una pieza sin material (el icono de la pestaña) se enseña de cobalto
        else if mat.is_none() && let Some(n) = own.iter().find(|n| *n == "cobalt").or_else(|| own.iter().min()) { out.push(format!("{i}:{n}")); }
    }
    // la tinta invisible los quita del dibujo, no de la herramienta
    let hidden = stack::custom(stack).map(stack::data_of).and_then(|d| d.get(crate::core::worktable::INK).cloned()).unwrap_or_default();
    let ups: Vec<String> = stack::upgrades(stack).into_iter().map(|u| u.0).filter(|m| !hidden.split(',').any(|h| h == m)).collect();
    if b.draw.first.is_empty() && b.draw.mods.is_empty() && b.mods.is_empty() { return; }
    let data = stack::custom(stack).map(stack::data_of).unwrap_or_default();
    // la punta con poción no es una mejora: basta con que la lleve
    for f in &b.draw.first { if f.r#mod.is_empty() || ups.contains(&f.r#mod) || f.r#mod.ends_with(":tipped") && data.contains_key(&f.r#mod) { over(&f.l, stack, &mats, &data, out); } }
    for m in ups {
        if let Some(l) = b.draw.mods.get(&m) { over(l, stack, &mats, &data, out); continue; }
        let n = format!("tconstruct_{}", suffix(&m));
        if b.mods.contains(&n) { out.push(format!("mod:{n}")); }
    }
}

fn over(l: &[Over], stack: &ItemStack, mats: &[String], data: &std::collections::BTreeMap<String, String>, out: &mut Vec<String>) {
    for o in l {
        if let Some((f, i, want)) = &o.when && mats.get(*i).is_some_and(|m| stack::has_fallback(m, &f.iter().map(String::as_str).collect::<Vec<_>>())) != *want { continue; }
        if !o.tank.is_empty() {
            // los tanques van de cubo en cubo
            let n = stack::fluids(stack::custom(stack)).first().map_or(0, |f| f.amount);
            if n == 0 || (n % 1000 == 0) != (o.tank == "full") { continue; }
        }
        let short_of = |k: &str| data.get(k).map(|v| suffix(v.trim_start_matches("minecraft:")));
        let names: Vec<String> = match o.pick.as_str() {
            "" => { out.push(o.k.clone()); continue; }
            "trim" => short_of("tconstruct:trim_material").into_iter().collect(),
            "banner" => data.get("tconstruct:banner_patterns").map(|l| l.split(';').filter_map(|p| Some(p.split_once('=')?.0.to_owned())).collect()).unwrap_or_default(),
            "skull" => mats.first().map(|m| DATA.render(m).and_then(|r| r["texture"].as_str()).map_or_else(|| suffix(m), str::to_owned)).into_iter().collect(),
            _ => short_of(&format!("tconstruct:{}", o.pick)).into_iter().collect(),
        };
        out.extend(names.iter().filter_map(|n| o.m.get(n).or_else(|| o.m.get(n.trim_start_matches("tconstruct_"))).or_else(|| o.m.get("")).cloned()));
    }
}

/// Tensándose, cargada… : el estado de más carga que ya se haya alcanzado.
fn state(host: &dyn mod_api::ClientHost, input: &mod_api::ItemModelUpdateInput<'_>, states: &[String]) -> Option<String> {
    if let Some(a) = crate::effects::ranged::loaded(input.stack) {
        let n = if crate::nbt::Get::str(a, "id").as_deref() == Some("minecraft:firework_rocket") { "ammo=2" } else { "ammo=1" };
        return states.iter().find(|s| *s == n).cloned();
    }
    let o = input.context.owner.as_ref().filter(|o| o.using_this_item)?;
    let (f, id) = (crate::effects::facts(host), input.stack.item().id(host)?.to_owned());
    let g = crate::effects::Gear::read(&id, input.stack, &f)?;
    let charge = (o.use_duration - o.use_item_remaining_ticks) as f32 / crate::effects::ranged::drawtime(host, &g, &f, None);
    states.iter().filter_map(|s| {
        let need = if s == "charging=1" { 0.0 } else { s.strip_prefix("charge=")?.strip_suffix("+charging=1")?.parse::<f32>().ok()? };
        (charge >= need).then_some((need, s))
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1.clone())
}

pub fn register(event: &mut RegisterItemModelsEvent<'_>) {
    event.register(Identifier::parse("tconstruct:tool").unwrap(), |config, children| {
        let raw: mod_api::serde_json::Value = config.decode()?;
        let node: Node = serde_json::from_str(&raw.to_string()).map_err(|e| e.to_string())?;
        children.add_object("tinted")?;
        let bound = bind(&node, children)?;
        // los estados (rota, cargando…) son nodos completos del mismo tipo
        let states = if config.field::<mod_api::serde_json::Value>("states")?.is_some() { children.add_object("states")? } else { vec![] };
        Ok(move |host: &dyn mod_api::ClientHost, input: &mod_api::ItemModelUpdateInput<'_>, out: &mut Vec<ItemModelLayer>| {
            if stack::is_broken(input.stack) && states.iter().any(|s| s == "broken=1") {
                out.push(ItemModelLayer::new("broken=1").with_item_transform(ItemTransformMode::Model));
                return;
            }
            if let Some(s) = state(host, input, &states) {
                out.push(ItemModelLayer::new(s).with_item_transform(ItemTransformMode::Model));
                return;
            }
            let mut names = vec![];
            layers(&bound, input.stack, &mut names);
            out.extend(names.into_iter().map(|n| ItemModelLayer::new(n).with_item_transform(ItemTransformMode::Model)));
        })
    });
}

pub fn register_tints(event: &mut RegisterItemTintSourcesEvent<'_>) {
    event.register(Identifier::parse("tconstruct:material").unwrap(), |config| {
        let index = match config.get("index") { Some(Tag::Int(i)) => usize::try_from(*i).ok(), _ => None };
        Ok(move |_host: &dyn mod_api::ClientHost, input: &mod_api::ItemTintInput<'_>| {
            index.and_then(|i| stack::materials(input.stack).get(i).map(|m| DATA.color(m))).unwrap_or(u32::MAX)
        })
    });
    event.register(Identifier::parse("tconstruct:data").unwrap(), |config| {
        let text = |k: &str| match config.get(k) { Some(Tag::String(s)) => s.to_string_lossy().to_string(), _ => String::new() };
        let (key, of) = (text("key"), text("of"));
        Ok(move |_host: &dyn mod_api::ClientHost, input: &mod_api::ItemTintInput<'_>| {
            let Some(c) = stack::custom(input.stack) else { return u32::MAX };
            let data = || stack::data_of(c);
            0xFF00_0000 | match key.as_str() {
                "dyed" => data().get(recipes::DYED).and_then(|v| v.parse().ok()),
                "embellishment" => data().get("tconstruct:embellishment").map(|m| DATA.color(m)),
                "potion" => data().get("tconstruct:tipped").map(|p| potion_color(p)),
                "fluid" => stack::fluids(Some(c)).first().map(|f| f.potion.as_deref().map_or_else(|| fluid_color(&f.id), potion_color)),
                // un mismo dibujo dos veces: gana el de encima
                _ => data().get("tconstruct:banner_patterns").and_then(|l| l.rsplit(';').filter_map(|p| p.split_once('=')).find(|p| p.0 == of).and_then(|p| recipes::DYES.iter().find(|d| d.0 == p.1)).map(|d| d.1)),
            }.unwrap_or(0xFF_FFFF)
        })
    });
}
/// Color medio de un líquido, para los tanques dibujados en las herramientas.
pub fn fluid_color(id: &str) -> u32 {
    match id { "minecraft:water" => 0x3F76E4, "minecraft:lava" => 0xD4691C, "minecraft:milk" | "tconstruct:milk" => 0xF4F6F6, _ => DATA.fluids.get(short(id).trim_end_matches("_fluid")).and_then(|f| f["mean"].as_u64()).map_or(0xFF_FFFF, |c| c as u32) }
}
/// Color de una poción de vanilla.
pub fn potion_color(p: &str) -> u32 {
    let p = short(p).trim_start_matches("minecraft:"); let p = p.trim_start_matches("long_").trim_start_matches("strong_");
    const C: &[(&str, u32)] = &[("swiftness", 0x33EBFF), ("slowness", 0x8BAFE0), ("strength", 0xFFC700), ("healing", 0xF82423), ("harming", 0xA9656A), ("leaping", 0xFDFF84), ("regeneration", 0xCD5CAB), ("fire_resistance", 0xFF9900),
        ("water_breathing", 0x98DAC0), ("invisibility", 0xF6F6F6), ("night_vision", 0xC2FF66), ("weakness", 0x484D48), ("poison", 0x87A363), ("slow_falling", 0xF3CFB9), ("luck", 0x59C106), ("turtle_master", 0x8E7EB0),
        ("wind_charged", 0xBDC9FF), ("weaving", 0x78695A), ("oozing", 0x99FFA3), ("infested", 0x8C9B8C)];
    C.iter().find(|c| c.0 == p).map_or(0x385DC6, |c| c.1)
}
