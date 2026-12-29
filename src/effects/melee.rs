//! Golpes cuerpo a cuerpo de las herramientas (`ToolAttackUtil`).
//!
//! El golpe lo da el juego con los atributos del objeto; aquí se le suma lo que cambian los modificadores y se
//! aplican sus efectos antes y después.
use super::*;
use mod_api::{AttackEntityEvent, CriticalHitEvent, Flow, HitHost, LivingDamagePostEvent, LivingIncomingDamageEvent, SweepAttackEvent, ParticleKey, ParticleOptions};

struct Pending { me: LivingRef, target: u32, slot: EquipmentSlot, gear: Gear, bonus: f32, base: f32, cooldown: f32, critical: f32, knockback: f32, attacker: Snap, victim: Option<Snap>, hit: bool }
/// Partículas de los golpes, con la clave que da el juego al registrar.
pub static PARTICLES: std::sync::OnceLock<HashMap<&'static str, ParticleKey>> = std::sync::OnceLock::new();
static NOW: Mutex<Option<HashMap<u32, Pending>>> = Mutex::new(None);
pub fn stopped() { *lock(&NOW) = None; }

pub const CHARGED: f32 = 0.9;

/// La herramienta que pega: la de la mano o, con la mano vacía, el peto.
fn weapon(host: &dyn Host, l: LivingRef, f: &Facts) -> Option<(EquipmentSlot, Gear)> {
    if l.with_equipment(host, EquipmentSlot::MainHand, |_| ()).is_none() {
        return gear(host, l, EquipmentSlot::Chest).filter(|g| g.has(f, "melee/unarmed")).map(|g| (EquipmentSlot::Chest, g));
    }
    gear(host, l, EquipmentSlot::MainHand).filter(|g| g.has(f, "melee")).map(|g| (EquipmentSlot::MainHand, g))
}
/// Daño después de los modificadores.
fn modified(cx: Cx<'_>, base: f32) -> f32 {
    let mut d = base;
    for m in cx.gear.modules(cx.f) {
        match m.kind {
            "conditional_melee_damage" if entity_is(m.json.get("attacker"), cx.attacker, cx.f) && entity_is(m.json.get("target"), cx.target, cx.f) => d = cx.value(&m, d, "attack_damage", "damage"),
            _ => {}
        }
    }
    // modificadores que el original escribe en Java, sin módulos
    let a = cx.attacker;
    let mult = cx.gear.built.multiplier("attack_damage");
    if let Some(a) = a {
        let l = cx.gear.level("insatiable");
        if l > 0.0 { d += a.effect(cx.f, "tconstruct:insatiable_melee") as f32 * l / 2.0 * mult; }
        let l = cx.gear.level("conducting");
        if l > 0.0 && a.fire_ticks > 0 {
            let mut b = (a.fire_ticks as f32 / 200.0).min(1.0);
            if a.effect(cx.f, "minecraft:fire_resistance") > 0 { b /= 2.0; }
            d *= 1.0 + b * l * 0.2;
        }
    }
    d -= 0.5 * cx.gear.level("piercing") * mult;
    d.max(0.0)
}

