//! Arcos, ballestas y todo lo que se lanza.
//!
//! El juego no deja dibujar a gusto las flechas de vanilla, así que lo lanzado son entidades del mod: la física,
//! los golpes y la recogida son los de `AbstractArrow` y `ThrownTool`, y cada una lleva su objeto para dibujarlo.
use super::*;
use crate::nbt::{self, Get};
use mod_api::{AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, AttachmentSyncCodec, ClipBlock, ClipFluid, ClipOutcome, CodecContext, CollisionContext, EntitySpawn, ExplosionInteraction, ExplosionSettings, GeneralEntityCategory, GeneralSavePolicy, Hand, Holder, HostSide, InteractionResult, JavaString, Registrar, ReleaseUsingEvent, SpawnBody, UseItemEvent};

pub const ENTITY: &str = "tconstruct:projectile";
/// Ticks de uso que da `consume_seconds` (los 72000 del original).
pub const USE_TICKS: i32 = 72000;
const AMMO: &str = "tc_ammo";

#[derive(Clone, Copy, PartialEq, Default)]
enum Kind { #[default] Arrow, Tool, Shuriken, Fluid, Lob }
/// Algo en vuelo o clavado.
#[derive(Clone, Default)]
pub struct Shot {
    stack: Compound, kind: Kind, vel: [f64; 3], damage: f32, crit: bool, pierce: i32, hits: Vec<u32>, knock: f32,
    /// 0 nadie, 1 cualquiera, 2 solo en creativo.
    pickup: u8, slot: i32, water: f32, gravity: f32, charge: f32, mult: f32, power: f32, sound_hit: bool,
    age: i32, ground: i32, face: [i32; 3], block: [i32; 3], life: i32, float: i32, fuse: i32, fire: bool, done: bool, back: bool, mined: bool, reuse: bool,
    mods: Vec<(String, f32)>, data: BTreeMap<String, String>, item: String, dead: bool,
}
fn three(t: Option<&Tag>) -> [f64; 3] { let l = nbt::list(t); [0, 1, 2].map(|i| l.get(i).and_then(nbt::num).unwrap_or(0.0)) }
fn vec3(v: [f64; 3]) -> Tag { Tag::List(v.map(nbt::d).into()) }
impl Shot {
    fn spins(&self) -> bool { self.kind == Kind::Shuriken && !self.data.contains_key(BALL) || self.kind == Kind::Lob && self.item.ends_with("shuriken") }
    fn save(&self) -> Compound {
        let int = |v: i32| Tag::Int(v);
        nbt::comp([
            ("stack", Tag::Compound(self.stack.clone())), ("kind", int(self.kind as i32)), ("vel", vec3(self.vel)), ("damage", nbt::f(self.damage)), ("crit", nbt::b(self.crit)), ("pierce", int(self.pierce)), ("knock", nbt::f(self.knock)),
            ("pickup", int(i32::from(self.pickup))), ("slot", int(self.slot)), ("water", nbt::f(self.water)), ("gravity", nbt::f(self.gravity)), ("charge", nbt::f(self.charge)), ("mult", nbt::f(self.mult)), ("power", nbt::f(self.power)),
            ("age", int(self.age)), ("ground", int(self.ground)), ("face", vec3(self.face.map(f64::from))), ("block", vec3(self.block.map(f64::from))), ("life", int(self.life)), ("float", int(self.float)), ("fuse", int(self.fuse)),
            ("flags", int([self.fire, self.done, self.back, self.mined, self.reuse, self.sound_hit].iter().enumerate().map(|(i, b)| i32::from(*b) << i).sum())),
            ("mods", Tag::Compound(self.mods.iter().map(|(k, v)| (JavaString::from(k.as_str()), nbt::f(*v))).collect())),
            ("data", Tag::Compound(self.data.iter().map(|(k, v)| (JavaString::from(k.as_str()), nbt::s(v))).collect())), ("item", nbt::s(&self.item)),
        ])
    }
    fn load(c: &Compound) -> Shot {
        let f = |k: &str| c.at(k).and_then(nbt::num).unwrap_or(0.0) as f32;
        let i = |k: &str| c.int(k) as i32;
        let map = |k: &str| match c.at(k) { Some(Tag::Compound(m)) => m.clone(), _ => Compound::new() };
        let flag = |n: i32| i("flags") >> n & 1 == 1;
        Shot {
            stack: map("stack"), kind: match i("kind") { 1 => Kind::Tool, 2 => Kind::Shuriken, 3 => Kind::Fluid, 4 => Kind::Lob, _ => Kind::Arrow }, vel: three(c.at("vel")), damage: f("damage"), crit: i("crit") != 0, pierce: i("pierce"), hits: vec![], knock: f("knock"),
            pickup: i("pickup") as u8, slot: i("slot"), water: f("water"), gravity: f("gravity"), charge: f("charge"), mult: f("mult"), power: f("power"), age: i("age"), ground: i("ground"),
            face: three(c.at("face")).map(|v| v as i32), block: three(c.at("block")).map(|v| v as i32), life: i("life"), float: i("float"), fuse: i("fuse"),
            fire: flag(0), done: flag(1), back: flag(2), mined: flag(3), reuse: flag(4), sound_hit: flag(5),
            mods: map("mods").iter().map(|(k, v)| (k.to_string_lossy(), nbt::num(v).unwrap_or(0.0) as f32)).collect(),
            data: map("data").iter().filter_map(|(k, v)| Some((k.to_string_lossy(), nbt::text(v)?))).collect(), item: c.str("item").unwrap_or_default(), dead: false,
        }
    }
    fn gear(&self) -> Gear {
        let built = Built { modifiers: self.mods.clone(), multipliers: [("projectile_damage".to_owned(), self.mult)].into_iter().collect(), ..Default::default() };
        Gear { item: self.item.clone(), tool: Tool { id: short(&self.item).to_owned(), data: self.data.clone(), ..Default::default() }, built: Arc::new(built), damage: 0, max: 0 }
    }
    fn level(&self, m: &str) -> f32 { self.mods.iter().find(|e| short(&e.0) == m).map_or(0.0, |e| e.1) }
    fn flag(&self, k: &str) -> f32 { self.data.get(&format!("tconstruct:{k}")).and_then(|v| v.parse().ok()).unwrap_or(0.0) }
}
/// Lo que el cliente necesita para dibujarlo.
#[derive(Clone, Default, PartialEq)]
pub struct Look { pub stack: Compound, pub spin: bool, pub stuck: bool }
pub struct Keys { shot: AttachmentKey<Shot>, pub look: AttachmentKey<Look> }
pub static KEYS: std::sync::OnceLock<Keys> = std::sync::OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    if let Err(e) = r.declare_general_entity("projectile", GeneralEntityCategory::Misc, 0.5, 0.5, None, GeneralSavePolicy::Save, false, false, true, None, 4, 1, 1, &[]) { log::error!("proyectil: {e:?}"); return; }
    let save = AttachmentCodec::new(|s: &Shot, _: &CodecContext| Ok::<_, AttachmentError>(Some(s.save())), |c, _| Ok(Shot::load(c)));
    let look_out = |l: &Look, _: &CodecContext| Ok::<_, AttachmentError>(Some(nbt::comp([("stack", Tag::Compound(l.stack.clone())), ("spin", nbt::b(l.spin)), ("stuck", nbt::b(l.stuck))])));
    let look_in = |c: &Compound, _: &CodecContext| Ok::<_, AttachmentError>(Look { stack: match c.at("stack") { Some(Tag::Compound(s)) => s.clone(), _ => Compound::new() }, spin: c.int("spin") != 0, stuck: c.int("stuck") != 0 });
    let shot = r.register_attachment_type(AttachmentDescriptor::new("tconstruct:projectile", Shot::default).serialize(save));
    let look = r.register_attachment_type(AttachmentDescriptor::new("tconstruct:projectile_look", Look::default).serialize(AttachmentCodec::new(look_out, look_in)).sync(AttachmentSyncCodec::new(|l, c, _| Ok(Some(nbt::comp([("stack", Tag::Compound(l.stack.clone())), ("spin", nbt::b(l.spin)), ("stuck", nbt::b(l.stuck))]))).inspect(|_| { let _ = c; }), look_in)));
    match (shot, look) { (Ok(shot), Ok(look)) => { let _ = KEYS.set(Keys { shot, look }); } (a, b) => log::error!("datos del proyectil: {:?} {:?}", a.err(), b.err()) }
}

// ------------------------------------------------------------------ estadísticas que dependen de quien la usa
pub fn stat(host: &dyn Host, g: &Gear, f: &Facts, who: Option<&Snap>, name: &str) -> f32 { stat_from(host, g, f, who, name, g.built.stat(name)) }
fn stat_from(host: &dyn Host, g: &Gear, f: &Facts, who: Option<&Snap>, name: &str, base: f32) -> f32 {
    let Some(who) = who else { return base };
    if !tool::supports(name, &g.item, f) { return base; }
    let cx = Cx { gear: g, f, holder: Some(who), attacker: Some(who), target: None, block: None };
    let mult = g.built.multiplier(name);
    let mut v = base;
    for m in g.of_kind(f, "conditional_stat") {
        if short(m.text("stat")) == name && entity_is(m.json.get("entity"), Some(who), f) { v = cx.value(&m, v, name, "value"); }
    }
    match name {
        "draw_speed" => { let l = g.level("momentum"); if l > 0.0 { v *= 1.0 + l * who.effect(f, "tconstruct:momentum_ranged") as f32 / 40.0; } }
        "velocity" => {
            let (l, y) = (g.level("dwarven"), who.pos[1] as f32);
            if l > 0.0 {
                let (lo, height) = host.entity(who.id).and_then(|e| e.level(host)).and_then(|x| x.height(host)).unwrap_or((-64, 384));
                let top = ((lo + height - 192) as f32).max(96.0);
                if y < 64.0 { v += l * ((64.0 - y) / 64.0).clamp(0.0, 2.0) * 0.05 * mult; } else if y > top { v *= (1.0 - (y - top) / 128.0 * 0.75).max(0.25); }
            }
        }
        "projectile_damage" => {
            v += who.effect(f, "tconstruct:insatiable_ranged") as f32 * g.level("insatiable") / 4.0 * mult;
            let l = g.level("conducting");
            if l > 0.0 && who.fire_ticks > 0 {
                let mut b = (who.fire_ticks as f32 / 200.0).min(1.0);
                if who.effect(f, "minecraft:fire_resistance") > 0 { b /= 2.0; }
                v *= 1.0 + b * l * 0.2;
            }
        }
        _ => {}
    }
    v.max(0.0)
}
/// Cuántos ticks tarda en tensarse.
pub fn drawtime(host: &dyn Host, g: &Gear, f: &Facts, who: Option<&Snap>) -> f32 {
    let factor = g.modules(f).filter_map(|m| m.json.get("drawtime_multiplier").and_then(Value::as_f64)).next().unwrap_or(1.0) as f32;
    let mut speed = stat(host, g, f, who, "draw_speed");
    let melee = g.built.level("throwing") > 0.0 || g.of_kind(f, "sling_knockback").next().is_some();
    if melee && g.has(f, "melee/weapon") { speed *= g.built.stat("attack_speed"); }
    (20.0 * factor / speed.max(0.01)).ceil().max(1.0)
}
fn inaccuracy(host: &dyn Host, g: &Gear, f: &Facts, who: Option<&Snap>) -> f32 { 3.0 * (1.0 / stat(host, g, f, who, "accuracy").max(0.01) - 1.0) }

