//! Nombre y lista de estadísticas, como `TooltipUtil` del original: normal, con Mayús y con Control.
use crate::core::{data::DATA, short, tool::{self, Built, Tags, TIERS}};
use crate::stack::{self, HostTags};
use mod_api::{ClientHost, Host, ItemStack, ItemTooltipEvent, Text};
use mod_api::text::TextStyle;
use serde_json::Value;

fn hex(c: u32) -> String { format!("#{:06X}", c & 0xFF_FFFF) }
pub fn colored(t: Text, c: u32) -> Text { let mut s = TextStyle::default(); s.color = Some(hex(c)); t.with_style(s) }
pub fn tr(k: impl Into<String>) -> Text { Text::translate(k, vec![]) }

/// `#.##` del original.
pub fn number(v: f32) -> String {
    let r = (f64::from(v) * 100.0).round() / 100.0;
    format!("{r}")
}
fn hold(k: &str) -> Text { Text::translate(format!("tooltip.tconstruct.hold_{k}"), vec![colored(tr(format!("key.tconstruct.{k}")), 0xFFFF55)]) }
fn line(key: &str, value: Text) -> Text { Text::literal("").append(tr(key)).append(value) }

pub fn material_name(m: &str) -> Text { tr(format!("material.tconstruct.{}", short(m).replace(['#', '/'], "."))) }
pub fn with_material(item: Text, m: &str) -> Text {
    let key = format!("material.tconstruct.{}.format", short(m).replace(['#', '/'], "."));
    if DATA.render(m).is_some_and(|r| r["format"] == true) { Text::translate(key, vec![item]) }
    else { Text::translate("item.tconstruct.tool.format", vec![material_name(m), item]) }
}

/// Nombre con el material principal, si la herramienta lo lleva.
pub fn name(id: &str, stack: &ItemStack) -> Option<Text> {
    let base = tr(format!("item.tconstruct.{}", short(id)));
    let mats = stack::materials(stack);
    if DATA.tools.contains_key(short(id)) {
        for kind in ["fixed_material_name", "unique_material_name", "custom_material_name"] {
            for m in DATA.tool_modules(id, kind) {
                if let Some(mat) = mats.get(m["index"].as_u64().unwrap_or(0) as usize) { return Some(with_material(base, mat)); }
            }
        }
        return None;
    }
    mats.first().map(|m| with_material(base, m))
}

