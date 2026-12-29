//! Modificadores sueltos: sobrecalentar, fundir lo que cae, intercambiar bloques, caña con gancho, leche y mapa del casco.
use super::*;
use crate::core::{recipes::Item, smeltery::{self, Fluid, Rate}};
use mod_api::{BlockHit, Hand, LivingKnockbackEvent, PlacementContext, PlayerFishEvent};

// ------------------------------------------------------------------ cada tick, con lo puesto y lo de las manos
const OVERSLIME: &str = "tconstruct:overslime";
const BURN: &str = "tconstruct:overburn";
pub fn tick(host: &mut dyn ServerHost, l: LivingRef, list: &Worn, f: &Facts) {
    let e = l.entity().id();
    let now = l.entity().tick_count(host).unwrap_or(0);
    for (slot, g) in list {
        let n = g.level("overburn").min(6.0) as u32;
        if n > 0 && i64::from(now) % (5i64 << (6 - n)) == 0 && l.used_item_hand(host).map(hand_slot) != Some(*slot) { overburn(host, l, *slot, g, 5i64 << (6 - n), f); }
    }
    let _ = e;
}
/// Quema el combustible del depósito y lo convierte en limo de reserva.
fn overburn(host: &mut dyn ServerHost, l: LivingRef, slot: EquipmentSlot, g: &Gear, every: i64, _f: &Facts) {
    let e = l.entity().id();
    if wear::amount(e, slot, g, OVERSLIME) >= g.capacity(OVERSLIME) { return; }
    let Some(time) = l.entity().level(host).and_then(|v| v.game_time(host)) else { return };
    let old = g.tool.data.get(BURN).and_then(|v| { let (a, b) = v.split_once(' ')?; Some((a.parse::<i64>().ok()?, b.parse::<i64>().ok()?)) }).filter(|b| b.0 > time);
    let rate = match old {
        Some((_, rate)) => rate,
        None => {
            let had = g.tool.data.contains_key(BURN);
            let Some((x, fuel)) = fluids::held(host, l, slot).and_then(|x| { let y = smeltery::fuel(&x.id, &stack::HostTags(host))?; Some((x, y)) }) else {
                if had { edit_data(host, e, slot, |d| { d.remove(BURN); }); }
                return;
            };
            let used = fuel.amount.min(x.amount).max(1);
            let lasts = fuel.duration * used / fuel.amount.max(1) * every / 5;
            fluids::spend(host, l, slot, used);
            edit_data(host, e, slot, |d| { if lasts >= every { d.insert(BURN.into(), format!("{} {}", time + lasts, fuel.rate)); } else { d.remove(BURN); } });
            fuel.rate
        }
    };
    let n = rate / 10 + i64::from(chance((rate % 10) as f32 / 10.0));
    if n > 0 { wear::add_overslime(e, slot, g, n as f32); }
}
/// Leche con el casco de calavera de esqueleto o de esqueleto wither.
pub fn milk(host: &mut dyn ServerHost, l: LivingRef) {
    let head = gear(host, l, EquipmentSlot::Head);
    let bones = head.as_ref().map_or(0.0, |g| g.level("strong_bones")) as i32;
    if bones > 0 { give_effect(host, l, "minecraft:resistance", 600 + 600 * bones, 0); }
    let calcium: i32 = worn(l.entity().id()).iter().filter(|(s, _)| ARMOR.contains(s)).map(|(_, g)| (g.level("withered") + g.level("frosttouch")) as i32).sum();
    if calcium > 0 { give_effect(host, l, "tconstruct:calcified", 600 + 600 * calcium, 0); }
}
/// «Crystalstrike»: el empujón solo sale en unas pocas direcciones.
pub fn knockback(event: &mut LivingKnockbackEvent<'_>) {
    let n: i32 = worn(event.entity as u32).iter().map(|(_, g)| g.level("crystalstrike") as i32).sum();
    if n <= 0 { return; }
    let step = std::f64::consts::TAU / f64::from(1 << (6 - n).max(2));
    let (len, a) = (event.x.hypot(event.z), event.x.atan2(event.z));
    let a = (a / step).round() * step;
    (event.x, event.z) = (a.sin() * len, a.cos() * len);
}

