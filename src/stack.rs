//! Herramientas dentro de un `ItemStack`: lo guardado en `minecraft:custom_data` y los componentes de vanilla
//! que resultan de construirla (durabilidad, minado, atributos). Se rehacen solo al cambiar la herramienta.
use crate::core::{represent, recipes, data::{base_material, Slots, DATA}, formula::leveling, short, smeltery::{Fluid, Vessel}, tool::{self, Built, Tags, Tool, TIERS}};
use crate::nbt::{self, Get};
use mod_api::{Compound, Host, Identifier, ItemStack, JavaString, Tag};
use serde_json::Value;

pub const DATA_KEY: &str = "minecraft:custom_data";
const MATERIALS: &str = "tc_materials";
const UPGRADES: &str = "tc_upgrades";
const SLOTS: &str = "tc_slots";
const DATA_TAG: &str = "tc_data";
/// Objetos guardados dentro de la herramienta, por clave.
pub const BAG: &str = "tc_inv";
pub const CRYSTAL: &str = "tc_modifier";
/// Líquidos de un tanque, igual en el bloque que en su objeto (la tabla de botín los copia).
pub const TANK: &str = "tank";

/// Etiquetas de objeto del juego.
pub struct HostTags<'a>(pub &'a dyn Host);
impl Tags for HostTags<'_> {
    fn has(&self, item: &str, tag: &str) -> bool {
        let (Ok(i), Ok(t)) = (Identifier::parse(item), Identifier::parse(tag)) else { return false };
        let Some(key) = self.0.item_key(&i) else { return false };
        let Some(t) = self.0.tags().key(&t) else { return false };
        self.0.tags().is_in_tag(key, t.typed()).unwrap_or(false)
    }
    fn fluid(&self, id: &str, tag: &str) -> bool {
        let Some(t) = Identifier::parse(tag).ok().and_then(|t| self.0.tags().key(&t)) else { return false };
        self.0.fluid_key(id).is_some_and(|k| self.0.tags().fluid_in_tag(k, t.typed()).unwrap_or(false))
    }
    fn fluid_of(&self, tag: &str) -> Option<String> {
        let t = self.0.tags().key(&Identifier::parse(tag).ok()?)?;
        match self.0.tags().fluids(t.typed()) { mod_api::TagMembers::Members(v) => represent(v.iter().filter_map(|k| Some((k.id(self.0)?.to_owned(), ())))).map(|p| p.0), _ => None }
    }
    fn item_of(&self, tag: &str) -> Option<String> {
        let t = self.0.tags().key(&Identifier::parse(tag).ok()?)?;
        match self.0.tags().items(t.typed()) { mod_api::TagMembers::Members(v) => represent(v.iter().filter_map(|k| Some((k.id(self.0)?.to_owned(), ())))).map(|p| p.0), _ => None }
    }
}
/// Líquidos ↔ NBT.
pub fn fluids(c: Option<&Compound>) -> Vec<Fluid> {
    nbt::list(c.and_then(|c| c.at(TANK))).iter().filter_map(fluid_from).collect()
}
fn fluid_from(t: &Tag) -> Option<Fluid> { Some(Fluid { id: t.str("id")?, amount: t.int("amount"), potion: t.str("potion") }).filter(|f| f.amount > 0) }
pub fn fluids_tag(l: &[Fluid]) -> Tag {
    Tag::List(l.iter().map(|f| {
        let mut c = nbt::comp([("id", nbt::s(&f.id)), ("amount", Tag::Int(f.amount as i32))]);
        if let Some(p) = &f.potion { c.insert("potion".into(), nbt::s(p)); }
        Tag::Compound(c)
    }).collect())
}
pub fn potion(stack: &ItemStack) -> Option<String> { stack.components()?.as_nbt().at("minecraft:potion_contents").and_then(|p| nbt::text(p).or_else(|| p.str("potion"))) }
/// Cómo queda un recipiente tras llenarlo o vaciarlo.
pub fn vessel(host: &dyn Host, base: &ItemStack, v: &Vessel, f: &Fluid) -> Option<ItemStack> {
    match v {
        Vessel::Item(id) => {
            let mut s = ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?);
            if id == "minecraft:potion" && let Some(p) = &f.potion { set_potion(&mut s, p); }
            Some(s)
        }
        Vessel::Holds(f) => {
            let mut s = base.clone();
            let _ = s.set_count(1);
            set_fluid(&mut s, f.as_ref());
            Some(s)
        }
    }
}
pub fn set_potion(s: &mut ItemStack, p: &str) { let _ = s.apply_components(&nbt::comp([("minecraft:potion_contents", nbt::map([("potion", nbt::s(p))]))])); }
pub fn set_fluid(s: &mut ItemStack, f: Option<&Fluid>) {
    set_custom(s, |c| match f { Some(f) => { c.insert(TANK.into(), fluids_tag(std::slice::from_ref(f))); } None => { c.remove(&JavaString::from(TANK)); } });
}

