//! Lo que hace cada líquido al echarlo encima de algo (`FluidEffects`) y los modificadores que lo usan:
//! escupir, verter al golpear, salpicar, beber y las armaduras que mojan a quien pega.
use super::*;
use crate::core::smeltery::{self as sm, Fluid};
use mod_api::{BlockState, BlockStates, BlockUpdateFlags, ExplosionCalculator, ExplosionInteraction, ExplosionSettings, JavaString, PushReaction, StatType};

/// Los efectos de un líquido y cuánto gasta por nivel. Los de líquidos de otros mods llevan `conditions` y no cuentan.
pub struct Recipe { pub amount: i64, pub block: &'static [Value], pub entity: &'static [Value] }
type Known = HashMap<String, Option<(&'static Value, i64)>>;
static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
static ALL: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../gen/fluid_effects.json")).unwrap_or_default());
pub fn stopped() { *lock(&KNOWN) = None; }
pub fn recipe(host: &dyn Host, id: &str) -> Option<Recipe> {
    let hit = *lock(&KNOWN).get_or_insert_with(HashMap::new).entry(id.to_owned()).or_insert_with(|| {
        ALL.as_object()?.values().filter(|r| r.get("conditions").is_none()).find_map(|r| {
            let i = &r["fluid"];
            // las etiquetas comunes llevan el nombre del líquido; `ender` y `slime` son las que no
            let tag = i["tag"].as_str().unwrap_or("");
            let same = match tag { "forge:ender" => "molten_ender", "forge:slime" => "earth_slime", t => t.split(':').next_back().unwrap_or("") };
            if !tag.is_empty() && same == id.split(':').next_back().unwrap_or("") { return Some((r, i["amount"].as_i64()?)); }
            Some((r, sm::fluid_amount(i, id, &stack::HostTags(host))?))
        })
    });
    let (r, amount) = hit?;
    Some(Recipe { amount: amount.max(1), block: super::list(r, "block_effects"), entity: super::list(r, "entity_effects") })
}

/// Sobre qué y desde dónde se aplica.
#[derive(Clone, Copy)]
pub struct Spot { pub level: LevelRef, pub me: Option<LivingRef>, pub direct: Option<EntityRef>, pub vel: [f64; 3], pub target: Option<EntityRef>, pub pos: [i32; 3], pub face: [i32; 3], pub at: [f64; 3] }
impl Spot {
    pub fn entity(host: &dyn Host, me: Option<LivingRef>, target: EntityRef) -> Option<Spot> {
        let at = target.position(host)?;
        Some(Spot { level: target.level(host)?, me, direct: None, vel: [0.0; 3], target: Some(target), pos: at.map(|v| v.floor() as i32), face: [0, 1, 0], at })
    }
    fn living(&self, host: &dyn Host) -> Option<LivingRef> { host.living(self.target?) }
    fn by(&self) -> Option<EntityRef> { self.me.map(|m| m.entity()) }
    fn moved(self, d: [i32; 3]) -> Spot { Spot { pos: [0, 1, 2].map(|i| self.pos[i] + d[i]), ..self } }
}
/// Lo gastado al aplicar hasta `level` niveles del líquido.
pub fn apply(host: &mut dyn ServerHost, f: &Fluid, level: f32, cx: Spot, entity: bool) -> i64 {
    let Some(r) = recipe(host, &f.id) else { return 0 };
    if f.amount <= 0 || level <= 0.0 { return 0; }
    let value = level.min(f.amount as f32 / r.amount as f32);
    let mut used = 0f32;
    for e in if entity { r.entity } else { r.block } { used = used.max(one(host, e, f, value, level, cx)); }
    ((r.amount as f32 * used.min(value)).ceil() as i64).min(f.amount)
}
/// Si beberlo haría algo (`FluidAction.SIMULATE`).
pub fn drinkable(host: &dyn Host, f: &Fluid, me: LivingRef) -> bool {
    recipe(host, &f.id).is_some_and(|r| r.entity.iter().any(|e| match e["type"].as_str().map(short).unwrap_or("") {
        "restore_hunger" => me.player(host).is_some_and(|p| e["can_always_eat"] == true || p.needs_food(host).unwrap_or(false)),
        "cure_effects" => { let mut any = false; let _ = me.visit_effects(host, &mut |_: ActiveEffect| { any = true; std::ops::ControlFlow::Continue(()) }); any }
        "remove_effect" => e["effect"].as_str().and_then(|i| host.effect_key(i)).is_some_and(|k| me.effect(host, k).is_some()),
        "conditional" => target_is(host, e.get("target"), Some(me), &facts(host)),
        "potion" => f.potion.is_some(),
        _ => true,
    }))
}

fn num(v: &Value, k: &str) -> f32 { v[k].as_f64().unwrap_or(0.0) as f32 }
fn at_scale(v: &Value, k: &str, scale: f32) -> f32 { num(&v[k], "flat") + num(&v[k], "each_level") * scale }
fn target_is(host: &dyn Host, p: Option<&Value>, l: Option<LivingRef>, f: &Facts) -> bool {
    let name = p.and_then(|p| p.as_str()).unwrap_or("");
    match name {
        "mantle:can_freeze" => l.and_then(|l| l.can_freeze(host)).unwrap_or(false),
        "mantle:water_sensitive" => l.and_then(|l| l.entity().kind(host)).is_some_and(|k| ["enderman", "blaze", "snow_golem", "strider"].iter().any(|n| f.kind(&format!("minecraft:{n}")) == Some(k))),
        _ => entity_is(p, l.and_then(|l| Snap::of(host, l)).as_ref(), f),
    }
}
fn in_tag(host: &dyn Host, s: BlockState, tag: &str) -> bool {
    let tags = host.tags();
    Identifier::parse(&tag_name(tag)).ok().and_then(|t| tags.key(&t)).and_then(|t| s.is_in_tag(tags, t.typed())).unwrap_or(false)
}
fn block_is(host: &dyn Host, p: &Value, s: BlockState) -> bool {
    let id = || s.block().id(host).unwrap_or("");
    match p.as_str().or_else(|| p["type"].as_str()).unwrap_or("").split(':').next_back().unwrap_or("") {
        "inverted" => !block_is(host, &inner(p), s),
        "or" => super::list(p, "predicates").iter().any(|q| block_is(host, q, s)),
        "and" => super::list(p, "predicates").iter().all(|q| block_is(host, q, s)),
        "set" => super::list(p, "blocks").iter().any(|b| b.as_str() == Some(id())),
        "tag" => in_tag(host, s, p["tag"].as_str().unwrap_or("")),
        "can_be_replaced" => host.block_states().replaceable(s).unwrap_or(false),
        "blocks_motion" => host.block_states().is_solid(s).unwrap_or(false),
        "bush" => ["sapling", "flower", "grass", "fern", "dead_bush", "tulip", "mushroom"].iter().any(|w| id().contains(w)) && !id().ends_with("grass_block"),
        "harvest_tier" => !in_tag(host, s, &format!("minecraft:incorrect_for_{}_tool", p["tier"].as_str().unwrap_or("").trim_start_matches("minecraft:").replace("wood", "wooden"))),
        _ => true,
    }
}

fn effect_on(host: &mut dyn ServerHost, l: LivingRef, e: &Value, value: f32, max: f32) -> f32 {
    let (id, time, amp) = (e["effect"].as_str().unwrap_or(""), num(e, "time"), e["level"].as_i64().unwrap_or(1) as i32 - 1);
    let Some(k) = facts(host).effect(id).or_else(|| host.effect_key(id)) else { return 0.0 };
    let (mut ticks, mut used) = ((time * value) as i32, value);
    if let Some(now) = l.effect(host, k).filter(|n| n.amplifier >= amp) {
        if now.amplifier > amp { return 0.0; }
        if e["action"] == "add" { if ticks <= 0 { return 0.0; } ticks += now.duration; }
        else {
            let has = now.duration as f32 / time;
            let to = (value + has).min(max);
            if to <= has { return 0.0; }
            used = to - has;
            ticks = (time * to) as i32;
        }
    }
    if give_effect(host, l, id, ticks, amp) { used } else { 0.0 }
}
fn one(host: &mut dyn ServerHost, e: &Value, f: &Fluid, value: f32, max: f32, cx: Spot) -> f32 {
    let full = value >= 1.0;
    let on = cx.living(host);
    let state = cx.level.block_state(host, cx.pos);
    let air = state.is_none_or(|s| host.block_states().is_air(s).unwrap_or(true));
    match e["type"].as_str().map(short).unwrap_or("") {
        // ---- combinaciones
        "conditional" => {
            let ok = match e.get("block") { Some(p) => state.is_some_and(|s| block_is(host, p, s)), None => target_is(host, e.get("target"), on, &facts(host)) };
            if ok { one(host, &e["effect"], f, value, max, cx) } else { 0.0 }
        }
        "sequence" => { let mut best = 0f32; for x in super::list(e, "effects") { let n = one(host, x, f, value, max, cx); if n <= 0.0 { break; } best = best.max(n); } best }
        "alternatives" => super::list(e, "effects").iter().map(|x| one(host, x, f, value, max, cx)).find(|n| *n > 0.0).unwrap_or(0.0),
        "scaling" => super::list(e, "effects").iter().rev().find(|x| value >= num(x, "level")).map_or(0.0, |x| { let l = num(x, "level"); one(host, &x["effect"], f, value / l, max / l, cx) * l }),
        "offset" => {
            let to = cx.moved(if e["offset_direction"] == "up" { [0, 1, 0] } else { cx.face });
            let mut inner = e.clone();
            inner["type"] = e["offset_type"].clone();
            one(host, &inner, f, value, max, to)
        }
        // ---- criaturas
        "damage" => {
            let Some(t) = cx.target else { return 0.0 };
            let ty = e["damage_type"][if cx.direct.is_some() { "ranged" } else { "melee" }].as_str().unwrap_or("minecraft:generic");
            if hurt_by(host, t, ty, num(e, "damage") * value, cx.direct.or(cx.by()), cx.by()) { value } else { 0.0 }
        }
        "mob_effect" => on.map_or(0.0, |l| effect_on(host, l, e, value, max)),
        "fire" => {
            let Some(t) = cx.target.filter(|t| !t.fire_immune(host).unwrap_or(false)) else { return 0.0 };
            let now = t.fire_ticks(host).unwrap_or(0);
            t.set_remaining_fire_ticks(host, ((num(e, "time") * value).round() as i32 + (now + 10) / 20) * 20);
            value
        }
        "extinguish" => match cx.target { Some(t) if t.fire_ticks(host).unwrap_or(0) > 0 => { t.set_remaining_fire_ticks(host, 0); sound(host, t, "minecraft:entity.generic.extinguish_fire", 1.6); value.min(1.0) } _ => 0.0 },
        "freeze" => {
            let Some(t) = cx.target.filter(|_| on.and_then(|l| l.can_freeze(host)).unwrap_or(false)) else { return 0.0 };
            let now = t.ticks_frozen(host).unwrap_or(0).max(140);
            t.set_ticks_frozen(host, now + (num(e, "time") * value).round() as i32);
            t.set_remaining_fire_ticks(host, 0);
            value
        }
        "cure_effects" => if full && on.is_some_and(|l| l.remove_all_effects(host)) { 1.0 } else { 0.0 },
        "remove_effect" => if full && on.is_some_and(|l| e["effect"].as_str().and_then(|i| host.effect_key(i)).is_some_and(|k| l.remove_effect(host, k))) { 1.0 } else { 0.0 },
        "add_breath" => {
            let Some(t) = cx.target.filter(|_| on.is_some()) else { return 0.0 };
            let (now, top, n) = (t.air_supply(host).unwrap_or(300), t.max_air_supply(host).unwrap_or(300), num(e, "amount"));
            t.set_air_supply(host, (now + (n * value).round() as i32).clamp(-20, top));
            value.min(if n > 0.0 { top - now } else { now } as f32 / n.abs().max(1.0))
        }
        "award_stat" => match on.and_then(|l| l.player(host)) { Some(p) => { p.award_stat(host, StatType::Custom, e["stat"].as_str().unwrap_or(""), (num(e, "amount") * value).round() as i32); value } None => 0.0 },
        "restore_hunger" => match on.and_then(|l| l.player(host)) {
            Some(p) if e["can_always_eat"] == true || p.needs_food(host).unwrap_or(false) => { p.feed(host, (num(e, "hunger") * value) as i32, num(e, "saturation")); value }
            _ => 0.0,
        },
        "push_entity" => {
            let Some(t) = cx.target else { return 0.0 };
            let dir = match (cx.direct, cx.by()) {
                (Some(_), _) => cx.vel,
                (None, Some(b)) if b != t => { let (a, c) = (t.position(host).unwrap_or(cx.at), b.position(host).unwrap_or(cx.at)); [0, 1, 2].map(|i| a[i] - c[i]) }
                _ => { let r = t.rotation(host).unwrap_or_default(); ranged::aim(r[1], r[0]) }
            };
            let k = f64::from(num(e, "flat") + num(e, "each_level") * value) / dir.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6);
            let _ = t.push(host, dir.map(|v| v * k));
            let _ = t.sync_velocity(host);
            value
        }
        "teleport" => match on { Some(l) => { random_teleport(host, l, at_scale(e, "diameter", value) as i64, at_scale(e, "chances", value).max(1.0) as i32); value } None => 0.0 },
        "potion" => {
            let (Some(l), Some(p)) = (on, &f.potion) else { return 0.0 };
            let mut used = 0.0;
            for (id, ticks, amp) in ranged::potion(p) {
                let k = num(e, "scale");
                let hit = if ticks <= 1 { let n = ((amp + 1) as f32 * k * value * 2.0) as i32 - 1; n >= 0 && give_effect(host, l, &id, 1, n) } else { give_effect(host, l, &id, (ticks as f32 * k * value) as i32, amp) };
                if hit { used = value; }
            }
            used
        }
        "calcified" => match on { Some(l) => { give_effect(host, l, "tconstruct:calcified", (num(e, "flat") + num(e, "each_level") * value).max(20.0 * value) as i32, 0); value } None => 0.0 },
        // ---- bloques
        "place_block" => if full { place(host, e, cx) } else { 0.0 },
        "set_block" => {
            let Some(b) = e["block"].as_str().and_then(|b| host.block_key(b)).and_then(|b| BlockState::of(&host.block_states(), b, &[]).ok()) else { return 0.0 };
            if full && cx.level.set_block(host, cx.pos, b, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false) { 1.0 } else { 0.0 }
        }
        "remove_block" => if !air && matches!(cx.level.destroy_block(host, cx.pos, false, None, cx.by(), false), Ok(Some(_))) { value.min(1.0) } else { 0.0 },
        "break_block" => {
            let Some(s) = state.filter(|_| !air) else { return 0.0 };
            let hard = host.block_states().destroy_speed(s).unwrap_or(-1.0);
            if hard < 0.0 { return 0.0; }
            let need = if num(e, "hardness") > 0.0 { hard / num(e, "hardness") } else { 1.0 };
            if need > value { return 0.0; }
            let mut tool = host.item_key(&Identifier::parse("minecraft:stick").unwrap()).map(ItemStack::of);
            if let (Some(t), Some(Value::Object(l))) = (&mut tool, e.get("enchantments")) {
                let list = l.iter().map(|(k, v)| (JavaString::from(k.as_str()), Tag::Int(v.as_i64().unwrap_or(1) as i32))).collect();
                let _ = t.apply_components(&crate::nbt::comp([("minecraft:enchantments", Tag::Compound(list))]));
            }
            if matches!(cx.level.destroy_block(host, cx.pos, true, tool.as_ref(), cx.by(), false), Ok(Some(_))) { need } else { 0.0 }
        }
        "move_block" => if full && shove(host, cx, e["push"] == true) { 1.0 } else { 0.0 },
        "melt_block" => 0.0,
        "mob_effect_cloud" => cloud(host, cx, value, super::list(e, "effects").iter().filter_map(|x| Some((x["effect"].as_str()?.to_owned(), (num(x, "time") * value) as i32, x["level"].as_i64()? as i32 - 1))).filter(|x| x.1 > 10).collect()),
        "potion_cloud" => {
            let Some(p) = &f.potion else { return 0.0 };
            let k = num(e, "scale") * value;
            cloud(host, cx, value, ranged::potion(p).into_iter().filter_map(|(id, t, a)| if t <= 1 { let n = ((a + 1) as f32 * k * 2.0) as i32 - 1; (n >= 0).then_some((id, 1, n)) } else { let n = (t as f32 * k) as i32; (n > 10).then_some((id, n, a)) }).collect())
        }
        // ---- las dos cosas
        "drop_item" => {
            let n = value as i32;
            let Some(k) = e["item"].as_str().or_else(|| e["item"]["item"].as_str()).and_then(|i| Identifier::parse(i).ok()).and_then(|i| host.item_key(&i)) else { return 0.0 };
            if n <= 0 { return 0.0; }
            let _ = cx.level.spawn_item(host, cx.at[0], cx.at[1], cx.at[2], ItemStack::of(k).times(n as u32), 10);
            n as f32
        }
        "explosion" => {
            let r = at_scale(e, "radius", value);
            if r < 0.5 { return 0.0; }
            blast(host, cx, r, at_scale(e, "damage", value), at_scale(e, "knockback", value), e["place_fire"] == true, e["block_interaction"] != "keep");
            value
        }
        _ => 0.0,
    }
}
fn hurt_by(host: &mut dyn ServerHost, t: EntityRef, ty: &str, amount: f32, direct: Option<EntityRef>, by: Option<EntityRef>) -> bool {
    let last = t.damage_cooldown_time(host);
    t.set_damage_cooldown_time(host, 0);
    let hit = t.hurt(host, ty, amount, direct, by) == Some(true);
    if let Some(l) = last { t.set_damage_cooldown_time(host, l); }
    hit
}
/// `CustomExplosion`: el estallido del juego rompe y empuja; el daño va aparte, con la fórmula del mod.
fn blast(host: &mut dyn ServerHost, cx: Spot, r: f32, damage: f32, knock: f32, fire: bool, breaks: bool) {
    let d = f64::from(r) * 2.0;
    let near: Vec<(EntityRef, f64)> = nearby(host, cx.level, cx.at.map(|v| v - d - 1.0), cx.at.map(|v| v + d + 1.0)).into_iter()
        .filter(|x| Some(*x) != cx.direct && host.living(*x).is_some()).filter_map(|x| Some((x, dist2(x.position(host)?, cx.at).sqrt() / d))).filter(|x| x.1 <= 1.0).collect();
    let settings = ExplosionSettings { calculator: Some(ExplosionCalculator { explodes_blocks: breaks, damages_entities: false, knockback_multiplier: Some(knock), immune_blocks: None }), ..Default::default() };
    let _ = cx.level.explode(host, cx.direct.or(cx.by()), cx.at, r, fire, if breaks { ExplosionInteraction::Tnt } else { ExplosionInteraction::None }, settings);
    if damage <= 0.0 { return; }
    let ty = match (cx.me.is_some(), cx.direct.is_some()) { (true, true) => "mob_explosion_ranged", (true, false) => "mob_explosion_melee", (false, true) => "explosion_ranged", _ => "explosion_melee" };
    for (x, far) in near {
        let s = 1.0 - far as f32;
        hurt_by(host, x, &format!("tconstruct:{ty}"), ((s * s + s) / 2.0 * damage + 1.0).floor(), cx.direct.or(cx.by()), cx.by());
    }
}
/// Nube que se queda en el sitio. La API no deja crear una, así que la pone la consola.
fn cloud(host: &mut dyn ServerHost, cx: Spot, value: f32, list: Vec<(String, i32, i32)>) -> f32 {
    let to = cx.moved(cx.face);
    let free = |h: &dyn Host, p| cx.level.block_state(h, p).and_then(|s| h.block_states().replaceable(s)).unwrap_or(false);
    if list.is_empty() || !(free(host, to.pos) || free(host, cx.pos)) { return 0.0; }
    let effects: Vec<String> = list.iter().map(|(id, t, a)| format!("{{id:\"{id}\",duration:{t},amplifier:{a}}}")).collect();
    let line = format!("execute in {} run summon minecraft:area_effect_cloud {:.3} {:.3} {:.3} {{Radius:1f,RadiusOnUse:-0.5f,WaitTime:10,Duration:600,RadiusPerTick:-0.0016667f,potion_contents:{{custom_effects:[{}]}}}}", cx.level.dimension().id(host).unwrap_or("minecraft:overworld"), cx.at[0], cx.at[1], cx.at[2], effects.join(","));
    if host.commands().run_command(&line) { value } else { log::warn!("sin nube: {line}"); 0.0 }
}
fn place(host: &mut dyn ServerHost, e: &Value, cx: Spot) -> f32 {
    let states: BlockStates<'_> = host.block_states();
    let to = if cx.level.block_state(host, cx.pos).and_then(|s| states.replaceable(s)).unwrap_or(false) { cx } else { cx.moved(cx.face) };
    if !cx.level.block_state(host, to.pos).and_then(|s| states.replaceable(s)).unwrap_or(false) { return 0.0; }
    let (name, from) = match e["block"].as_str() {
        Some(b) => (b.to_owned(), None),
        // sin bloque fijo pone uno de la otra mano
        None => {
            let Some(me) = cx.me else { return 0.0 };
            let Some((slot, s, id)) = [EquipmentSlot::OffHand, EquipmentSlot::MainHand].into_iter().find_map(|x| {
                let s = me.with_equipment(host, x, |v| v.project()).flatten()?;
                let id = s.item().id(host)?.to_owned();
                host.block_key(&id).is_some().then_some((x, s, id))
            }) else { return 0.0 };
            (id, Some((slot, s)))
        }
    };
    if name == "tconstruct:glow" { return if ranged::glow(host, cx.level, to.pos, cx.face.map(|v| -v)) { 1.0 } else { 0.0 }; }
    if name == "minecraft:fire" { return if interact::fire(host, cx.level, cx.pos, cx.face) { 1.0 } else { 0.0 }; }
    let Some(b) = host.block_key(&name).and_then(|b| BlockState::of(&states, b, &[]).ok()) else { return 0.0 };
    if !cx.level.can_survive(host, to.pos, b).unwrap_or(true) { return 0.0; }
    if host.block_states().is_solid(b).unwrap_or(true) && nearby(host, cx.level, to.pos.map(f64::from), to.pos.map(|v| f64::from(v) + 1.0)).into_iter().any(|x| host.living(x).is_some()) { return 0.0; }
    if !cx.level.place_block(host, to.pos, b, true).unwrap_or(false) { return 0.0; }
    let tone = e["sound"].as_str().map_or_else(|| host.block_states().sound(b).map(|s| s.place.as_str().to_owned()), |s| Some(s.to_owned()));
    if let Some(s) = tone { cx.level.play_sound(host, &s, to.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.8, None); }
    if let (Some((slot, s)), Some(me)) = (from, cx.me) && me.player(host).and_then(|p| p.is_creative(host)) != Some(true) {
        let _ = me.set_hand_item(host, if slot == EquipmentSlot::OffHand { mod_api::Hand::Off } else { mod_api::Hand::Main }, s.shrink(1));
    }
    1.0
}
/// Mueve una fila de bloques como un pistón, de golpe.
fn shove(host: &mut dyn ServerHost, cx: Spot, push: bool) -> bool {
    let Some(first) = cx.level.block_state(host, cx.pos) else { return false };
    let dir = if push { cx.face.map(|v| -v) } else { cx.face };
    let kind = |h: &dyn Host, s: BlockState, start: bool| -> Option<bool> {
        // Some(true): se puede mover; Some(false): se rompe o es aire y ahí acaba la fila
        let st = h.block_states();
        if st.is_air(s).unwrap_or(true) { return Some(false); }
        if st.destroy_speed(s).unwrap_or(-1.0) < 0.0 || st.has_block_entity(s).unwrap_or(true) || ["minecraft:obsidian", "minecraft:crying_obsidian", "minecraft:respawn_anchor", "minecraft:reinforced_deepslate"].contains(&s.block().id(h).unwrap_or("")) { return None; }
        match st.piston_push_reaction(s).ok().flatten()? { PushReaction::PushPull => Some(true), PushReaction::Push if push || !start => Some(true), PushReaction::Popped if !start => Some(false), _ => None }
    };
    let step = |i: i32| [0, 1, 2].map(|a| cx.pos[a] + dir[a] * i);
    if host.block_states().piston_push_reaction(first).ok().flatten() == Some(PushReaction::Popped) { return matches!(cx.level.destroy_block(host, cx.pos, true, None, cx.by(), false), Ok(Some(_))); }
    let mut row = vec![];
    for i in 0..=12 {
        let Some(s) = cx.level.block_state(host, step(i)) else { return false };
        match kind(host, s, i == 0) { Some(true) => row.push(s), Some(false) if i > 0 => break, _ => return false }
        if i == 12 { return false; }
    }
    let end = step(row.len() as i32);
    if cx.level.block_state(host, end).is_some_and(|s| !host.block_states().is_air(s).unwrap_or(true)) { let _ = cx.level.destroy_block(host, end, true, None, cx.by(), false); }
    for (i, s) in row.iter().enumerate().rev() { let _ = cx.level.set_block(host, step(i as i32 + 1), *s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS); }
    if let Some(a) = host.block_key("minecraft:air").and_then(|b| BlockState::of(&host.block_states(), b, &[]).ok()) { let _ = cx.level.set_block(host, cx.pos, a, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS); }
    cx.level.play_sound(host, "tconstruct:slime_sling", cx.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 0.5, random() * 0.2 + 0.6, None);
    true
}