// ------------------------------------------------------------------ fundir
/// «Melting»: lo que se funda con lo que calienta la herramienta va a su depósito.
pub fn melt_drops(host: &mut dyn ServerHost, g: &Gear, m: &Module<'_>, f: &Facts, tool: &ItemStack, player: Option<u128>, drops: &mut mod_api::HookList<'_, ItemStack, mod_api::StackWriteError>, mine: bool) {
    let Some(me) = player.and_then(|u| host.player(u)).and_then(|p| body(host, p)) else { return };
    let limit = m.leveled("temperature", m.level, 1000.0) as i64;
    let rate = Rate(m.leveled("nuggets_per_metal", m.level, 9.0) as i64, m.leveled("shards_per_gem", m.level, 4.0) as i64);
    let force = mine && g.built.flags.contains_key("tconstruct:force_melting");
    let had = fluids::tank(tool);
    let mut now = had.clone();
    let cap = g.built.stat("tank_capacity") as i64;
    for i in (0..drops.len()).rev() {
        let Some(s) = drops.get(i) else { continue };
        let one = stack::item(host, &s).map(|x| Item { count: 1, ..x });
        let got = one.and_then(|x| smeltery::melt(&x, rate, &stack::HostTags(host))).filter(|x| x.temperature <= limit).map(|x| x.output);
        let Some(out) = got.filter(|o| o.amount > 0 && now.as_ref().is_none_or(|n| n.same(o))) else { if force { drops.remove(i); } continue };
        let room = cap - now.as_ref().map_or(0, |n| n.amount);
        let n = if force { i64::from(s.count()) } else { (room / out.amount).min(i64::from(s.count())) };
        if n <= 0 { continue; }
        let total = now.as_ref().map_or(0, |x| x.amount) + (n * out.amount).min(room);
        now = Some(out.with(total));
        if n as u32 >= s.count() { drops.remove(i); } else { let left = s.count() - n as u32; let _ = drops.set(i, s.times(left)); }
    }
    let add = now.as_ref().map_or(0, |n| n.amount) - had.map_or(0, |h| h.amount);
    if let Some(n) = now && add > 0 { pour(me, EquipmentSlot::MainHand, n, add, cap); }
}
fn pour(me: LivingRef, slot: EquipmentSlot, x: Fluid, n: i64, cap: i64) {
    later(move |h| {
        let old = fluids::held(h, me, slot);
        if old.as_ref().is_some_and(|o| !o.same(&x)) { return; }
        let n = n.min(cap - old.map_or(0, |o| o.amount));
        if n > 0 { fluids::fill(h, me, slot, &x.id, n); }
    });
}
/// Un golpe cargado saca de la criatura lo que daría en la fundición.
pub fn melt_hit(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, g: &Gear, f: &Facts, target: EntityRef, dealt: f32) {
    let Some(kind) = target.kind(host) else { return };
    let (out, damage) = {
        let h: &dyn Host = host;
        let id = kind.id(h).map(|i| i.to_string()).unwrap_or_default();
        smeltery::entity(&|t, tag| if tag { h.entity_type_in_tag(&id, &tag_name(t)) } else { t == id }, &stack::HostTags(h))
    };
    let n = (out.amount as f32 * (dealt / damage.max(0.1)).min(2.0)) as i64;
    if n > 0 { pour(me, slot, out, n, g.built.stat("tank_capacity") as i64); }
}
/// «Ram attack»: el golpe a la carrera suena como un cuerno de cabra.
pub fn horn(host: &mut dyn ServerHost, me: LivingRef) {
    if let (Some(l), Some(p)) = (me.entity().level(host), me.entity().position(host)) { l.play_sound(host, &format!("minecraft:item.goat_horn.sound.{}", random_int(4)), p, SoundSource::Records, 4.0, 1.0, None); }
}

