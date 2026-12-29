//! Lo que hace la armadura sin que nadie pegue: atributos por conjunto, huellas al andar, rebote, saltos extra, disfraces y comida.
use super::*;
use mod_api::{AttributeModifier, AttributeOperation, BlockState, BlockUpdateFlags, Flow, LivingFallEvent, ModifierLifetime};

/// Lo que se recuerda de cada jugador entre ticks.
#[derive(Default)]
struct Me { block: Option<[i32; 3]>, pos: [f64; 3], speed: [f64; 3], bouncy: bool, crouch: bool, gravity: f64, knockback: f64, jump: bool, jumps: i32, air: i32, bonus: HashMap<String, (String, f64)>, disguise: Vec<String>, slung: bool }
static ALL: Mutex<Option<HashMap<u32, Me>>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
pub fn stopped() { *lock(&ALL) = None; }
pub fn forget(id: u32) { if let Some(m) = lock(&ALL).as_mut() { m.remove(&id); } }
fn with<R>(id: u32, f: impl FnOnce(&mut Me) -> R) -> R { f(lock(&ALL).get_or_insert_with(HashMap::new).entry(id).or_default()) }

/// Tras un tirachinas se rebota al caer en vez de hacerse daño.
pub fn sling_bounce(id: u32) { with(id, |m| m.slung = true); }
fn op(s: &str) -> AttributeOperation {
    match s { "multiply_base" => AttributeOperation::AddMultipliedBase, "multiply_total" => AttributeOperation::AddMultipliedTotal, _ => AttributeOperation::AddValue }
}

pub fn tick(host: &mut dyn ServerHost, l: LivingRef, list: &Worn, s: &Snap, f: &Facts) {
    let (e, id) = (l.entity(), l.entity().id());
    let Some(level) = e.level(host) else { return };
    let mut want: HashMap<String, (String, f64, AttributeOperation)> = HashMap::new();
    let mut max: HashMap<String, f32> = HashMap::new();
    let mut disguise = vec![];
    let gold = ARMOR.iter().filter(|slot| match list.iter().find(|x| x.0 == **slot) {
        Some((_, g)) => g.built.flags.contains_key("tconstruct:piglin_neutral"),
        None => l.with_equipment(host, **slot, |s| s.project()).flatten().and_then(|s| s.item().id(host)).is_some_and(|i| f.has(i, "minecraft:piglin_safe_armor")),
    }).count() as f32;
    let at = [s.pos[0], s.pos[1] + 0.5, s.pos[2]].map(|v| v.floor() as i32);
    let mut edible = false;
    for (slot, g) in list {
        let worn = ARMOR.contains(slot);
        for m in g.modules(f) {
            let attr = || stack::attribute(m.text("attribute"));
            match m.kind {
                "max_armor_attribute" if worn || m.json["held_tag"].as_str().is_some_and(|t| f.has(&g.item, t)) => {
                    let top = max.entry(m.id.to_owned()).or_default();
                    if m.level > *top { *top = m.level; want.insert(m.id.to_owned(), (attr(), f64::from(formula::leveling(m.json, m.level)), op(m.text("operation")))); }
                }
                "golden_attribute" if worn => { want.insert(m.id.to_owned(), (attr(), f64::from(formula::leveling(m.json, gold)), op(m.text("operation")))); }
                "lightspeed_attribute" if *slot == EquipmentSlot::Feet => {
                    let bright = level.brightness(host, LightLayer::Block, at).unwrap_or(0) - m.json["min_light"].as_i64().unwrap_or(0) as i32;
                    if bright > 0 && s.ground { want.insert(m.id.to_owned(), (attr(), f64::from(bright) * m.json["per_level"].as_f64().unwrap_or(0.0) * f64::from(m.level), op(m.text("operation")))); }
                }
                "soulspeed" if *slot == EquipmentSlot::Feet => {
                    let under = level.block_state(host, [s.pos[0], s.pos[1] - 0.2, s.pos[2]].map(|v| v.floor() as i32)).and_then(|b| b.block().id(host).map(|i| f.block(i, "minecraft:soul_speed_blocks"))).unwrap_or(false);
                    if under { want.insert(m.id.to_owned(), ("minecraft:movement_speed".into(), 0.03 * (1.0 + 0.35 * f64::from(m.level)), AttributeOperation::AddValue)); want.insert(format!("{}_grip", m.id), ("minecraft:movement_efficiency".into(), 1.0, AttributeOperation::AddValue)); }
                }
                "mob_disguise" if *slot == EquipmentSlot::Head => disguise.push(m.text("entity").to_owned()),
                "edible" if worn => edible = true,
                _ => {}
            }
        }
    }
    let _ = edible;
    let value = |h: &dyn Host, a: &str, d: f64| l.attribute_value(h, a).unwrap_or(d);
    let (bouncy, knockback, gravity) = (value(host, "tconstruct:bouncy", 0.0) >= 1.0, value(host, "tconstruct:knockback_multiplier", 1.0), value(host, "minecraft:gravity", 0.08));
    let (old, walked) = with(id, |me| {
        let walked = me.block.is_some_and(|b| b != at);
        if me.block.is_some() { me.speed = [0, 1, 2].map(|i| s.pos[i] - me.pos[i]); }
        (me.block, me.pos, me.crouch, me.bouncy, me.knockback, me.gravity, me.disguise) = (Some(at), s.pos, s.crouch, bouncy, knockback, gravity, disguise);
        if s.ground || s.in_water || s.climbing { me.jumps = 0; me.air = 0; } else { me.air += 1; }
        (std::mem::take(&mut me.bonus), walked)
    });
    // atributos: solo se toca lo que cambió
    for (n, (a, v)) in &old { if want.get(n).is_none_or(|w| w.0 != *a || w.1 != *v) && let Ok(i) = Identifier::parse(&format!("tconstruct:worn/{}", short(n))) { l.remove_attribute_modifier(host, a, &i); } }
    for (n, (a, v, o)) in &want {
        if old.get(n).is_none_or(|x| x.0 != *a || x.1 != *v) && let Ok(i) = Identifier::parse(&format!("tconstruct:worn/{}", short(n))) { l.replace_attribute_modifier(host, a, AttributeModifier::new(i, *v, *o), ModifierLifetime::Transient); }
    }
    let shrunk = old.values().any(|x| x.0 == "minecraft:max_health");
    with(id, |me| me.bonus = want.into_iter().map(|(n, w)| (n, (w.0, w.1))).collect());
    if shrunk && let (Some(h), Some(m)) = (l.health(host), l.max_health(host)) && h > m { l.set_health(host, m); }
    if walked && s.ground && let Some((_, g)) = list.iter().find(|x| x.0 == EquipmentSlot::Feet) { walk(host, l, level, g, s, f); }
}