pub fn custom(stack: &ItemStack) -> Option<&Compound> {
    match stack.components()?.as_nbt().get(&JavaString::from(DATA_KEY))? { Tag::Compound(c) => Some(c), _ => None }
}
pub fn component_int(stack: &ItemStack, id: &str) -> Option<i32> {
    match stack.components()?.as_nbt().get(&JavaString::from(id))? { Tag::Int(n) => Some(*n), _ => None }
}
/// Los materiales guardados en una herramienta, o el único de una pieza.
pub fn materials(stack: &ItemStack) -> Vec<String> {
    custom(stack).map(|c| nbt::list(c.at(MATERIALS)).iter().filter_map(nbt::text).collect()).unwrap_or_default()
}
pub fn upgrades(stack: &ItemStack) -> Vec<(String, f32)> {
    let Some(c) = custom(stack) else { return vec![] };
    nbt::list(c.at(UPGRADES)).iter().filter_map(|e| Some((e.str("name")?, e.at("level").and_then(nbt::num)? as f32))).collect()
}
/// Los datos sueltos de los modificadores, dentro de `custom_data`.
pub fn data_of(c: &Compound) -> std::collections::BTreeMap<String, String> {
    let mut data = std::collections::BTreeMap::new();
    if let Some(Tag::Compound(c)) = c.at(DATA_TAG) { for (k, v) in c { if let Some(v) = nbt::text(v) { data.insert(k.to_string_lossy(), v); } } }
    data
}
pub fn set_data(c: &mut Compound, data: &std::collections::BTreeMap<String, String>) {
    if data.is_empty() { c.remove(&JavaString::from(DATA_TAG)); }
    else { c.insert(DATA_TAG.into(), Tag::Compound(data.iter().map(|(k, v)| (JavaString::from(k.as_str()), nbt::s(v))).collect())); }
}
/// Lee la herramienta de un objeto cuyo id es `id`.
pub fn read(id: &str, stack: &ItemStack) -> Option<Tool> {
    DATA.tools.get(short(id))?;
    let mut extra = Slots::new();
    if let Some(Tag::Compound(c)) = custom(stack).and_then(|c| c.at(SLOTS)) {
        for (k, v) in c { extra.insert(k.to_string_lossy(), nbt::num(v).unwrap_or(0.0) as i64); }
    }
    let data = custom(stack).map(data_of).unwrap_or_default();
    let stored = match custom(stack).and_then(|c| c.at(BAG)) { Some(Tag::Compound(c)) => c.iter().map(|(k, v)| (k.to_string_lossy().to_string(), nbt::list(Some(v)).len())).collect(), _ => Default::default() };
    Some(Tool { id: short(id).to_owned(), materials: materials(stack), upgrades: upgrades(stack), extra_slots: extra, data, stored })
}
/// Lo que ven las recetas de un objeto.
pub fn item(host: &dyn Host, stack: &ItemStack) -> Option<crate::core::recipes::Item> {
    let id = stack.item().id(host)?.to_owned();
    let tool = id.starts_with("tconstruct:").then(|| read(&id, stack)).flatten();
    let material = if tool.is_none() { materials(stack).into_iter().next() } else { None };
    let max_damage = max_damage(stack).or_else(|| host.item_default_component(stack.item(), "minecraft:max_damage").as_ref().and_then(nbt::num).map(|v| v as i64)).unwrap_or(0);
    let comps = stack.components();
    let key = if id == "minecraft:enchanted_book" { "minecraft:stored_enchantments" } else { "minecraft:enchantments" };
    // el cebo y la suerte de las cañas propias salen de sus estadísticas, no son encantamientos que convertir
    let comps = comps.filter(|_| !id.ends_with(":fishing_rod") || !id.starts_with("tconstruct:"));
    let enchants = comps.as_ref().and_then(|c| c.as_nbt().at(key).cloned()).and_then(|t| if let Tag::Compound(c) = t { Some(c.iter().map(|(k, v)| (k.to_string_lossy().to_string(), nbt::num(v).unwrap_or(0.0) as i64)).collect()) } else { None }).unwrap_or_default();
    let enchantable = host.item_default_component(stack.item(), "minecraft:enchantable").is_some();
    let banner = id.ends_with("_banner").then(|| comps.as_ref().and_then(|c| c.as_nbt().at("minecraft:banner_patterns").cloned())).flatten().map(|t| nbt::list(Some(&t)).iter().filter_map(|p| Some(format!("{}={}", p.str("pattern")?.trim_start_matches("minecraft:"), p.str("color")?))).collect::<Vec<_>>().join(";"));
    Some(crate::core::recipes::Item { banner, enchants, enchantable, max_damage, fluid: fluids(custom(stack)).into_iter().next(), potion: potion(stack), count: stack.count(), material, crystal: custom(stack).and_then(|c| c.str(CRYSTAL)), damage: i64::from(stack.damage()), tool, id })
}