// ------------------------------------------------------------------ munición
#[derive(Clone)]
enum From { Slot(u32), Endless { cost: i32 }, Bag { modifier: String, slot: usize } }
struct Ammo { stack: ItemStack, from: From }
fn in_tag(host: &dyn Host, s: &ItemStack, tag: &str) -> bool { s.item().id(host).is_some_and(|i| stack::HostTags(host).has(i, tag)) }
fn is_id(host: &dyn Host, s: &ItemStack, id: &str) -> bool { s.item().id(host).is_some_and(|i| i == id) }
fn slots(host: &dyn Host, p: PlayerRef) -> Vec<(u32, ItemStack)> {
    p.with_inventory(host, |v| (0..41u32).filter(|s| !(36..40).contains(s)).filter_map(|s| Some((s, v.get(s)?.project()?))).collect()).unwrap_or_default()
}
/// Manos primero y luego la bolsa, como el original.
fn find(host: &dyn Host, p: PlayerRef, g: &Gear, f: &Facts, bow: u32) -> Option<Ammo> {
    let ballista = g.has(f, "ranged/ballistas") && g.built.flags.contains_key("tconstruct:ballista");
    let crossbow = g.has(f, "ranged/crossbows");
    let selected = p.selected_slot(host).unwrap_or(0) as u32;
    let mut all = slots(host, p);
    all.sort_by_key(|(s, _)| if *s == selected { 0 } else if *s == 40 { 1 } else { *s + 2 });
    let whole = |s: &ItemStack| !stack::is_broken(s);
    let fits = |s: u32, x: &ItemStack| s != bow && (in_tag(host, x, "minecraft:arrows")
        || (s == selected || s == 40) && (crossbow && is_id(host, x, "minecraft:firework_rocket") || ballista && whole(x) && in_tag(host, x, "tconstruct:modifiable/ballista_ammo")));
    let mut out = if g.built.flags.contains_key("tconstruct:skip_inventory_ammo") { None } else { all.into_iter().find(|(s, x)| fits(*s, x)).map(|(s, stack)| Ammo { stack, from: From::Slot(s) }) };
    // el primer modificador que ofrezca algo gana, como en el original
    let me = p.with_inventory(host, |v| v.get(bow)?.project()).flatten();
    for m in g.modules(f) {
        match m.kind {
            "infinity" => {
                if m.json["check_standard_arrows"] != false && out.is_some() { continue; }
                let id = m.json["ammo"].as_str().or_else(|| m.json["ammo"]["item"].as_str()).unwrap_or("minecraft:arrow");
                // la flecha de cristal del original es una munición sin objeto propio en la mano
                let key = Identifier::parse(id).ok().and_then(|i| host.item_key(&i)).or_else(|| host.item_key(&Identifier::parse("minecraft:arrow").ok()?));
                if let Some(k) = key { out = Some(Ammo { stack: ItemStack::of(k), from: From::Endless { cost: m.json["durability_usage"].as_i64().unwrap_or(0) as i32 } }); break; }
            }
            "bulk_quiver" | "trick_quiver" => {
                if m.kind == "bulk_quiver" && m.json["check_standard_arrows"] != false && out.is_some() { continue; }
                let any = |x: &ItemStack| in_tag(host, x, "minecraft:arrows") || crossbow && is_id(host, x, "minecraft:firework_rocket") || ballista && whole(x) && in_tag(host, x, "tconstruct:modifiable/ballista_ammo");
                if let Some((slot, stack)) = me.as_ref().and_then(|s| crate::inventory::ammo(host, s, g, f, &m, &any)) { out = Some(Ammo { stack, from: From::Bag { modifier: m.id.to_owned(), slot } }); break; }
            }
            _ => {}
        }
    }
    if out.is_none() && p.is_creative(host).unwrap_or(false) && !g.built.flags.contains_key("tconstruct:skip_inventory_ammo") {
        out = host.item_key(&Identifier::parse("minecraft:arrow").ok()?).map(|k| Ammo { stack: ItemStack::of(k), from: From::Endless { cost: 0 } });
    }
    out
}
/// Saca hasta `want` de la misma munición.
fn take(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, ammo: &Ammo, bow: u32, want: u32) -> ItemStack {
    let creative = p.is_creative(host).unwrap_or(false);
    match &ammo.from {
        _ if creative => ammo.stack.clone().times(want),
        From::Endless { cost } => { wear::damage(host, me, hand_slot(hand), *cost * want as i32, "tconstruct:crystalshot"); ammo.stack.clone().times(want) }
        From::Bag { modifier, slot } => { let n = crate::inventory::take(host, p, bow, modifier, *slot, want); ammo.stack.clone().times(n) }
        From::Slot(first) => {
            let first = *first;
            let mut got = 0;
            let mut list = slots(host, p);
            list.sort_by_key(|(s, _)| *s != first);
            for (s, x) in list {
                if got >= want { break; }
                if s == bow || !same(&x, &ammo.stack) { continue; }
                let n = x.count().min(want - got);
                got += n;
                let _ = p.set_inventory_slot(host, s, x.shrink(n));
            }
            ammo.stack.clone().times(got)
        }
    }
}
fn same(a: &ItemStack, b: &ItemStack) -> bool { a.clone().times(1) == b.clone().times(1) }

// ------------------------------------------------------------------ usar el arma
fn weapon_slot(host: &dyn Host, p: PlayerRef, hand: Hand) -> u32 { if hand == Hand::Off { 40 } else { p.selected_slot(host).unwrap_or(0) as u32 } }
/// La ballesta cargada guarda su munición con su cuenta.
pub fn loaded(s: &ItemStack) -> Option<&Compound> { match stack::custom(s)?.at(AMMO)? { Tag::Compound(c) => Some(c), _ => None } }
fn set_loaded(s: &mut ItemStack, c: Option<Compound>) { stack::set_custom(s, |x| match c { Some(c) => { x.insert(AMMO.into(), Tag::Compound(c)); } None => { x.remove(&JavaString::from(AMMO)); } }); }

pub fn use_item(side: HostSide, event: &UseItemEvent<'_>) -> Option<InteractionResult> {
    let host: &dyn Host = match &side { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h };
    let server = matches!(side, HostSide::Server(_));
    let id = event.stack.item().id(host)?.to_owned();
    if !id.starts_with("tconstruct:") { return None; }
    if stack::is_broken(event.stack) { return Some(InteractionResult::Fail); }
    let f = facts(host);
    let g = Gear::read(&id, event.stack, &f)?;
    let (player, hand) = (event.player, event.hand);
    let p = host.player(player);
    if g.has(&f, "ammo/thrown") {
        if server { later(move |h| toss(h, player, hand)); }
        return Some(InteractionResult::Success);
    }
    let bow = g.has(&f, "ranged/bows");
    if g.has(&f, "ranged/crossbows") && loaded(event.stack).is_some() {
        if server { later(move |h| fire_crossbow(h, player, hand)); }
        return Some(InteractionResult::Consume);
    }
    if bow {
        // el cliente puede no ver la bolsa: entonces decide el servidor
        let p = p?;
        let me = body(host, p)?;
        let snap = Snap::of(host, me);
        let empty = find(host, p, &g, &f, weapon_slot(host, p, hand)).is_none();
        if server && empty && !g.built.modifiers.iter().any(|(m, _)| DATA.in_own_tag("modifiers", m, "tconstruct:charge_empty_bow_with_drawtime") || DATA.in_own_tag("modifiers", m, "tconstruct:charge_empty_bow_without_drawtime")) { return Some(InteractionResult::Fail); }
        if server {
            let e = me.entity();
            let crossbow = g.has(&f, "ranged/crossbows");
            let ticks = drawtime(host, &g, &f, snap.as_ref());
            later(move |h| if let (Some(l), Some(at)) = (e.level(h), e.position(h)) {
                if crossbow { l.play_sound(h, "minecraft:item.crossbow.quick_charge_1", at, SoundSource::Players, 0.75, 1.0, None); lock(&LOADING).push((e.id(), ticks as i32)); }
                else { l.play_sound(h, "tconstruct:longbow.charge", at, SoundSource::Players, 0.75, 1.0, None); }
            });
        }
        return None;
    }
    // mano izquierda: dagas, doble empuñadura y parar golpes
    let parry = g.level("parrying") > 0.0;
    if hand == Hand::Off && g.built.flags.contains_key("tconstruct:duel_wielding") {
        if !server { return if parry { None } else { Some(InteractionResult::Pass) }; }
        let me = p.and_then(|p| body(host, p))?;
        let now = me.entity().level(host).and_then(|l| l.game_time(host)).unwrap_or(0);
        if lock(&OFFHAND).get(&player).is_some_and(|t| now < *t && *t - now < 200) { return if parry { Some(InteractionResult::Fail) } else { use_rest(host, event, &g, server) }; }
        let wait = (20.0 / g.built.stat("attack_speed").max(0.1)).ceil() as i64;
        lock(&OFFHAND).insert(player, now + wait);
        later(move |h| offhand(h, player));
        if !parry { return Some(InteractionResult::Consume); }
        lock(&PARRY).push((me.entity().id(), 20, g.item.clone(), wait as i32));
        return None;
    }
    if parry && g.level("blocking") <= 0.0 { return Some(InteractionResult::Pass); }
    // el cubo integrado recoge del suelo
    if let Some(m) = g.modules(&f).find(|m| m.kind == "bucket") && !crate::core::worktable::on_attack(&g.tool, m.id) && server && let Some(me) = p.and_then(|p| body(host, p)) && me.entity().is_crouching(host) == Some(false) {
        let HostSide::Server(h) = side else { return None };
        if interact::scoop(&mut *h, player, hand) { return Some(InteractionResult::Success); }
        return use_rest(h, event, &g, true);
    }
    use_rest(host, event, &g, server)
}
fn use_rest(host: &dyn Host, event: &UseItemEvent<'_>, g: &Gear, server: bool) -> Option<InteractionResult> {
    let (f, p) = (facts(host), host.player(event.player));
    // bolas de slime: salen al momento, si queda alguna
    if let Some(m) = g.modules(&f).find(|m| m.kind == "fireball") && let Some(p) = p {
        let (player, hand) = (event.player, event.hand);
        if slime_ammo(host, p, g, &f, m.json, weapon_slot(host, p, hand)).is_some() {
            if server { later(move |h| slime(h, player, hand)); }
            return Some(InteractionResult::Success);
        }
    }
    // escupir y beber del depósito
    let (spits, slurps) = (g.level("spitting"), g.level("slurping"));
    if spits > 0.0 || slurps > 0.0 {
        let tank = fluids::tank(event.stack);
        if spits > 0.0 && tank.as_ref().is_some_and(|t| fluids::recipe(host, &t.id).is_some()) { return None; }
        if slurps > 0.0 && spits <= 0.0 && let (Some(t), Some(me)) = (&tank, p.and_then(|p| body(host, p))) && fluids::drinkable(host, t, me) { return None; }
        if g.built.stat("hunger") <= 0.0 && !g.modules(&f).any(|m| m.kind == "throwing" || m.kind.starts_with("sling_")) { return Some(InteractionResult::Pass); }
    }
    None
}
/// Ballestas cargándose: a quién y cuántos ticks faltan para el chasquido.
static LOADING: Mutex<Vec<(u32, i32)>> = Mutex::new(vec![]);
/// Cuándo puede volver a pegar la mano izquierda de cada jugador, y quién está parando golpes (ticks que le quedan, objeto y espera).
static OFFHAND: Mutex<std::collections::BTreeMap<u128, i64>> = Mutex::new(std::collections::BTreeMap::new());
static PARRY: Mutex<Vec<(u32, i32, String, i32)>> = Mutex::new(vec![]);
/// Golpe con la herramienta de la mano izquierda a lo que se tenga delante.
fn offhand(host: &mut dyn ServerHost, player: u128) {
    let Some(me) = host.player(player).and_then(|p| body(host, p)) else { return };
    let e = me.entity();
    let Some(g) = gear(host, me, EquipmentSlot::OffHand) else { return };
    me.swing(host, Hand::Off, true);
    let (Some(level), Some(eye), Some(r)) = (e.level(host), e.eye_position(host), e.rotation(host)) else { return };
    let (look, reach) = (aim(r[1], r[0]), me.attribute_value(host, "minecraft:entity_interaction_range").unwrap_or(3.0));
    let mut end = [0, 1, 2].map(|i| eye[i] + look[i] * reach);
    if let Ok(ClipOutcome::Hit(h)) = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::None, CollisionContext::Entity(e)) { end = h.location; }
    let Some(t) = level.ray_trace_nearest_entity(host, eye, end, 0.0, Some(e), &mut |x| host_living(host, x)).ok().flatten().map(|h| h.entity) else { return };
    if g.built.flags.contains_key("tconstruct:no_melee") { say(host, me, "tconstruct:toy_squeak", 1.0, 1.0); return; }
    melee::bonk(host, me, EquipmentSlot::OffHand, t, &g, 1.0, 1.0);
}
pub fn stopped() { lock(&LOADING).clear(); lock(&OFFHAND).clear(); lock(&PARRY).clear(); }
pub fn server_tick(host: &mut dyn ServerHost) {
    let mut list = std::mem::take(&mut *lock(&PARRY));
    list.retain_mut(|(id, left, item, wait)| {
        let Some(l) = host.entity(*id).and_then(|e| host.living(e)) else { return false };
        *left -= 1;
        let using = l.used_item_hand(host).is_some();
        if using && *left > 0 || *left >= 18 { return true; }
        if using { l.release_using_item(host); }
        if let Some(p) = l.player(host) { p.set_item_cooldown(host, item, *wait); }
        false
    });
    lock(&PARRY).extend(list);
    let mut list = std::mem::take(&mut *lock(&LOADING));
    list.retain_mut(|(id, left)| {
        let Some(l) = host.entity(*id).and_then(|e| host.living(e)) else { return false };
        if l.used_item_hand(host).is_none() || l.item_use_remaining(host).unwrap_or(0) <= 0 { return false; }
        *left -= 1;
        if *left == 0 { sound(host, l.entity(), "minecraft:item.crossbow.loading_middle", 1.0); }
        *left > 0
    });
    lock(&LOADING).extend(list);
}

