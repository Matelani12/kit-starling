//! Lo que sueltan bloques y criaturas: fundir al picar, cabezas, y botín de los encantamientos de la armadura.
use super::*;
use mod_api::{GetEnchantmentLevelEvent, LootDropsEvent, RecipeInput};

fn smelt(host: &dyn Host, level: LevelRef, f: &Facts, s: &ItemStack) -> Option<ItemStack> {
    if s.item().id(host).is_some_and(|i| f.has(i, "tconstruct:autosmelt_blacklist")) { return None; }
    let ty = Identifier::parse("minecraft:smelting").ok()?;
    let m = level.recipe_for(host, &ty, &RecipeInput::Single(s.clone().times(1))).ok()??;
    let n = m.output.count() * s.count();
    Some(m.output.times(n))
}

pub fn loot(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_, '_>) {
    let c = event.context;
    let f = facts(host);
    bones(host, &f, event);
    nuggets(host, &f, event);
    let Some(tool) = c.tool.or(c.weapon) else { return };
    let Some(g) = Gear::of(host, tool) else { return };
    let Some(level) = host.level(c.dimension) else { return };
    // una criatura que muere, no un cofre ni una pesca
    let dead = c.entity.filter(|_| c.block.is_none() && c.damage_source.is_some());
    if c.block.is_none() && dead.is_none() { return; }
    for m in g.modules(&f) {
        match m.kind {
            "autosmelt" => {
                let extra = m.json["extra_drop_chance"].as_f64().unwrap_or(0.0) as f32;
                for i in 0..event.drops.len() {
                    let Some(s) = event.drops.get(i) else { continue };
                    let Some(out) = smelt(host, level, &f, &s) else { continue };
                    let more = (m.level as i64 - 1).max(0) as u32 * s.count();
                    let bonus = if out.item().id(host).is_some_and(|x| f.has(x, "tconstruct:autosmelt_plus_blacklist")) { 0 } else { (0..more).filter(|_| random() < extra).count() as u32 };
                    let n = out.count() + bonus;
                    let _ = event.drops.set(i, out.times(n));
                }
            }
            "loot_to_capacity" => if let Some(p) = c.player.and_then(|u| host.player(u)) {
                let (tag, p_each) = (m.json["consume"]["tag"].as_str().unwrap_or("").to_owned(), m.leveled("chance", m.level, 0.0));
                let mut got = 0;
                for i in (0..event.drops.len()).rev() {
                    let Some(s) = event.drops.get(i) else { continue };
                    if !s.item().id(host).is_some_and(|x| f.has(x, &tag)) { continue; }
                    let n = (0..s.count()).filter(|_| chance(p_each)).count() as u32;
                    if n == s.count() { event.drops.remove(i); } else if n > 0 { let _ = event.drops.set(i, s.clone().times(s.count() - n)); }
                    got += i64::from(n);
                }
                if got > 0 { wear::change(p.entity().id(), EquipmentSlot::MainHand, &g, m.json["owner"].as_str().unwrap_or(m.id), got * m.json["amount"].as_i64().unwrap_or(1)); }
            },
            "melting" => {
                let mine = c.block.is_none_or(|(_, s)| host.block_states().is_correct_tool_for_drops(tool, s).unwrap_or(false));
                more::melt_drops(host, &g, &m, &f, tool, c.player, event.drops, mine);
            }
            "severing" => if let Some((id, kind)) = dead { sever(host, &g, &m, &f, id, kind, c.player.is_some(), event); },
            _ => {}
        }
    }
}
fn item(host: &dyn Host, id: &str, n: i64) -> Option<ItemStack> { (n > 0).then(|| Identifier::parse(id).ok().and_then(|i| host.item_key(&i))).flatten().map(|k| ItemStack::of(k).times(n as u32)) }
/// El esqueleto wither suelta huesos necróticos, y con «Tasty» los cerdos dan tocino.
fn bones(host: &mut dyn ServerHost, f: &Facts, event: &mut LootDropsEvent<'_, '_>) {
    let c = event.context;
    let (Some((_, kind)), None, Some(src)) = (c.entity, c.block, c.damage_source.as_ref()) else { return };
    if kind == "minecraft:wither_skeleton" {
        for i in 0..event.drops.len() {
            let Some(s) = event.drops.get(i) else { continue };
            if s.item().id(host) == Some("minecraft:bone") && let Some(b) = item(host, "tconstruct:necrotic_bone", i64::from(s.count())) { let _ = event.drops.set(i, b); }
        }
    }
    if host.entity_type_in_tag(kind, "tconstruct:bacon_producer") {
        let Some(g) = host.entity(src.causing as u32).and_then(|e| host.living(e)).and_then(|l| gear(host, l, EquipmentSlot::MainHand)) else { return };
        if g.level("tasty") <= 0.0 { return; }
        let looting = g.level("looting") + g.level("luck");
        let n = random_int(4) - 2 + (looting * random()).round() as i64;
        if let Some(b) = item(host, "tconstruct:bacon", n) { let _ = event.drops.push(b); }
    }
    let _ = f;
}
/// «Lustrous» y «Chrysophilite»: pepitas de más al picar menas sin toque de seda.
fn nuggets(host: &mut dyn ServerHost, f: &Facts, event: &mut LootDropsEvent<'_, '_>) {
    let c = event.context;
    let Some((_, state)) = c.block else { return };
    let ore = state.block().id(host).unwrap_or("").to_owned();
    let dropped = |event: &LootDropsEvent<'_, '_>, h: &dyn Host, tag: &str| event.drops.iter().any(|s| s.item().id(h).is_some_and(|i| f.has(i, tag)));
    // como la fortuna sobre las menas
    let bonus = |n: i64, l: i64| if l > 0 { n * (random_int(l + 2) - 1).max(0) + n } else { n };
    let shiny = c.tool.and_then(|t| Gear::of(host, t)).map_or(0.0, |g| g.level("lustrous")) as i64;
    if shiny > 0 {
        for (metal, nugget) in [("iron", "minecraft:iron_nugget"), ("gold", "minecraft:gold_nugget"), ("copper", "minecraft:copper_nugget"), ("cobalt", "tconstruct:cobalt_nugget"), ("netherite_scrap", "tconstruct:debris_nugget")] {
            let tag = format!("c:ores/{metal}");
            if !f.has(&ore, &tag) || dropped(event, host, &tag) { continue; }
            if let Some(s) = item(host, nugget, bonus(2 + random_int(3), shiny - 1)) { let _ = event.drops.push(s); }
        }
    }
    if f.has(&ore, "tconstruct:chrysophilite_ores") && !dropped(event, host, "tconstruct:chrysophilite_ores") {
        let l = c.player.and_then(|u| host.player(u)).and_then(|p| body(host, p)).and_then(|l| l.attribute_value(host, "tconstruct:chrysophilite")).unwrap_or(0.0) as i64;
        if l > 0 && let Some(s) = item(host, "minecraft:gold_nugget", bonus(2 + random_int(5), l - 1)) { let _ = event.drops.push(s); }
    }
}
fn sever(host: &mut dyn ServerHost, g: &Gear, m: &Module<'_>, f: &Facts, id: u32, kind: &str, _by_player: bool, event: &mut LootDropsEvent<'_, '_>) {
    let head = |s: &ItemStack, h: &dyn Host| s.item().id(h).is_some_and(|i| f.has(i, "c:heads") || f.has(i, "minecraft:skulls"));
    if event.drops.iter().any(|s| head(&s, host)) { return; }
    let e = host.entity(id);
    let rare = f.kind(kind).is_some_and(|k| f.entity(k, "tconstruct:rare_mobs"));
    let looting = g.level("looting") + g.level("luck");
    // una cría mide menos que su especie
    let baby = e.and_then(|e| e.bounding_box(host)).zip(host.entity_type_dimensions(kind)).is_some_and(|(b, d)| b[1][1] - b[0][1] < f64::from(d.height) * 0.75);
    for ty in ["severing", "ageable_severing", "mooshroom_demushrooming", "player_beheading", "sheep_shearing", "snow_golem_beheading"] {
        for (_, r) in DATA.recipes.get(&format!("tconstruct:{ty}")).and_then(Value::as_object).into_iter().flatten() {
            let fixed = match ty { "mooshroom_demushrooming" => "minecraft:mooshroom", "player_beheading" => "minecraft:player", "sheep_shearing" => "minecraft:sheep", "snow_golem_beheading" => "minecraft:snow_golem", _ => "" };
            let ing = &r["entity"];
            let fits = if !fixed.is_empty() { fixed == kind } else {
                ing["type"].as_str() == Some(kind) || ing["types"].as_array().is_some_and(|a| a.iter().any(|x| x == kind))
                    || ing["tag"].as_str().is_some_and(|t| host.entity_type_in_tag(kind, t))
            };
            if !fits { continue; }
            let n = |k: &str, d: f32| r[k].as_f64().map_or(d, |v| v as f32);
            let p = (n("per_level_chance", 0.05) * m.level + n("looting_bonus", 0.01) * looting) * if rare { 2.0 } else { 1.0 };
            if !chance(p) { continue; }
            let out = match ty {
                "ageable_severing" => if baby { &r["child_result"] } else { &r["adult_result"] },
                _ => &r["result"],
            };
            let (item, count) = match ty {
                "player_beheading" => ("minecraft:player_head".to_owned(), 1),
                "snow_golem_beheading" => ("minecraft:carved_pumpkin".to_owned(), 1),
                "mooshroom_demushrooming" => ("minecraft:red_mushroom".to_owned(), 5),
                "sheep_shearing" => ("minecraft:white_wool".to_owned(), 2),
                _ => (out.as_str().or_else(|| out["item"].as_str()).unwrap_or("").to_owned(), out["count"].as_u64().unwrap_or(1) as u32),
            };
            let Some(k) = Identifier::parse(&item).ok().and_then(|i| host.item_key(&i)) else { continue };
            let count = if count > 1 { random_int(i64::from(count)) as u32 + 1 } else { 1 };
            let _ = event.drops.push(ItemStack::of(k).times(count));
        }
    }
}