/// Las botas dejan huella alrededor.
fn walk(host: &mut dyn ServerHost, l: LivingRef, level: LevelRef, g: &Gear, s: &Snap, f: &Facts) {
    let expanded = g.built.flags.get("tconstruct:expanded").copied().unwrap_or(0) as f32;
    let center = [s.pos[0], s.pos[1] + 0.5, s.pos[2]].map(|v| v.floor() as i32);
    let hurt = |h: &mut dyn ServerHost, n: i32, id: &str| { wear::damage(h, l, EquipmentSlot::Feet, n, id); };
    for m in g.modules(f) {
        if m.kind == "lightspeed_attribute" {
            let bright = level.brightness(host, LightLayer::Block, center).unwrap_or(0) - m.json["min_light"].as_i64().unwrap_or(0) as i32;
            if chance(m.json["damage_chance"].as_f64().unwrap_or(0.0) as f32 * bright.max(0) as f32) { hurt(host, 1, m.id); }
            continue;
        }
        if !["fire_walker", "glow_walker", "replace_fluid", "cover_ground", "tool_action_walk_transform"].contains(&m.kind) { continue; }
        let reach = m.leveled("radius", m.level + expanded, 0.0).min(16.0);
        let r = reach.floor() as i32;
        'area: for x in -r..=r { for z in -r..=r {
            let at = [center[0] + x, center[1], center[2] + z];
            let d: f64 = (0..3).map(|i| (f64::from(at[i]) + 0.5 - s.pos[i]).powi(2)).sum();
            if d >= f64::from(reach * reach) { continue; }
            let Some(here) = level.block_state(host, at) else { continue };
            let empty = host.block_states().is_air(here).unwrap_or(false);
            let low = [at[0], at[1] - 1, at[2]];
            let Some(ground) = level.block_state(host, low) else { continue };
            let full = host.block_states().collision_is_full_block(ground).unwrap_or(false);
            let put = |h: &mut dyn ServerHost, at: [i32; 3], id: &str| -> bool {
                let Some(b) = h.block_key(id).and_then(|b| BlockState::of(&h.block_states(), b, &[]).ok()) else { return false };
                level.set_block(h, at, b, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) == Ok(true)
            };
            match m.kind {
                "fire_walker" if empty && full => {
                    let soul = ground.block().id(host).is_some_and(|b| f.block(b, "minecraft:soul_fire_base_blocks"));
                    if put(host, at, if soul { "minecraft:soul_fire" } else { "minecraft:fire" }) {
                        level.play_sound(host, "minecraft:item.flintandsteel.use", at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.8 + random() * 0.4, None);
                        hurt(host, 1, m.id);
                    }
                }
                "glow_walker" if empty && full && level.brightness(host, LightLayer::Block, at).unwrap_or(15) < m.json["min_light"].as_i64().unwrap_or(3) as i32 => {
                    if put(host, at, "tconstruct:glow") { hurt(host, m.json["tool_damage"].as_i64().unwrap_or(5) as i32, m.id); break 'area; }
                }
                "cover_ground" if empty && full && !ground.block().id(host).is_some_and(|b| f.block(b, "minecraft:snow_layer_cannot_survive_on")) => { put(host, at, m.text("block")); }
                "replace_fluid" if empty => for r in m.json["replace"].as_array().into_iter().flatten() {
                    let t = &r["target"];
                    if ground.block().id(host) != t["block"].as_str() { continue; }
                    let states = host.block_states();
                    if !t["properties"].as_object().is_none_or(|p| p.iter().all(|(k, v)| ground.property(&states, k).ok().flatten() == v.as_str())) { continue; }
                    if let Some(id) = r["block"].as_str() && put(host, low, id) && let Some(b) = host.block_key(id) { level.schedule_block_tick(host, low, b, 60 + random_int(61) as i32, mod_api::TickPriority::Normal); break; }
                },
                "tool_action_walk_transform" if host.block_states().replaceable(here).unwrap_or(false) => {
                    let vanilla = if m.text("tool_action") == "till" { "minecraft:iron_hoe" } else { "minecraft:iron_shovel" };
                    let Some(tool) = Identifier::parse(vanilla).ok().and_then(|i| host.item_key(&i)).map(ItemStack::of) else { continue };
                    let Some(p) = l.player(host) else { continue };
                    let Some(t) = level.block_transform(host, p, mod_api::Hand::Main, &tool, low, mining::hit(low, [0, 1, 0])) else { continue };
                    let _ = level.set_block(host, low, t.state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
                    if !empty { let _ = level.destroy_block(host, at, true, None, None, false); }
                    level.play_sound(host, m.text("sound"), low.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None);
                    hurt(host, 1, m.id);
                }
                _ => {}
            }
            if gear(host, l, EquipmentSlot::Feet).is_none() { return; }
        } }
    }
}