/// Una pieza de un material.
pub fn part(stack: &mut ItemStack, material: &str) {
    set_custom(stack, |c| { c.insert(MATERIALS.into(), Tag::List(vec![nbt::s(material)])); });
}
pub fn set_custom(stack: &mut ItemStack, edit: impl FnOnce(&mut Compound)) {
    let mut c = custom(stack).cloned().unwrap_or_default();
    edit(&mut c);
    let _ = stack.apply_components(&nbt::comp([(DATA_KEY, Tag::Compound(c))]));
}

/// Rota: a un punto de `max_damage`, que vale durabilidad + 1 para que vanilla nunca borre el objeto.
pub fn is_broken(stack: &ItemStack) -> bool {
    max_damage(stack).is_some_and(|m| m > 1 && i64::from(stack.damage()) >= m - 1)
}
pub fn max_damage(stack: &ItemStack) -> Option<i64> {
    stack.components()?.as_nbt().at("minecraft:max_damage").and_then(nbt::num).map(|v| v as i64)
}

fn operation(o: &str) -> &'static str {
    match o { "multiply_base" => "add_multiplied_base", "multiply_total" => "add_multiplied_total", _ => "add_value" }
}
/// Atributos de Forge y propios, con el nombre que tienen en 26.3 cuando vanilla ya los trae.
pub fn attribute(id: &str) -> String {
    match id {
        "forge:entity_gravity" => "minecraft:gravity".into(),
        "forge:block_reach" => "minecraft:block_interaction_range".into(),
        "forge:entity_reach" => "minecraft:entity_interaction_range".into(),
        "forge:step_height_addition" => "minecraft:step_height".into(),
        "forge:swim_speed" => "tconstruct:swim_speed".into(),
        "tconstruct:generic.safe_fall_distance" => "minecraft:safe_fall_distance".into(),
        "tconstruct:generic.jump_boost" => "minecraft:jump_strength".into(),
        "tconstruct:player.mining_speed_multiplier" => "minecraft:block_break_speed".into(),
        _ => id.replace("generic.", "").replace("player.", ""),
    }
}
/// Ranura de vanilla de una pieza de armadura; `None` para lo que se lleva en la mano.
pub fn armor_slot(id: &str) -> Option<&'static str> {
    let id = short(id);
    Some(match id.rsplit('_').next()? {
        "helmet" => "head",
        "chestplate" | "wings" => "chest",
        "leggings" => "legs",
        "boots" => "feet",
        _ => return None,
    })
}