pub fn attack_entity(host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
    let Some(p) = host.players().acting_player() else { return Flow::Continue };
    let f = facts(host);
    let Some(me) = body(host, p) else { return Flow::Continue };
    let target = EntityRef::new(me.entity().epoch(), event.entity as u32);
    let Some((slot, g)) = weapon(host, me, &f) else { return Flow::Continue };
    let Some(attacker) = Snap::of(host, me) else { return Flow::Continue };
    let on = host.living(target);
    let victim = on.and_then(|l| Snap::of(host, l));
    let base = me.attribute_value(host, "minecraft:attack_damage").unwrap_or(1.0) as f32;
    let cooldown = p.attack_strength_scale(host, 0.5).unwrap_or(1.0);
    let cx = Cx { gear: &g, f: &f, holder: Some(&attacker), attacker: Some(&attacker), target: victim.as_ref(), block: None };
    let bonus = modified(cx, base) - base;
    let mut knockback = 0.0;
    for m in g.modules(&f) {
        match m.kind {
            "knockback" if m.text("allow") != "projectile" && entity_is(m.json.get("entity"), victim.as_ref(), &f) => knockback = cx.value(&m, knockback, "", "knockback"),
            "weapon_mob_effect" if m.json["apply_before_melee"] == true => if let Some(l) = on && cooldown > CHARGED { weapon_effect(host, &m, &f, l); },
            "fiery_attack" => if target.fire_ticks(host).unwrap_or(1) <= 0 { target.set_remaining_fire_ticks(host, 1); },
            "melee_capacity" if m.json["run_before"] == true => capacity(me.entity().id(), slot, &g, &m, 1.0),
            _ => {}
        }
    }
    lock(&NOW).get_or_insert_with(HashMap::new).insert(me.entity().id(), Pending { me, target: target.id(), slot, gear: g, bonus, base, cooldown, critical: 1.0, knockback, attacker, victim, hit: false });
    let id = me.entity().id();
    later(move |_| { if let Some(m) = lock(&NOW).as_mut() { m.remove(&id); } });
    Flow::Continue
}
/// `CapacitySourceModule.apply`: 0 vacía la reserva, lo demás suma o resta.
pub fn capacity(e: u32, slot: EquipmentSlot, g: &Gear, m: &Module<'_>, times: f32) {
    let owner = m.json["owner"].as_str().unwrap_or(m.id);
    let grant = m.leveled("grant", m.level, 0.0) as i64;
    if grant == 0 { wear::change(e, slot, g, owner, i64::from(i32::MIN)); }
    else if grant > 0 && short(owner) == "overslime" { wear::add_overslime(e, slot, g, grant as f32 * times); }
    else { wear::change(e, slot, g, owner, (grant as f32 * times) as i64); }
}
fn weapon_effect(host: &mut dyn ServerHost, m: &Module<'_>, f: &Facts, on: LivingRef) {
    if m.json["hooks"].as_array().is_some_and(|h| !h.iter().any(|x| x == "tconstruct:melee_hit")) || !chance(m.leveled("chance", m.level, 1.0)) { return; }
    module_effect(host, m, f, m.level, on);
}

pub fn critical_hit(host: &mod_api::HostSide<'_>, event: &mut CriticalHitEvent<'_>) {
    let mod_api::HostSide::Server(host) = host else { return };
    let Some(p) = host.players().acting_player() else { return };
    // atributo del mod: cuánto pega de más un crítico
    if event.critical && let Some(v) = body(&**host, p).and_then(|l| l.attribute_value(&**host, "tconstruct:critical_damage")) && (v - 1.5).abs() > 1e-4 { event.damage_multiplier = v as f32; }
    if let Some(x) = lock(&NOW).as_mut().and_then(|m| m.get_mut(&p.entity().id())) { x.critical = if event.critical { event.damage_multiplier } else { 1.0 }; }
}
/// El barrido es de la herramienta, no de la espada de vanilla.
pub fn sweep_attack(host: &mod_api::HostSide<'_>, event: &mut SweepAttackEvent<'_>) -> Flow {
    let mod_api::HostSide::Server(host) = host else { return Flow::Continue };
    let mine = host.players().acting_player().is_some_and(|p| lock(&NOW).as_ref().is_some_and(|m| m.contains_key(&p.entity().id())));
    if mine { event.sweeping = false; }
    Flow::Continue
}
/// Suma el daño de los modificadores al golpe directo.
pub fn incoming(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.source.causing != event.source.direct || event.source.causing == 0 { return; }
    let mut now = lock(&NOW);
    let Some(p) = now.as_mut().and_then(|m| m.get_mut(&(event.source.causing as u32))) else { return };
    if p.hit || p.target != event.entity as u32 || !["minecraft:player_attack", "minecraft:mace_smash", "minecraft:spear"].contains(&event.source.damage_type) { return; }
    p.hit = true;
    let c = 0.2 + p.cooldown * p.cooldown * 0.8;
    let d = (event.container.new_damage() + p.bonus * c).max(0.0);
    let _ = event.container.set_new_damage(d);
}
pub fn damaged(_level: &mut dyn HitHost, event: &LivingDamagePostEvent<'_>) {
    if event.source.causing != event.source.direct { return; }
    let mut now = lock(&NOW);
    let Some(m) = now.as_mut() else { return };
    let id = event.source.causing as u32;
    if m.get(&id).is_none_or(|p| !p.hit || p.target != event.entity as u32) { return; }
    let Some(p) = m.remove(&id) else { return };
    let (dealt, total) = (event.container.health_damage(), event.container.original());
    drop(now);
    later(move |h| after(h, p, dealt, total));
}