/// Al caer, las botas de limo devuelven la velocidad.
pub fn fall(event: &mut LivingFallEvent<'_>) -> Flow {
    let id = event.entity;
    let Some((crouch, speed, gravity)) = lock(&ALL).as_ref().and_then(|m| m.get(&id)).filter(|m| m.bouncy || m.slung).map(|m| (m.crouch, m.speed, m.gravity)) else { return Flow::Continue };
    with(id, |m| m.slung = false);
    if event.distance < 3.0 { return Flow::Continue; }
    if crouch { event.multiplier = 0.5; return Flow::Continue; }
    event.multiplier = 0.0;
    let v = [speed[0] / 0.975, (event.distance * gravity).sqrt(), speed[2] / 0.975];
    later(move |h| if let Some(e) = h.entity(id) {
        let _ = e.set_delta_movement(h, v);
        let _ = e.sync_velocity(h);
        sound(h, e, "tconstruct:slimy_bounce", 1.0);
    });
    Flow::Cancel
}
pub fn crouching(id: u32) -> bool { lock(&ALL).as_ref().and_then(|m| m.get(&id)).is_some_and(|m| m.crouch) }
pub fn knockback(entity: i32, strength: &mut f32) { if let Some(k) = lock(&ALL).as_ref().and_then(|m| m.get(&(entity as u32))).map(|m| m.knockback) { *strength *= k as f32; } }
pub fn visibility(host: &dyn Host, event: &mut mod_api::LivingVisibilityEvent) {
    let Some(d) = lock(&ALL).as_ref().and_then(|m| m.get(&event.entity.entity().id())).filter(|m| !m.disguise.is_empty()).map(|m| m.disguise.clone()) else { return };
    if let Some(k) = event.looking.and_then(|e| e.kind(host)) && let Some(f) = known_facts() && d.iter().any(|x| f.kind(x) == Some(k)) { event.visibility /= 2.0; }
}
/// Pulsar salto en el aire gasta uno de los saltos extra.
pub fn input(host: &mut dyn ServerHost, player: u128, flags: i32) {
    let Some(l) = host.player(player).and_then(|p| body(host, p)) else { return };
    let (e, jump) = (l.entity(), flags & 16 != 0);
    let pressed = with(e.id(), |me| !std::mem::replace(&mut me.jump, jump)) && jump;
    if !pressed { return; }
    let extra = l.attribute_value(host, "tconstruct:jump_count").unwrap_or(1.0).floor() as i32 - 1;
    if extra <= 0 || e.on_ground(host) != Some(false) || l.is_climbing(host) == Some(true) || e.is_in_water(host) == Some(true) { return; }
    // el aviso de la tecla puede llegar con el salto normal ya empezado
    let Some((used, speed, air)) = lock(&ALL).as_ref().and_then(|m| m.get(&e.id())).map(|m| (m.jumps, m.speed, m.air)) else { return };
    if used >= extra || air < 3 { return; }
    with(e.id(), |me| me.jumps += 1);
    let boost = facts(host).effect("minecraft:jump_boost").and_then(|k| l.effect(host, k)).map_or(0.0, |x| 0.1 * f64::from(x.amplifier + 1));
    let up = l.attribute_value(host, "minecraft:jump_strength").unwrap_or(0.42) + boost;
    let _ = e.set_delta_movement(host, [speed[0], up, speed[2]]);
    let _ = e.sync_velocity(host);
    let _ = e.reset_fall_distance(host);
    sound(host, e, "tconstruct:extra_jump", 0.5);
}
/// Los multiplicadores de duración vuelven a poner el efecto con el tiempo cambiado.
pub fn effect_added(host: &mut dyn ServerHost, l: LivingRef, new: &ActiveEffect) {
    if new.duration <= 0 || BUSY.load(Ordering::Relaxed) || l.player(host).is_none() { return; }
    let good = new.id.id(host).map(str::to_owned).is_some_and(|i| GOOD.contains(&short_any(&i)));
    let v = l.attribute_value(host, if good { "tconstruct:good_effect_duration_multiplier" } else { "tconstruct:bad_effect_duration_multiplier" }).unwrap_or(1.0);
    if (v - 1.0).abs() < 1e-6 { return; }
    let mut e = new.clone();
    e.duration = ((f64::from(new.duration) * v) as i32).max(1);
    later(move |h| {
        BUSY.store(true, Ordering::Relaxed);
        l.remove_effect(h, e.id);
        l.add_effect(h, &e);
        BUSY.store(false, Ordering::Relaxed);
    });
}
fn short_any(s: &str) -> &str { s.split(':').next_back().unwrap_or(s) }
const GOOD: &[&str] = &["speed", "haste", "strength", "jump_boost", "regeneration", "resistance", "fire_resistance", "water_breathing", "invisibility", "night_vision", "health_boost", "absorption", "saturation", "luck", "slow_falling", "conduit_power", "dolphins_grace", "hero_of_the_village", "experienced", "bouncy", "repulsive", "magnetic", "double_jump", "calcified", "momentum_armor", "momentum_harvest", "momentum_ranged", "insatiable_melee", "insatiable_ranged", "insatiable_armor"];