fn wrap(s: &str, n: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for w in s.split_whitespace() {
        let l = out.last_mut().expect("nunca vacía");
        if !l.is_empty() && l.chars().count() + 1 + w.chars().count() > n { out.push(w.to_owned()); } else { if !l.is_empty() { l.push(' '); } l.push_str(w); }
    }
    out
}
fn roman(n: i64) -> String {
    let mut n = n; let mut s = String::new();
    for (v, t) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] { while n >= v { s += t; n -= v; } }
    s
}
/// El nombre con lo que lleva dentro: el color, el adorno, el material o la poción.
pub fn modifier_label(id: &str, level: f32, data: &std::collections::BTreeMap<String, String>) -> Text {
    let v = |k: &str| data.get(&format!("tconstruct:{k}")).map(String::as_str);
    let plain = || colored(modifier_name(id, level), modifier_color(id));
    let path = |s: &str| s.trim_start_matches("minecraft:").replace(':', ".");
    match short(id) {
        "dyed" => v("dyed").and_then(|c| c.parse::<u32>().ok()).map(|c| colored(tr("modifier.tconstruct.dyed"), modifier_color(id)).append(Text::literal(" ")).append(colored(Text::literal(hex(c)), c))),
        "trim" => v("trim_material").map(|m| {
            let name = match m.strip_prefix("tconstruct:") { Some(m) => Text::translate("trim_material.tconstruct.format", vec![tr(format!("material.tconstruct.{m}"))]), None => tr(format!("trim_material.minecraft.{}", path(m))) };
            let c = match m.strip_prefix("tconstruct:") { Some(k) => DATA.color(&format!("tconstruct:{k}")), None => TRIM_COLORS.iter().find(|t| t.0 == path(m)).map_or(0xFFFFFF, |t| t.1) };
            let pattern = v("trim_pattern").map_or_else(|| tr("modifier.tconstruct.trim"), |p| tr(format!("trim_pattern.minecraft.{}", path(p))));
            colored(Text::translate("modifier.tconstruct.trim.formatted", vec![pattern, name]), c)
        }),
        "embellishment" => v("embellishment").map(|m| colored(Text::translate("modifier.tconstruct.embellishment.formatted", vec![material_name(m)]), DATA.color(m))),
        "tipped" => v("tipped").map(|p| {
            let p = path(p); let base = p.trim_start_matches("long_").trim_start_matches("strong_");
            colored(Text::translate("modifier.tconstruct.tipped.format", vec![Text::literal(roman(level as i64)), tr(format!("item.minecraft.potion.effect.{base}"))]), crate::models::potion_color(base))
        }),
        _ => None,
    }.unwrap_or_else(plain)
}
const TRIM_COLORS: [(&str, u32); 11] = [("iron", 0xECECEC), ("copper", 0xB4684D), ("gold", 0xDEB12D), ("lapis", 0x416E97), ("emerald", 0x11A036), ("diamond", 0x6EECD2), ("netherite", 0x625859), ("redstone", 0x971607), ("amethyst", 0x9A5CC6), ("quartz", 0xE3D4C4), ("resin", 0xFC7812)];
/// Dónde se enseña un modificador: en el objeto solo los normales; los cosméticos y los de ranuras, en la mesa.
pub fn shown(id: &str, station: bool) -> bool {
    DATA.modifiers.get(short(id)).is_none_or(|d| match d["show_in_tooltips"].as_str() { None if d["show_in_tooltips"].is_array() => station, None => true, Some("bonus_slot" | "advanced") => station, _ => false })
}
pub fn modifier_name(id: &str, level: f32) -> Text {
    let m = DATA.modifiers.get(short(id));
    let key = m.and_then(|m| m["translation_key"].as_str().map(str::to_owned)).unwrap_or_else(|| format!("modifier.tconstruct.{}", short(id)));
    if level <= 0.0 { return tr(key); }
    let mut d = m.map_or(&Value::Null, |m| &m["level_display"]);
    let mut n = level as i64;
    if d["type"] == "tconstruct:cap" { n = n.min(d["cap"].as_i64().unwrap_or(n)); d = &d["apply"]; }
    let kind = d.as_str().or(d["type"].as_str()).unwrap_or("tconstruct:default");
    match short(kind) {
        "single_level" if n == 1 => tr(key),
        "no_levels" => tr(key),
        "unique" => {
            if n == 1 && d["first_unique"] != true { tr(key) }
            else if n <= d["unique_until"].as_i64().unwrap_or(0) { tr(format!("{key}.{n}")) }
            else { tr(key).append(Text::literal(format!(" {}", roman(n)))) }
        }
        "pluses" => tr(key).append(Text::literal("+".repeat((n - 1).max(0) as usize))),
        _ => tr(key).append(Text::literal(format!(" {}", roman(n)))),
    }
}

const COLORS: &[(&str, u32)] = &[("use_item_speed", 0x78A0CD), ("attack_damage", 0xD76464), ("attack_speed", 0x8547CC), ("mining_speed", 0x78A0CD), ("armor", 0x8547CC), ("armor_toughness", 0x8547CC), ("knockback_resistance", 0x8547CC), ("block_amount", 0x78A0CD), ("block_angle", 0x78A0CD), ("draw_speed", 0x8547CC), ("velocity", 0x78A0CD), ("accuracy", 0x8547CC), ("projectile_damage", 0xD76464), ("durability", 0x47CC47), ("overslime", 0x71DC85)];
pub fn stat_line(stat: &str, v: f32) -> Text {
    let c = COLORS.iter().find(|c| c.0 == stat).map_or(0xFFFFFF, |c| c.1);
    line(&format!("tool_stat.tconstruct.{stat}"), colored(Text::literal(number(v)), c))
}
pub fn tier_line(tier: usize) -> Text {
    let c = [0x7E6059, 0xFFD000, 0x9A9A9A, 0xD8D8D8, 0x8CF4E2, 0x867B86][tier];
    line("tool_stat.tconstruct.harvest_tier", colored(tr(format!("stat.tconstruct.harvest_tier.{}", TIERS[tier].replace(':', "."))), c))
}