fn block_set(p: &Value) -> Option<Tag> {
    if let Some(t) = p["tag"].as_str() { return Some(nbt::s(&format!("#{}", crate::effects::tag_name(t)))); }
    p["blocks"].as_array().map(|a| Tag::List(a.iter().filter_map(Value::as_str).map(nbt::s).collect()))
}
/// Si el primer bloque del conjunto ya es de los que la herramienta pica bien.
fn effective(host: &dyn Host, p: &Value, tag: &str) -> bool {
    let tags = host.tags();
    let key = |t: &str| Identifier::parse(&crate::effects::tag_name(t)).ok().and_then(|t| tags.key(&t));
    let first = match p["tag"].as_str() {
        Some(t) => key(t).and_then(|t| match tags.blocks(t.typed()) { mod_api::TagMembers::Members(v) => v.first().copied(), _ => None }),
        None => p["blocks"][0].as_str().and_then(|b| host.block_key(b)),
    };
    first.zip(key(tag)).is_some_and(|(b, t)| tags.block_in_tag(b, t.typed()).unwrap_or(false))
}

fn tool_component(host: &dyn Host, id: &str, b: &Built) -> Option<Tag> {
    let eff = DATA.tool_modules(id, "is_effective").next()?;
    let speed = b.stat("mining_speed");
    let mut tier = b.tier;
    if let Some(m) = DATA.tool_modules(id, "max_tier").next() {
        tier = tier.min(TIERS.iter().position(|t| m["tier"] == *t).unwrap_or(tier));
    }
    let rule = |blocks: Tag, speed: f32, drops: bool| {
        let mut c = nbt::comp([("blocks", blocks), ("speed", nbt::f(speed.max(1.0)))]);
        if drops { c.insert("correct_for_drops".into(), nbt::b(true)); }
        Tag::Compound(c)
    };
    let name = ["wooden", "gold", "stone", "iron", "diamond", "netherite"][tier];
    let mut rules = vec![nbt::map([("blocks", nbt::s(&format!("#minecraft:incorrect_for_{name}_tool"))), ("correct_for_drops", nbt::b(false))])];
    let tag = eff["tag"].as_str().unwrap_or("");
    let mut late = vec![];
    for m in DATA.tool_modules(id, "mining_speed_modifier") {
        let f = m["modifier"].as_f64().unwrap_or(1.0) as f32;
        // «esto y no lo que ya pica bien»: va detrás de la regla principal, que gana
        if let Some(first) = m["predicates"].get(0) {
            if let Some(set) = block_set(first) { late.push(rule(set, f, false)); }
        } else if let Some(set) = block_set(m) {
            let e = effective(host, m, tag);
            rules.push(rule(set, if e { speed * f } else { f }, e));
        }
    }
    rules.push(rule(block_set(eff)?, speed, true));
    rules.extend(late);
    Some(nbt::map([("rules", Tag::List(rules)), ("damage_per_block", Tag::Int(if id == "dagger" || id.contains("sword") || id == "cleaver" || id == "swasher" { 2 } else { 1 }))]))
}

