//! Armadura puesta: bloquear, devolver y reducir daño, y lo que hace cada pocos ticks.
use super::*;
use mod_api::{Flow, HitHost, LivingDamagePreEvent, LivingEquipmentChangeEvent, LivingIncomingDamageEvent, Reduction};

static SNAPS: Mutex<Option<HashMap<u32, Snap>>> = Mutex::new(None);
pub fn stopped() { *lock(&SNAPS) = None; }
fn snap_of(id: u32) -> Option<Snap> { lock(&SNAPS).as_ref().and_then(|m| m.get(&id).cloned()) }
/// Módulos que miran cómo está quien ataca.
const WATCH: &[&str] = &["airborn", "tempered_protection", "shock", "scorch_protection", "stalwart"];

/// Los que cuentan como armadura: piezas puestas, y escudos en la mano.
fn valid(slot: EquipmentSlot, g: &Gear, f: &Facts) -> bool { if ARMOR.contains(&slot) { g.has(f, "armor") } else { g.has(f, "armor/held") } }
pub fn armor(id: u32, f: &Facts) -> Worn { worn(id).into_iter().filter(|(s, g)| valid(*s, g, f)).collect() }

pub fn equipment(host: &mut dyn ServerHost, event: &LivingEquipmentChangeEvent<'_>) {
    let id = event.entity.entity().id();
    let old = worn(id).into_iter().find(|e| e.0 == event.slot).map(|e| e.1);
    let new = event.to.as_ref().and_then(|v| v.project()).and_then(|s| Gear::of(host, &s));
    if old.is_none() && new.is_none() { return; }
    set_worn(id, event.slot, new.clone());
    if let (Some(a), Some(b)) = (&old, &new) && b.item == a.item && b.tool.materials == a.tool.materials { return; }
    let (l, f) = (event.entity, facts(host));
    let bonus = |g: &Gear| g.of_kind(&f, "update_health").filter(|m| m.json["slots"].as_array().is_some_and(|a| a.iter().any(|s| s == slot_name(event.slot)))).fold((false, 0.0), |b, m| (true, b.1 + m.leveled("bonus", m.level, 0.0)));
    for (g, sign) in new.iter().map(|g| (g, 1.0)).chain(old.iter().map(|g| (g, -1.0))) {
        let (any, b) = bonus(g);
        if any { later(move |h| extra::health(h, l, b * sign)); }
    }
    let Some(g) = old else { return };
    if !valid(event.slot, &g, &f) { return; }
    for m in g.modules(&f) {
        match m.kind {
            "clear_effect_on_unequip" => { let e = m.text("effect").to_owned(); later(move |h| if let Some(k) = h.effect_key(&e) { l.remove_effect(h, k); }); }
            "damage_on_unequip" => { let (d, t) = (m.json["damage"].as_f64().unwrap_or(1.0) as f32, m.text("damage_type").to_owned()); later(move |h| { hurt_secondary(h, l.entity(), &t, d, None); }); }
            "reduce_effect_on_unequip" => { let (c, n) = (m.text("category").to_owned(), m.leveled("percent", m.level, 0.0)); later(move |h| extra::shorten(h, l, &c, n)); }
            _ => {}
        }
    }
}
fn slot_name(s: EquipmentSlot) -> &'static str {
    match s { EquipmentSlot::Head => "head", EquipmentSlot::Chest => "chest", EquipmentSlot::Legs => "legs", EquipmentSlot::Feet => "feet", EquipmentSlot::OffHand => "offhand", _ => "mainhand" }
}

// ------------------------------------------------------------------ recibir un golpe
/// Ranura con la que se está bloqueando: ahí los contraataques valen el doble.
fn boosted(slot: EquipmentSlot, level: f32, s: &Snap) -> f32 { if s.blocking == Some(slot) { level * 2.0 } else { level } }