pub fn stats(id: &str, b: &Built, tags: &dyn Tags, damage: i64) -> Vec<Text> {
    let item = format!("tconstruct:{}", short(id));
    let has = |t: &str| tags.has(&item, &format!("tconstruct:modifiable/{t}"));
    let mut out = vec![];
    if has("durability") {
        let max = b.stat("durability") as i64;
        let left = max - damage;
        if left <= 0 { out.push(line("tool_stat.tconstruct.durability", colored(tr("tooltip.tconstruct.tool.broken"), 0xAA0000))); }
        else {
            let c = hue(left as f32 / max as f32);
            out.push(line("tool_stat.tconstruct.durability", colored(Text::literal(format!("{left}")), c).append(colored(Text::literal(" / "), 0xAAAAAA)).append(colored(Text::literal(format!("{max}")), 0x47CC47))));
        }
    }
    let mut add = |s: &str, v: f32| out.push(stat_line(s, v));
    let primary = has("melee/primary");
    if primary { add("attack_damage", b.stat("attack_damage") + 1.0); add("attack_speed", b.stat("attack_speed")); }
    if has("ranged") {
        add("draw_speed", b.stat("draw_speed")); add("velocity", b.stat("velocity"));
        if has("ranged/launcher") { add("projectile_damage", b.stat("projectile_damage")); }
        add("accuracy", b.stat("accuracy"));
    }
    if !primary && has("melee/weapon") { add("attack_damage", b.stat("attack_damage") + 1.0); add("attack_speed", b.stat("attack_speed")); }
    if has("harvest") {
        if has("harvest/primary") { out.push(tier_line(b.tier)); }
        out.push(stat_line("mining_speed", b.stat("mining_speed")));
    }
    if has("armor") {
        for (s, k) in [("armor", 1.0), ("armor_toughness", 1.0), ("knockback_resistance", 10.0)] { if b.stat(s) > 0.0 { out.push(stat_line(s, b.stat(s) * k)); } }
    }
    for s in ["upgrades", "abilities", "defense", "souls"] {
        let used: i64 = 0;
        let n = b.slots.get(s).copied().unwrap_or(0) - used;
        if n > 0 { out.push(line(&format!("stat.tconstruct.slot.prefix.{s}"), colored(Text::literal(format!("{n}")), match s { "upgrades" => 0xCCBA47, "abilities" => 0xB8A0FF, "defense" => 0xA8FFA0, _ => 0xFFFFFF }))); }
    }
    out
}
fn hue(f: f32) -> u32 {
    let h = (f / 3.0).max(0.01) * 6.0;
    let (r, g) = if h < 1.0 { (1.0, h) } else { (2.0 - h, 1.0) };
    ((r.clamp(0.0, 1.0) * 255.0) as u32) << 16 | ((g.clamp(0.0, 1.0) * 255.0) as u32) << 8
}

/// Las líneas de un material en una parte.
pub fn material_stats(stat: &str, mat: &str, scale: f32) -> Vec<Text> {
    let Some(v) = DATA.stats(mat, stat) else { return vec![] };
    let n = |k: &str| v[k].as_f64().unwrap_or(0.0) as f32;
    let pct = |k: &str, label: &str| line(&format!("tool_stat.tconstruct.{label}"), colored(Text::literal(format!("{:+}%", (n(k) * 100.0).round())), if n(k) < 0.0 { 0xCC4747 } else { 0x47CC47 }));
    match short(stat) {
        "head" => vec![stat_line("durability", (n("durability") * scale).trunc()), tier_line(TIERS.iter().position(|t| v["mining_tier"] == *t).unwrap_or(0)), stat_line("mining_speed", n("mining_speed") * scale), stat_line("attack_damage", n("melee_attack") * scale)],
        "handle" => vec![pct("durability", "durability"), pct("melee_damage", "attack_damage"), pct("melee_speed", "attack_speed"), pct("mining_speed", "mining_speed")],
        "limb" => vec![stat_line("durability", (n("durability") * scale).trunc()), stat_line("draw_speed", n("draw_speed")), stat_line("velocity", n("velocity")), stat_line("accuracy", n("accuracy"))],
        "grip" => vec![pct("durability", "durability"), stat_line("accuracy", n("accuracy")), stat_line("attack_damage", n("melee_damage") * scale)],
        s if s.starts_with("plating_") => vec![stat_line("durability", (n("durability") * scale).trunc()), stat_line("armor", n("armor") * scale), stat_line("armor_toughness", n("toughness") * scale), stat_line("knockback_resistance", n("knockback_resistance") * scale * 10.0)],
        _ => vec![],
    }
}

