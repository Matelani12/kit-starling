//! Picar: velocidad, bloques en área y lo que pasa al romper (`ToolHarvestLogic` y los iteradores del original).
use super::*;
use mod_api::{BlockHit, BlockState, BreakBlockEvent, Flow, HostSide, LeftClickBlockEvent, PlayerBreakSpeedEvent};
use std::collections::VecDeque;

/// Cara del bloque que está picando cada jugador.
static FACE: Mutex<Option<HashMap<u32, [i32; 3]>>> = Mutex::new(None);
static AREA: AtomicBool = AtomicBool::new(false);
/// Lo que multiplica la experiencia del bloque que se está rompiendo, en milésimas.
static BONUS: Mutex<Option<HashMap<u128, i32>>> = Mutex::new(None);
pub fn bonus(player: u128, amount: u32) -> u32 { let k = lock(&BONUS).as_ref().and_then(|m| m.get(&player).copied()).unwrap_or(1000); (i64::from(amount) * i64::from(k) / 1000).max(0) as u32 }
pub fn stopped() { *lock(&BONUS) = None; *lock(&FACE) = None; AREA.store(false, Ordering::Relaxed); }

pub fn left_click(host: &mut dyn ServerHost, event: &LeftClickBlockEvent) {
    if let Some(p) = host.players().acting_player() { lock(&FACE).get_or_insert_with(HashMap::new).insert(p.entity().id(), event.face); }
}

pub fn block(host: &dyn Host, level: LevelRef, pos: [i32; 3], state: BlockState) -> Block {
    let s = host.block_states();
    Block {
        id: state.block().id(host).unwrap_or("").to_owned(),
        hardness: s.destroy_speed(state).unwrap_or(0.0), resistance: s.explosion_resistance(state).unwrap_or(0.0),
        needs_tool: s.requires_correct_tool(state).unwrap_or(false), light: light(host, level, pos).0,
        temperature: temperature(host, level, pos), melts: s.block_item_melts(host, state),
    }
}
trait Melts { fn block_item_melts(&self, host: &dyn Host, state: BlockState) -> bool; }
impl Melts for mod_api::BlockStates<'_> {
    fn block_item_melts(&self, host: &dyn Host, state: BlockState) -> bool {
        state.block().id(host).is_some_and(|i| crate::core::smeltery::melts(i, &stack::HostTags(host)))
    }
}
/// Pica bien ese bloque: lo dicen las reglas escritas en el objeto.
fn effective(host: &dyn Host, stack: &ItemStack, state: BlockState) -> bool { host.block_states().is_correct_tool_for_drops(stack, state).unwrap_or(false) && in_rules(host, stack, state) }
/// La herramienta es de las que pican ese bloque (`is_effective`), sin mirar el nivel.
fn in_rules(host: &dyn Host, stack: &ItemStack, state: BlockState) -> bool {
    let Some(id) = stack.item().id(host) else { return false };
    let tags = host.tags();
    DATA.tool_modules(short(id), "is_effective").next().and_then(|m| m["tag"].as_str()).and_then(|t| Identifier::parse(&tag_name(t)).ok()).and_then(|t| tags.key(&t))
        .and_then(|t| state.is_in_tag(tags, t.typed())).unwrap_or(false)
}
fn block_is(p: Option<&Value>, b: &Block, f: &Facts) -> bool {
    let Some(p) = p else { return true };
    match p.as_str().or_else(|| p["type"].as_str()).unwrap_or("").split(':').next_back().unwrap_or("") {
        "inverted" => !block_is(Some(&inner(p)), b, f),
        "requires_tool" => b.needs_tool,
        "can_melt" => b.melts,
        "tag" => f.block(&b.id, p["tag"].as_str().unwrap_or("")),
        _ => true,
    }
}