pub fn incoming(level: &mut dyn HitHost, event: &mut LivingIncomingDamageEvent<'_>) -> Flow {
    let Some(f) = known_facts() else { return Flow::Continue };
    let id = event.entity as u32;
    let src = Source { ty: event.source.damage_type.to_owned(), causing: event.source.causing, direct: event.source.direct };
    let list = armor(id, &f);
    // agacharse al pegar, y los efectos que abren la guardia
    let mut scale = 1.0;
    if let Some(v) = level.causing().filter(|v| worn::crouching(v.id())) { scale *= v.attribute_value("tconstruct:crouch_damage_multiplier").unwrap_or(1.0) as f32; }
    if let Some(v) = level.victim() {
        let s = Snap::during(None, v);
        for (tag, effect) in [("tconstruct:protection/fire", "tconstruct:conductive"), ("tconstruct:protection/magic", "tconstruct:venom")] { if f.damage(&src.ty, tag) { scale *= 2f32.powi(s.effect(&f, effect)); } }
    }
    if scale != 1.0 { let d = event.container.new_damage() * scale; let _ = event.container.set_new_damage(d); }
    let foe = (src.causing != 0 && src.causing != event.entity).then(|| level.causing().map(|v| (v.entity(), Snap::during(snap_of(src.causing as u32), v)))).flatten();
    if list.is_empty() {
        attacker_armor(&src, &f, event);
        return Flow::Continue;
    }
    let Some(victim) = level.victim() else { return Flow::Continue };
    let me = Snap::during(snap_of(id), victim);
    let cap = victim.attribute_value("tconstruct:protection_cap").unwrap_or(0.8) as f32 * 25.0;
    let who = victim.entity();
    let from = foe.as_ref().map(|e| &e.1);
    let cx = |g| Cx { gear: g, f: &f, holder: Some(&me), attacker: from, target: Some(&me), block: None };

    // inmunidades
    for (_, g) in &list { for m in g.of_kind(&f, "block_damage") { if src.is(m.json.get("damage_source"), &f, from) { return Flow::Cancel; } } }
    let mut amount = event.container.new_damage();
    counters(&list, &f, &src, foe.as_ref(), &me, who, amount);
    // armaduras que mojan a quien pega o a quien las lleva
    if !src.can_protect(&f) || src.causing == event.entity { } else {
        for (slot, g) in &list {
            for (name, own) in [("bursting", false), ("wetting", true)] {
                let l = boosted(*slot, g.level(name), &me);
                if l <= 0.0 || !chance(0.25 * l) || (!own && (src.causing == 0 || src.causing != src.direct)) { continue; }
                let Some(on) = (if own { Some(who) } else { foe.as_ref().map(|e| e.0) }) else { continue };
                let (slot, me) = (*slot, who);
                later(move |h| if let Some(l) = h.living(me) { fluids::soak(h, l, slot, on); });
            }
        }
    }
    attacker_armor(&src, &f, event);

    // lo que cambia el daño antes de la protección
    let bypass = f.damage(&src.ty, "minecraft:bypasses_invulnerability");
    for (slot, g) in &list {
        for m in g.modules(&f) {
            match m.kind {
                "teleport_dodge" => if src.is(m.json.get("damage_source"), &f, from) && me.effect(&f, "tconstruct:enderference") == 0 && chance(m.leveled("chance", m.level, 0.0)) {
                    let (slot, used, wait, cause) = (*slot, amount as i32, m.leveled("cooldown", m.level, 200.0) as i32, m.id.to_owned());
                    later(move |h| if let Some(l) = h.living(who) && random_teleport(h, l, 16, 16) {
                        give_effect(h, l, "tconstruct:enderference", wait, 0);
                        wear::damage(h, l, slot, used, &cause);
                    });
                    return Flow::Cancel;
                },
                "damage_to_capacity" => if src.is(m.json.get("source"), &f, from) {
                    let mult = m.leveled("multiplier", m.level, 1.0);
                    let added = wear::change(id, *slot, g, m.json["owner"].as_str().unwrap_or(m.id), (amount * mult).ceil() as i64);
                    if m.json["reduce_damage"] == true && mult > 0.0 { amount = (amount - added as f32 / mult).max(0.0); }
                },
                "recurrent_protection" if !bypass && slot_in_charge(&list, *slot, m.id) => {
                    let level: f32 = list.iter().map(|e| e.1.level(m.id)).sum();
                    amount = (amount - me.effect(&f, "tconstruct:momentum_armor") as f32).max(0.0);
                    let reduction = (m.leveled("percent", level, 0.5) * amount) as i32;
                    if reduction > 0 { let t = (100.0 * level) as i32; later(move |h| if let Some(l) = h.living(who) { give_effect(h, l, "tconstruct:momentum_armor", t, reduction - 1); }); }
                }
                "kinetic" if src.causing != 0 && slot_in_charge(&list, *slot, m.id) => {
                    let level = list.iter().map(|e| e.1.level(m.id)).sum::<f32>() as i32;
                    let now = me.effect(&f, "tconstruct:insatiable_armor");
                    later(move |h| if let Some(l) = h.living(who) { give_effect(h, l, "tconstruct:insatiable_armor", 200, now.min(level - 1)); });
                }
                "smelting" => { let (slot, amount) = (*slot, amount); later(move |h| if let Some(l) = h.living(who) { extra::cook(h, l, slot, amount); }); }
                "restore_lost_health" => if amount > 0.0 && chance(m.leveled("chance", m.level, 0.0)) {
                    let heal = (m.leveled("percentage", m.level, 0.0) * amount) as i32;
                    let amp = (m.leveled("effect_level", m.level, 1.0) as i32 - 1).clamp(0, 5);
                    if heal > 0 {
                        let (slot, used, cause) = (*slot, m.leveled("durability_usage", m.level, 0.0) as i32, m.id.to_owned());
                        later(move |h| if let Some(l) = h.living(who) { give_effect(h, l, "minecraft:regeneration", heal * (50 >> amp), amp); wear::damage(h, l, slot, used, &cause); });
                    }
                },
                _ => {}
            }
        }
    }
    let _ = event.container.set_new_damage(amount);

    // protección: se suma a la de los encantamientos, en su mismo paso
    let mut add = 0.0;
    for (slot, g) in &list {
        for m in g.modules(&f) {
            match m.kind {
                "protection" => if src.is(m.json.get("damage_source"), &f, from) && entity_is(m.json.get("wearing_entity"), Some(&me), &f) && entity_is(m.json.get("attacker"), from, &f) { add = cx(g).value(&m, add, "armor", "protection"); },
                "depth_protection" => if src.is(m.json.get("damage_source"), &f, from) {
                    let (y, base, neutral) = (me.pos[1] as f32, m.json["baseline_height"].as_f64().unwrap_or(64.0) as f32, m.json["neutral_range"].as_f64().unwrap_or(32.0) as f32);
                    let scale = if y < base { ((base - y) / base).min(2.0) } else if y > base + neutral { ((base + neutral - y) / base).max(-1.0) } else { 0.0 };
                    add += formula::leveling(m.json, m.level) * scale;
                },
                "overshield" => if src.can_protect(&f) {
                    let want = m.leveled("consumed", m.level, 0.0);
                    let used = -wear::change(id, *slot, g, "tconstruct:overslime", -(want as i64)) as f32;
                    if want > 0.0 { add += m.leveled("protection", m.level, 0.0) * used / want; }
                },
                "flame_barrier" => if src.can_protect(&f) && me.fire_ticks > 0 { add += formula::leveling(m.json, m.level); },
                _ => {}
            }
        }
    }
    if add != 0.0 {
        event.container.add_reduction_modifier(Reduction::Enchantments, move |c, r| {
            let d = c.new_damage();
            if d <= 0.0 { return r; }
            d * (25.0 * r / d + add).clamp(-20.0, cap) / 25.0
        });
    }
    Flow::Continue
}
/// Cuando varias piezas llevan lo mismo, solo una responde.
fn slot_in_charge(list: &Worn, slot: EquipmentSlot, id: &str) -> bool { list.iter().find(|e| e.1.level(id) > 0.0).is_some_and(|e| e.0 == slot) }