pub fn release(side: HostSide, event: &ReleaseUsingEvent<'_>) {
    let HostSide::Server(host) = side else { return };
    let host: &mut dyn ServerHost = &mut *host;
    let Some(me) = event.entity.and_then(|e| host.entity(e as u32)).and_then(|e| host.living(e)) else { return };
    // al soltar, el juego ya puede haber olvidado con qué mano era
    let hand = me.used_item_hand(host).unwrap_or_else(|| if me.with_equipment(host, EquipmentSlot::MainHand, |v| v.project()).flatten().as_ref() == Some(event.stack) { Hand::Main } else { Hand::Off });
    let used = USE_TICKS - event.time_left;
    let Some(p) = me.player(host) else { return };
    let Some(g) = Gear::of(host, event.stack) else { return };
    let f = facts(host);
    if g.has(&f, "ranged/longbows") { later(move |h| loose(h, p, me, hand, used)); }
    else if g.has(&f, "ranged/crossbows") { later(move |h| load(h, p, me, hand, used)); }
    else if g.level("spitting") > 0.0 && fluids::tank(event.stack).is_some_and(|t| fluids::recipe(host, &t.id).is_some()) { later(move |h| spit(h, p, me, hand, used)); }
    else if g.level("throwing") > 0.0 { later(move |h| throw(h, p, me, hand, used)); }
    else if g.modules(&f).any(|m| m.kind.starts_with("sling_") && m.kind != "sling_force") { later(move |h| sling(h, p, me, hand, used)); }
}
fn held(host: &dyn Host, me: LivingRef, hand: Hand) -> Option<(ItemStack, Gear)> {
    let s = me.with_equipment(host, hand_slot(hand), |v| v.project()).flatten()?;
    let g = Gear::of(host, &s)?;
    Some((s, g))
}
fn say(host: &mut dyn ServerHost, me: LivingRef, id: &str, volume: f32, pitch: f32) {
    let e = me.entity();
    if let (Some(l), Some(at)) = (e.level(host), e.position(host)) { l.play_sound(host, id, at, SoundSource::Players, volume, pitch, None); }
}