pub fn break_speed(host: &HostSide<'_>, event: &mut PlayerBreakSpeedEvent) {
    let host: &dyn Host = match host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h };
    let Some(l) = host.entity(event.player).and_then(|e| host.living(e)) else { return };
    let Some(s) = l.with_equipment(host, EquipmentSlot::MainHand, |v| v.project()).flatten() else { return };
    if !s.item().id(host).is_some_and(|i| i.starts_with("tconstruct:")) { return; }
    if stack::is_broken(&s) { event.new_speed = event.new_speed.min(0.3); return; }
    let (Some(g), Some(level)) = (Gear::of(host, &s), l.entity().level(host)) else { return };
    let Some(state) = level.block_state(host, event.pos) else { return };
    let f = facts(host);
    let (b, snap) = (block(host, level, event.pos, state), Snap::of(host, l));
    let ok = effective(host, &s, state);
    let cx = Cx { gear: &g, f: &f, holder: snap.as_ref(), attacker: None, target: None, block: Some(&b) };
    let mult = g.built.multiplier("mining_speed");
    let mut v = event.new_speed;
    // las sumas de los modificadores van sobre la velocidad de la herramienta; prisa, agua y aire ya están dentro
    let factor = if ok { event.original_speed / g.built.stat("mining_speed").max(0.1) } else { event.original_speed };
    let factor = if factor.is_finite() && factor > 0.0 { factor } else { 1.0 };
    v /= factor;
    for m in g.of_kind(&f, "conditional_mining_speed") {
        if (m.json["require_effective"] == true && !ok) || !entity_is(m.json.get("entity"), snap.as_ref(), &f) || !block_is(m.json.get("blocks"), &b, &f) { continue; }
        v = cx.value(&m, v, "mining_speed", "speed");
    }
    if ok {
        let n = g.level("momentum");
        if n > 0.0 { v *= 1.0 + n * snap.as_ref().map_or(0, |s| s.effect(&f, "tconstruct:momentum_harvest")) as f32 / 40.0; }
        let n = g.level("dwarven");
        if n > 0.0 {
            let y = event.pos[1] as f32;
            let (lo, height) = level.height(host).unwrap_or((-64, 384));
            let base = ((lo + height - 192) as f32).max(96.0);
            if y < 64.0 { v += n * ((64.0 - y) / 64.0).clamp(0.0, 2.0) * 6.0 * mult; }
            else if y > base { v *= (1.0 - (y - base) / 128.0 * 0.75).max(0.25); }
        }
    }
    event.new_speed = (v * factor).max(0.0);
}

