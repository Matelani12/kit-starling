//! Desgaste: escudos que gastan reserva, refuerzos y reparto entre piezas (`ToolDamageUtil` del original).
use super::*;
use mod_api::DamageItemEvent;
use std::cell::RefCell;

type Away = (Vec<(i32, String)>, BTreeMap<String, i64>);
thread_local! { static AWAY: RefCell<Option<Away>> = const { RefCell::new(None) }; }
thread_local! { static CAUSE: RefCell<Option<String>> = const { RefCell::new(None) }; }
/// Cambios de reserva pendientes de escribir: durante el desgaste el juego tiene prestado el objeto.
static SPENT: Mutex<BTreeMap<(u32, usize, String), i64>> = Mutex::new(BTreeMap::new());
pub fn stopped() { lock(&SPENT).clear(); }
fn index(s: EquipmentSlot) -> usize { SLOTS.iter().position(|x| *x == s).unwrap_or(0) }

pub fn pending(entity: u32, slot: EquipmentSlot, id: &str) -> i64 { lock(&SPENT).get(&(entity, index(slot), id.to_owned())).copied().unwrap_or(0) }
/// Reserva actual de un modificador, contando lo pendiente.
pub fn amount(entity: u32, slot: EquipmentSlot, g: &Gear, id: &str) -> i64 { (g.stored(id) + pending(entity, slot, id)).max(0) }
/// Suma (o resta) a la reserva sin salirse de lo que cabe; dice cuánto cambió.
pub fn change(entity: u32, slot: EquipmentSlot, g: &Gear, id: &str, by: i64) -> i64 {
    if let Some(n) = AWAY.with(|a| a.borrow_mut().as_mut().map(|a| {
        let now = g.stored(id) + a.1.get(id).copied().unwrap_or(0);
        let next = if by > 0 { (now + by).min(g.capacity(id).max(now)) } else { (now + by).max(0) };
        *a.1.entry(id.to_owned()).or_insert(0) += next - now;
        next - now
    })) { return n; }
    let now = amount(entity, slot, g, id);
    let next = if by > 0 { (now + by).min(g.capacity(id).max(now)) } else { (now + by).max(0) };
    if next != now { *lock(&SPENT).entry((entity, index(slot), id.to_owned())).or_insert(0) += next - now; }
    next - now
}
/// El limo que se añade rinde más con «overworked».
pub fn add_overslime(entity: u32, slot: EquipmentSlot, g: &Gear, by: f32) -> i64 {
    change(entity, slot, g, "tconstruct:overslime", (by * (1.0 + g.level("overworked"))) as i64)
}
pub fn flush(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *lock(&SPENT));
    let mut by: BTreeMap<(u32, usize), Vec<(String, i64)>> = BTreeMap::new();
    for ((e, s, id), v) in all { if v != 0 { by.entry((e, s)).or_default().push((id, v)); } }
    for ((e, s), list) in by {
        edit_data(host, e, SLOTS[s], |d| for (id, v) in list {
            let now: i64 = d.get(&id).and_then(|x| x.parse().ok()).unwrap_or(0);
            let next = (now + v).max(0);
            if next == 0 { d.remove(&id); } else { d.insert(id, next.to_string()); }
        });
    }
}

/// Gasta la herramienta de una ranura por culpa de un modificador (`cause`, vacío si es el uso normal).
pub fn damage(host: &mut dyn ServerHost, l: LivingRef, slot: EquipmentSlot, amount: i32, cause: &str) {
    if amount <= 0 { return; }
    if AWAY.with(|a| a.borrow_mut().as_mut().map(|a| a.0.push((amount, cause.to_owned()))).is_some()) { return; }
    CAUSE.with(|c| *c.borrow_mut() = (!cause.is_empty()).then(|| cause.to_owned()));
    let _ = l.hurt_and_break(host, slot, amount);
    CAUSE.with(|c| *c.borrow_mut() = None);
}
fn cause_ok(p: Option<&Value>, cause: Option<&str>) -> bool {
    let Some(p) = p else { return true };
    if p["type"] == "mantle:inverted" { return !cause_ok(Some(&inner(p)), cause); }
    cause.is_some_and(|c| DATA.in_own_tag("modifiers", c, p["tag"].as_str().unwrap_or("")))
}

