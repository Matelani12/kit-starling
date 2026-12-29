//! Lo que no encaja en otro sitio: conservar al morir, el horno de bolsillo y las bolas de slime de los bastones.
use super::*;
use crate::inventory;
use mod_api::{AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, CodecContext, Holder, LivingDeathEvent, LivingDropsEvent, RecipeInput, Registrar};
use std::sync::OnceLock;

/// Lo que espera a que su dueño reaparezca: casilla y objeto.
static KEPT: OnceLock<AttachmentKey<Compound>> = OnceLock::new();
/// Casillas marcadas en el momento de morir, hasta que el juego enseña lo que suelta.
static MARKED: Mutex<Vec<(u32, Vec<(u32, ItemStack)>)>> = Mutex::new(vec![]);
pub fn stopped() { lock(&MARKED).clear(); }

pub fn register(r: &mut dyn Registrar) {
    let codec = AttachmentCodec::new(|c: &Compound, _: &CodecContext| Ok::<_, AttachmentError>((!c.is_empty()).then(|| c.clone())), |c: &Compound, _| Ok(c.clone()));
    match r.register_attachment_type(AttachmentDescriptor::new("tconstruct:soulbound", Compound::default).serialize(codec).copy_on_death()) {
        Ok(k) => { let _ = KEPT.set(k); }
        Err(e) => log::error!("ligado al alma: {e:?}"),
    }
}

// ------------------------------------------------------------------ ligado al alma
pub fn death(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
    if event.cancelled || event.kind != "minecraft:player" { return; }
    let id = event.entity;
    let Some(p) = host.entity(id).and_then(|e| host.living(e)).and_then(|l| l.player(host)) else { return };
    let f = facts(host);
    let belt = armor::armor(id, &f).iter().any(|(s, g)| *s != EquipmentSlot::MainHand && g.level("soul_belt") > 0.0);
    let all: Vec<(u32, ItemStack)> = p.with_inventory(host, |v| (0..41u32).filter_map(|s| Some((s, v.get(s)?.project()?))).collect()).unwrap_or_default();
    // `Gear::of` no da las rotas, y esas también se conservan
    let bound = |s: &ItemStack| s.item().id(host).filter(|i| i.starts_with("tconstruct:")).and_then(|i| Gear::read(i, s, &f)).is_some_and(|g| g.built.flags.contains_key("tconstruct:soulbound"));
    let keep: Vec<_> = all.into_iter().filter(|(slot, s)| belt && *slot < 9 || bound(s)).collect();
    let mut m = lock(&MARKED);
    m.retain(|e| e.0 != id);
    if !keep.is_empty() { m.push((id, keep)); }
}
/// Aparta de lo soltado lo que se marcó. Con `keep_inventory` no se suelta nada y no hay nada que apartar.
pub fn drops(event: &mut LivingDropsEvent<'_>) {
    let id = event.entity;
    let list = { let mut m = lock(&MARKED); let Some(i) = m.iter().position(|e| e.0 == id) else { return }; m.swap_remove(i).1 };
    let kept: Vec<_> = list.into_iter().filter(|(_, s)| event.drops.iter().position(|d| d.stack == *s).map(|i| event.drops.remove(i)).is_some()).collect();
    if kept.is_empty() { return; }
    // mientras muere, sus datos no se pueden tocar: se guardan al acabar el tick
    later(move |h| {
        let out: Compound = kept.iter().filter_map(|(slot, s)| Some((slot.to_string().as_str().into(), Tag::Compound(s.to_nbt(h)?)))).collect();
        let saved = KEPT.get().is_some_and(|k| h.entity(id).and_then(|e| e.uuid(h)).is_some_and(|u| k.set(h, Holder::Player(u), out).map_err(|e| log::error!("ligado al alma: {e:?}")).is_ok()));
        // antes en el suelo que perdido
        if !saved && let Some(e) = h.entity(id) && let (Some(l), Some(at)) = (e.level(h), e.position(h)) { for (_, s) in kept { let _ = l.pop_resource(h, at.map(|v| v.floor() as i32), s); } }
    });
}
/// Al reaparecer vuelve todo a su sitio, o donde quepa.
pub fn respawned(host: &mut dyn ServerHost, player: u128) {
    let (Some(key), Some(p)) = (KEPT.get(), host.player(player)) else { return };
    let holder = Holder::Player(player);
    let Ok(Some(all)) = key.get_existing(host, holder, |c| c.cloned()) else { return };
    let _ = key.set(host, holder, Compound::new());
    for (slot, t) in all.iter() {
        let (Ok(slot), Tag::Compound(c)) = (slot.to_string_lossy().parse::<u32>(), t) else { continue };
        let Some(s) = ItemStack::from_nbt(host, c) else { continue };
        if p.with_inventory(host, |v| v.get(slot).and_then(|x| x.project()).is_none()).unwrap_or(false) && p.set_inventory_slot(host, slot, Some(s.clone())).is_ok() { continue; }
        if let Ok(Some(rest)) = p.give_stack(host, s) { let _ = p.drop_stack(host, rest, false); }
    }
}