// ------------------------------------------------------------------ el depósito de una herramienta
pub fn tank(s: &ItemStack) -> Option<Fluid> { stack::fluids(stack::custom(s)).into_iter().next() }
fn free(host: &dyn Host, me: LivingRef) -> bool { me.player(host).and_then(|p| p.is_creative(host)) == Some(true) }
pub fn held(host: &dyn Host, me: LivingRef, slot: EquipmentSlot) -> Option<Fluid> { tank(&me.with_equipment(host, slot, |v| v.project()).flatten()?) }
pub fn spend(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, n: i64) {
    if n <= 0 || free(host, me) { return; }
    let Some(f) = held(host, me, slot) else { return };
    let left = (f.amount > n).then(|| f.with(f.amount - n));
    edit_custom(host, me.entity().id(), slot, |c| match &left { Some(f) => { c.insert(stack::TANK.into(), stack::fluids_tag(std::slice::from_ref(f))); } None => { c.remove(&JavaString::from(stack::TANK)); } });
}
pub fn fill(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, id: &str, n: i64) {
    let now = held(host, me, slot).map_or_else(|| Fluid { id: id.to_owned(), amount: n, ..Default::default() }, |f| { let a = f.amount + n; f.with(a) });
    edit_custom(host, me.entity().id(), slot, |c| { c.insert(stack::TANK.into(), stack::fluids_tag(&[now])); });
}
fn splash(host: &mut dyn ServerHost, t: EntityRef) { sound(host, t, "minecraft:entity.generic.splash", 1.5); }
/// «Spilling»: un golpe cargado echa el líquido encima.
pub fn spill(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, target: EntityRef, direct: Option<EntityRef>, level: f32) {
    let (Some(f), Some(cx)) = (held(host, me, slot), Spot::entity(host, Some(me), target)) else { return };
    let vel = direct.and_then(|d| d.delta_movement(host)).unwrap_or_default();
    let n = apply(host, &f, level, Spot { direct, vel, ..cx }, true);
    if n > 0 { splash(host, target); spend(host, me, slot, n); }
}
/// «Bursting» moja a quien pega y «Wetting» a quien recibe.
pub fn soak(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, target: EntityRef) { spill(host, me, slot, target, None, 1.0); }
/// «Slurping»: beber del depósito.
pub fn drink(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, level: f32) {
    let (Some(f), Some(cx)) = (held(host, me, slot), Spot::entity(host, Some(me), me.entity())) else { return };
    let n = apply(host, &f, level, cx, true);
    if n > 0 { spend(host, me, slot, n); }
}
/// «Splashing» sobre un bloque y los de alrededor que alcance la herramienta.
pub fn wash_block(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, g: &Gear, level: f32, pos: [i32; 3], face: [i32; 3], more: Vec<[i32; 3]>) -> bool {
    let (Some(mut f), Some(world)) = (held(host, me, slot), me.entity().level(host)) else { return false };
    if recipe(host, &f.id).is_none_or(|r| r.block.is_empty()) { return false; }
    let cx = Spot { level: world, me: Some(me), direct: None, vel: [0.0; 3], target: None, pos, face, at: [0, 1, 2].map(|i| f64::from(pos[i]) + 0.5 + f64::from(face[i]) * 0.51) };
    let (mut used, mut hits) = (0, 0);
    for p in std::iter::once(pos).chain(more) {
        if f.amount <= 0 { break; }
        let d = [0, 1, 2].map(|i| f64::from(p[i] - pos[i]));
        let n = apply(host, &f, level, Spot { pos: p, at: [0, 1, 2].map(|i| cx.at[i] + d[i]), ..cx }, false);
        if n > 0 { used += n; f.amount -= n; hits += 1; }
    }
    after_wash(host, me, slot, g, level, used, hits)
}
pub fn wash_entity(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, g: &Gear, level: f32, target: EntityRef) -> bool {
    let (Some(mut f), Some(cx)) = (held(host, me, slot), Spot::entity(host, Some(me), target)) else { return false };
    if recipe(host, &f.id).is_none_or(|r| r.entity.is_empty()) { return false; }
    let r = 1.0 + f64::from(g.built.flags.get("tconstruct:expanded").copied().unwrap_or(0) as i32);
    let list: Vec<EntityRef> = nearby(host, cx.level, [cx.at[0] - r, cx.at[1] - 0.25, cx.at[2] - r], [cx.at[0] + r, cx.at[1] + 2.25, cx.at[2] + r]).into_iter()
        .filter(|x| *x != target && *x != me.entity() && host.living(*x).is_some() && x.position(host).is_some_and(|p| dist2(p, cx.at) < r * r)).collect();
    let (mut used, mut hits) = (0, 0);
    for t in std::iter::once(target).chain(list) {
        if f.amount <= 0 { break; }
        let Some(cx) = Spot::entity(host, Some(me), t) else { continue };
        let n = apply(host, &f, level, cx, true);
        if n > 0 { splash(host, t); used += n; f.amount -= n; hits += 1; }
    }
    after_wash(host, me, slot, g, level, used, hits)
}
fn after_wash(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, g: &Gear, level: f32, used: i64, hits: i32) -> bool {
    let f = facts(host);
    let who = Snap::of(host, me);
    let speed = ranged::stat(host, g, &f, who.as_ref(), "draw_speed").max(0.1);
    if let Some(p) = me.player(host) { p.set_item_cooldown(host, &g.item, (20.0 / speed) as i32); }
    if hits > 0 { spend(host, me, slot, used); wear::damage(host, me, slot, (hits as f32 * level).ceil() as i32, "tconstruct:splashing"); sound(host, me.entity(), "minecraft:entity.generic.splash", 1.5); }
    true
}
/// Caras ordenadas según hacia dónde iba el proyectil.
pub fn sides(v: [f64; 3]) -> [[i32; 3]; 6] {
    let mut d = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
    d.sort_by(|a, b| { let k = |x: &[i32; 3]| -(0..3).map(|i| f64::from(x[i]) * v[i]).sum::<f64>(); k(a).total_cmp(&k(b)) });
    d
}