/// Experiencia de criaturas y bloques.
pub fn experience(host: &dyn Host, player: u128, amount: i32, mob: Option<u32>) -> i32 {
    let Some(l) = host.player(player).and_then(|p| body(host, p)) else { return amount };
    let f = facts(host);
    let held = gear(host, l, EquipmentSlot::MainHand).map_or(0.0, |g| g.of_kind(&f, "volatile_float").filter(|m| m.text("flag") == "tconstruct:experience").map(|m| f64::from(formula::leveling(m.json, m.level))).sum::<f64>());
    let own = l.attribute_value(host, "tconstruct:experience_multiplier").unwrap_or(1.0);
    let blessed = mob.and_then(|e| host.entity(e)).and_then(|e| host.living(e)).and_then(|m| f.effect("tconstruct:experienced").and_then(|k| m.effect(host, k))).map_or(0.0, |e| f64::from(e.amplifier + 1));
    (f64::from(amount) * (own + held + blessed)) as i32
}

/// Comerse la herramienta: quita durabilidad en vez de gastar el objeto.
pub fn eaten(host: &mut dyn ServerHost, l: LivingRef, slot: EquipmentSlot) {
    let Some(g) = gear(host, l, slot) else { return };
    let f = facts(host);
    for m in g.modules(&f) {
        match m.kind {
            "edible_consume_durability" => { let n = m.leveled("durability_usage", m.level, 0.0) as i32; wear::damage(host, l, slot, n, m.id); }
            "slurping" => fluids::drink(host, l, slot, m.leveled("strength", m.level, m.level)),
            "edible_mob_effect" => module_effect(host, &m, &f, m.level, l),
            "edible_remove_effect" => if let Some(k) = f.effect(m.text("effect")).or_else(|| host.effect_key(m.text("effect"))) { l.remove_effect(host, k); },
            "edible_cure_random_effect" => {
                let mut all = vec![];
                let _ = l.visit_effects(host, &mut |e: ActiveEffect| { all.push(e.id); std::ops::ControlFlow::Continue(()) });
                if !all.is_empty() { l.remove_effect(host, all[random_int(all.len() as i64) as usize]); }
            }
            _ => {}
        }
    }
}