/// Lo que define a la herramienta, sin lo que se deriva.
pub fn put(c: &mut Compound, tool: &Tool) {
    c.insert(MATERIALS.into(), Tag::List(tool.materials.iter().map(|m| nbt::s(m)).collect()));
    c.insert(UPGRADES.into(), Tag::List(tool.upgrades.iter().map(|(n, l)| nbt::map([("name", nbt::s(n)), ("level", nbt::f(*l))])).collect()));
    c.insert(SLOTS.into(), Tag::Compound(tool.extra_slots.iter().map(|(k, v)| (JavaString::from(k.as_str()), Tag::Int(*v as i32))).collect()));
    set_data(c, &tool.data);
}
/// Escribe la herramienta en el objeto con todo lo que se deriva de ella.
pub fn write(host: &dyn Host, stack: &mut ItemStack, tool: &Tool) -> Built {
    let tags = HostTags(host);
    let built = tool::build(tool, &tags);
    let id = short(&tool.id);
    set_custom(stack, |c| put(c, tool));
    let mut patch = Compound::new();
    let item = format!("tconstruct:{id}");
    if tags.has(&item, "tconstruct:modifiable/durability") {
        let max = built.stat("durability") as i64;
        patch.insert("minecraft:max_damage".into(), Tag::Int(i32::try_from(max + 1).unwrap_or(i32::MAX)));
        patch.insert("minecraft:damage".into(), Tag::Int(i64::from(stack.damage()).min(max) as i32));
        patch.insert("minecraft:max_stack_size".into(), Tag::Int(1));
    }
    let mut attrs = vec![];
    let mut push = |attr: &str, name: String, amount: f32, op: &str, slot: &str| {
        attrs.push(nbt::map([("type", nbt::s(attr)), ("id", nbt::s(&name)), ("amount", nbt::d(f64::from(amount))), ("operation", nbt::s(op)), ("slot", nbt::s(slot))]));
    };
    let worn = armor_slot(id);
    if let Some(slot) = worn {
        for (stat, attr) in [("armor", "armor"), ("armor_toughness", "armor_toughness"), ("knockback_resistance", "knockback_resistance")] {
            let v = built.stat(stat);
            if v > 0.0 { push(&format!("minecraft:{attr}"), format!("tconstruct:{slot}/{attr}"), v, "add_value", slot); }
        }
    } else if tags.has(&item, "tconstruct:modifiable/melee") && !built.flags.contains_key("tconstruct:no_melee") {
        push("minecraft:attack_damage", "minecraft:base_attack_damage".into(), built.stat("attack_damage"), "add_value", "mainhand");
        push("minecraft:attack_speed", "minecraft:base_attack_speed".into(), built.stat("attack_speed") - 4.0, "add_value", "mainhand");
    }
    let here: &[&str] = match worn { Some(s) => &[s], None => &["mainhand", "offhand"] };
    for (id, level) in &built.modifiers {
        for (n, m) in DATA.modules(id).iter().enumerate().filter(|(_, m)| m["type"] == "tconstruct:attribute") {
            if m.get("tool").is_some_and(|p| !tool::tool_predicate(p, &item, &built.modifiers, &tags)) { continue; }
            for slot in m["slots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s| here.contains(s)) {
                push(&attribute(m["attribute"].as_str().unwrap_or("")), format!("tconstruct:{}/{n}/{slot}", short(id)), leveling(m, *level), operation(m["operation"].as_str().unwrap_or("")), slot);
            }
        }
    }
    // las protecciones llevan el encantamiento solo por lo que hace además de proteger: arder menos y salir menos volando
    if let Some(slot) = worn {
        for (id, level) in &built.modifiers {
            for m in DATA.modules(id).iter().filter(|m| m["type"] == "tconstruct:enchantment_ignoring_protection") {
                let n = m["level"].as_f64().map_or_else(|| leveling(&m["level"], *level), |n| n as f32 * level);
                let (attr, v, op) = if m["name"] == "minecraft:blast_protection" { ("explosion_knockback_resistance", 0.15, "add_value") } else { ("burning_time", -0.15, "add_multiplied_base") };
                push(&format!("minecraft:{attr}"), format!("tconstruct:{}/{attr}/{slot}", short(id)), n * v, op, slot);
            }
        }
    }
    patch.insert("minecraft:attribute_modifiers".into(), Tag::List(attrs));
    if let Some(t) = tool_component(host, id, &built) { patch.insert("minecraft:tool".into(), t); }
    // cómo se lleva puesto, si planea, si bloquea y si se come
    let flag = |f: &str| built.flags.contains_key(&format!("tconstruct:{f}"));
    if let Some(slot) = worn {
        let kind = if id.starts_with("travelers") { "travelers" } else if id.starts_with("slim") { "slime" } else { "plate" };
        patch.insert("minecraft:equippable".into(), nbt::map([("slot", nbt::s(slot)), ("asset_id", nbt::s(&look(id, tool, flag("elyta")))),
            ("equip_sound", nbt::map([("sound_id", nbt::s(&format!("tconstruct:equip.{kind}")))]))]));
        // el tinte y el adorno los pinta el juego
        if let Some(c) = tool.data.get(recipes::DYED).and_then(|c| c.parse::<i32>().ok()) { patch.insert("minecraft:dyed_color".into(), Tag::Int(c)); }
        if let (Some(m), Some(p)) = (tool.data.get("tconstruct:trim_material"), tool.data.get("tconstruct:trim_pattern")) { patch.insert("minecraft:trim".into(), nbt::map([("material", nbt::s(m)), ("pattern", nbt::s(p))])); }
        if flag("elyta") { patch.insert("minecraft:glider".into(), Tag::Compound(Compound::new())); }
    } else if tags.has(&item, "tconstruct:modifiable/shields") {
        patch.insert("minecraft:equippable".into(), nbt::map([("slot", nbt::s("offhand")), ("swappable", Tag::Byte(0))]));
    }
    if worn.is_none() && (built.level("blocking") > 0.0 || built.level("parrying") > 0.0) {
        let cut = nbt::map([("base", nbt::f(built.stat("block_amount"))), ("factor", nbt::f(0.0)), ("horizontal_blocking_angle", nbt::f(built.stat("block_angle").clamp(1.0, 180.0)))]);
        patch.insert("minecraft:blocks_attacks".into(), nbt::map([("block_delay_seconds", nbt::f(0.25)), ("damage_reductions", Tag::List(vec![cut])), ("bypassed_by", nbt::s("#minecraft:bypasses_shield")),
            ("item_damage", nbt::map([("threshold", nbt::f(3.0)), ("base", nbt::f(1.0)), ("factor", nbt::f(1.0))])),
            ("block_sound", nbt::s("minecraft:item.shield.block")), ("disabled_sound", nbt::s("minecraft:item.shield.break"))]));
    } else if worn.is_none() && built.stat("hunger") > 0.0 && tags.has(&item, "tconstruct:modifiable/interactable/charge") {
        let n = built.stat("hunger").round();
        patch.insert("minecraft:food".into(), nbt::map([("nutrition", Tag::Int(n as i32)), ("saturation", nbt::f(n * built.stat("saturation") * 2.0))]));
        patch.insert("minecraft:consumable".into(), nbt::map([("consume_seconds", nbt::f(if built.stat("eat_duration") > 0.0 { built.stat("eat_duration") } else { 16.0 } / 20.0))]));
    }
    if worn.is_none() && let Some(pose) = pose(&item, &built, &tags) {
        patch.insert("minecraft:consumable".into(), nbt::map([("consume_seconds", nbt::f(if pose == "drink" { 1.05 } else { 3600.0 })), ("animation", nbt::s(pose)), ("has_consume_particles", nbt::b(false))]));
    }
    // la caña de vanilla lee cebo y suerte de sus encantamientos
    let mut hidden: Vec<Tag> = ["attribute_modifiers", "tool", "dyed_color", "trim"].map(|c| nbt::s(&format!("minecraft:{c}"))).into();
    if tags.has(&item, "tconstruct:modifiable/fishing_rods") {
        let l: Compound = [("lure", "lure"), ("luck_of_the_sea", "sea_luck")].iter().map(|(e, s)| (*e, built.stat(s) as i32)).filter(|e| e.1 > 0).map(|(e, n)| (JavaString::from(format!("minecraft:{e}").as_str()), Tag::Int(n.min(255)))).collect();
        patch.insert("minecraft:enchantments".into(), Tag::Compound(l));
        patch.insert("minecraft:enchantment_glint_override".into(), Tag::Byte(0));
        hidden.push(nbt::s("minecraft:enchantments"));
    }
    if flag("shiny") { patch.insert("minecraft:enchantment_glint_override".into(), Tag::Byte(1)); }
    if flag("netherite") || flag("indestructible") { patch.insert("minecraft:damage_resistant".into(), nbt::map([("types", nbt::s("#minecraft:is_fire"))])); }
    let rare = ["common", "uncommon", "rare", "epic"];
    let best = built.modifiers.iter().flat_map(|(m, _)| DATA.modules(m)).filter(|m| m["type"] == "tconstruct:rarity").filter_map(|m| rare.iter().position(|r| m["rarity"] == *r)).max().unwrap_or(0);
    if best > 0 { patch.insert("minecraft:rarity".into(), nbt::s(rare[best])); }
    // la lista propia de estadísticas sustituye a la de vanilla
    patch.insert("minecraft:tooltip_display".into(), nbt::map([("hidden_components", Tag::List(hidden))]));
    // lo que un cambio de piezas o de mejoras haya dejado de dar
    for old in ["dyed_color", "trim", "glider", "blocks_attacks", "food", "consumable", "enchantment_glint_override", "damage_resistant", "rarity"] {
        if !patch.contains_key(&JavaString::from(format!("minecraft:{old}").as_str())) { patch.insert(format!("!minecraft:{old}").as_str().into(), Tag::Compound(Compound::new())); }
    }
    if let Err(e) = stack.apply_components(&patch) { log::error!("{id}: componentes rechazados: {e:?}"); }
    built
}