/// La armadura de quien pega también puede dejar efectos.
fn attacker_armor(src: &Source, f: &Facts, event: &LivingIncomingDamageEvent<'_>) {
    if src.causing == 0 || src.causing == event.entity { return; }
    let on = event.entity as u32;
    for (_, g) in armor(src.causing as u32, f) {
        for m in g.of_kind(f, "armor_attack_mob_effect") {
            if !src.is(m.json.get("damage_source"), f, None) || !chance(m.leveled("chance", m.level, 1.0)) { continue; }
            let (json, id, level) = (m.json.clone(), m.id.to_owned(), m.level);
            later(move |h| if let Some(l) = h.entity(on).and_then(|e| h.living(e)) { let f = facts(h); module_effect(h, &Module { id: &id, level, kind: "", json: &json }, &f, level, l); });
        }
    }
}

fn counters(list: &Worn, f: &Facts, src: &Source, foe: Option<&(EntityRef, Snap)>, me: &Snap, who: EntityRef, _amount: f32) {
    let direct = src.causing != 0 && src.ty != "minecraft:thorns";
    let from = foe.map(|e| &e.1);
    let Some((enemy, _)) = foe else { return };
    let enemy = *enemy;
    let mut bounce: Option<f32> = None;
    for (slot, g) in list {
        let slot = *slot;
        for m in g.modules(f) {
            let kind = m.kind;
            let counter = matches!(kind, "thorns" | "fiery_counter" | "freezing_counter" | "counter_mob_effect" | "knockback_counter" | "enderclearance") || kind == "mob_effect";
            if !counter || (!direct && m.json["direct_damage"] != "always") { continue; }
            if !src.is(m.json.get("damage_source"), f, from) || !entity_is(m.json.get("defender"), Some(me), f) || !entity_is(m.json.get("attacker"), from, f) { continue; }
            if (kind == "mob_effect" || kind == "enderclearance") && !g.has(f, "armor") { continue; }
            let level = boosted(slot, m.level, me);
            if !chance(m.leveled("chance", level, 0.15 * level)) { continue; }
            let value = |c: &str, r: &str| m.leveled(c, level, 0.0) + random() * m.leveled(r, level, 0.0);
            let used = m.json["durability_usage"].as_i64().unwrap_or(if kind == "enderclearance" { 0 } else { 1 }) as i32;
            let cause = m.id.to_owned();
            match kind {
                "thorns" => {
                    let (d, t) = (value("constant_damage", "random_damage"), m.text("damage_type").to_owned());
                    later(move |h| { let _ = enemy.hurt(h, &t, d, Some(who), Some(who)); });
                }
                "fiery_counter" => { if from.is_some_and(|s| s.fire_immune) { continue; } let t = value("constant_seconds", "random_seconds").round() as i32 * 20; later(move |h| { enemy.set_remaining_fire_ticks(h, t); }); }
                "freezing_counter" => {
                    let t = (value("constant_seconds", "random_seconds") * 40.0) as i32;
                    later(move |h| if h.living(enemy).and_then(|l| l.can_freeze(h)).unwrap_or(false) { let n = enemy.ticks_frozen(h).unwrap_or(0).max(140) + t; enemy.set_ticks_frozen(h, n); enemy.set_remaining_fire_ticks(h, 0); });
                }
                "knockback_counter" => { let v = value("flat_knockback", "random_knockback"); bounce = Some(bounce.unwrap_or(0.0).max(v)); }
                "enderclearance" => { let d = m.leveled("diameter", level, 16.0) as i64; later(move |h| if let Some(l) = h.living(enemy) { random_teleport(h, l, d, 16); }); }
                _ => {
                    let on = if m.json["target_self"] == true { who } else { enemy };
                    let json = m.json.clone();
                    let id = cause.clone();
                    later(move |h| if let Some(l) = h.living(on) { let f = facts(h); module_effect(h, &Module { id: &id, level, kind: "", json: &json }, &f, level, l); });
                }
            }
            if used > 0 { later(move |h| if let Some(l) = h.living(who) { wear::damage(h, l, slot, used, &cause); }); }
        }
        // hemorragia de las piezas con «lacerating»
        let n = boosted(slot, g.level("lacerating"), me);
        if n > 0.0 && direct && chance(0.25) {
            later(move |h| if let Some(l) = h.living(enemy) { let f = facts(h); melee::bleeding(h, l, &f, (n * 40.0) as i32, 0); if let Some(l) = h.living(who) { wear::damage(h, l, slot, 1, "tconstruct:lacerating"); } });
        }
    }
    if let Some(v) = bounce && v > 0.0 && let Some(s) = from {
        let yaw = s.yaw;
        later(move |h| if let Some(l) = h.living(enemy) { knock(h, l, v, yaw, false); });
    }
}

