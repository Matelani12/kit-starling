//! Efectos de poción propios con algo que hacer cada tick.
use super::*;
use mod_api::{MobEffectPart, OnEffectAddedEvent, Registrar, ShouldApplyEffectTickThisTickEvent, ApplyEffectTickEvent, ExplosionInteraction, ExplosionSettings};

/// Dónde estaba quien va a volver.
static HOME: Mutex<Option<HashMap<u32, (mod_api::DimensionKey, [f64; 3])>>> = Mutex::new(None);
pub fn stopped() { *lock(&HOME) = None; }

pub fn register(r: &mut dyn Registrar) {
    let _ = melee::PARTICLES.set(["minecraft:sweep_attack", "minecraft:crit"].map(|p| (p, r.particle_key(p))).into());
    for (name, every) in [("magnetic", 2), ("repulsive", 2), ("bleeding", 20), ("returning", -1), ("self_destructing", -1), ("venom", 25)] {
        let key = r.effect_key(&format!("tconstruct:{name}"));
        if let Err(e) = r.mob_effect_part(&key, Tick { name, every }) { log::error!("efecto {name}: {e:?}"); }
    }
}
struct Tick { name: &'static str, every: i32 }
#[mod_api::sunrise_part]
impl MobEffectPart for Tick {
    fn should_apply_effect_tick_this_tick(&self, _host: &dyn Host, event: &mut ShouldApplyEffectTickThisTickEvent) {
        event.apply = if self.every < 0 { event.tick_count == 1 } else { event.tick_count > 0 && event.tick_count % (self.every >> if self.name == "venom" { event.amplifier.clamp(0, 4) } else { 0 }).max(1) == 0 };
    }
    fn apply_effect_tick(&self, _host: &dyn Host, event: &mut ApplyEffectTickEvent<'_>) {
        let (l, amp, name) = (event.holder, event.amplifier, self.name);
        later(move |h| run(h, name, l, amp));
    }
    fn on_effect_added(&self, host: &mut dyn ServerHost, event: &mut OnEffectAddedEvent) {
        if self.name != "returning" { return; }
        let e = event.entity.entity();
        if let (Some(p), Some(l)) = (e.position(host), e.level(host)) { lock(&HOME).get_or_insert_with(HashMap::new).entry(e.id()).or_insert((l.dimension(), p.map(f64::floor))); }
    }
}
fn run(host: &mut dyn ServerHost, name: &str, l: LivingRef, amp: i32) {
    let e = l.entity();
    let (Some(at), Some(level)) = (e.position(host), e.level(host)) else { return };
    match name {
        "bleeding" => { hurt_secondary(host, e, "tconstruct:bleeding", 1.0, None); }
        "venom" => { let _ = e.hurt(host, "tconstruct:venom", 1.0, None, None); }
        "magnetic" => pull(host, level, at, f64::from(3 + amp), 0.05 * f64::from(amp + 1), 100, |h, x| h.item_entity(x).is_some()),
        "repulsive" => pull(host, level, at, f64::from(2 + amp), -0.1 * f64::from(amp + 1), 10, move |h, x| x.id() != e.id() && h.living(x).is_some()),
        "returning" => {
            let home = lock(&HOME).as_mut().and_then(|m| m.remove(&e.id()));
            if let Some((dim, p)) = home && dim == level.dimension() && l.random_teleport(host, p, None) { sound(host, e, "tconstruct:slime_teleport", 1.0); }
        }
        "self_destructing" => {
            let _ = level.explode(host, Some(e), at, (amp + 1) as f32, false, ExplosionInteraction::Mob, ExplosionSettings::default());
            let _ = e.hurt(host, "tconstruct:self_destruct", 99999.0, Some(e), Some(e));
        }
        _ => {}
    }
}
pub fn pull(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], range: f64, speed: f64, max: usize, want: impl Fn(&dyn Host, EntityRef) -> bool) {
    let mut n = 0;
    for x in nearby(host, level, at.map(|v| v - range), at.map(|v| v + range)) {
        if !want(host, x) { continue; }
        let Some(p) = x.position(host) else { continue };
        let d = dist2(at, p);
        if d < 0.25 { continue; }
        let k = speed / d.sqrt();
        let _ = x.push(host, [(at[0] - p[0]) * k, (at[1] - p[1]) * k + 0.04, (at[2] - p[2]) * k]);
        let _ = x.sync_velocity(host);
        n += 1;
        if n > max { break; }
    }
}