// ------------------------------------------------------------------ horno de bolsillo
const TIMES: &str = "tconstruct:smelting_time";
/// Casilla de inventario de lo que se lleva en un hueco del cuerpo.
fn index(host: &dyn Host, p: PlayerRef, slot: EquipmentSlot) -> u32 {
    match slot { EquipmentSlot::OffHand => 40, EquipmentSlot::Feet => 36, EquipmentSlot::Legs => 37, EquipmentSlot::Chest => 38, EquipmentSlot::Head => 39, _ => p.selected_slot(host).unwrap_or(0) as u32 }
}
/// Usar la herramienta cocina lo que lleva dentro.
pub fn cook(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, amount: f32) {
    if amount <= 0.0 { return; }
    let Some(p) = me.player(host) else { return };
    let at = index(host, p, slot);
    let Some(s) = p.with_inventory(host, |v| v.get(at)?.project()).flatten() else { return };
    let (Some(g), Some(level)) = (Gear::of(host, &s), me.entity().level(host)) else { return };
    if g.level("smelting") <= 0.0 { return; }
    let f = facts(host);
    let bags: Vec<_> = inventory::bags(&g, &f).into_iter().filter(|b| b.modifier == "tconstruct:smelting").collect();
    let (Some(from), Some(to)) = (bags.iter().find(|b| !b.output), bags.iter().find(|b| b.output)) else { return };
    let (mut raw, mut done) = (inventory::load(host, &s, from), inventory::load(host, &s, to));
    if raw.iter().all(Option::is_none) { return; }
    let old = g.tool.data.get(TIMES).cloned().unwrap_or_default();
    let mut times: Vec<i32> = old.split(',').map(|v| v.parse().unwrap_or(0)).collect();
    times.resize(raw.len(), 0);
    let power = g.of_kind(&f, "smelting").next().map_or(10.0, |m| m.json["multiplier"].as_f64().unwrap_or(10.0) as f32) * amount;
    let Ok(ty) = Identifier::parse("minecraft:smelting") else { return };
    let mut changed = false;
    for i in 0..raw.len() {
        let Some(x) = &raw[i] else { times[i] = 0; continue };
        let Ok(Some(r)) = level.recipe_for(host, &ty, &RecipeInput::Single(x.clone().times(1))) else { times[i] = 0; continue };
        if times[i] <= 0 { times[i] = r.processing_time as i32; }
        if times[i] as f32 > power { times[i] -= power as i32; continue; }
        let n = r.output.count();
        match &mut done[i] {
            None => done[i] = Some(r.output.clone()),
            Some(y) if y.clone().times(1) == r.output.clone().times(1) && y.count() + n <= host.max_stack_size(y.item()).unwrap_or(64) => { let c = y.count() + n; let _ = y.set_count(c); }
            // lleno, u otro resultado: espera a que lo saquen
            _ => { times[i] = 1; continue; }
        }
        times[i] = 0;
        raw[i] = raw[i].take().and_then(|x| x.shrink(1));
        changed = true;
        let e = me.entity();
        sound(host, e, "minecraft:entity.generic.extinguish_fire", 1.0);
        let xp = r.experience.floor() as i32 + i32::from(random() < r.experience.fract());
        if xp > 0 { let _ = p.give_experience_points(host, xp); }
    }
    let new = times.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
    if new != old || changed { inventory::save(host, p, at, &[(from, &raw), (to, &done)], &[(TIMES, new)]); }
}

// ------------------------------------------------------------------ cambios de equipo
/// `UPDATE_HEALTH`: el corazón que da la pieza viene lleno, y al quitarla se pierde.
pub fn health(host: &mut dyn ServerHost, l: LivingRef, bonus: f32) {
    let (Some(now), Some(max)) = (l.health(host), l.max_health(host)) else { return };
    if now + bonus > max { let _ = l.set_health(host, max); }
    else if bonus > 0.0 { let _ = l.set_health(host, now + bonus); }
    else if bonus < 0.0 { hurt_secondary(host, l.entity(), "tconstruct:update_health", -bonus, None); }
}
/// Quitarse la pieza acorta los efectos de esa clase.
pub fn shorten(host: &mut dyn ServerHost, l: LivingRef, category: &str, percent: f32) {
    let good = category == "beneficial";
    let mut all = vec![];
    let _ = l.visit_effects(host, &mut |e| { all.push(e); std::ops::ControlFlow::Continue(()) });
    for e in all {
        let Some(k) = e.id.category(host) else { continue };
        if e.duration < 0 || (k == mod_api::EffectCategory::Beneficial) != good { continue; }
        let mut new = e.clone();
        new.duration = ((e.duration as f32 * (1.0 - percent)) as i32).max(1);
        if l.remove_effect(host, e.id) { l.add_effect(host, &new); }
    }
}