/// Tras la protección: los que limitan el daño final.
pub fn before_damage(level: &mut dyn HitHost, event: &mut LivingDamagePreEvent<'_>) {
    let Some(f) = known_facts() else { return };
    let id = event.entity as u32;
    let list = armor(id, &f);
    if list.is_empty() { return; }
    let Some(v) = level.victim() else { return };
    let me = Snap::during(snap_of(id), v);
    let src = Source { ty: event.source.damage_type.to_owned(), causing: event.source.causing, direct: event.source.direct };
    let mut d = event.container.new_damage();
    for (_, g) in &list {
        for m in g.of_kind(&f, "adjust_damage") {
            if !src.is(m.json.get("damage_source"), &f, None) || !entity_is(m.json.get("holder"), Some(&me), &f) { continue; }
            d = Cx { gear: g, f: &f, holder: Some(&me), attacker: None, target: Some(&me), block: None }.value(&m, d, "armor", "protection");
        }
    }
    if d != event.container.new_damage() { let _ = event.container.set_new_damage(d.max(0.0)); }
}

pub fn immune(host: &dyn Host, l: LivingRef, effect: mod_api::EffectKey) -> bool {
    let f = facts(host);
    armor(l.entity().id(), &f).iter().any(|(_, g)| g.of_kind(&f, "effect_immunity").any(|m| f.effect(m.text("effect")) == Some(effect)))
}