/// Lo que pasa tras un golpe que ha hecho daño.
fn after(host: &mut dyn ServerHost, p: Pending, dealt: f32, total: f32) {
    let f = facts(host);
    let me = p.me;
    let from = me.entity();
    let target = EntityRef::new(from.epoch(), p.target);
    let charged = p.cooldown > CHARGED;
    // ataques en área de la herramienta
    area(host, &p, &f, target, total, charged);
    effects(host, &p, &f, target, dealt, false);
    if p.knockback > 0.0 && let Some(l) = host.living(target) { knock(host, l, p.knockback, p.attacker.yaw, true); }
    // herramientas lentas dejan más invulnerabilidad y las rápidas menos
    let time = (20.0 / p.gear.built.stat("attack_speed").max(0.01)).round() as i32;
    if let Some(now) = target.damage_cooldown_time(host) && time < now { target.set_damage_cooldown_time(host, (now + time) / 2); }
    let from = from.id();
    if !p.gear.has(&f, "melee/unarmed") && p.victim.is_some() { wear::damage(host, me, p.slot, if p.gear.has(&f, "melee/primary") { 1 } else { 2 }, ""); }
    let _ = from;
}
fn effects(host: &mut dyn ServerHost, p: &Pending, f: &Facts, target: EntityRef, dealt: f32, extra: bool) {
    let me = p.me;
    let (e, charged) = (me.entity().id(), p.cooldown > CHARGED);
    let on = host.living(target);
    let g = &p.gear;
    let mult = g.built.multiplier("attack_damage");
    for m in g.modules(f) {
        match m.kind {
            "weapon_mob_effect" if charged && m.json["apply_before_melee"] != true => if let Some(l) = on { weapon_effect(host, &m, f, l); },
            "mob_effect" if charged => if let Some(l) = on { weapon_effect(host, &m, f, l); },
            "tool_usage_mob_effect" if charged && !extra => weapon_effect(host, &m, f, me),
            "fiery_attack" => { let _ = target.set_remaining_fire_ticks(host, ((m.leveled("seconds", m.level, 0.0)).round() as i32) * 20); }
            "freezing_attack" => if on.and_then(|l| l.can_freeze(host)).unwrap_or(false) {
                let t = target.ticks_frozen(host).unwrap_or(0).max(140) + (m.leveled("seconds", m.level, 0.0) * 40.0) as i32;
                target.set_ticks_frozen(host, t);
                target.set_remaining_fire_ticks(host, 0);
            },
            "lifesteal" => if charged && p.critical > 1.0 && dealt > 0.0 && !target.kind(host).is_some_and(|k| f.entity(k, "tconstruct:necrotic_blacklist")) {
                let pct = m.leveled("percentage", m.level, 0.0);
                if pct > 0.0 {
                    me.heal(host, pct * dealt);
                    sound(host, me.entity(), "tconstruct:necrotic_heal", 1.0);
                    wear::damage(host, me, p.slot, m.leveled("durability_usage", m.level, 0.0) as i32, m.id);
                }
            },
            "spilling" if charged && dealt > 0.0 => fluids::spill(host, me, p.slot, target, None, formula::leveling(m.json, m.level)),
            "melting" if charged && !extra && dealt > 0.0 && on.is_some() => more::melt_hit(host, me, p.slot, g, f, target, dealt),
            "melee_instrument" if charged && !extra && p.attacker.sprint => more::horn(host, me),
            "melee_capacity" if m.json["run_before"] != true => capacity(e, p.slot, g, &m, 1.0),
            "enderclearance" => if let Some(l) = on { random_teleport(host, l, m.leveled("diameter", m.level, 16.0) as i64, 16); },
            _ => {}
        }
    }
    // modificadores en Java
    if let Some(l) = on {
        let bleed = g.level("lacerating");
        if bleed > 0.0 && charged { bleeding(host, l, f, (bleed * 40.0) as i32, 0); }
        let pierce = g.level("piercing");
        if pierce > 0.0 {
            let d = pierce * mult * p.cooldown * if p.critical > 1.0 { 1.5 } else { 1.0 };
            hurt_secondary(host, target, "tconstruct:piercing", d, Some(me.entity()));
        }
    }
    if g.level("smelting") > 0.0 && dealt > 0.0 { let (slot, n) = (p.slot, dealt); later(move |h| extra::cook(h, me, slot, n)); }
    if g.level("insatiable") > 0.0 && charged {
        let l = Snap::of(host, me).map_or(0, |s| s.effect(f, "tconstruct:insatiable_melee"));
        give_effect(host, me, "tconstruct:insatiable_melee", 100, l.min(4));
    }
    if g.level("enderporting") > 0.0 && charged && !extra && let Some(l) = on
        && let (Some(a), Some(b)) = (me.entity().position(host), target.position(host))
        && a != b && l.random_teleport(host, a, None) && me.random_teleport(host, b, None) {
        sound(host, me.entity(), "tconstruct:enderporting", 1.0);
        wear::damage(host, me, p.slot, 2, "tconstruct:enderporting");
    }
}
/// Hemorragia: se alarga si ya la hay con la misma fuerza.
pub fn bleeding(host: &mut dyn ServerHost, l: LivingRef, f: &Facts, ticks: i32, amplifier: i32) {
    let extra = f.effect("tconstruct:bleeding").and_then(|k| l.effect(host, k)).map_or(19, |e| if e.amplifier == amplifier { e.duration } else { 19 });
    give_effect(host, l, "tconstruct:bleeding", ticks + extra, amplifier);
}