// ------------------------------------------------------------------ intercambiar
/// Pone en el hueco el bloque de la otra mano (o la luz de «Glowing»).
pub fn exchange(host: &mut dyn ServerHost, me: LivingRef, at: [i32; 3], old: mod_api::BlockState, side: [i32; 3]) {
    let (Some(p), Some(level)) = (me.player(host), me.entity().level(host)) else { return };
    let Some(now) = level.block_state(host, at) else { return };
    if now == old || !host.block_states().is_air(now).unwrap_or(false) && level.fluid_state(host, at).is_none_or(|x| x.is_empty()) { return; }
    let off = me.with_equipment(host, EquipmentSlot::OffHand, |v| v.project()).flatten();
    let block = off.as_ref().and_then(|s| Some((s.clone(), host.block_key(s.item().id(host)?)?)));
    let Some((s, block)) = block else {
        for slot in [EquipmentSlot::MainHand, EquipmentSlot::OffHand] {
            let Some(g) = gear(host, me, slot) else { continue };
            let cost = { let f = facts(host); g.of_kind(&f, "block_item_provider").next().map(|m| m.json["tool_damage"].as_i64().unwrap_or(0) as i32) };
            if let Some(n) = cost {
                if [[0, -1, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0]].iter().any(|d| ranged::glow(host, level, at, *d)) { wear::damage(host, me, slot, n, "tconstruct:glowing"); }
                return;
            }
        }
        return;
    };
    if old.block() == block { return; }
    let r = me.entity().rotation(host).unwrap_or([0.0, 0.0]);
    let face = match side { [0, 1, 0] => mod_api::Direction::Up, [0, -1, 0] => mod_api::Direction::Down, [0, 0, -1] => mod_api::Direction::North, [0, 0, 1] => mod_api::Direction::South, [-1, ..] => mod_api::Direction::West, _ => mod_api::Direction::East };
    let hit: BlockHit = mining::hit(at, side);
    let mut cx = PlacementContext::new(mod_api::BlockPos { x: at[0], y: at[1], z: at[2] }, face, Some(s.item()));
    cx.hit = hit.point;
    cx.replace_clicked = true;
    if let mod_api::PlacementSource::Player { yaw, pitch, .. } = &mut cx.source { (*yaw, *pitch) = (r[0], r[1]); }
    let Ok(Some(state)) = level.state_for_placement(host, block, &cx) else { return };
    let to = match side { [0, 1, 0] => mod_api::BlockFace::Up, [0, -1, 0] => mod_api::BlockFace::Down, [0, 0, -1] => mod_api::BlockFace::North, [0, 0, 1] => mod_api::BlockFace::South, [-1, ..] => mod_api::BlockFace::West, _ => mod_api::BlockFace::East };
    if p.place_block(host, level, at, state, to, true).is_err() { return; }
    level.set_placed_by(host, at, Some(&s)).ok();
    if p.is_creative(host) != Some(true) { let left = s.shrink(1); let _ = me.set_hand_item(host, Hand::Off, left); }
    me.swing(host, Hand::Off, true);
}