// ------------------------------------------------------------------ cada tick
pub fn tick(host: &mut dyn ServerHost, p: PlayerRef) {
    let Some(l) = body(host, p) else { return };
    let id = l.entity().id();
    let list = worn(id);
    let f = facts(host);
    if list.is_empty() { if lock(&SNAPS).as_mut().and_then(|m| m.remove(&id)).is_some() && let Some(s) = Snap::of(host, l) { worn::tick(host, l, &list, &s, &f); } return; }
    let Some(s) = Snap::of(host, l) else { return };
    let (at, level) = (s.pos, l.entity().level(host));
    worn::tick(host, l, &list, &s, &f);
    lock(&SNAPS).get_or_insert_with(HashMap::new).insert(id, s);
    if let Some(level) = level && list.iter().any(|(slot, g)| valid(*slot, g, &f) && g.built.modifiers.iter().any(|m| WATCH.contains(&short(&m.0)))) {
        for e in nearby(host, level, at.map(|v| v - 8.0), at.map(|v| v + 8.0)) {
            if e.id() != id && let Some(x) = host.living(e).and_then(|x| Snap::of(host, x)) { lock(&SNAPS).get_or_insert_with(HashMap::new).insert(e.id(), x); }
        }
    }
    more::tick(host, l, &list, &f);
    more::maps(host, p, l, &f);
    let now = l.entity().tick_count(host).unwrap_or(0);
    for (slot, g) in &list {
        for m in g.modules(&f) {
            match m.kind {
                "overgrowth" if now % 20 == 0 && chance(m.leveled("chance", m.level, 0.0)) => { wear::add_overslime(id, *slot, g, 1.0); }
                _ => {}
            }
        }
    }
}
/// Los datos de las demás criaturas caducan pronto.
pub fn forget_mobs(host: &dyn Host) { if let Some(m) = lock(&SNAPS).as_mut() { m.retain(|id, _| host.entity(*id).is_some_and(|e| e.is_alive(host) == Some(true))); } }