fn area(host: &mut dyn ServerHost, p: &Pending, f: &Facts, target: EntityRef, damage: f32, charged: bool) {
    let me = p.me;
    let expanded = p.gear.built.flags.get("tconstruct:expanded").copied().unwrap_or(0) as f32;
    for m in DATA.tool_modules(&p.gear.tool.id, "sweep_melee").chain(DATA.tool_modules(&p.gear.tool.id, "circle_melee")).chain(DATA.tool_modules(&p.gear.tool.id, "melee_particle")) {
        let kind = short(m["type"].as_str().unwrap_or(""));
        if kind == "melee_particle" || kind == "particle" { if charged { particle(host, me, m["particle"].as_str().unwrap_or("")); } continue; }
        let circle = kind.starts_with("circle");
        // el barrido no sale corriendo, saltando ni con un crítico
        if !circle && (!charged || p.attacker.sprint || p.critical > 1.0 || !p.attacker.ground) { continue; }
        let range = m["diameter"].as_f64().or_else(|| m["range"].as_f64()).unwrap_or(0.0) + f64::from(expanded);
        if range <= 0.0 { continue; }
        let (Some([lo, hi]), Some(level), Some(at), Some(mine)) = (target.bounding_box(host), target.level(host), target.position(host), me.entity().position(host)) else { return };
        let reach = if circle { range } else { range + 2.0 }.powi(2);
        let list = nearby(host, level, [lo[0] - range, lo[1] - 0.25, lo[2] - range], [hi[0] + range, hi[1] + 0.25, hi[2] + range]);
        for e in list {
            if e.id() == target.id() || e.id() == me.entity().id() { continue; }
            let Some(l) = host.living(e) else { continue };
            let Some(q) = e.position(host) else { continue };
            if dist2(if circle { at } else { mine }, q) >= reach || e.entities_team_damage_allowed(host, me.entity()) == Some(false) { continue; }
            knock(host, l, 0.4, p.attacker.yaw, true);
            if circle {
                let victim = Snap::of(host, l);
                let cx = Cx { gear: &p.gear, f, holder: Some(&p.attacker), attacker: Some(&p.attacker), target: victim.as_ref(), block: None };
                let d = (modified(cx, p.base) + p.base * (p.critical - 1.0)) * (0.2 + p.cooldown * p.cooldown * 0.8);
                let before = l.health(host).unwrap_or(0.0);
                if e.hurt(host, "minecraft:player_attack", d, Some(me.entity()), Some(me.entity())) == Some(true) {
                    let dealt = (before - l.health(host).unwrap_or(0.0)).max(0.0);
                    effects(host, p, f, e, dealt, true);
                    if !p.gear.has(f, "melee/unarmed") { wear::damage(host, me, p.slot, if p.gear.has(f, "melee/primary") { 1 } else { 2 }, ""); }
                }
            } else {
                // el porcentaje lo da «sweeping edge»
                let pct: f32 = p.gear.of_kind(f, "sweeping_edge").map(|m| formula::leveling(m.json, m.level)).sum();
                let d = if pct > 1.0 { damage } else if pct > 0.0 { damage.min(pct * damage + 1.0) } else { 1.0 };
                let _ = e.hurt(host, "minecraft:player_attack", d, Some(me.entity()), Some(me.entity()));
            }
        }
        sound(host, me.entity(), "minecraft:entity.player.attack.sweep", 1.0);
        particle(host, me, "minecraft:sweep_attack");
    }
}
fn particle(host: &mut dyn ServerHost, me: LivingRef, id: &str) {
    let e = me.entity();
    let (Some(k), Some(p), Some(r), Some(level)) = (PARTICLES.get().and_then(|m| m.get(id).copied()), e.position(host), e.rotation(host), e.level(host)) else { return };
    let k: ParticleKey = k;
    let (y, x) = (f64::from(r[0]).to_radians(), f64::from(r[1]).to_radians());
    let d = [-y.sin() * x.cos(), -x.sin(), y.cos() * x.cos()];
    level.send_particles(host, &ParticleOptions::simple(k), None, [p[0] + d[0], p[1] + 1.44, p[2] + d[2]], d, 0.0, 0);
}