/// Cómo se sujeta al mantener pulsado, para lo que se tensa y se suelta.
fn pose(item: &str, b: &Built, tags: &dyn Tags) -> Option<&'static str> {
    if tags.has(item, "tconstruct:modifiable/ranged/longbows") { return Some("bow"); }
    if tags.has(item, "tconstruct:modifiable/ranged/crossbows") { return Some("crossbow"); }
    b.modifiers.iter().flat_map(|(id, level)| DATA.modules(id).iter().filter(move |m| tool::applies(m, item, *level, &b.modifiers, tags))).find_map(|m| match short(m["type"].as_str()?) {
        "throwing" => Some("trident"),
        "spitting" => Some("bow"),
        "slurping" => Some("drink"),
        "zoom" if m["style"] == "spyglass" => Some("spyglass"),
        "sling_leap" | "sling_teleport" | "sling_knockback" => Some("bow"),
        _ => None,
    })
}

/// El aspecto de una pieza puesta: un archivo por combinación de materiales (los hace el generador).
fn look(id: &str, t: &Tool, wings: bool) -> String {
    let group = match id { "slime_helmet" => "slimeskull", "slime_wings" => "slime_wings", _ if id.starts_with("slim") => "slime", _ => id.split('_').next().unwrap_or("plate") };
    let mut name: Vec<String> = t.materials.iter().map(|m| short(m).replace('#', "_")).collect();
    // teñida: la capa del tinte solo distingue qué textura gris lleva debajo
    let layer = match group { "plate" => Some((1, &["metal", "metal_contrast"][..])), "travelers" => Some((1, &["wool"][..])), "slime" => Some((0, &["bone"][..])), _ => None };
    let dyed = layer.filter(|_| t.data.contains_key(recipes::DYED));
    if let Some((i, over)) = dyed && let Some(m) = t.materials.get(i) { name[i] = if has_fallback(m, over) { "over" } else { "plain" }.into(); }
    format!("tconstruct:{}{}{group}/{}", if wings { "wings/" } else { "" }, if dyed.is_some() { "dyed/" } else { "" }, name.join("__"))
}
pub fn has_fallback(m: &str, over: &[&str]) -> bool { DATA.render(m).and_then(|r| r["fallbacks"].as_array()).is_some_and(|a| a.iter().any(|f| f.as_str().is_some_and(|f| over.contains(&f)))) }