// ------------------------------------------------------------------ bloques en área
type Dir = [i32; 3];
const UP: Dir = [0, 1, 0];
fn neg(d: Dir) -> Dir { d.map(|v| -v) }
fn cw(d: Dir) -> Dir { [-d[2], 0, d[0]] }
fn go(p: [i32; 3], d: Dir, n: i32) -> [i32; 3] { [p[0] + d[0] * n, p[1] + d[1] * n, p[2] + d[2] * n] }
/// Hacia dónde mira el jugador, en horizontal.
pub fn facing(yaw: f32) -> Dir { [[0, 0, 1], [-1, 0, 0], [0, 0, -1], [1, 0, 0]][((yaw / 90.0 + 0.5).floor() as i32).rem_euclid(4) as usize] }
struct Box3 { width: Dir, height: Dir, depth: Dir, down: bool }
fn directions(kind: &str, side: Dir, yaw: f32, pitch: f32) -> Box3 {
    let look = facing(yaw);
    let depth = if side[1] != 0 { look } else { neg(side) };
    match kind {
        "pitch" if pitch < -60.0 => Box3 { width: cw(look), height: look, depth: UP, down: true },
        "pitch" if pitch > 60.0 => Box3 { width: cw(look), height: look, depth: neg(UP), down: true },
        "pitch" => Box3 { width: cw(look), height: UP, depth: look, down: true },
        "height" => Box3 { width: cw(depth), height: UP, depth, down: false },
        _ if side[1] != 0 => Box3 { width: cw(look), height: look, depth: neg(side), down: true },
        _ => Box3 { width: neg(cw(side)), height: UP, depth: neg(side), down: true },
    }
}
/// Los bloques en área de una herramienta, sin el del centro.
pub fn area(host: &dyn Host, id: &str, expanded: i32, level: LevelRef, at: [i32; 3], side: Dir, look: [f32; 2], valid: &dyn Fn([i32; 3], BlockState) -> bool) -> Vec<[i32; 3]> {
    let ok = |p: [i32; 3]| level.block_state(host, p).is_some_and(|s| valid(p, s));
    let mut mods = DATA.tool_modules(id, "conditional_aoe").chain(DATA.tool_modules(id, "box_aoe")).chain(DATA.tool_modules(id, "circle_aoe")).chain(DATA.tool_modules(id, "vein_aoe")).chain(DATA.tool_modules(id, "tree_aoe"));
    let Some(mut m) = mods.next() else { return vec![] };
    if m["type"] == "tconstruct:conditional_aoe" {
        let log = level.block_state(host, at).and_then(|s| Some(facts(host).block(s.block().id(host)?, "tconstruct:tree_log") || facts(host).block(s.block().id(host)?, "tconstruct:tree_logs"))).unwrap_or(false);
        m = if log { &m["if_true"] } else { &m["if_false"] };
    }
    match short(m["type"].as_str().unwrap_or("")) {
        "box_aoe" => {
            let mut size = [0; 3];
            let mut add = |v: &Value| for (i, k) in ["width", "height", "depth"].iter().enumerate() { size[i] += v[*k].as_i64().unwrap_or(0) as i32; };
            add(&m["bonus"]);
            if let Some(e) = m["expansions"].as_array().filter(|e| !e.is_empty()) { for i in 0..expanded.max(0) as usize { add(&e[i % e.len()]); } }
            if size == [0; 3] { return vec![]; }
            fill(at, &directions(short(m["expansion_direction"].as_str().unwrap_or("side_hit")), side, look[0], look[1]), size, |_| true, ok)
        }
        "circle_aoe" => circle(at, side, look, m["diameter"].as_i64().unwrap_or(1) as i32 + expanded, m["3D"] == true, ok),
        "vein_aoe" => vein(host, level, at, m["max_distance"].as_i64().unwrap_or(0) as i32 + expanded, ok),
        "tree_aoe" => tree(host, level, at, side, look[0], m["width_bonus"].as_i64().unwrap_or(0) as i32 + (expanded + 1) / 2, m["depth_bonus"].as_i64().unwrap_or(0) as i32 + expanded / 2),
        _ => vec![],
    }
}
pub fn circle(at: [i32; 3], side: Dir, look: [f32; 2], diameter: i32, solid: bool, ok: impl Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    if diameter <= 1 { return vec![]; }
    let (r2, e) = (diameter * diameter / 4, diameter / 2);
    fill(at, &directions("side_hit", side, look[0], look[1]), [e, e, if solid { e } else { 0 }], |p| (0..3).map(|i| (p[i] - at[i]).pow(2)).sum::<i32>() <= r2, ok)
}
fn fill(at: [i32; 3], d: &Box3, [w, h, z]: [i32; 3], shape: impl Fn([i32; 3]) -> bool, ok: impl Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    let mut out = vec![];
    for k in 0..=z { for j in (if d.down { -h } else { 0 })..=h { for i in -w..=w {
        let p = go(go(go(at, d.width, i), d.height, j), d.depth, k);
        if p != at && shape(p) && ok(p) { out.push(p); }
    } } }
    out
}
fn vein(host: &dyn Host, level: LevelRef, at: [i32; 3], max: i32, ok: impl Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    let Some(kind) = level.block_state(host, at).map(|s| s.block()) else { return vec![] };
    let (mut out, mut seen, mut todo) = (vec![], HashSet::from([at]), VecDeque::from([(at, 0)]));
    while let Some((p, n)) = todo.pop_front() {
        if p != at { out.push(p); }
        if n >= max || out.len() > 4096 { continue; }
        for d in [UP, neg(UP), [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]] {
            let q = go(p, d, 1);
            if seen.insert(q) && level.block_state(host, q).is_some_and(|s| s.block() == kind) && ok(q) { todo.push_back((q, n + 1)); }
        }
    }
    out
}
struct Tree<'a> { is: &'a dyn Fn([i32; 3]) -> bool, min: [i32; 2], max: [i32; 2], seen: HashSet<[i32; 3]> }
impl Tree<'_> {
    fn outside(&self, p: [i32; 3]) -> bool { p[0] < self.min[0] || p[0] > self.max[0] || p[2] < self.min[1] || p[2] > self.max[1] }
    fn branch(&mut self, p: [i32; 3]) -> bool {
        if !self.outside(p) { return false; }
        let d = |v: i32, i: usize| (v - self.min[i]).abs().min((v - self.max[i]).abs());
        d(p[0], 0) + d(p[2], 1) <= 10 && self.seen.insert(p) && (self.is)(p)
    }
}
/// El tronco hacia arriba y sus ramas (`TreeAOEIterator`).
fn tree(host: &dyn Host, level: LevelRef, at: [i32; 3], side: Dir, yaw: f32, width: i32, depth: i32) -> Vec<[i32; 3]> {
    let Some(kind) = level.block_state(host, at).map(|s| s.block()) else { return vec![] };
    let is = |p: [i32; 3]| level.block_state(host, p).is_some_and(|s| s.block() == kind);
    let solid = |p: [i32; 3]| level.block_state(host, p).and_then(|s| host.block_states().is_solid_render(s)).unwrap_or(false);
    let mut t = Tree { is: &is, min: [at[0], at[2]], max: [at[0], at[2]], seen: HashSet::new() };
    // (sitio, dirección, comprobado)
    let mut todo: VecDeque<([i32; 3], Dir, bool)> = VecDeque::from([(go(at, UP, 1), UP, false)]);
    let mut out = vec![];
    if width > 0 || depth > 0 {
        let deep = if side[1] != 0 { facing(yaw) } else { neg(side) };
        for d in 0..=depth { for w in -width..=width {
            if d == 0 && w == 0 { continue; }
            let p = go(go(at, deep, d), cw(deep), w);
            if !is(p) { continue; }
            todo.push_back((p, UP, true));
            t.min = [t.min[0].min(p[0]), t.min[1].min(p[2])];
            t.max = [t.max[0].max(p[0]), t.max[1].max(p[2])];
        } }
    }
    let sides: [Dir; 4] = [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0]];
    while let Some((p, dir, checked)) = todo.pop_front() {
        if out.len() > 4096 { break; }
        if dir == UP {
            let up = checked || is(p);
            let mut near = |t: &mut Tree<'_>, q: [i32; 3], d: Dir| if t.branch(q) && !solid(go(q, UP, -1)) { todo.push_back((q, d, true)); };
            for d in sides { near(&mut t, go(p, d, 1), if up { d } else { UP }); }
            if !up { continue; }
            for (x, edge_x) in [(-1, t.min[0]), (1, t.max[0])] { for (z, edge_z) in [(-1, t.min[1]), (1, t.max[1])] {
                if p[0] == edge_x && p[2] == edge_z { near(&mut t, [p[0] + x, p[1], p[2] + z], [x, 0, 0]); }
            } }
            todo.push_back((go(p, UP, 1), UP, false));
            if t.outside(p) { t.seen.insert(p); }
        } else {
            for q in [go(p, UP, 1), go(p, dir, 1), go(go(p, dir, 1), UP, 1)] { if t.branch(go(q, UP, 0)) { todo.push_back((q, dir, true)); break; } }
            for r in [cw(dir), neg(cw(dir))] {
                let s = go(p, r, 1);
                for q in [s, go(s, UP, 1), go(s, dir, 1), go(go(s, dir, 1), UP, 1)] { if t.branch(q) { todo.push_back((q, r, true)); break; } }
            }
        }
        out.push(p);
    }
    out
}