// ------------------------------------------------------------------ caña
struct Cast { hook: Option<u32>, fast: f64, power: f32, grapple: bool, drill: bool, collect: bool, stuck: Option<[f64; 3]>, velocity: f32, wait: u8 }
static CASTS: Mutex<Option<HashMap<u128, Cast>>> = Mutex::new(None);
pub fn stopped() { *lock(&CASTS) = None; lock(&SENT).clear(); }
fn hook_of(host: &dyn ServerHost, p: PlayerRef) -> Option<EntityRef> {
    let e = p.entity();
    let (level, at) = (e.level(host)?, e.position(host)?);
    nearby(host, level, at.map(|v| v - 34.0), at.map(|v| v + 34.0)).into_iter().find(|x| host.fishing_hook(*x).and_then(|h| h.player_owner(host)).is_some_and(|o| o.id() == e.id()))
}
pub fn fish(host: &mut dyn ServerHost, event: &PlayerFishEvent<'_>) {
    let Some(p) = host.player(event.player) else { return };
    let Some(me) = body(host, p) else { return };
    let f = facts(host);
    if event.state == 0 {
        lock(&CASTS).get_or_insert_default().remove(&event.player);
        let g = [EquipmentSlot::MainHand, EquipmentSlot::OffHand].into_iter().find_map(|s| gear(host, me, s).filter(|g| g.has(&f, "fishing_rods")));
        let Some(g) = g else { return };
        let can = |a: &str| interact::ability(&g, &f, a);
        let c = Cast { hook: None, fast: 0.0, power: g.built.stat("projectile_damage"), grapple: can("grapple_hook"), drill: can("drill_attack"), collect: can("item_hook"), stuck: None, velocity: g.built.stat("velocity"), wait: 10 };
        lock(&CASTS).get_or_insert_default().insert(event.player, c);
        return;
    }
    if event.state == 1 { return; }
    let Some(c) = lock(&CASTS).as_mut().and_then(|m| m.remove(&event.player)) else { return };
    let Some(hook) = c.hook.and_then(|e| host.entity(e)) else { return };
    let (Some(to), Some(from)) = (hook.position(host), me.entity().position(host)) else { return };
    let caught = host.fishing_hook(hook).and_then(|h| h.hooked_in(host));
    let land = c.stuck.is_some() || hook.on_ground(host) == Some(true);
    later(move |h| {
        if let Some(t) = caught {
            if h.item_entity(t).is_some() {
                // el objeto llega al momento
                if c.collect { t.teleport_to(h, from, None); if let Some(i) = h.item_entity(t) { i.set_pickup_delay(h, 0); } }
            } else if c.power > 0.0 {
                let d = (c.fast as f32 * c.power * 15.0).ceil() / 10.0;
                hurt_secondary(h, t, "tconstruct:fishing_hook", d, Some(me.entity()));
            }
        }
        if c.grapple && (land || c.drill && caught.is_some()) {
            let v: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
            let k = 0.58 * v.iter().map(|x| x * x).sum::<f64>().max(0.01).powf(-0.25);
            let _ = me.entity().push(h, v.map(|x| x * k));
            let _ = me.entity().sync_velocity(h);
            let _ = me.entity().reset_fall_distance(h);
        }
    });
}
/// Sigue los anzuelos lanzados: su velocidad, y los que se clavan en la pared.
pub fn casts(host: &mut dyn ServerHost) {
    let all: Vec<u128> = lock(&CASTS).iter().flat_map(|m| m.keys().copied()).collect();
    for u in all {
        let Some(mut c) = lock(&CASTS).as_mut().and_then(|m| m.remove(&u)) else { continue };
        let Some(p) = host.player(u) else { continue };
        let hook = match c.hook { Some(e) => host.entity(e).filter(|e| e.is_alive(host) == Some(true)), None => hook_of(host, p) };
        let Some(e) = hook else { if c.hook.is_none() && c.wait > 0 { c.wait -= 1; lock(&CASTS).get_or_insert_default().insert(u, c); } continue };
        let v = e.delta_movement(host).unwrap_or_default();
        if c.hook.is_none() {
            c.hook = Some(e.id());
            if (c.velocity - 1.0).abs() > 0.01 && c.velocity > 0.0 { let _ = e.set_delta_movement(host, v.map(|x| x * f64::from(c.velocity))); let _ = e.sync_velocity(host); }
        }
        if host.fishing_hook(e).and_then(|h| h.hooked_in(host)).is_none() {
            let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            if n > 0.0 { c.fast = n; }
        }
        if c.grapple {
            if c.stuck.is_none() && (e.horizontal_collision(host) == Some(true) || e.on_ground(host) == Some(true)) { c.stuck = e.position(host); }
            if let Some(at) = c.stuck { let _ = e.set_delta_movement(host, [0.0; 3]); e.teleport_to(host, at, None); }
        }
        lock(&CASTS).get_or_insert_default().insert(u, c);
    }
}