/// Quién usa ese objeto sobre `target`: el aviso del juego no lo dice, así que se busca a quien lo lleva y mira hacia allí.
pub fn user(host: &dyn Host, target: EntityRef, item: &ItemStack, slot: EquipmentSlot) -> Option<LivingRef> {
    let (level, at) = (target.level(host)?, target.position(host)?);
    nearby(host, level, at.map(|v| v - 12.0), at.map(|v| v + 12.0)).into_iter().filter_map(|x| host.living(x)).filter(|l| l.player(host).is_some() && l.with_equipment(host, slot, |v| v.project()).flatten().as_ref() == Some(item))
        .filter_map(|l| { let (e, r) = (l.entity().eye_position(host)?, l.entity().rotation(host)?); let a = ranged::aim(r[1], r[0]); let d = [at[0] - e[0], at[1] + 0.9 - e[1], at[2] - e[2]]; Some((l, (0..3).map(|i| a[i] * d[i]).sum::<f64>() / d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6))) })
        .max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

// ------------------------------------------------------------- descripción para el libro

fn say(k: &str, args: Vec<mod_api::Text>) -> mod_api::Text { mod_api::Text::translate(format!("fluid_effect.tconstruct.{k}"), args) }
fn effect_name(e: &Value, action: &str) -> mod_api::Text {
    use mod_api::Text;
    let l = e["level"].as_i64().unwrap_or(1);
    let mut n = Text::translate(format!("effect.{}", e["effect"].as_str().unwrap_or("").replace(':', ".")), vec![]);
    if l > 1 { n = Text::translate("potion.withAmplifier", vec![n, Text::translate(format!("potion.potency.{}", l - 1), vec![])]); }
    say(&format!("mob_effect.{action}"), vec![Text::literal((e["time"].as_i64().unwrap_or(0) / 20).to_string()), n])
}
fn joined(l: impl Iterator<Item = mod_api::Text>) -> Option<mod_api::Text> { l.reduce(|a, b| say("separator", vec![a, b])) }
fn thing(id: &str) -> mod_api::Text { mod_api::Text::translate(format!("block.{}", id.replace(':', ".")), vec![]) }
/// Qué hace un efecto, con las mismas frases que `getDescription` del original.
fn describe(e: &Value) -> Option<mod_api::Text> {
    use mod_api::Text;
    let kind = short(e["type"].as_str().or(e.as_str())?);
    let num = |v: f64| Text::literal(crate::tooltip::number(v as f32));
    let action = e["action"].as_str().unwrap_or("set");
    let one = |v: &Value| v.as_f64().unwrap_or_else(|| v["flat"].as_f64().unwrap_or(0.0) + v["each_level"].as_f64().unwrap_or(0.0));
    Some(match kind {
        "conditional" | "offset" => return describe(&e["effect"]),
        "scaling" => return describe(&e["effects"].as_array()?.last()?["effect"]),
        "alternatives" => return describe(e["effects"].as_array()?.first()?),
        "sequence" => return joined(e["effects"].as_array()?.iter().filter_map(describe)),
        "mob_effect" | "area_mob_effect" => effect_name(e, action),
        "mob_effect_cloud" => say(kind, vec![joined(e["effects"].as_array()?.iter().map(|x| effect_name(x, "set")))?]),
        "damage" => match e["damage_type"]["melee"].as_str() {
            Some(t) => say(&format!("damage.tconstruct.fluid.{}", short(t).trim_start_matches("fluid_").trim_end_matches("_melee")), vec![num(e["damage"].as_f64()?)]),
            None => say("damage", vec![num(e["damage"].as_f64()?)]),
        },
        "fire" => say(&format!("fire.{action}"), vec![num(e["time"].as_f64()?)]),
        "freeze" => say(&format!("freeze.{action}"), vec![num((e["time"].as_f64()? / 20.0).trunc())]),
        "restore_hunger" => say(kind, vec![num(e["hunger"].as_f64()?)]),
        "remove_effect" => say(kind, vec![Text::translate(format!("effect.{}", e["effect"].as_str()?.replace(':', ".")), vec![])]),
        "add_breath" => { let a = e["amount"].as_f64()?; say(if a >= 0.0 { "add_breath.add" } else { "add_breath.subtract" }, vec![num(a.abs() / 30.0)]) }
        "award_stat" => { let a = e["amount"].as_f64()?; say(if a >= 0.0 { "award_stat.add" } else { "award_stat.subtract" }, vec![Text::literal(format!("{} min", (a.abs() / 1200.0).round())), Text::translate(format!("stat.{}", e["stat"].as_str()?.replace(':', ".")), vec![])]) }
        "push_entity" => say(if one(&e["each_level"]) + one(&e["flat"]) >= 0.0 { "push_entity.push" } else { "push_entity.pull" }, vec![]),
        "move_block" => say(if e["push"] == true { "move_block.push" } else { "move_block.pull" }, vec![]),
        "place_block" => match e["block"].as_str() { Some(b) => say(kind, vec![thing(b)]), None => say("place_block.held", vec![]) },
        "set_block" => say(kind, vec![thing(e["block"].as_str().or(e["block"]["block"].as_str())?)]),
        "break_block" => {
            let hard = e["hardness"].as_f64().filter(|h| *h != 0.0);
            let ench = joined(e["enchantments"].as_object().into_iter().flatten().map(|(k, l)| {
                let n = Text::translate(format!("enchantment.{}", k.replace(':', ".")), vec![]);
                if k.ends_with("silk_touch") { n } else { n.append(Text::literal(" ")).append(Text::translate(format!("enchantment.level.{}", l.as_i64().unwrap_or(1)), vec![])) }
            }));
            match (ench, hard) { (None, None) => say(kind, vec![]), (None, Some(h)) => say("break_block.hardness", vec![num(h)]), (Some(e), None) => say("break_block.enchanted", vec![e]), (Some(e), Some(h)) => say("break_block.enchanted.hardness", vec![num(h), e]) }
        }
        "drop_item" => { let i = e["item"].as_str().or(e["item"]["item"].as_str())?; say(kind, vec![Text::translate(format!("item.{}", i.replace(':', ".")), vec![])]) }
        "explosion" => say(kind, vec![num(one(&e["radius"]))]),
        "interact" => return None,
        _ => say(kind, vec![]),
    })
}
/// Las líneas de un líquido sobre una criatura (`entity`) o un bloque (`block`).
pub fn describe_all(name: &str, on: &str) -> Vec<mod_api::Text> {
    ALL[name][format!("{on}_effects")].as_array().into_iter().flatten().filter_map(|e| if short(e["type"].as_str().unwrap_or("")) == "interact" { Some(say(&format!("interact.{on}"), vec![])) } else { describe(e) }).collect()
}