/// Golpe de una herramienta que vuela (`ToolAttackUtil.performAttack` con proyectil).
#[allow(clippy::too_many_arguments)]
pub fn thrown(host: &mut dyn ServerHost, me: LivingRef, target: EntityRef, direct: EntityRef, g: &Gear, x: &mut ItemStack, power: f32, charge: f32) -> bool {
    let f = facts(host);
    let Some(mut p) = pending(host, me, EquipmentSlot::MainHand, target, g, &f, g.built.stat("attack_damage") * power, charge) else { return false };
    let d = ((p.base + p.bonus) * (0.2 + charge * charge * 0.8)).max(0.0);
    let on = host.living(target);
    let before = on.and_then(|l| l.health(host)).unwrap_or(0.0);
    let mut hit = false;
    wear::away(host, x, |host| {
        hit = target.hurt(host, "tconstruct:thrown_tool", d, Some(direct), Some(me.entity())) == Some(true);
        if !hit { return; }
        let dealt = (before - on.and_then(|l| l.health(host)).unwrap_or(0.0)).max(0.0);
        // el dardo empuja desde donde viene, no desde quien lo tiró
        if let Some(r) = direct.rotation(host) { p.attacker.yaw = -r[0]; }
        effects(host, &p, &f, target, dealt, false);
        if p.knockback > 0.0 && let Some(l) = host.living(target) { knock(host, l, p.knockback, p.attacker.yaw, true); }
        wear::damage(host, me, p.slot, if g.has(&f, "melee/primary") { 1 } else { 2 }, "");
    });
    hit
}
/// Golpe de la vara que da en la cara («bonking»).
pub fn bonk(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, target: EntityRef, g: &Gear, times: f32, charge: f32) -> bool {
    let f = facts(host);
    let base = if slot == EquipmentSlot::MainHand { me.attribute_value(host, "minecraft:attack_damage").unwrap_or(1.0) as f32 } else { 1.0 + g.built.stat("attack_damage") };
    let Some(p) = pending(host, me, slot, target, g, &f, base, charge) else { return false };
    let on = host.living(target);
    let before = on.and_then(|l| l.health(host)).unwrap_or(0.0);
    let d = ((p.base + p.bonus) * times * (0.2 + charge * charge * 0.8)).max(0.0);
    if target.hurt(host, "minecraft:player_attack", d, Some(me.entity()), Some(me.entity())) != Some(true) { return false; }
    let dealt = (before - on.and_then(|l| l.health(host)).unwrap_or(0.0)).max(0.0);
    effects(host, &p, &f, target, dealt, false);
    wear::damage(host, me, slot, if g.has(&f, "melee/primary") { 1 } else { 2 }, "");
    true
}
#[allow(clippy::too_many_arguments)]
fn pending(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, target: EntityRef, g: &Gear, f: &Facts, base: f32, cooldown: f32) -> Option<Pending> {
    let attacker = Snap::of(host, me)?;
    let victim = host.living(target).and_then(|l| Snap::of(host, l));
    let cx = Cx { gear: g, f, holder: Some(&attacker), attacker: Some(&attacker), target: victim.as_ref(), block: None };
    let bonus = modified(cx, base) - base;
    let knockback = g.of_kind(f, "knockback").filter(|m| m.text("allow") != "melee" && entity_is(m.json.get("entity"), victim.as_ref(), f)).fold(0.0, |k, m| cx.value(&m, k, "", "knockback"));
    Some(Pending { me, target: target.id(), slot, gear: g.clone(), bonus, base, cooldown, critical: 1.0, knockback, attacker, victim, hit: true })
}