// ------------------------------------------------------------------ mapa del casco
pub const MAP: &str = "tconstruct:minimap_selected";
#[derive(mod_api::Wire)]
pub struct MapView { pub id: i32, pub center: Vec<i32>, pub scale: i32, pub colors: Vec<u8> }
pub static TO_CLIENT: std::sync::OnceLock<mod_api::ToClient<MapView>> = std::sync::OnceLock::new();
/// Lo último que se mandó a cada jugador, para no repetirlo.
static SENT: Mutex<Vec<(u32, i32, u64)>> = Mutex::new(vec![]);
pub fn map_id(s: &ItemStack) -> Option<i32> { stack::component_int(s, "minecraft:map_id") }
pub fn maps(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, f: &Facts) {
    let e = me.entity();
    let now = e.tick_count(host).unwrap_or(0);
    if now % 4 != 0 { return; }
    let Some(s) = me.with_equipment(host, EquipmentSlot::Head, |v| v.project()).flatten() else { return };
    let Some(g) = Gear::of(host, &s).filter(|g| g.level("minimap") > 0.0) else { return };
    let Some(b) = crate::inventory::bag_of(&g, f, "tconstruct:minimap") else { return };
    let Some(id) = crate::inventory::load(host, &s, &b).into_iter().nth(g.stored(MAP) as usize).flatten().and_then(|x| map_id(&x)) else { return };
    let (Some(level), Some(at)) = (e.level(host), e.position(host)) else { return };
    let mut got = None;
    let _ = level.visit_map_data(host, id, &mut |m| got = Some((m.center, m.scale, m.locked, m.dimension.to_owned(), m.colors.to_vec())));
    let Some((center, scale, locked, dim, mut colors)) = got else { return };
    let here = level.dimension().id(host).is_some_and(|d| d.to_string() == dim);
    if here && !locked && explore(host, level, at, center, scale, (now / 4) as i32, &mut colors) { level.set_map_data(host, id, &colors); }
    if now % 20 != 0 { return; }
    let hash = colors.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ u64::from(*c)).wrapping_mul(0x100_0000_01b3));
    {
        let mut sent = lock(&SENT);
        if sent.contains(&(e.id(), id, hash)) && now % 200 != 0 { return; }
        sent.retain(|x| x.0 != e.id());
        sent.push((e.id(), id, hash));
    }
    if let Some(t) = TO_CLIENT.get() && let Err(e) = t.send(host, p, &MapView { id, center: center.to_vec(), scale: i32::from(scale), colors }) { log::debug!("mapa sin enviar: {e:?}"); }
}
/// `MapItem.update`: una de cada dieciséis columnas de lo que rodea al jugador.
fn explore(host: &dyn Host, level: LevelRef, at: [f64; 3], center: [i32; 2], scale: u8, turn: i32, colors: &mut [u8]) -> bool {
    let step = 1 << scale;
    let px = (at[0].floor() as i32 - center[0]).div_euclid(step) + 64;
    let pz = (at[2].floor() as i32 - center[1]).div_euclid(step) + 64;
    let r = 128 / step;
    let world = |i: i32, c: usize| (center[c] / step + i - 64) * step + step / 2;
    let mut changed = false;
    for i in (px - r + 1).max(0)..(px + r).min(128) {
        if (i & 15) != (turn & 15) { continue; }
        let rows: Vec<i32> = ((pz - r).max(-1)..(pz + r).min(128)).filter(|k| (i - px).pow(2) + (k - pz).pow(2) < r * r).collect();
        let columns: Vec<_> = rows.iter().map(|k| (world(i, 0), world(*k, 1))).collect();
        let mut heights = vec![];
        let _ = level.visit_surface_heights(host, &columns, mod_api::Heightmap::WorldSurface, &mut |_, h| { heights.push(h); std::ops::ControlFlow::Continue(()) });
        let mut last: Option<i32> = None;
        for ((k, (x, z)), h) in rows.iter().zip(&columns).zip(&heights) {
            let Some(h) = *h else { last = None; continue };
            let mut y = h - 1;
            let states = host.block_states();
            let mut color = 0;
            // lo que no tiene color deja ver lo de debajo
            for _ in 0..16 {
                color = level.block_state(host, [*x, y, *z]).and_then(|s| states.map_color(s)).unwrap_or(0);
                if color != 0 { break; }
                y -= 1;
            }
            let odd = f64::from((i + k) & 1);
            let shade = if color == 12 {
                let mut d = 1;
                while d < 24 && level.block_state(host, [*x, y - d, *z]).and_then(|s| states.map_color(s)) == Some(12) { d += 1; }
                let v = f64::from(d) * 0.1 + odd * 0.2;
                if v < 0.5 { 2 } else if v > 0.9 { 0 } else { 1 }
            } else {
                let v = f64::from(y - last.unwrap_or(y)) * 4.0 / f64::from(step + 4) + (odd - 0.5) * 0.4;
                if v > 0.6 { 2 } else if v < -0.6 { 0 } else { 1 }
            };
            last = Some(y);
            if *k < 0 || color == 0 { continue; }
            let c = color * 4 + shade;
            let o = &mut colors[(i + k * 128) as usize];
            if *o != c { *o = c; changed = true; }
        }
    }
    changed
}