/// Soltar el arco.
fn loose(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, used: i32) {
    let Some((_, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    let Some(snap) = Snap::of(host, me) else { return };
    let who = Some(&snap);
    let at = weapon_slot(host, p, hand);
    let Some(ammo) = find(host, p, &g, &f, at) else { return };
    let charge = (used as f32 / drawtime(host, &g, &f, who)).min(1.0);
    let mut velocity = stat(host, &g, &f, who, "velocity");
    let mut power = charge * velocity;
    if power < 0.1 { return; }
    let thrown = in_tag(host, &ammo.stack, "tconstruct:modifiable/ballista_ammo");
    let want = if thrown { 1 } else { 1 + g.built.flags.get("tconstruct:multishot").copied().unwrap_or(0) as u32 };
    let creative = p.is_creative(host).unwrap_or(false);
    let endless = matches!(ammo.from, From::Endless { .. });
    let shots = take(host, p, me, hand, &ammo, at, want);
    let n = shots.count();
    let mut water = 0.6;
    if thrown && let Some(t) = Gear::of(host, &shots) {
        let v = stat(host, &t, &f, who, "velocity");
        power *= v * stat(host, &t, &f, who, "draw_speed") / 1.5;
        if t.has(&f, "melee/weapon") { power *= t.built.stat("attack_speed"); }
        velocity *= v;
        water = t.built.stat("water_inertia");
    }
    let miss = inaccuracy(host, &g, &f, who);
    for i in 0..n {
        let angle = -5.0 * (n - 1) as f32 + 10.0 * i as f32;
        let mut s = shot(host, &shots, if thrown { Kind::Tool } else { Kind::Arrow }, creative || endless);
        s.crit = charge >= 1.0;
        s.charge = charge;
        s.power = velocity;
        s.water = if thrown { water } else { s.water };
        s.slot = if let (true, From::Slot(x)) = (thrown, &ammo.from) { *x as i32 } else { -1 };
        s.damage = stat_from(host, &g, &f, who, "projectile_damage", s.damage - 2.0 + g.built.stat("projectile_damage"));
        launch(host, me, s, &shots, Some((&g, hand)), [angle, 0.0], power * 3.0, miss, i == n / 2);
        say(host, me, if thrown { "minecraft:item.trident.throw" } else { "minecraft:entity.arrow.shoot" }, 1.0, 1.0 / (random() * 0.4 + 1.2) + charge * 0.5 + angle / 10.0);
    }
    wear::damage(host, me, hand_slot(hand), n as i32 * if thrown { 3 } else { 1 }, "");
}
/// Escupir el líquido del depósito.
fn spit(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, used: i32) {
    let Some((s, g)) = held(host, me, hand) else { return };
    let (f, Some(snap), Some(tank)) = (facts(host), Snap::of(host, me), fluids::tank(&s)) else { return };
    let Some(r) = fluids::recipe(host, &tank.id) else { return };
    let who = Some(&snap);
    let charge = (used as f32 / (drawtime(host, &g, &f, who) * 1.5)).min(1.0);
    if charge <= 0.0 { return; }
    let power = charge * stat(host, &g, &f, who, "projectile_damage");
    let shots = (g.level("spitting") as i64).max(1);
    let amount = tank.amount.min((r.amount as f32 * power) as i64 * shots) / shots;
    if amount <= 0 { return; }
    let velocity = stat(host, &g, &f, who, "velocity") * charge * 3.0;
    let (miss, water) = (inaccuracy(host, &g, &f, who), stat(host, &g, &f, who, "water_inertia").clamp(0.0, 0.99));
    for i in 0..shots {
        let angle = -5.0 * (shots - 1) as f32 + 10.0 * i as f32;
        let mut x = Shot { kind: Kind::Fluid, stack: nbt::comp([("fluid", nbt::s(&tank.id))]), power, knock: 1.0, water: if water > 0.0 { water } else { 0.6 }, gravity: 0.06, mult: 1.0, slot: -1, ground: -1, fuse: -1, ..Default::default() };
        x.data.insert("fluid".into(), tank.id.clone());
        x.data.insert("amount".into(), amount.to_string());
        if let Some(p) = &tank.potion { x.data.insert("potion".into(), p.clone()); }
        launch(host, me, x, &s, Some((&g, hand)), [angle, 0.0], velocity, miss, i == shots / 2);
        say(host, me, "minecraft:entity.llama.spit", 1.0, 1.0 / (random() * 0.4 + 1.2) + charge * 0.5 + angle / 10.0);
    }
    if p.is_creative(host) != Some(true) { fluids::spend(host, me, hand_slot(hand), amount * shots); }
    wear::damage(host, me, hand_slot(hand), shots as i32, "tconstruct:spitting");
}
impl Shot {
    fn fluid(&self) -> Option<crate::core::smeltery::Fluid> { Some(crate::core::smeltery::Fluid { id: self.data.get("fluid")?.clone(), amount: self.data.get("amount")?.parse().ok()?, potion: self.data.get("potion").cloned() }) }
}
/// El líquido lanzado llega a algo.
fn splat(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, target: Option<EntityRef>, block: [i32; 3], face: [i32; 3], at: [f64; 3], me: Option<LivingRef>) {
    let (Some(mut f), Some(level)) = (s.fluid(), e.level(host)) else { s.dead = true; return };
    let cx = fluids::Spot { level, me, direct: Some(e), vel: s.vel, target, pos: block, face, at };
    if let Some(t) = target {
        let h = s.vel[0].hypot(s.vel[2]);
        if s.knock > 0.0 && h > 1e-6 { let k = f64::from(s.knock) * 0.6 / h; let _ = t.push(host, [s.vel[0] * k, 0.1, s.vel[2] * k]); let _ = t.sync_velocity(host); }
        f.amount -= fluids::apply(host, &f, s.power, cx, true);
        s.hits.push(t.id());
    } else {
        f.amount -= fluids::apply(host, &f, s.power, cx, false);
        for d in fluids::sides(s.vel) {
            if f.amount <= 0 { break; }
            let go = |p: [i32; 3]| [0, 1, 2].map(|i| p[i] - d[i]);
            f.amount -= fluids::apply(host, &f, s.power, fluids::Spot { pos: go(block), at: [0, 1, 2].map(|i| at[i] - f64::from(d[i])), ..cx }, false);
        }
        f.amount = 0;
    }
    sound(host, e, "minecraft:entity.generic.splash", 1.6);
    if f.amount <= 0 { s.dead = true; } else { s.data.insert("amount".into(), f.amount.to_string()); }
}
/// Cargar la ballesta: al soltar con la cuerda tensa la munición queda dentro.
fn load(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, used: i32) {
    let Some((mut s, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    if loaded(&s).is_some() || (used as f32) < drawtime(host, &g, &f, Snap::of(host, me).as_ref()) { return; }
    let at = weapon_slot(host, p, hand);
    let Some(ammo) = find(host, p, &g, &f, at) else { return };
    let endless = matches!(ammo.from, From::Endless { .. });
    let got = take(host, p, me, hand, &ammo, at, 1 + g.built.flags.get("tconstruct:multishot").copied().unwrap_or(0) as u32);
    let Some(mut c) = got.to_nbt(host) else { return };
    if endless { c.insert("tc_endless".into(), nbt::b(true)); }
    // `take` puede haber gastado la propia ballesta
    if let Some((now, _)) = held(host, me, hand) { s = now; }
    set_loaded(&mut s, Some(c));
    let _ = me.set_hand_item(host, hand, Some(s));
    say(host, me, "minecraft:item.crossbow.loading_end", 1.0, 1.0 / (random() * 0.5 + 1.0) + 0.2);
}
/// Con la ballesta cargada, el clic izquierdo también dispara.
pub fn shoot_loaded(host: &mut dyn ServerHost, p: PlayerRef, s: &ItemStack) -> bool {
    if loaded(s).is_none() { return false; }
    let Some(player) = p.entity().uuid(host) else { return false };
    fire_crossbow(host, player, Hand::Main);
    true
}
fn fire_crossbow(host: &mut dyn ServerHost, player: u128, hand: Hand) {
    let Some((p, me)) = host.player(player).and_then(|p| Some((p, body(host, p)?))) else { return };
    let Some((mut s, g)) = held(host, me, hand) else { return };
    let Some(c) = loaded(&s).cloned() else { return };
    let endless = c.int("tc_endless") != 0;
    set_loaded(&mut s, None);
    let _ = me.set_hand_item(host, hand, Some(s));
    let Some(ammo) = ItemStack::from_nbt(host, &c) else { return };
    let f = facts(host);
    let snap = Snap::of(host, me);
    let who = snap.as_ref();
    let velocity = stat(host, &g, &f, who, "velocity");
    let miss = inaccuracy(host, &g, &f, who);
    let creative = p.is_creative(host).unwrap_or(false);
    let n = ammo.count();
    let firework = is_id(host, &ammo, "minecraft:firework_rocket");
    for i in 0..n {
        let angle = -5.0 * (n - 1) as f32 + 10.0 * i as f32;
        if firework { rocket(host, me, &ammo, angle, velocity * 1.5, miss); }
        else {
            let mut x = shot(host, &ammo, Kind::Arrow, creative || endless);
            x.crit = true;
            x.charge = 1.0;
            x.power = velocity;
            x.damage = stat_from(host, &g, &f, who, "projectile_damage", x.damage - 2.0 + g.built.stat("projectile_damage"));
            launch(host, me, x, &ammo, Some((&g, hand)), [0.0, angle], velocity * 3.0, miss, i == n / 2);
        }
        say(host, me, "minecraft:item.crossbow.shoot", 1.0, if i == n / 2 { 1.0 } else { 1.0 / (random() * 0.5 + 1.8) + if i % 2 == 0 { 0.53 } else { 0.43 } });
    }
    wear::damage(host, me, hand_slot(hand), if firework { 3 } else { n as i32 }, "");
}
fn rocket(host: &mut dyn ServerHost, me: LivingRef, s: &ItemStack, angle: f32, power: f32, miss: f32) {
    let e = me.entity();
    let (Some(l), Some(eye), Some(r), Some(item)) = (e.level(host), e.eye_position(host), e.rotation(host), s.clone().times(1).to_nbt(host)) else { return };
    let v = scatter(aim(r[1], r[0] + angle), miss).map(|x| x * f64::from(power));
    let c = nbt::comp([("FireworksItem", Tag::Compound(item)), ("Motion", vec3(v)), ("ShotAtAngle", nbt::b(true)), ("LifeTime", Tag::Int(20))]);
    if let Err(x) = l.summon(host, "minecraft:firework_rocket", [eye[0], eye[1] - 0.15, eye[2]], c) { log::warn!("cohete: {x:?}"); }
}
/// Lanzar la herramienta de la mano (jabalinas y el modificador «throwing»).
fn throw(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, used: i32) {
    if used <= 10 { return; }
    let Some((s, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    let snap = Snap::of(host, me);
    let who = snap.as_ref();
    let charge = (used as f32 / drawtime(host, &g, &f, who)).min(1.0);
    let velocity = stat(host, &g, &f, who, "velocity");
    let creative = p.is_creative(host).unwrap_or(false);
    let mut x = shot(host, &s, Kind::Tool, creative);
    x.charge = charge;
    x.power = velocity;
    x.water = g.built.stat("water_inertia");
    x.slot = weapon_slot(host, p, hand) as i32;
    let miss = inaccuracy(host, &g, &f, who);
    if launch(host, me, x, &s, None, [0.0, 0.0], charge * velocity * 2.0, miss, true).is_none() { return; }
    if !creative { let _ = me.set_hand_item(host, hand, None); }
    say(host, me, "minecraft:item.trident.throw", 1.0, 1.0);
}
/// Los objetos arrojadizos sueltos: bola luminosa, bola explosiva y los shurikens de cuarzo y de pedernal.
pub fn lob(host: &mut dyn ServerHost, player: u128, hand: Hand) {
    let Some((p, me)) = host.player(player).and_then(|p| Some((p, body(host, p)?))) else { return };
    let Some(s) = me.with_equipment(host, hand_slot(hand), |v| v.project()).flatten() else { return };
    let mut x = shot(host, &s, Kind::Lob, true);
    (x.damage, x.knock, x.gravity) = match short(&x.item) { "quartz_shuriken" => (5.0, 0.4, 0.03), "flint_shuriken" => (3.0, 0.6, 0.03), _ => (0.0, 0.0, 0.03) };
    x.water = 0.8;
    let spin = x.spins();
    if launch(host, me, x, &s, None, [0.0, 0.0], 1.5, 1.0, true).is_none() { return; }
    say(host, me, if spin { "tconstruct:throw.shuriken" } else { "tconstruct:throw.throwball" }, 0.5, 0.4 / (random() * 0.4 + 0.8));
    if spin { let id = s.item().id(host).unwrap_or("").to_owned(); let _ = p.set_item_cooldown(host, &id, 4); }
    if !p.is_creative(host).unwrap_or(false) { let _ = me.set_hand_item(host, hand, s.shrink(1)); }
}
/// Marca de las bolas de slime, con su tipo de daño.
const BALL: &str = "ball";
fn ball_kind<'a>(host: &dyn Host, m: &'a Value, s: &ItemStack) -> Option<&'a Value> {
    m["options"].as_array()?.iter().find(|o| match (o["match"]["tag"].as_str(), o["match"]["item"].as_str()) { (Some(t), _) => in_tag(host, s, &tag_name(t)), (_, Some(i)) => is_id(host, s, i), _ => false })
}
/// La bola elegida en la «Astilla», o la primera de las manos y la bolsa.
fn slime_ammo(host: &dyn Host, p: PlayerRef, g: &Gear, f: &Facts, m: &Value, at: u32) -> Option<Ammo> {
    let fits = |x: &ItemStack| ball_kind(host, m, x).is_some();
    if !g.built.flags.contains_key("tconstruct:skip_inventory_ammo") {
        let selected = p.selected_slot(host).unwrap_or(0) as u32;
        let mut all = slots(host, p);
        all.sort_by_key(|(s, _)| if *s == selected { 0 } else if *s == 40 { 1 } else { *s + 2 });
        if let Some((s, stack)) = all.into_iter().find(|(s, x)| *s != at && fits(x)) && !g.modules(f).any(|m| m.kind == "trick_quiver") { return Some(Ammo { stack, from: From::Slot(s) }); }
    }
    let me = p.with_inventory(host, |v| v.get(at)?.project()).flatten()?;
    let q = g.modules(f).find(|m| m.kind == "trick_quiver")?;
    let (slot, stack) = crate::inventory::ammo(host, &me, g, f, &q, &fits)?;
    fits(&stack).then(|| Ammo { stack, from: From::Bag { modifier: q.id.to_owned(), slot } })
}
fn slime(host: &mut dyn ServerHost, player: u128, hand: Hand) {
    let Some((p, me)) = host.player(player).and_then(|p| Some((p, body(host, p)?))) else { return };
    let Some((_, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    let Some(m) = g.modules(&f).find(|m| m.kind == "fireball") else { return };
    let at = weapon_slot(host, p, hand);
    let Some(ammo) = slime_ammo(host, p, &g, &f, m.json, at) else { return };
    let Some(kind) = ball_kind(host, m.json, &ammo.stack).cloned() else { return };
    let got = take(host, p, me, hand, &ammo, at, 1);
    let snap = Snap::of(host, me);
    let who = snap.as_ref();
    let num = |v: &Value| v["damage_multiplier"].as_f64().unwrap_or(1.0) as f32;
    let ty = kind["damage_type"]["ranged"].as_str().or_else(|| m.json["damage_type"]["ranged"].as_str()).unwrap_or("minecraft:thrown").to_owned();
    let power = stat(host, &g, &f, who, "projectile_damage");
    let mut x = Shot { kind: Kind::Shuriken, stack: got.clone().times(1).to_nbt(host).unwrap_or_default(), item: got.item().id(host).unwrap_or("").to_owned(), damage: power * num(m.json) * num(&kind), power, charge: 1.0, pickup: 0, water: 0.8, mult: 1.0, slot: -1, ground: -1, fuse: -1, ..Default::default() };
    x.data.insert(BALL.into(), ty);
    for e in m.json["ammo_modifiers"].as_array().into_iter().chain(kind["ammo_modifiers"].as_array()).flatten() {
        if let Some(id) = e["name"].as_str() { x.mods.push((id.to_owned(), e["level"].as_f64().unwrap_or(1.0) as f32)); }
    }
    let (velocity, miss, wait) = (stat(host, &g, &f, who, "velocity"), inaccuracy(host, &g, &f, who), drawtime(host, &g, &f, who));
    if launch(host, me, x, &got, Some((&g, hand)), [0.0, 0.0], velocity * 1.5, miss, true).is_none() { return; }
    say(host, me, m.json["sound"].as_str().unwrap_or("minecraft:entity.blaze.shoot"), 2.0, (random() - random()) * 0.2 + 1.0);
    let _ = p.set_item_cooldown(host, &g.item, wait as i32);
    if p.is_creative(host) != Some(true) { wear::damage(host, me, hand_slot(hand), m.leveled("durability", m.level, 1.0) as i32, m.id); }
}
/// Shurikens y hachas arrojadizas: al momento.
pub fn toss(host: &mut dyn ServerHost, player: u128, hand: Hand) {
    let Some((p, me)) = host.player(player).and_then(|p| Some((p, body(host, p)?))) else { return };
    let Some((s, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    let snap = Snap::of(host, me);
    let who = snap.as_ref();
    let creative = p.is_creative(host).unwrap_or(false);
    let axe = in_tag(host, &s, "minecraft:arrows") || g.tool.id == "throwing_axe";
    let mut x = shot(host, &s, if axe { Kind::Arrow } else { Kind::Shuriken }, creative);
    let velocity = stat(host, &g, &f, who, "velocity");
    x.damage = stat(host, &g, &f, who, "projectile_damage");
    x.charge = 1.0;
    let miss = inaccuracy(host, &g, &f, who) + 1.0;
    if launch(host, me, x, &s, None, [0.0, 0.0], velocity * 1.5, miss, true).is_none() { return; }
    say(host, me, "tconstruct:throw.shuriken", 0.5, 0.4 / (random() * 0.4 + 0.8));
    let _ = p.set_item_cooldown(host, &g.item, 10);
    if !creative { let _ = me.set_hand_item(host, hand, s.shrink(1)); }
}

// ------------------------------------------------------------------ en el aire
fn shot(host: &dyn Host, s: &ItemStack, kind: Kind, creative: bool) -> Shot {
    let mut x = Shot { stack: s.clone().times(1).to_nbt(host).unwrap_or_default(), kind, damage: 2.0, pickup: if creative { 2 } else { 1 }, slot: -1, water: 0.6, gravity: 0.05, mult: 1.0, power: 1.0, ground: -1, fuse: -1, item: s.item().id(host).unwrap_or("").to_owned(), ..Default::default() };
    if let Some(g) = Gear::of(host, s) {
        let ammo = kind != Kind::Tool;
        if ammo { x.damage = g.built.stat("projectile_damage"); }
        x.water = g.built.stat("water_inertia");
        x.reuse = !ammo || g.built.flags.contains_key("tconstruct:indestructible");
        if kind == Kind::Shuriken { x.gravity = 0.03; }
    }
    x
}
pub fn aim(pitch: f32, yaw: f32) -> [f64; 3] {
    let (x, y) = (f64::from(pitch).to_radians(), f64::from(yaw).to_radians());
    [-y.sin() * x.cos(), -x.sin(), y.cos() * x.cos()]
}
fn scatter(v: [f64; 3], miss: f32) -> [f64; 3] { v.map(|c| c + f64::from(random() - random()) * 0.0172275 * f64::from(miss.max(0.0))) }
fn len(v: [f64; 3]) -> f64 { v.iter().map(|c| c * c).sum::<f64>().sqrt() }
/// Guiñada y cabeceo de una flecha según hacia dónde va.
fn facing(v: [f64; 3]) -> [f32; 2] { [v[0].atan2(v[2]).to_degrees() as f32, v[1].atan2(v[0].hypot(v[2])).to_degrees() as f32] }

#[allow(clippy::too_many_arguments)]
fn launch(host: &mut dyn ServerHost, me: LivingRef, mut s: Shot, item: &ItemStack, bow: Option<(&Gear, Hand)>, turn: [f32; 2], power: f32, miss: f32, primary: bool) -> Option<EntityRef> {
    let e = me.entity();
    let (level, eye, r) = (e.level(host)?, e.eye_position(host)?, e.rotation(host)?);
    let f = facts(host);
    let ammo = Gear::of(host, item).filter(|_| s.kind != Kind::Fluid);
    let mut power = power;
    // la flecha modificable vuelve a contar su propia velocidad al salir
    if s.kind == Kind::Arrow && let Some(a) = &ammo { power *= a.built.stat("velocity"); }
    s.vel = scatter(aim(r[1] + turn[0], r[0] + turn[1]), miss).map(|c| c * f64::from(power));
    if s.kind != Kind::Fluid && let Some(m) = e.delta_movement(host) { s.vel[0] += m[0]; s.vel[2] += m[2]; if !e.on_ground(host).unwrap_or(true) { s.vel[1] += m[1]; } }
    for g in ammo.iter().chain(bow.iter().map(|b| b.0)) {
        for (id, l) in &g.built.modifiers {
            match s.mods.iter_mut().find(|m| m.0 == *id) { Some(m) => m.1 += l, None => s.mods.push((id.clone(), *l)) }
        }
        s.mult *= g.built.multiplier("projectile_damage");
    }
    s.mods.sort_by_key(|(id, _)| std::cmp::Reverse(DATA.priority(id)));
    if let Some(a) = &ammo { launched(host, me, a, None, &mut s, primary, &f); }
    if let Some((g, hand)) = bow { launched(host, me, g, Some(hand), &mut s, primary, &f); }
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some(facing(s.vel));
    spawn.owner = Some(e);
    let look = Look { stack: s.stack.clone(), spin: s.spins(), stuck: false };
    let keys = KEYS.get()?;
    let made = host.transaction(|h, _| {
        let x = level.spawn_entity(h, ENTITY, [eye[0], eye[1] - 0.1, eye[2]], &spawn);
        if let Some(x) = x {
            let _ = keys.shot.set(h, Holder::Entity(x.id()), s);
            let _ = keys.look.set(h, Holder::Entity(x.id()), look);
        }
        Ok::<_, mod_api::TransactionError<std::convert::Infallible>>(x)
    });
    match made { Ok(x) => x, Err(e) => { log::warn!("no sale el proyectil: {e:?}"); None } }
}
fn normal(f: mod_api::BlockFace) -> [i32; 3] {
    use mod_api::BlockFace::*;
    match f { Down => [0, -1, 0], North => [0, 0, -1], South => [0, 0, 1], West => [-1, 0, 0], East => [1, 0, 0], _ => [0, 1, 0] }
}
fn hooks(m: &Module<'_>, name: &str, default: bool) -> bool { m.json["hooks"].as_array().map_or(default, |h| h.iter().any(|x| x.as_str().map(short) == Some(name))) }
/// Lo que hacen los modificadores al salir el tiro (`PROJECTILE_LAUNCH`, `_SHOT` y `_THROWN`).
fn launched(host: &mut dyn ServerHost, me: LivingRef, g: &Gear, bow: Option<Hand>, s: &mut Shot, primary: bool, f: &Facts) {
    let hook = if bow.is_some() { "projectile_launch" } else if s.kind == Kind::Tool { "projectile_thrown" } else { "projectile_shot" };
    let slot = hand_slot(bow.unwrap_or(Hand::Main));
    let spend = |h: &mut dyn ServerHost, n: i32, id: &str| if bow.is_some() && primary { wear::damage(h, me, slot, n, id) };
    for m in g.modules(f) {
        match m.kind {
            "volatile_flag" if hooks(&m, hook, false) => { s.data.insert(m.text("flag").to_owned(), "1".into()); }
            "volatile_int" | "volatile_float" if hooks(&m, hook, false) => { let k = m.text("flag"); let v = s.data.get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0) + formula::leveling(m.json, m.level); s.data.insert(k.to_owned(), v.to_string()); }
            "punch" => s.knock = formula::leveling(m.json, m.level).floor().max(s.knock),
            "arrow_pierce" => s.pierce = (formula::leveling(m.json, m.level) as i32).max(s.pierce),
            "projectile_gravity" if bow.is_none() => s.float = formula::leveling(m.json, m.level) as i32,
            "projectile_fuse" if bow.is_none() => s.fuse = m.leveled("time", m.level, 0.0) as i32,
            "restrict_projectile_angle" => { let n = s.data.get("angle").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0) + m.level as i32; s.data.insert("angle".into(), n.to_string()); s.vel = snap_angle(s.vel, n); }
            "fiery_attack" => s.fire = true,
            "damage_on_shoot" => { let _ = me.entity().hurt(host, m.text("damage_type"), m.json["damage"].as_f64().unwrap_or(0.0) as f32 * m.level, None, None); }
            "launch_capacity" if bow.is_some() => melee::capacity(me.entity().id(), slot, g, &m, 1.0),
            "tool_usage_mob_effect" if primary && chance(m.leveled("chance", m.level, 1.0)) => module_effect(host, &m, f, m.level, me),
            "projectile_place_glow" => spend(host, m.json["tool_damage"].as_i64().unwrap_or(0) as i32, m.id),
            "smelting" if bow.is_some() => { let n = s.damage.max(s.power); later(move |h| extra::cook(h, me, slot, n)); }
            "lifesteal" => spend(host, m.leveled("durability_usage", m.level, 0.0) as i32, m.id),
            _ => {}
        }
    }
    if g.level("enderporting") > 0.0 { if primary { spend(host, 10, "tconstruct:enderporting"); } else { s.data.insert("secondary".into(), "1".into()); } }
    if primary && (s.crit || s.kind == Kind::Shuriken) {
        if g.level("momentum") > 0.0 { let l = Snap::of(host, me).map_or(0, |x| x.effect(f, "tconstruct:momentum_ranged")); give_effect(host, me, "tconstruct:momentum_ranged", 200, l.min(9)); }
        let d = g.level("decay") as i32;
        if d > 0 && random_int(3) == 0 { give_effect(host, me, "minecraft:wither", decay(d), d - 1); }
    }
    if g.level("olympic") > 0.0 && let Some(p) = me.entity().position(host) { s.data.insert("start".into(), format!("{} {} {}", p[0], p[1], p[2])); }
    if g.level("enderference") > 0.0 { s.data.insert("tconstruct:enderference".into(), "1".into()); }
}
fn decay(level: i32) -> i32 { 20 * (5 + random_int(i64::from(level * 3)) as i32) }
/// «Crystalbound»: solo unas pocas direcciones.
fn snap_angle(v: [f64; 3], level: i32) -> [f64; 3] {
    let step = std::f64::consts::TAU / f64::from((1 << (6 - level).clamp(0, 6)).max(4));
    let a = (v[0].atan2(v[2]) / step).round() * step;
    let h = v[0].hypot(v[2]);
    [a.sin() * h, v[1], a.cos() * h]
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(keys) = KEYS.get() else { return };
    let Some(e) = host.entity(id) else { return };
    let holder = Holder::Entity(id);
    let Ok(Some(mut s)) = keys.shot.get_existing(host, holder, |s| s.cloned()) else { e.discard(host); return };
    let before = Look { stack: s.stack.clone(), spin: s.spins(), stuck: s.ground >= 0 };
    let f = facts(host);
    step(host, e, &mut s, &f);
    if s.dead { e.discard(host); return; }
    let after = Look { stack: s.stack.clone(), spin: s.spins(), stuck: s.ground >= 0 };
    let _ = keys.shot.set(host, holder, s);
    if after != before { let _ = keys.look.set(host, holder, after); }
}
fn step(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, f: &Facts) {
    let (Some(at), Some(level)) = (e.position(host), e.level(host)) else { return };
    s.age += 1;
    if at[1] < f64::from(level.height(host).map_or(-64, |h| h.0)) - 64.0 {
        if s.kind == Kind::Tool && s.pickup == 1 && s.flag_of(host, "loyalty") > 0.0 { s.done = true; s.back = true; } else { s.dead = true; return; }
    }
    if s.fuse >= 0 { s.fuse -= 1; if s.fuse < 0 { fused(host, e, s, at, f); if s.dead { return; } } }
    let magnet = s.flag_of(host, "magnet");
    if magnet > 0.0 && s.kind == Kind::Tool { potions::pull(host, level, at, 2.0 + f64::from(magnet), 0.05 * f64::from(magnet), 32, |h, x| h.item_entity(x).is_some()); }
    if s.kind == Kind::Tool && !s.done && s.ground > 4 { wear_away(host, s, 1); s.done = true; }
    if (s.done || s.back) && s.kind == Kind::Tool && returning(host, e, s, at) { return; }
    if s.ground >= 0 {
        s.ground += 1;
        s.life += 1;
        let free = level.block_state(host, s.block).is_none_or(|b| host.block_states().is_air(b).unwrap_or(true));
        if free { s.ground = -1; s.life = 0; s.vel = s.vel.map(|v| v * f64::from(random()) * 0.2); }
        let forever = s.kind == Kind::Tool && s.pickup == 1 && s.flag_of(host, "indestructible") > 0.0;
        if !forever && s.life >= if s.kind == Kind::Tool && s.pickup == 1 { 6000 } else { 1200 } { s.dead = true; return; }
        if s.ground > 7 { pick_up(host, e, s, at, level); }
        return;
    }
    let mut to = [0, 1, 2].map(|i| at[i] + s.vel[i]);
    let mut wall = None;
    if len(s.vel) > 1e-7 && let Ok(ClipOutcome::Hit(h)) = level.clip(host, at, to, ClipBlock::Collider, ClipFluid::None, CollisionContext::Empty) { to = h.location; wall = Some(h); }
    let owner = e.owner(host);
    // atravesar a varios en el mismo tick
    for _ in 0..=s.pierce.max(0) {
        if s.done { break; }
        let (skip, young) = (s.hits.clone(), s.age < 5);
        let hit = level.ray_trace_nearest_entity(host, at, to, 0.3, Some(e), &mut |x| x != e && !(young && Some(x) == owner) && !skip.contains(&x.id()) && host_living(host, x)).ok().flatten();
        let Some(hit) = hit else { break };
        wall = None;
        on_entity(host, e, s, hit.entity, hit.location, owner, f);
        if s.dead { return; }
        if s.hits.last() != Some(&hit.entity.id()) || s.done { to = hit.location; break; }
    }
    if let Some(h) = wall {
        let face = normal(h.face);
        on_block(host, e, s, h.block, face, h.location, owner, f);
        if s.dead { return; }
        if s.ground >= 0 {
            let n = len(s.vel).max(1e-6);
            to = [0, 1, 2].map(|i| h.location[i] - s.vel[i] / n * 0.05);
            let _ = e.teleport_to(host, to, Some(facing(s.vel)));
            s.vel = [0.0; 3];
            return;
        }
    }
    let wet = e.is_in_water(host).unwrap_or(false);
    let drag = f64::from(if wet { s.water } else { 0.99 });
    s.vel = s.vel.map(|v| v * drag);
    if s.float > 0 { s.float -= 1; } else { s.vel[1] -= f64::from(s.gravity); }
    let _ = e.teleport_to(host, to, Some(facing(s.vel)));
    if s.crit && s.kind == Kind::Arrow && let Some(k) = melee::PARTICLES.get().and_then(|m| m.get("minecraft:crit")) {
        level.send_particles(host, &mod_api::ParticleOptions::simple(*k), None, at, [0.05; 3], 0.0, 1);
    }
}
fn host_living(host: &dyn Host, x: EntityRef) -> bool { host.living(x).is_some_and(|l| l.health(host).unwrap_or(0.0) > 0.0) && !host.living(x).and_then(|l| l.player(host)).is_some_and(|p| p.is_spectator(host).unwrap_or(false)) }
impl Shot {
    fn item(&self, host: &dyn Host) -> Option<ItemStack> { ItemStack::from_nbt(host, &self.stack) }
    /// Una marca de la herramienta que vuela.
    fn flag_of(&self, host: &dyn Host, k: &str) -> f32 {
        if self.kind == Kind::Arrow && !self.reuse { return 0.0; }
        self.item(host).and_then(|s| Gear::read(&self.item, &s, &facts(host))).and_then(|g| g.built.flags.get(&format!("tconstruct:{k}")).copied()).unwrap_or(0) as f32
    }
}
fn wear_away(host: &mut dyn ServerHost, s: &mut Shot, amount: i32) {
    let Some(mut x) = s.item(host) else { return };
    wear::loose(host, &mut x, amount, &[]);
    if let Some(c) = x.to_nbt(host) { s.stack = c; }
}
/// «Returning»: vuelve a quien la lanzó atravesando paredes.
fn returning(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, at: [f64; 3]) -> bool {
    let l = f64::from(s.flag_of(host, "loyalty"));
    if l <= 0.0 { return false; }
    let owner = e.owner(host).and_then(|o| host.living(o)).filter(|o| o.health(host).unwrap_or(0.0) > 0.0);
    let Some(o) = owner else { return false };
    if !s.back { s.back = true; sound(host, e, "minecraft:item.trident.return", 10.0 / 10.0); }
    s.ground = -1;
    let Some(eye) = o.entity().eye_position(host) else { return false };
    let d = [0, 1, 2].map(|i| eye[i] - at[i]);
    let n = len(d).max(1e-6);
    s.vel = [0, 1, 2].map(|i| s.vel[i] * 0.95 + d[i] / n * 0.05 * l);
    let to = [at[0] + s.vel[0], at[1] + s.vel[1] + d[1] * 0.015 * l, at[2] + s.vel[2]];
    let _ = e.teleport_to(host, to, Some(facing(s.vel)));
    if n < 1.5 && let (Some(p), Some(level)) = (o.player(host), e.level(host)) { grab(host, e, s, p, to, level); }
    true
}
fn pick_up(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, at: [f64; 3], level: LevelRef) {
    if s.pickup == 0 { return; }
    // la caja del jugador (0,6 × 1,8) ensanchada un bloque, contra la del proyectil
    for x in nearby(host, level, [at[0] - 1.25, at[1] - 0.5, at[2] - 1.25], [at[0] + 1.25, at[1] + 1.0, at[2] + 1.25]) {
        let Some(p) = host.living(x).filter(|l| l.health(host).unwrap_or(0.0) > 0.0).and_then(|l| l.player(host)) else { continue };
        if p.is_spectator(host).unwrap_or(false) { continue; }
        grab(host, e, s, p, at, level);
        if s.dead { return; }
    }
}
fn grab(host: &mut dyn ServerHost, _e: EntityRef, s: &mut Shot, p: PlayerRef, at: [f64; 3], level: LevelRef) {
    let creative = p.is_creative(host).unwrap_or(false);
    if s.pickup == 2 && !creative { return; }
    if s.pickup == 1 {
        let Some(x) = s.item(host) else { s.dead = true; return };
        let all = slots(host, p);
        let free = |n: u32| !all.iter().any(|(k, _)| *k == n);
        if s.slot >= 0 && free(s.slot as u32) { let _ = p.set_inventory_slot(host, s.slot as u32, Some(x)); }
        else if (0..36).any(free) || all.iter().any(|(_, y)| same(y, &x) && y.count() < 64 && s.kind != Kind::Tool) { let _ = p.give_stack(host, x); }
        else { return; }
    }
    s.dead = true;
    level.play_sound(host, "minecraft:entity.item.pickup", at, SoundSource::Players, 0.2, (random() - random()) * 1.4 + 2.0, None);
}

// ------------------------------------------------------------------ impactos
fn on_entity(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, target: EntityRef, at: [f64; 3], owner: Option<EntityRef>, f: &Facts) {
    let on = host.living(target);
    let me = owner.and_then(|o| host.living(o));
    if s.kind == Kind::Fluid { splat(host, e, s, Some(target), at.map(|v| v.floor() as i32), [0, 1, 0], at, me); return; }
    if s.kind == Kind::Lob {
        s.dead = true;
        if s.spins() {
            if target.hurt(host, "minecraft:thrown", s.damage, Some(e), owner) == Some(true) && let Some(l) = on {
                let r = (1.0 - l.attribute_value(host, "minecraft:knockback_resistance").unwrap_or(0.0)).max(0.0);
                let h = s.vel[0].hypot(s.vel[2]).max(1e-6);
                let k = f64::from(s.knock) * 0.6 * r / h;
                let _ = target.push(host, [s.vel[0] * k, 0.1, s.vel[2] * k]);
                let _ = target.sync_velocity(host);
            }
        } else if let Some(level) = e.level(host) {
            if s.item.ends_with("efln_ball") { crate::gadgets::blast(host, e, owner, level, at); }
            else if let Some(p) = target.position(host) { glow(host, level, p.map(|v| v.floor() as i32), [0, -1, 0]); }
        }
        return;
    }
    let g = s.gear();
    let (holder, victim) = (me.and_then(|l| Snap::of(host, l)), on.and_then(|l| Snap::of(host, l)));
    let enderman = victim.as_ref().is_some_and(|v| v.kind == f.kind("minecraft:enderman")) && s.data.get("tconstruct:enderference").is_none() && victim.as_ref().is_none_or(|v| v.effect(f, "tconstruct:enderference") == 0);
    if enderman && s.kind != Kind::Tool { if let Some(l) = on { random_teleport(host, l, 64, 16); } s.hits.push(target.id()); return; }
    let open = victim.as_ref().is_none_or(|v| v.blocking.is_none());
    if s.kind == Kind::Tool {
        s.done = true;
        strike(host, e, s, target, me, f);
        s.vel = [s.vel[0] * -0.01, s.vel[1] * -0.1, s.vel[2] * -0.01];
        let broken = s.item(host).is_some_and(|x| stack::is_broken(&x));
        sound(host, e, if broken { "minecraft:entity.item.break" } else { "minecraft:item.trident.hit" }, 1.0);
        hit_modules(host, e, s, &g, f, Some((target, on)), me, at, open);
        s.dead = false;
        return;
    }
    // el daño que cambian los modificadores del proyectil
    for m in modules(&s.mods) {
        if m.kind != "conditional_power" || !entity_is(m.json.get("target"), victim.as_ref(), f) || !entity_is(m.json.get("holder"), holder.as_ref(), f) { continue; }
        s.damage = Cx { gear: &g, f, holder: holder.as_ref(), attacker: holder.as_ref(), target: victim.as_ref(), block: None }.value(&m, s.damage, "projectile_damage", "damage");
    }
    if hit_modules(host, e, s, &g, f, Some((target, on)), me, at, open) || s.dead { return; }
    let arrow = s.kind == Kind::Arrow;
    let mut d = if arrow { (len(s.vel) * f64::from(s.damage)).clamp(0.0, 2.1e9).ceil() as f32 } else { s.damage };
    if arrow && s.crit { d += random_int(d as i64 / 2 + 2) as f32; }
    if arrow && s.fire && !enderman { target.set_remaining_fire_ticks(host, 100); }
    let hit = target.hurt(host, if arrow { "minecraft:arrow" } else { s.data.get(BALL).map_or("minecraft:thrown", String::as_str) }, d, Some(e), owner) == Some(true);
    if hit {
        if let Some(l) = on {
            if s.knock > 0.0 {
                let r = (1.0 - l.attribute_value(host, "minecraft:knockback_resistance").unwrap_or(0.0)).max(0.0);
                let h = s.vel[0].hypot(s.vel[2]).max(1e-6);
                let k = f64::from(s.knock) * 0.6 * r / h;
                let _ = target.push(host, [s.vel[0] * k, 0.1, s.vel[2] * k]);
                let _ = target.sync_velocity(host);
            }
            tipped(host, s, l);
            let spill = s.level("spilling");
            if spill > 0.0 && let Some(me) = me { fluids::spill(host, me, EquipmentSlot::MainHand, target, Some(e), spill); }
            // lo que solo pasa si ha hecho daño
            if s.item == "minecraft:spectral_arrow" { give_effect(host, l, "minecraft:glowing", 200, 0); }
        }
        if arrow { sound(host, e, "minecraft:entity.arrow.hit", 1.2 / (random() * 0.2 + 0.9)); }
        else if s.reuse { drop_item(host, e, s, at); }
        s.hits.push(target.id());
        if s.hits.len() as i32 > s.pierce { if arrow && s.reuse { s.vel = s.vel.map(|v| v * -0.01); s.done = true; } else { s.dead = true; } }
    } else {
        if arrow { s.vel = s.vel.map(|v| v * -0.1); s.hits.push(target.id()); if len(s.vel) < 1e-3 { drop_item(host, e, s, at); s.dead = true; } }
        else { drop_item(host, e, s, at); s.dead = true; }
    }
}
fn drop_item(host: &mut dyn ServerHost, e: EntityRef, s: &Shot, at: [f64; 3]) {
    if s.pickup != 1 { return; }
    if let (Some(x), Some(level)) = (s.item(host), e.level(host)) { let _ = level.pop_resource(host, at.map(|v| v.floor() as i32), x); }
}
/// Golpe de una herramienta lanzada: un ataque cuerpo a cuerpo de quien la tiró.
fn strike(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, target: EntityRef, me: Option<LivingRef>, f: &Facts) {
    let (Some(mut x), Some(me)) = (s.item(host), me) else { return };
    let Some(g) = Gear::of(host, &x) else { return };
    if g.built.flags.contains_key("tconstruct:no_melee") { sound(host, me.entity(), "tconstruct:toy_squeak", 1.0); return; }
    if !g.has(f, "melee") { return; }
    if melee::thrown(host, me, target, e, &g, &mut x, s.power, s.charge) { if let Some(c) = x.to_nbt(host) { s.stack = c; } }
}
fn modules(mods: &[(String, f32)]) -> Vec<Module<'_>> {
    mods.iter().flat_map(|(id, level)| DATA.modules(id).iter().filter(move |m| tool::in_range(m.get("modifier_level"), *level, 1.0)).map(move |m| Module { id, level: *level, kind: short(m["type"].as_str().unwrap_or("")), json: m })).collect()
}
/// `PROJECTILE_HIT` de cada modificador; `true` si alguno se queda el golpe.
#[allow(clippy::too_many_arguments)]
fn hit_modules(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, g: &Gear, f: &Facts, target: Option<(EntityRef, Option<LivingRef>)>, me: Option<LivingRef>, at: [f64; 3], open: bool) -> bool {
    let mods = s.mods.clone();
    let Some(level) = e.level(host) else { return false };
    let on = target.and_then(|t| t.1);
    // lo que ya hizo el golpe cuerpo a cuerpo no se repite
    let melee = s.kind == Kind::Tool;
    for m in modules(&mods) {
        match m.kind {
            "projectile_explosion" if !melee && boom(host, e, s, &m, at) => return true,
            "projectile_attract_mobs" => attract(host, e, s, &m, at),
            "projectile_place_glow" => if let Some((t, _)) = target && m.json["entities"] == true && let Some(p) = t.position(host) { glow(host, level, p.map(|v| v.floor() as i32), [0, -1, 0]); },
            "reverse_punch" => if let Some(l) = on {
                let k = f64::from(formula::leveling(m.json, m.level) + 0.8) * (1.0 - l.attribute_value(host, "minecraft:knockback_resistance").unwrap_or(0.0)).max(0.0);
                let h = s.vel[0].hypot(s.vel[2]);
                if h > 1e-6 && k > 0.0 { let _ = l.entity().push(host, [-s.vel[0] / h * k, 0.1, -s.vel[2] / h * k]); let _ = l.entity().sync_velocity(host); }
            },
            "channeling" => if let Some((t, _)) = target { let to = t.position(host).unwrap_or(at); lightning(host, level, &m, to); },
            _ if melee => {}
            "mob_effect" | "weapon_mob_effect" if hooks(&m, "projectile_hit", m.kind == "mob_effect") => if let Some(l) = on && chance(m.leveled("chance", m.level, 1.0)) { module_effect(host, &m, f, m.level, l); },
            "tool_usage_mob_effect" if open && target.is_some() => if let Some(l) = me && chance(m.leveled("chance", m.level, 1.0)) { module_effect(host, &m, f, m.level, l); },
            "fiery_attack" => if let Some((t, _)) = target { let _ = t.set_remaining_fire_ticks(host, m.leveled("seconds", m.level, 0.0).round() as i32 * 20); },
            "freezing_attack" => if let Some(l) = on && l.can_freeze(host).unwrap_or(false) {
                let t = l.entity();
                let n = t.ticks_frozen(host).unwrap_or(0).max(140) + (m.leveled("seconds", m.level, 0.0) * 40.0) as i32;
                t.set_ticks_frozen(host, n);
            },
            "lifesteal" => if let (true, Some(l), Some(me)) = (open, on, me) && !l.entity().kind(host).is_some_and(|k| f.entity(k, "tconstruct:necrotic_blacklist")) {
                let n = m.leveled("percentage", m.level, 0.0) * l.health(host).unwrap_or(0.0).min(s.damage);
                if n > 0.0 { me.heal(host, n); sound(host, me.entity(), "tconstruct:necrotic_heal", 1.0); }
            },
            "enderclearance" => if let Some(l) = on { random_teleport(host, l, m.leveled("diameter", m.level, 16.0) as i64, 16); },
            _ => {}
        }
    }
    let _ = g;
    if melee { return false; }
    let full = s.kind != Kind::Arrow || s.crit;
    if let Some(l) = on {
        let bleed = s.level("lacerating");
        if bleed > 0.0 && full { melee::bleeding(host, l, f, (bleed * 40.0) as i32, 0); }
        let d = s.level("decay") as i32;
        if d > 0 && full { give_effect(host, l, "minecraft:wither", decay(d), d - 1); }
        if s.level("enderference") > 0.0 { give_effect(host, l, "tconstruct:enderference", 100, 0); }
        if s.level("enderporting") > 0.0 && !s.data.contains_key("secondary") && let Some(me) = me
            && let (Some(a), Some(b)) = (me.entity().position(host), l.entity().position(host)) && me.random_teleport(host, b, None) {
            sound(host, me.entity(), "tconstruct:enderporting", 1.0);
            let _ = l.random_teleport(host, a, None);
        }
        let o = s.level("olympic");
        if o > 0.0 && open && random_int(20) < o as i64 && l.entity().kind(host).is_some_and(|k| k.category(host) == Some(mod_api::MobCategory::Monster)) { olympic(host, s, l.entity(), me); }
    }
    if s.level("insatiable") > 0.0 && open && target.is_some() && let Some(me) = me {
        let l = Snap::of(host, me).map_or(0, |x| x.effect(f, "tconstruct:insatiable_ranged"));
        give_effect(host, me, "tconstruct:insatiable_ranged", 200, l.min(4));
    }
    false
}
fn olympic(host: &mut dyn ServerHost, s: &Shot, t: EntityRef, me: Option<LivingRef>) {
    let from: Vec<f64> = s.data.get("start").map(|v| v.split(' ').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let (Some(p), &[x, y, z]) = (t.position(host), &from[..]) else { return };
    let id = match dist2(p, [x, y, z]) { d if d > 2500.0 => "tconstruct:cobalt_nugget", d if d > 1600.0 => "minecraft:gold_nugget", d if d > 900.0 => "minecraft:iron_nugget", d if d > 400.0 => "minecraft:copper_nugget", _ => return };
    let (Some(k), Some(level)) = (Identifier::parse(id).ok().and_then(|i| host.item_key(&i)), t.level(host)) else { return };
    let _ = level.pop_resource(host, p.map(|v| v.floor() as i32), ItemStack::of(k));
    if let Some(me) = me { sound(host, me.entity(), "minecraft:entity.player.levelup", 1.0); }
}
fn boom(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, m: &Module<'_>, at: [f64; 3]) -> bool {
    let mut r = m.leveled("radius", m.level, 0.0);
    if r <= 0.5 || s.reuse { return false; }
    if s.flag("efln") > 0.0 { r += m.json["efln_bonus"].as_f64().unwrap_or(0.0) as f32; }
    let mode = if m.text("block_interaction") == "keep" { ExplosionInteraction::None } else { ExplosionInteraction::Tnt };
    if let Some(l) = e.level(host) { let _ = l.explode(host, Some(e), at, r, m.json["place_fire"] == true, mode, ExplosionSettings::default()); }
    s.dead = true;
    true
}
fn attract(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, m: &Module<'_>, at: [f64; 3]) {
    let Some(level) = e.level(host) else { return };
    let (r, k) = (f64::from(m.leveled("radius", m.level, 0.0)), f64::from(m.leveled("strength", m.level, 0.0)));
    let mut n = 0;
    for x in nearby(host, level, at.map(|v| v - r), at.map(|v| v + r)) {
        if host.living(x).is_none() { continue; }
        let Some(p) = x.position(host) else { continue };
        let d = dist2(at, p);
        if d < 0.25 { continue; }
        let w = k * d.powf(-0.25);
        let _ = x.push(host, [0, 1, 2].map(|i| (at[i] - p[i]) * w));
        let _ = x.sync_velocity(host);
        n += 1;
        if n > 25 { break; }
    }
    if n > 0 && !s.reuse { s.dead = true; }
}
pub fn glow(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], face: [i32; 3]) -> bool {
    let Some(old) = level.block_state(host, at) else { return false };
    if !host.block_states().is_air(old).unwrap_or(false) { return false; }
    let name = match face { [0, 1, 0] => "up", [0, _, 0] => "down", [0, 0, 1] => "south", [0, 0, _] => "north", [1, ..] => "east", _ => "west" };
    let Some(b) = host.block_key("tconstruct:glow").and_then(|b| mod_api::BlockState::of(&host.block_states(), b, &[mod_api::StateConstraint::new("facing", name)]).ok()) else { return false };
    level.set_block(host, at, b, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS).is_ok()
}
fn lightning(host: &mut dyn ServerHost, level: LevelRef, m: &Module<'_>, at: [f64; 3]) {
    let b = at.map(|v| v.floor() as i32);
    if !level.can_see_sky(host, b).unwrap_or(false) { return; }
    let key = if level.is_thundering(host).unwrap_or(false) { "chance_thunder" } else if level.is_raining(host).unwrap_or(false) { "chance_rain" } else { "chance_clear" };
    if !chance(m.json[key].as_f64().unwrap_or(0.0) as f32) { return; }
    let _ = level.summon(host, "minecraft:lightning_bolt", [f64::from(b[0]) + 0.5, f64::from(b[1]), f64::from(b[2]) + 0.5], Compound::new());
    level.play_sound(host, "minecraft:item.trident.thunder", at, SoundSource::Neutral, 5.0, 1.0, None);
}
fn fused(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, at: [f64; 3], _f: &Facts) {
    let mods = s.mods.clone();
    for m in modules(&mods) {
        match m.kind { "projectile_explosion" => { boom(host, e, s, &m, at); } "projectile_attract_mobs" => attract(host, e, s, &m, at), _ => {} }
        if s.dead { return; }
    }
    if s.reuse { s.vel = [0.0; 3]; } else { s.dead = true; }
}
#[allow(clippy::too_many_arguments)]
fn on_block(host: &mut dyn ServerHost, e: EntityRef, s: &mut Shot, block: [i32; 3], face: [i32; 3], at: [f64; 3], owner: Option<EntityRef>, f: &Facts) {
    let Some(level) = e.level(host) else { return };
    let mods = s.mods.clone();
    let me = owner.and_then(|o| host.living(o));
    if s.kind == Kind::Fluid { splat(host, e, s, None, block, face, at, me); return; }
    if s.kind == Kind::Lob {
        s.dead = true;
        if s.item.ends_with("efln_ball") { crate::gadgets::blast(host, e, owner, level, at); }
        else if s.item.ends_with("glow_ball") { glow(host, level, [0, 1, 2].map(|i| block[i] + face[i]), face.map(|v| -v)); }
        return;
    }
    for m in modules(&mods) {
        match m.kind {
            "projectile_bounce" => {
                let n = s.data.get(m.id).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                let axis = face.iter().position(|v| *v != 0).unwrap_or(1);
                if n < formula::leveling(m.json, m.level) as i32 && s.vel[axis].abs() > 0.3 {
                    let back = -s.vel[axis];
                    s.vel = s.vel.map(|v| v * 0.9);
                    s.vel[axis] = back;
                    s.data.insert(m.id.to_owned(), (n + 1).to_string());
                    s.hits.clear();
                    sound(host, e, "tconstruct:slimy_bounce", 1.0);
                    return;
                }
            }
            "projectile_explosion" if boom(host, e, s, &m, at) => return,
            "projectile_attract_mobs" => attract(host, e, s, &m, at),
            "projectile_place_glow" if m.json["blocks"] == true => if glow(host, level, [0, 1, 2].map(|i| block[i] + face[i]), face.map(|v| -v)) && !s.reuse { s.dead = true; },
            "channeling" => lightning(host, level, &m, block.map(|v| f64::from(v) + 0.5)),
            "tool_usage_mob_effect" if s.kind != Kind::Tool => if let Some(l) = me && chance(m.leveled("chance", m.level, 1.0)) { module_effect(host, &m, f, m.level, l); },
            _ => {}
        }
        if s.dead { return; }
    }
    if s.kind == Kind::Tool && !s.mined {
        s.mined = true;
        if !s.done && dig(host, s, block, me, level, f) { s.done = true; s.vel = [s.vel[0] * -0.01, s.vel[1] * -0.1, s.vel[2] * -0.01]; return; }
    }
    if s.kind == Kind::Shuriken { drop_item(host, e, s, at); s.dead = true; return; }
    s.ground = 0;
    s.block = block;
    s.face = face;
    s.crit = false;
    s.pierce = 0;
    s.hits.clear();
    if s.kind == Kind::Tool { sound(host, e, "minecraft:item.trident.hit_ground", 1.0); } else { sound(host, e, "minecraft:entity.arrow.hit", 1.2 / (random() * 0.2 + 0.9)); }
}
/// Un pico lanzado con fuerza rompe el bloque en que cae.
fn dig(host: &mut dyn ServerHost, s: &mut Shot, at: [i32; 3], me: Option<LivingRef>, level: LevelRef, f: &Facts) -> bool {
    let (Some(x), Some(me)) = (s.item(host), me) else { return false };
    let (Some(g), Some(state)) = (Gear::of(host, &x), level.block_state(host, at)) else { return false };
    let b = mining::block(host, level, at, state);
    let good = DATA.tool_modules(&g.tool.id, "is_effective").any(|m| f.block(&b.id, m["tag"].as_str().unwrap_or("")));
    if !g.has(f, "harvest") || b.hardness < 0.0 || !good { return false; }
    let speed = if b.hardness > 0.0 { g.built.stat("mining_speed").max(1.0) * s.charge * s.power } else { 1.0 };
    if speed <= 1.5 * b.hardness { return false; }
    if !matches!(level.destroy_block(host, at, true, Some(&x), Some(me.entity()), false), Ok(Some(_))) { return false; }
    wear_away(host, s, 1);
    true
}

/// Efectos de las pociones de vanilla: (id, efecto, ticks, nivel).
const POTIONS: &[(&str, &str, i32, i32)] = &[
    ("night_vision", "night_vision", 3600, 0), ("long_night_vision", "night_vision", 9600, 0), ("invisibility", "invisibility", 3600, 0), ("long_invisibility", "invisibility", 9600, 0),
    ("leaping", "jump_boost", 3600, 0), ("long_leaping", "jump_boost", 9600, 0), ("strong_leaping", "jump_boost", 1800, 1), ("fire_resistance", "fire_resistance", 3600, 0), ("long_fire_resistance", "fire_resistance", 9600, 0),
    ("swiftness", "speed", 3600, 0), ("long_swiftness", "speed", 9600, 0), ("strong_swiftness", "speed", 1800, 1), ("slowness", "slowness", 1800, 0), ("long_slowness", "slowness", 4800, 0), ("strong_slowness", "slowness", 400, 3),
    ("turtle_master", "slowness", 400, 3), ("turtle_master", "resistance", 400, 2), ("long_turtle_master", "slowness", 800, 3), ("long_turtle_master", "resistance", 800, 2), ("strong_turtle_master", "slowness", 400, 5), ("strong_turtle_master", "resistance", 400, 3),
    ("water_breathing", "water_breathing", 3600, 0), ("long_water_breathing", "water_breathing", 9600, 0), ("healing", "instant_health", 1, 0), ("strong_healing", "instant_health", 1, 1), ("harming", "instant_damage", 1, 0), ("strong_harming", "instant_damage", 1, 1),
    ("poison", "poison", 900, 0), ("long_poison", "poison", 1800, 0), ("strong_poison", "poison", 432, 1), ("regeneration", "regeneration", 900, 0), ("long_regeneration", "regeneration", 1800, 0), ("strong_regeneration", "regeneration", 450, 1),
    ("strength", "strength", 3600, 0), ("long_strength", "strength", 9600, 0), ("strong_strength", "strength", 1800, 1), ("weakness", "weakness", 1800, 0), ("long_weakness", "weakness", 4800, 0), ("luck", "luck", 6000, 0),
    ("slow_falling", "slow_falling", 1800, 0), ("long_slow_falling", "slow_falling", 4800, 0), ("wind_charged", "wind_charged", 3600, 0), ("weaving", "weaving", 3600, 0), ("oozing", "oozing", 3600, 0), ("infested", "infested", 3600, 0),
];
/// Los efectos de una poción por su id: (efecto, ticks, nivel).
pub fn potion(p: &str) -> Vec<(String, i32, i32)> { POTIONS.iter().filter(|x| x.0 == short_id(p)).map(|x| (format!("minecraft:{}", x.1), x.2, x.3)).collect() }
/// Flechas con poción: las de vanilla duran un octavo; las del modificador, según su nivel.
fn tipped(host: &mut dyn ServerHost, s: &Shot, l: LivingRef) {
    let Some(p) = s.item(host).as_ref().and_then(|i| stack::potion(i).or_else(|| stack::data_of(stack::custom(i)?).remove("tconstruct:tipped"))) else { return };
    let level = s.level("tipped") as i32;
    let part = if s.item.starts_with("minecraft:") { 8 } else if level > 0 { 1 << (4 - level).max(0) } else { return };
    for (_, e, ticks, amp) in POTIONS.iter().filter(|x| x.0 == short_id(&p)) {
        let n = if *ticks == 1 { 1 } else { (ticks / part).max(1) };
        give_effect(host, l, &format!("minecraft:{e}"), n, *amp);
    }
}
fn short_id(s: &str) -> &str { s.rsplit(':').next().unwrap_or(s) }

// ------------------------------------------------------------------ varas que lanzan a quien las usa o a quien apuntan
fn sling(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, hand: Hand, used: i32) {
    let Some((_, g)) = held(host, me, hand) else { return };
    let f = facts(host);
    let Some(snap) = Snap::of(host, me) else { return };
    let who = Some(&snap);
    let e = me.entity();
    let (Some(level), Some(at), Some(r)) = (e.level(host), e.position(host), e.rotation(host)) else { return };
    let charge = (used as f32 / drawtime(host, &g, &f, who)).min(1.0);
    let power = stat(host, &g, &f, who, "projectile_damage") / 2.0 * stat(host, &g, &f, who, "velocity");
    let miss = f64::from(inaccuracy(host, &g, &f, who)) * 0.0075;
    let look = aim(r[1], r[0]);
    let spread = |v: [f64; 3]| v.map(|c| c + f64::from(random() + random() + random() - 1.5) * 1.6 * miss);
    let angled = |v: [f64; 3]| { let n: f32 = g.of_kind(&f, "restrict_projectile_angle").map(|m| m.level).sum(); if n > 0.0 { snap_angle(v, n as i32) } else { v } };
    let mut failed = None;
    for m in g.modules(&f) {
        if !m.kind.starts_with("sling_") || m.kind == "sling_force" { continue; }
        let fm = m.leveled("force_multiplier", m.level, 1.0);
        let times = charge * fm.abs();
        let force = |target: &Snap| {
            let cx = Cx { gear: &g, f: &f, holder: who, attacker: who, target: Some(target), block: None };
            g.of_kind(&f, "sling_force").filter(|x| sling_is(x.json.get("sling"), m.id)).fold(power * times, |v, x| {
                let list = &x.json["variables"];
                formula::module_value(x.json, x.level, v, times, "value", &|n| Some(if n == "multiplier" { times } else { cx.var(list.get(n)?) }))
            })
        };
        let ok = match m.kind {
            "sling_leap" => {
                let near = level.clip(host, e.eye_position(host).unwrap_or(at), std::array::from_fn(|i| at[i] + look[i] * 5.0 + if i == 1 { 1.62 } else { 0.0 }), ClipBlock::Outline, ClipFluid::None, CollisionContext::Entity(e)).is_ok_and(|o| matches!(o, ClipOutcome::Hit(_)));
                let fits = if m.id.ends_with("flinging") { snap.ground && near } else { entity_is(m.json.get("target"), who, &f) };
                let k = force(&snap);
                if charge > 0.0 && k > 0.0 && fits {
                    let mut v = look;
                    if m.json["bias_upwards"] == true { v[1] += (0.5 - f64::from(k) * 0.1 * f64::from(fm.signum())).max(0.0); }
                    let n = len(v).max(1e-6);
                    let mut v = spread(v.map(|c| c / n));
                    v[1] /= m.json["height_reduction"].as_f64().unwrap_or(1.0);
                    if fm < 0.0 { v = v.map(|c| -c); }
                    let v = angled(v).map(|c| c * f64::from(k));
                    let _ = e.push(host, v);
                    let _ = e.sync_velocity(host);
                    worn::sling_bounce(e.id());
                    say(host, me, "tconstruct:slime_sling", 1.0, 1.0);
                    true
                } else { false }
            }
            "sling_teleport" => {
                let k = force(&snap);
                charge > 0.0 && k > 0.0 && entity_is(m.json.get("target"), who, &f) && blink(host, me, level, at, angled(spread(look)).map(|c| c * f64::from(k)))
            }
            "sling_knockback" => {
                let eye = e.eye_position(host).unwrap_or(at);
                let mut end = [0, 1, 2].map(|i| eye[i] + look[i] * 5.0);
                if let Ok(ClipOutcome::Hit(h)) = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::None, CollisionContext::Entity(e)) { end = h.location; }
                let t = level.ray_trace_nearest_entity(host, eye, end, 0.0, Some(e), &mut |x| host_living(host, x)).ok().flatten().map(|h| h.entity);
                match t.and_then(|t| Some((t, host.living(t)?))) {
                    Some((t, l)) if charge > 0.0 => {
                        let victim = Snap::of(host, l).unwrap_or_default();
                        let k = force(&victim);
                        let more = m.json["damage_multiplier"].as_f64().unwrap_or(0.0) as f32;
                        let mut hit = false;
                        if more > 0.0 && g.has(&f, "melee") && !g.built.flags.contains_key("tconstruct:no_melee") { hit = melee::bonk(host, me, hand_slot(hand), t, &g, more, charge); }
                        if k > 0.0 { let v = angled(spread([look[0], 0.0, look[2]])); l.knockback(host, f64::from(k), [-v[0], -v[2]]); let _ = t.sync_velocity(host); hit = true; }
                        if hit { say(host, me, "tconstruct:bonk", 1.0, 0.5); }
                        hit
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        if ok {
            let _ = p.add_exhaustion(host, 0.2);
            let _ = p.set_item_cooldown(host, &g.item, 3);
            wear::damage(host, me, hand_slot(hand), 1, m.id);
            failed = None;
            break;
        }
        if failed.is_none() { failed = Some(match m.kind { "sling_teleport" => ("tconstruct:slime_sling.teleport", 0.5), "sling_knockback" => ("tconstruct:bonk", 1.0), _ => ("tconstruct:slime_sling", 0.5) }); }
    }
    if let Some((id, pitch)) = failed { say(host, me, id, 1.0, pitch); }
}
fn sling_is(p: Option<&Value>, id: &str) -> bool {
    let Some(p) = p else { return true };
    if p["type"] == "mantle:inverted" { return !sling_is(Some(&inner(p)), id); }
    p["tag"].as_str().is_none_or(|t| DATA.in_own_tag("modifiers", id, t))
}
/// Lo más lejos que se pueda hacia donde se mira, sin acabar dentro de un bloque.
fn blink(host: &mut dyn ServerHost, me: LivingRef, level: LevelRef, at: [f64; 3], mut off: [f64; 3]) -> bool {
    off[1] += 1.0;
    let e = me.entity();
    let mut best = None;
    while off.iter().any(|v| v.abs() > 0.5) {
        let b = [0, 1, 2].map(|i| (at[i] + off[i]).floor() as i32);
        if let Some(st) = level.block_state(host, b) {
            let solid = |h: &dyn Host, p: [i32; 3]| level.block_state(h, p).is_some_and(|s| !h.block_states().is_air(s).unwrap_or(true) && !h.block_states().replaceable(s).unwrap_or(true));
            if best.is_none() && !solid(host, b) && !solid(host, [b[0], b[1] + 1, b[2]]) { best = Some(b); }
            // ni a través de la piedra base
            if mining::block(host, level, b, st).hardness < 0.0 { best = None; }
        }
        off = off.map(|v| if v.abs() > 0.25 { v - v.signum() * 0.25 } else { v });
    }
    let Some(b) = best else { return false };
    if e.is_passenger(host).unwrap_or(false) { e.stop_riding(host); }
    let _ = e.teleport_to(host, [f64::from(b[0]) + 0.5, f64::from(b[1]), f64::from(b[2]) + 0.5], None);
    say(host, me, "tconstruct:slime_sling.teleport", 1.0, 1.0);
    true
}