/// Al romper el bloque del centro, los demás se rompen al acabar el tick, uno a uno como si los picara el jugador.
pub fn break_block(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) -> Flow {
    if event.cancelled { return Flow::Continue; }
    let Some(p) = host.players().acting_player() else { return Flow::Continue };
    let Some(me) = body(host, p) else { return Flow::Continue };
    if let Some(u) = p.entity().uuid(host) { let k = worn::experience(host, u, 1000, None); lock(&BONUS).get_or_insert_with(HashMap::new).insert(u, k); }
    let Some(s) = me.with_equipment(host, EquipmentSlot::MainHand, |v| v.project()).flatten() else { return Flow::Continue };
    let (Some(g), Some(level)) = (Gear::of(host, &s), me.entity().level(host)) else { return Flow::Continue };
    let f = facts(host);
    let e = me.entity().id();
    let (state, pos) = (event.state, event.pos);
    let first = !AREA.load(Ordering::Relaxed);
    let ok = effective(host, &s, state);
    for m in g.of_kind(&f, "mining_capacity") { if ok || m.json["run_before"] == true { melee::capacity(e, EquipmentSlot::MainHand, &g, &m, 1.0); } }
    if g.level("smelting") > 0.0 && g.has(&f, "harvest") { later(move |h| extra::cook(h, me, EquipmentSlot::MainHand, 1.0)); }
    if ok && first {
        let n = g.level("momentum");
        if n > 0.0 {
            let now = Snap::of(host, me).map_or(0, |s| s.effect(&f, "tconstruct:momentum_harvest"));
            let hardness = host.block_states().destroy_speed(state).unwrap_or(0.0);
            let ticks = ((2.5 * 20.0 * hardness / g.built.stat("mining_speed").max(0.1)) as i32).max(100);
            later(move |h| { give_effect(h, me, "tconstruct:momentum_harvest", ticks, now.min(9)); });
        }
        if g.level("enderporting") > 0.0 {
            later(move |h| if me.random_teleport(h, [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5], None) {
                sound(h, me.entity(), "tconstruct:enderporting", 1.0);
                wear::damage(h, me, EquipmentSlot::MainHand, 2, "tconstruct:enderporting");
            });
        }
    }
    if !ok { return Flow::Continue; }
    if g.level("exchanging") > 0.0 {
        let side = lock(&FACE).as_ref().and_then(|m| m.get(&e).copied()).unwrap_or([0, 1, 0]);
        later(move |h| more::exchange(h, me, pos, state, side));
    }
    if !first { return Flow::Continue; }
    let side = lock(&FACE).as_ref().and_then(|m| m.get(&e).copied()).unwrap_or([0, 1, 0]);
    let list = extra(host, me, &g, &s, level, pos, state, side);
    if !list.is_empty() { later(move |h| break_area(h, p, &list)); }
    Flow::Continue
}
/// Los bloques que caen con el del centro.
#[allow(clippy::too_many_arguments)]
fn extra(host: &dyn Host, me: LivingRef, g: &Gear, s: &ItemStack, level: LevelRef, pos: [i32; 3], state: BlockState, side: Dir) -> Vec<[i32; 3]> {
    let look = me.entity().rotation(host).unwrap_or([0.0, 0.0]);
    let hard = host.block_states().destroy_speed(state).unwrap_or(0.0);
    let expanded = g.built.flags.get("tconstruct:expanded").copied().unwrap_or(0) as i32;
    let can = |_: [i32; 3], x: BlockState| {
        let b = host.block_states();
        let v = b.destroy_speed(x).unwrap_or(-1.0);
        !b.is_air(x).unwrap_or(true) && v != -1.0 && (if hard == 0.0 { v == 0.0 } else { v / hard <= 3.0 }) && effective(host, s, x)
    };
    area(host, &g.tool.id, expanded, level, pos, side, look, &can)
}
/// Lo mismo antes de picar, para dibujar su contorno.
pub fn preview(host: &dyn Host, me: LivingRef, s: &ItemStack, pos: [i32; 3], state: BlockState, side: Dir) -> Option<Vec<[i32; 3]>> {
    if stack::is_broken(s) || !effective(host, s, state) { return None; }
    let g = Gear::of(host, s)?;
    Some(extra(host, me, &g, s, me.entity().level(host)?, pos, state, side))
}
fn break_area(host: &mut dyn ServerHost, p: PlayerRef, list: &[[i32; 3]]) {
    AREA.store(true, Ordering::Relaxed);
    let Some(me) = body(host, p) else { return };
    for at in list {
        // se para si se rompe o si cambia de herramienta
        if gear(host, me, EquipmentSlot::MainHand).is_none() { break; }
        p.destroy_block(host, *at, false);
    }
    AREA.store(false, Ordering::Relaxed);
}
/// Un golpe de clic en `pos` por su cara `side`.
pub fn hit(pos: [i32; 3], side: Dir) -> BlockHit { BlockHit::new([0, 1, 2].map(|i| f64::from(pos[i]) + 0.5 + f64::from(side[i]) * 0.5), side, false) }