/// Encantamientos que dan los modificadores: fortuna, toque de seda, botín, respiración…
pub fn enchantments(item: &str, event: &mut GetEnchantmentLevelEvent<'_>) {
    let Some(f) = known_facts() else { return };
    let Some(s) = event.stack.project() else { return };
    if stack::is_broken(&s) { return; }
    let Some(g) = Gear::read(item, &s, &f) else { return };
    for m in g.modules(&f) {
        let name = match m.kind { "constant_enchantment" => m.text("name"), "weapon_looting" => "minecraft:looting", _ => continue };
        if m.kind == "weapon_looting" && !g.has(&f, "melee") { continue; }
        if event.target.is_some_and(|t| t.to_string() != name) { continue; }
        let Ok(id) = Identifier::parse(name) else { continue };
        let add = m.json["level"].as_f64().map_or_else(|| formula::leveling(&m.json["level"], m.level), |n| n as f32 * m.level) as i64;
        if add > 0 { let now = event.enchantments.level(&id); event.enchantments.set(id, now + add as u32); }
    }
}
/// Lo que suma la armadura a la fortuna o el botín.
pub fn armor_bonus(entity: u32, enchantment: &str) -> u32 {
    let Some(f) = known_facts() else { return 0 };
    let mut n = 0.0;
    for (_, g) in armor::armor(entity, &f) {
        for m in g.modules(&f) {
            let hit = match m.kind { "armor_looting" => enchantment == "minecraft:looting", "armor_harvest_enchantment" => m.text("name") == enchantment, _ => false };
            if hit { n += m.json["level"].as_f64().map_or_else(|| formula::leveling(&m.json["level"], m.level), |v| v as f32 * m.level); }
        }
    }
    n as u32
}