static ALWAYS: std::sync::OnceLock<mod_api::SettingKey> = std::sync::OnceLock::new();
pub fn register(r: &mut dyn mod_api::Registrar) {
    let spec = mod_api::SettingSpec::toggle("always_stats", "setting.tconstruct.always_stats", false).tooltip("setting.tconstruct.always_stats.tooltip");
    match r.register_setting(spec) { Ok(k) => { let _ = ALWAYS.set(k); } Err(e) => log::error!("ajuste: {e}") }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(id) = event.stack.item().id(host).map(str::to_owned) else { return };
    if !id.starts_with("tconstruct:") { return; }
    let Some(stack) = event.stack.project() else { return };
    let mut out: Vec<Text> = crate::crystals::lines(&id, &stack).unwrap_or_default().into_iter().flat_map(|(k, args)| match (args.is_empty(), host.translate(&k)) {
        // una descripción larga se saldría de la pantalla
        (true, Some(s)) => wrap(&s, 44).into_iter().map(Text::literal).collect(),
        _ => vec![Text::translate(k, args)],
    }).collect();
    let keys = host.modifiers();
    // en el teléfono no hay teclas que mantener: el ajuste enseña siempre las estadísticas
    let always = ALWAYS.get().is_some_and(|k| host.setting_bool(*k).unwrap_or(false));
    let shift = keys.shift() || always;
    let data = stack::custom(&stack).map(stack::data_of).unwrap_or_default();
    let mods = |list: &[(String, f32)], out: &mut Vec<Text>| for (m, l) in list {
        if shown(m, false) { out.push(modifier_label(m, *l, &data)); }
    };
    if let Some(t) = stack::read(&id, &stack) {
        if t.materials.is_empty() && !tool::material_slots(&DATA, &id).is_empty() {
            out.push(tr("tooltip.tconstruct.tool.uninitialized"));
        } else {
            let tags = HostTags(host);
            let b = tool::build(&t, &tags);
            if shift {
                if always { mods(&b.modifiers, &mut out); }
                out.extend(stats(&id, &b, &tags, i64::from(stack.damage())));
            } else if keys.bits & 2 != 0 && !t.materials.is_empty() {
                for ((stat, scale), m) in tool::material_slots(&DATA, &id).iter().zip(&t.materials) {
                    let name = Text::literal("").append(material_name(m)).append(Text::literal(" ")).append(tr(format!("stat.tconstruct.{}", short(stat))));
                    out.push(colored(name, DATA.color(m)));
                    out.extend(material_stats(stat, m, *scale));
                    for (id, l) in DATA.traits(m, stat) { out.push(colored(modifier_name(&id, l), modifier_color(&id))); }
                }
            } else {
                let cap = b.stat("tank_capacity") as i64;
                if cap > 0 {
                    match stack::fluids(stack::custom(&stack)).first() {
                        Some(f) => out.push(colored(Text::literal(format!("{}: {} / {} mB", host.fluid_name(&f.id), f.amount, cap)), 0xAAAAAA)),
                        None => out.push(colored(Text::literal(format!("0 / {cap} mB")), 0xAAAAAA)),
                    }
                }
                mods(&b.modifiers, &mut out);
                out.push(Text::literal(""));
                out.push(hold("shift"));
                if !t.materials.is_empty() { out.push(hold("ctrl")); }
            }
        }
    } else if let Some(m) = stack::materials(&stack).first() {
        let stat = tool::part_stat(&id);
        out.extend(DATA.traits(m, stat).iter().map(|(id, l)| colored(modifier_name(id, *l), modifier_color(id))));
        if shift { out.extend(material_stats(stat, m, 1.0)); } else if !material_stats(stat, m, 1.0).is_empty() { out.push(hold("shift")); }
    }
    let at = event.lines.len().min(1);
    for (i, t) in out.into_iter().enumerate() { let _ = event.lines.insert(at + i, t, 0xFFAA_AAAA); }
}
/// Color de un modificador, el de `mantle/colors.json`.
pub fn modifier_color(id: &str) -> u32 { DATA.ui["colors"][short(id)].as_u64().map_or(0xFFFFFF, |c| c as u32) }
#[allow(dead_code)]
fn unused(_: &dyn Host) {}