pub fn damage_item(id: &str, host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) {
    let Some(max) = stack::max_damage(event.stack) else { return };
    let left = (max - 1 - i64::from(event.stack.damage())).max(0) as i32;
    let f = facts(host);
    let (Some(l), Some(g)) = (event.entity, Gear::read(&format!("tconstruct:{id}"), event.stack, &f)) else { event.amount = event.amount.min(left); return };
    let e = l.entity().id();
    let slot = SLOTS.into_iter().find(|s| l.with_equipment(host, *s, |v| v.project()).flatten().as_ref() == Some(event.stack));
    let cause = CAUSE.with(|c| c.borrow().clone());
    let cause = cause.as_deref();
    let mut amount = event.amount;
    let mut snap = None;
    for m in g.modules(&f) {
        if amount <= 0 { break; }
        match m.kind {
            "durability_shield" => if let Some(slot) = slot && cause_ok(m.json.get("cause"), cause) {
                amount += change(e, slot, &g, m.id, -i64::from(amount)) as i32;
            },
            "tool_damage_range" => if cause_ok(m.json.get("cause"), cause) {
                amount = amount.max(m.json["min"].as_i64().unwrap_or(0) as i32).min(m.json["max"].as_i64().unwrap_or(i64::from(i32::MAX)) as i32);
            },
            "reduce_tool_damage" => if cause_ok(m.json.get("cause"), cause) {
                if snap.is_none() { snap = Snap::of(host, l); }
                let cx = Cx { gear: &g, f: &f, holder: snap.as_ref(), attacker: None, target: None, block: None };
                let p = cx.value(&m, 0.0, "", "chance");
                if p >= 1.0 { amount = 0; } else if p > 0.0 { amount = (0..amount).filter(|_| random() >= p).count() as i32; }
            },
            "share_durability" => if let Some(slot) = slot { amount = share(host, l, slot, &m, &f, amount); },
            _ => {}
        }
    }
    event.amount = amount.min(left);
    if event.amount == left && left > 0 { later(move |h| broke(h, l)); }
}
/// Mientras dura `run`, lo que se gastaría de una ranura se apunta para la herramienta que va por el aire.
pub fn away(host: &mut dyn ServerHost, x: &mut ItemStack, run: impl FnOnce(&mut dyn ServerHost)) {
    AWAY.with(|a| *a.borrow_mut() = Some(Default::default()));
    run(host);
    let Some((spent, bars)) = AWAY.with(|a| a.borrow_mut().take()) else { return };
    let bars: Vec<(String, i64)> = bars.into_iter().collect();
    loose(host, x, 0, &bars);
    for (n, cause) in spent { CAUSE.with(|c| *c.borrow_mut() = Some(cause).filter(|c| !c.is_empty())); loose(host, x, n, &[]); }
    CAUSE.with(|c| *c.borrow_mut() = None);
}
/// Gasta un objeto que no está en ninguna ranura.
pub fn loose(host: &mut dyn ServerHost, x: &mut ItemStack, amount: i32, bars: &[(String, i64)]) {
    let Some(g) = Gear::of(host, x) else { return };
    let f = facts(host);
    let cause = CAUSE.with(|c| c.borrow().clone());
    let mut amount = amount;
    let mut data = g.tool.data.clone();
    let mut add = |id: &str, by: i64| {
        let now: i64 = data.get(id).and_then(|v| v.parse().ok()).unwrap_or(0);
        let next = (now + by).max(0);
        if next == 0 { data.remove(id); } else { data.insert(id.to_owned(), next.to_string()); }
        next - now
    };
    for (id, by) in bars { add(id, *by); }
    for m in g.modules(&f) {
        if amount <= 0 { break; }
        if !cause_ok(m.json.get("cause"), cause.as_deref()) { continue; }
        match m.kind {
            "durability_shield" => amount += add(m.id, -i64::from(amount)) as i32,
            "tool_damage_range" => amount = amount.max(m.json["min"].as_i64().unwrap_or(0) as i32).min(m.json["max"].as_i64().unwrap_or(i64::from(i32::MAX)) as i32),
            "reduce_tool_damage" => {
                let p = Cx { gear: &g, f: &f, holder: None, attacker: None, target: None, block: None }.value(&m, 0.0, "", "chance");
                amount = (0..amount).filter(|_| random() >= p).count() as i32;
            }
            _ => {}
        }
    }
    if data != g.tool.data { stack::set_custom(x, |c| stack::set_data(c, &data)); }
    if amount > 0 && g.max > 1 { x.set_damage((g.damage + i64::from(amount)).min(g.max - 1) as u32); }
}
fn broke(host: &mut dyn ServerHost, l: LivingRef) { sound(host, l.entity(), "minecraft:entity.item.break", 0.9); }

/// «Deciduous»: otra pieza puesta pone la durabilidad y a cambio recibe corteza.
fn share(host: &mut dyn ServerHost, l: LivingRef, slot: EquipmentSlot, m: &Module<'_>, f: &Facts, amount: i32) -> i32 {
    let others: Vec<(EquipmentSlot, Gear)> = SLOTS.into_iter().filter(|s| *s != slot).filter_map(|s| Some((s, gear(host, l, s)?))).filter(|(s, g)| (ARMOR.contains(s) || g.has(f, "armor/held")) && g.has(f, "durability") && g.durability() > g.damage).collect();
    if others.is_empty() { return amount; }
    let (to, g) = others[random_int(others.len() as i64) as usize].clone();
    let each = (m.leveled("consume", m.level, 1.0) as i32).max(1);
    let used = amount.min(((g.durability() - g.damage) / i64::from(each)) as i32);
    let grant = i64::from((m.leveled("grant", m.level, 1.0) * used as f32) as i32);
    let (shield, id) = (m.text("shield").to_owned(), m.id.to_owned());
    later(move |h| {
        damage(h, l, to, used * each, &id);
        let missing = g.level(&shield) == 0.0;
        if missing { upgrade(h, l, to, &shield); }
        if let Some(g) = gear(h, l, to) { change(l.entity().id(), to, &g, &shield, grant); }
    });
    amount - used
}
fn upgrade(host: &mut dyn ServerHost, l: LivingRef, slot: EquipmentSlot, modifier: &str) {
    let Some(mut s) = l.with_equipment(host, slot, |v| v.project()).flatten() else { return };
    let Some(id) = s.item().id(host).map(str::to_owned) else { return };
    let Some(mut t) = stack::read(&id, &s) else { return };
    t.upgrades.push((modifier.to_owned(), 1.0));
    stack::write(host, &mut s, &t);
    let _ = l.set_equipment(host, slot, Some(s));
}