/// Materiales al azar no, los primeros que valen: para la pestaña creativa y las pruebas.
pub fn with_material(host: &dyn Host, id: &str, material: &str) -> Option<ItemStack> {
    let slots = tool::material_slots(&DATA, id);
    let materials = slots.iter().map(|(stat, _)| pick(material, stat)).collect();
    make(host, id, materials, vec![])
}
/// `material` si sirve para esa parte; si no, uno clásico que sirva, y si no el primero.
pub fn pick(material: &str, stat: &str) -> String {
    let ok = |m: &str| DATA.stats(m, stat).is_some();
    [material, "wood", "iron", "string", "leather", "feather"].into_iter().find(|m| ok(m)).map(|m| format!("tconstruct:{}", short(m)))
        .or_else(|| DATA.materials.iter().find(|(k, v)| ok(k) && v["def"]["hidden"] != true).map(|(k, _)| format!("tconstruct:{k}")))
        .unwrap_or_else(|| "tconstruct:unknown".into())
}
pub fn make(host: &dyn Host, id: &str, materials: Vec<String>, upgrades: Vec<(String, f32)>) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(&format!("tconstruct:{}", short(id))).ok()?)?;
    let mut stack = ItemStack::of(key);
    write(host, &mut stack, &Tool { id: short(id).into(), materials, upgrades, ..Default::default() });
    Some(stack)
}
pub fn known_material(m: &str) -> bool { DATA.materials.contains_key(base_material(m)) }
