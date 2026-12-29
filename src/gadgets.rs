//! Artilugios: lo que se lanza, la mochila para llevar criaturas, marcos, soportes de armadura, tartas, púas y queso.
use crate::{effects::{self, Count as _, body, give_effect, later, lock, nearby, random_int, ranged, sound}, nbt::{self, Get}};
use mod_api::{
    AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, AttachmentSyncCodec, BlockEntityDrawContext, BlockFace, BlockKey, BlockMetadata as _, BlockPart, BlockState, BlockUpdateFlags, ClientHost, CodecContext, Compound, EntityRef, EntityRenderState,
    EntityRenderer, EntitySpawn, EquipmentSlot, ExplosionCalculator, ExplosionInteraction, ExplosionResistance, ExplosionSettings, Flow, GeneralEntityCategory, GeneralSavePolicy, Hand, Holder, Host, HostBlockStates, HostSide, HostTransaction, InteractionResult, ItemDisplayContext,
    ItemPart, ItemStack, LevelHost, LevelRef, LevelSide, LivingRef, ModelPart, PlayerRef, Registrar, ServerHost, SoundSource, SpawnBody, SupportType, Tag,
};
use std::{sync::{Arc, Mutex, OnceLock}};

type Pos = [i32; 3];
const CLIENTS: BlockUpdateFlags = BlockUpdateFlags::CLIENTS;
fn plus(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
const FACES: [(&str, Pos, BlockFace); 6] = [
    ("down", [0, -1, 0], BlockFace::Down), ("up", [0, 1, 0], BlockFace::Up), ("north", [0, 0, -1], BlockFace::North), ("south", [0, 0, 1], BlockFace::South), ("west", [-1, 0, 0], BlockFace::West), ("east", [1, 0, 0], BlockFace::East),
];
fn face_of(d: Pos) -> usize { FACES.iter().position(|f| f.1 == d).unwrap_or(1) }

pub fn register(r: &mut dyn Registrar) {
    for id in ["glow_ball", "efln_ball", "quartz_shuriken", "flint_shuriken"] { let k = r.item_key(&format!("tconstruct:{id}")); r.item_part(k, Thrown); }
    let k = r.item_key("tconstruct:piggy_backpack");
    r.item_part(k, Pack);
    for (i, f) in FRAMES.iter().enumerate() { let k = r.item_key(&format!("tconstruct:{f}_item_frame")); r.item_part(k, FrameItem(i as u8)); }
    for (i, s) in STANDS.iter().enumerate() { let k = r.item_key(&format!("tconstruct:{s}_armor_stand")); r.item_part(k, StandItem(i as u8)); }
    for (id, nutrition, sat, effect, ticks) in CAKES { let k = r.block_key(&format!("tconstruct:{id}_cake")); r.block_part(k, Cake { nutrition: *nutrition, sat: *sat, effect, ticks: *ticks, above: *id == "ichor", add: *id == "ender" }); }
    let k = r.block_key("tconstruct:punji");
    r.block_part(k, Punji(k));
    let k = r.block_key("tconstruct:cheese_block");
    r.block_part(k, Cheese);
    let k = r.block_key("tconstruct:glow");
    r.block_part(k, Glow);
    if let Err(e) = r.declare_general_entity("item_frame", GeneralEntityCategory::Misc, 0.5, 0.75, None, GeneralSavePolicy::Save, true, true, true, None, 10, 4, 1, &[]) { log::error!("marco: {e:?}"); }
    let load = |c: &Compound, _: &CodecContext| Ok::<_, AttachmentError>(Frame::load(c));
    match r.register_attachment_type(AttachmentDescriptor::new("tconstruct:frame", Frame::default).serialize(AttachmentCodec::new(|f: &Frame, _: &CodecContext| Ok(Some(f.save())), load)).sync(AttachmentSyncCodec::new(|f, _, _| Ok(Some(f.save())), load))) {
        Ok(k) => { let _ = FRAME.set(k); }
        Err(e) => log::error!("marcos: {e:?}"),
    }
    let load = |c: &Compound, _: &CodecContext| Ok::<_, AttachmentError>(c.int("kind") as i32);
    match r.register_attachment_type(AttachmentDescriptor::new("tconstruct:stand", || 0i32).serialize(AttachmentCodec::new(|v: &i32, _: &CodecContext| Ok(Some(nbt::comp([("kind", Tag::Int(*v))]))), load)).sync(AttachmentSyncCodec::new(|v, _, _| Ok(Some(nbt::comp([("kind", Tag::Int(*v))]))), load))) {
        Ok(k) => { let _ = STAND.set(k); }
        Err(e) => log::error!("soportes: {e:?}"),
    }
}
pub fn forget() { lock(&CARRY).clear(); lock(&SEEN).clear(); lock(&STOOD).clear(); lock(&TIMERS).clear(); }

// ------------------------------------------------------------------ lo que se lanza
struct Thrown;
#[mod_api::sunrise_part]
impl ItemPart for Thrown {
    fn use_item(&self, host: HostSide, event: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        let (p, hand) = (event.player, event.hand);
        if matches!(host, HostSide::Server(_)) { later(move |h| ranged::lob(h, p, hand)); }
        Some(InteractionResult::Success)
    }
}
/// La explosión en bola del EFLN: rompe por distancia y resistencia, sin rayos, y todo lo roto cae.
pub fn blast(host: &mut dyn ServerHost, e: EntityRef, owner: Option<EntityRef>, level: LevelRef, at: [f64; 3]) {
    let radius = 4.0f32;
    let d = f64::from(radius) * 2.0;
    let near: Vec<(EntityRef, f64)> = nearby(host, level, at.map(|v| v - d - 1.0), at.map(|v| v + d + 1.0)).into_iter().filter(|x| *x != e).filter_map(|x| Some((x, effects::dist2(x.position(host)?, at).sqrt() / d))).filter(|x| x.1 <= 1.0).collect();
    let c = at.map(|v| v.floor() as i32);
    let mut gone = vec![];
    for x in -4..=4 { for y in -4..=4 { for z in -4..=4 {
        let far = (x * x + y * y + z * z) as f32;
        let p = plus(c, [x, y, z]);
        if far > radius * radius || level.block_state(host, p).is_none_or(|b| host.block_states().is_air(b).unwrap_or(true)) { continue; }
        let hard = level.explosion_resistance(host, p, Some(e), at, radius, false, ExplosionInteraction::Tnt);
        let hard = match hard { Some(ExplosionResistance::Resists(r)) => r, _ => continue };
        if radius * (1.0 - far / (radius * radius)) - (hard + 0.3) * 0.3 > 0.0 { gone.push(p); }
    } } }
    let settings = ExplosionSettings { calculator: Some(ExplosionCalculator { explodes_blocks: false, damages_entities: false, knockback_multiplier: Some(1.0), immune_blocks: None }), ..Default::default() };
    let _ = level.explode(host, Some(e), at, radius, false, ExplosionInteraction::None, settings);
    for p in gone { let _ = level.destroy_block(host, p, true, None, Some(e), false); }
    for (x, far) in near {
        let s = 1.0 - far as f32;
        let _ = x.hurt(host, "minecraft:player_explosion", ((s * s + s) / 2.0 * 8.0 * radius + 1.0).floor(), Some(e), owner);
    }
}

// ------------------------------------------------------------------ la mochila
/// Quién lleva a quién, de abajo arriba.
static CARRY: Mutex<Vec<(u128, Vec<u32>)>> = Mutex::new(vec![]);
const PACK: &str = "tconstruct:piggy_backpack";
struct Pack;
fn riders(host: &dyn Host, base: EntityRef) -> Vec<EntityRef> {
    let mut out = vec![];
    let mut at = base;
    loop {
        let mut next = None;
        let _ = at.visit_passengers(host, &mut |x| { next = Some(x); std::ops::ControlFlow::Break(()) });
        match next { Some(x) if out.len() < 8 => { out.push(x); at = x; } _ => return out }
    }
}
fn mount(host: &mut dyn ServerHost, player: EntityRef, mob: EntityRef) -> bool {
    match riders(host, player).last().copied() {
        None => mob.ride_player(host, player, true).is_ok(),
        Some(top) => mob.start_riding(host, top, true).is_ok(),
    }
}
#[mod_api::sunrise_part]
impl ItemPart for Pack {
    fn item_interact_mob(&self, host: HostSide, event: &mut mod_api::ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Client(_)) { return Some(InteractionResult::Success); }
        let (id, hand, item) = (event.entity as u32, event.hand, event.stack.clone());
        later(move |h| pick_up(h, id, hand, &item));
        Some(InteractionResult::Success)
    }
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut mod_api::InventoryTickEvent<'_>) {
        // 102 es el pecho
        let mod_api::ItemPlace::PlayerSlot { player, .. } = event.place else { return };
        if event.slot != 102 { return; }
        let Some(p) = host.player(*player) else { return };
        let count = event.place.with_stack(host, |s| s.count()).unwrap_or(0) as usize;
        hold(host, p, count);
    }
}
fn pick_up(host: &mut dyn ServerHost, id: u32, hand: Hand, item: &ItemStack) {
    let slot = effects::hand_slot(hand);
    let Some(target) = host.entity(id) else { return };
    let Some(l) = effects::fluids::user(host, target, item, slot) else { return };
    let (Some(p), Some(stack)) = (l.player(host), l.with_equipment(host, slot, |v| v.project()).flatten()) else { return };
    let me = l.entity();
    if host.living(target).is_none_or(|t| t.player(host).is_some()) { return; }
    let banned = target.kind(host).and_then(|k| k.id(host)).is_some_and(|k| host.entity_type_in_tag(&k.to_string(), "tconstruct:piggybackpack_blacklist"));
    if banned || target.root_vehicle(host) == me.root_vehicle(host) { return; }
    let on = riders(host, me);
    if on.len() >= 3 { return; }
    let chest = l.with_equipment(host, EquipmentSlot::Chest, |v| v.project()).flatten();
    let worn = chest.as_ref().is_some_and(|c| c.item() == stack.item());
    if !mount(host, me, target) { return; }
    let Some(uuid) = p.entity().uuid(host) else { return };
    let mut all = riders(host, me).into_iter().map(EntityRef::id).collect::<Vec<_>>();
    let count = chest.as_ref().filter(|_| worn).map_or(0, |c| c.count() as usize);
    if !worn {
        let _ = l.set_equipment(host, EquipmentSlot::Chest, Some(stack.clone().times(1)));
        let _ = l.set_hand_item(host, hand, stack.shrink(1));
        if let Some(old) = chest && let Ok(Some(rest)) = p.give_stack(host, old) { let _ = me.spawn_at_location(host, rest, 0.0); }
    } else if count < all.len() {
        let _ = l.set_equipment(host, EquipmentSlot::Chest, chest.map(|c| c.times(count as u32 + 1)));
        let _ = l.set_hand_item(host, hand, stack.shrink(1));
    }
    all.truncate(3);
    let mut c = lock(&CARRY);
    match c.iter_mut().find(|x| x.0 == uuid) { Some(x) => x.1 = all, None => c.push((uuid, all)) }
}
/// Cada tick con la mochila puesta: tantos encima como mochilas, y el juego los baja al guardar, así que se vuelven a subir.
fn hold(host: &mut dyn ServerHost, p: PlayerRef, count: usize) {
    let me = p.entity();
    let Some(uuid) = me.uuid(host) else { return };
    let on = riders(host, me);
    for x in on.iter().skip(count).rev() { x.stop_riding(host); }
    let want = lock(&CARRY).iter().find(|c| c.0 == uuid).map(|c| c.1.clone()).unwrap_or_default();
    for id in want.iter().take(count) {
        if on.iter().any(|x| x.id() == *id) { continue; }
        let near = host.entity(*id).filter(|x| x.level(host) == me.level(host) && x.position(host).zip(me.position(host)).is_some_and(|(a, b)| effects::dist2(a, b) < 36.0) && x.vehicle(host).is_none());
        match near { Some(x) => { mount(host, me, x); } None => { if let Some(c) = lock(&CARRY).iter_mut().find(|c| c.0 == uuid) { c.1.retain(|i| i != id); } } }
    }
    let n = riders(host, me).len().min(count);
    if n > 0 && let Some(l) = body(host, p) { give_effect(host, l, "tconstruct:carry", 3, n as i32 - 1); }
}
/// Quien se quita la mochila suelta lo que lleva.
pub fn tick(host: &mut dyn ServerHost) {
    let all: Vec<u128> = lock(&CARRY).iter().map(|c| c.0).collect();
    for id in all {
        let Some(p) = host.player(id) else { lock(&CARRY).retain(|c| c.0 != id); continue };
        let on = body(host, p).and_then(|l| l.with_equipment(host, EquipmentSlot::Chest, |v| v.item().id(host).is_some_and(|i| i == PACK))).unwrap_or(false);
        if !on { for x in riders(host, p.entity()).into_iter().rev() { x.stop_riding(host); } lock(&CARRY).retain(|c| c.0 != id); }
    }
}

// ------------------------------------------------------------------ marcos
pub const FRAME_ID: &str = "tconstruct:item_frame";
const FRAMES: [&str; 6] = ["reversed_gold", "diamond", "manyullyn", "gold", "clear", "netherite"];
static FRAME: OnceLock<AttachmentKey<Frame>> = OnceLock::new();
#[derive(Clone, Default, PartialEq)]
pub struct Frame { kind: u8, face: u8, turn: i32, stack: Compound, wall: Pos }
impl Frame {
    fn save(&self) -> Compound { nbt::comp([("kind", Tag::Int(self.kind.into())), ("face", Tag::Int(self.face.into())), ("turn", Tag::Int(self.turn)), ("stack", Tag::Compound(self.stack.clone())), ("wall", Tag::List(self.wall.map(|v| nbt::d(f64::from(v))).into()))]) }
    fn load(c: &Compound) -> Frame {
        let l = nbt::list(c.at("wall"));
        Frame { kind: c.int("kind").clamp(0, 5) as u8, face: c.int("face").clamp(0, 5) as u8, turn: c.int("turn") as i32, stack: match c.at("stack") { Some(Tag::Compound(s)) => s.clone(), _ => Compound::new() }, wall: [0, 1, 2].map(|i| l.get(i).and_then(nbt::num).unwrap_or(0.0) as i32) }
    }
    fn fine(&self) -> bool { matches!(self.kind, 1 | 2 | 5) }
    fn item(&self, host: &dyn Host) -> Option<ItemStack> { host.item_key(&mod_api::Identifier::parse(&format!("tconstruct:{}_item_frame", FRAMES[self.kind as usize])).ok()?).map(ItemStack::of) }
    /// Vueltas: ocho posiciones, o dieciséis los finos; el de diamante se para en la última.
    fn rotate(&mut self, by: i32) { let t = self.turn + by; self.turn = match self.kind { 1 => t.clamp(0, 16), _ if self.fine() => t.rem_euclid(16), _ => t.rem_euclid(8) }; }
}
struct FrameItem(u8);
#[mod_api::sunrise_part]
impl ItemPart for FrameItem {
    fn use_on(&self, host: HostSide, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let host: &mut dyn ServerHost = &mut *host;
        let p = host.player(event.player)?;
        let (level, wall, face) = (p.level(host)?, event.pos, face_of(event.face));
        let at = plus(wall, event.face);
        if level.block_face_sturdy(host, wall, FACES[face].2, SupportType::Center) != Some(true) { return Some(InteractionResult::Fail); }
        let c = at.map(|v| f64::from(v) + 0.5);
        if nearby(host, level, c.map(|v| v - 0.6), c.map(|v| v + 0.6)).into_iter().any(|x| frame(host, x).is_some_and(|f| f.face as usize == face && f.wall == wall)) { return Some(InteractionResult::Fail); }
        let n = event.face.map(f64::from);
        // la caja va pegada a la pared y con la base abajo
        let pos = [c[0] - n[0] * 0.25, if n[1] > 0.0 { c[1] - 0.5 } else if n[1] < 0.0 { c[1] - 0.25 } else { c[1] - 0.375 }, c[2] - n[2] * 0.25];
        let new = Frame { kind: self.0, face: face as u8, wall, ..Default::default() };
        let key = FRAME.get()?;
        let made = host.transaction(|h, _| {
            let x = level.spawn_entity(h, FRAME_ID, pos, &EntitySpawn::new(SpawnBody::General));
            if let Some(x) = x { let _ = key.set(h, Holder::Entity(x.id()), new); }
            Ok::<_, mod_api::TransactionError<std::convert::Infallible>>(x)
        }).ok().flatten()?;
        sound(host, made, "minecraft:entity.item_frame.place", 1.0);
        spend(host, p, event.hand, event.stack);
        Some(InteractionResult::SuccessServer)
    }
}
fn spend(host: &mut dyn ServerHost, p: PlayerRef, hand: Hand, stack: &ItemStack) {
    if p.is_creative(host).unwrap_or(false) { return; }
    if let Some(l) = body(host, p) { let _ = l.set_hand_item(host, hand, stack.clone().shrink(1)); }
}
fn frame(host: &mut dyn Host, e: EntityRef) -> Option<Frame> { FRAME.get()?.get_existing(host, Holder::Entity(e.id()), |f| f.cloned()).ok().flatten() }
fn set_frame(host: &mut dyn ServerHost, e: EntityRef, f: Frame) { if let Some(k) = FRAME.get() { let _ = k.set(host, Holder::Entity(e.id()), f); } }
/// Quién está mirando a esa entidad de cerca: el gancho no lo dice.
fn looker(host: &dyn Host, target: EntityRef, hand: Hand, item: Option<&ItemStack>) -> Option<LivingRef> {
    let (level, at, tall) = (target.level(host)?, target.position(host)?, target.dimensions(host)?[1]);
    let slot = effects::hand_slot(hand);
    nearby(host, level, at.map(|v| v - 8.0), at.map(|v| v + 8.0)).into_iter().filter_map(|x| host.living(x)).filter(|l| l.player(host).is_some() && l.with_equipment(host, slot, |v| v.project()).flatten().as_ref() == item)
        .filter_map(|l| { let (e, r) = (l.entity().eye_position(host)?, l.entity().rotation(host)?); let a = ranged::aim(r[1], r[0]); let d = [at[0] - e[0], at[1] + tall / 2.0 - e[1], at[2] - e[2]]; Some((l, (0..3).map(|i| a[i] * d[i]).sum::<f64>() / d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-6))) })
        .max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}
pub fn interact(host: HostSide, event: &mod_api::EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != FRAME_ID { return None; }
    if let HostSide::Server(s) = host {
        let who = s.players().acting_player();
        let (id, hand, item) = (event.entity as u32, event.hand, event.stack.cloned());
        let who = who.map(|p| p.entity().id());
        later(move |h| {
            let Some(e) = h.entity(id) else { return };
            let Some(mut f) = frame(h, e) else { return };
            if f.stack.is_empty() {
                let (Some(s), Some(l)) = (item.as_ref(), who.and_then(|w| h.living(h.entity(w)?)).or_else(|| looker(h, e, hand, item.as_ref()))) else { return };
                let Some(p) = l.player(h) else { return };
                f.stack = s.clone().times(1).to_nbt(h).unwrap_or_default();
                if matches!(f.kind, 0 | 1 | 3) { f.turn = 0; timer(id, Some(0)); }
                spend(h, p, hand, s);
                sound(h, e, "minecraft:entity.item_frame.add_item", 1.0);
            } else if hand == Hand::Main {
                // el de diamante da cuerda hacia atrás en el tiempo: cada clic suma y luego baja solo
                f.rotate(1);
                timer(id, Some(0));
                sound(h, e, if f.kind == 1 { "tconstruct:item_frame_click" } else { "minecraft:entity.item_frame.rotate_item" }, 1.0);
            }
            set_frame(h, e, f);
        });
    }
    Some(InteractionResult::Success)
}
/// Un golpe saca el objeto; otro, el marco.
pub fn attack(host: &mut dyn ServerHost, id: u32, kind: &str) -> Flow {
    if kind != FRAME_ID { return Flow::Continue; }
    let Some(e) = host.entity(id) else { return Flow::Continue };
    let creative = host.players().acting_player().is_some_and(|p| p.is_creative(host).unwrap_or(false));
    knock_off(host, e, !creative);
    Flow::Cancel
}
fn knock_off(host: &mut dyn ServerHost, e: EntityRef, drop: bool) {
    let Some(mut f) = frame(host, e) else { e.discard(host); return };
    let give = |h: &mut dyn ServerHost, s: Option<ItemStack>| if drop && let Some(s) = s { let _ = e.spawn_at_location(h, s, 0.0); };
    if f.stack.is_empty() {
        let s = f.item(host);
        give(host, s);
        sound(host, e, "minecraft:entity.item_frame.break", 1.0);
        e.discard(host);
    } else {
        let s = ItemStack::from_nbt(host, &f.stack);
        give(host, s);
        f.stack = Compound::new();
        sound(host, e, "minecraft:entity.item_frame.remove_item", 1.0);
        set_frame(host, e, f);
    }
}
/// Los ticks de cada marco: guardarlos con él lo reenviaría a todos los jugadores en cada tick.
static TIMERS: Mutex<Vec<(u32, i32)>> = Mutex::new(vec![]);
fn timer(id: u32, set: Option<i32>) -> i32 {
    let mut a = lock(&TIMERS);
    let i = a.iter().position(|x| x.0 == id).unwrap_or_else(|| { a.push((id, 0)); a.len() - 1 });
    a[i].1 = set.unwrap_or(a[i].1 + 1);
    a[i].1
}
pub fn frame_tick(host: &mut dyn ServerHost, id: u32) {
    let t = timer(id, None);
    if t % 20 != 0 { return; }
    let Some(e) = host.entity(id) else { return };
    let Some(mut f) = frame(host, e) else { return };
    if e.level(host).and_then(|l| l.block_face_sturdy(host, f.wall, FACES[f.face as usize].2, SupportType::Center)) == Some(false) {
        if !f.stack.is_empty() { knock_off(host, e, true); }
        knock_off(host, e, true);
        return;
    }
    let by = match f.kind { 0 => -1, 3 => 1, 1 if t >= 300 && f.turn > 0 => -1, _ => 0 };
    if t >= 300 || by != 0 { timer(id, Some(0)); }
    if by != 0 { f.rotate(by); set_frame(host, e, f); }
}

static FRAME_MODELS: Mutex<Vec<(u8, bool, Option<mod_api::ModelRef>)>> = Mutex::new(vec![]);
pub fn models(event: &mut mod_api::StandaloneModelsEvent<'_>) {
    for f in ["gold", "diamond", "manyullyn", "clear", "netherite"] { event.register_model(format!("tconstruct:block/frame/{f}")); }
}
/// Los modelos de los marcos se piden otra vez en cada recarga de recursos.
pub fn baked(host: &dyn ClientHost) {
    let mut all = lock(&FRAME_MODELS);
    all.clear();
    for (i, f) in FRAMES.iter().enumerate() {
        let id = format!("tconstruct:block/frame/{}", if *f == "reversed_gold" { "gold" } else { f });
        let m = mod_api::Identifier::parse(&id).ok().and_then(|id| host.render_assets().model(&id).ok());
        if m.is_none() { log::warn!("marco sin modelo: {id}"); }
        all.push((i as u8, false, m));
    }
}
static STACKS: Mutex<Vec<(Compound, Option<ItemStack>)>> = Mutex::new(vec![]);
fn stack_of(c: &Compound) -> Option<ItemStack> {
    let mut all = lock(&STACKS);
    if let Some(x) = all.iter().find(|x| x.0 == *c) { return x.1.clone(); }
    if all.len() >= 128 { all.remove(0); }
    all.push((c.clone(), None));
    None
}
pub fn frame_pre(host: &mut dyn ClientHost) {
    for x in lock(&STACKS).iter_mut() { if x.1.is_none() { x.1 = ItemStack::from_nbt(host, &x.0); } }
    let Some(k) = STAND.get() else { return };
    if !lock(&SEEN).is_empty() && lock(&LAYERS).is_none() {
        let two = ["minecraft:armor_stand#main", "minecraft:armor_stand_small#main"].map(|l| host.bake_layer(l));
        if two.iter().any(Option::is_none) { log::warn!("soporte de armadura sin modelo"); }
        *lock(&LAYERS) = Some(two);
    }
    let ids: Vec<u32> = lock(&SEEN).iter().map(|x| x.0).collect();
    for id in ids {
        let v = k.get_existing(host, Holder::Entity(id), |v| v.copied()).ok().flatten();
        if let Some(x) = lock(&SEEN).iter_mut().find(|x| x.0 == id) { x.1 = v; }
    }
}
struct DrawFrame;
impl EntityRenderer for DrawFrame {
    fn submit(&self, e: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(f) = FRAME.get().and_then(|k| e.attachments.as_ref().and_then(|a| a.get(k).ok()?.cloned())) else { return Ok(()) };
        let n = FACES[f.face as usize].1.map(|v| v as f32);
        draw.push();
        draw.translate([n[0] * 0.25, if n[1] > 0.0 { 0.5 } else if n[1] < 0.0 { 0.25 } else { 0.375 }, n[2] * 0.25]);
        let yaw = match f.face { 2 => 180.0, 4 => 90.0, 5 => -90.0, _ => 0.0 };
        draw.rotate_about([1.0, 0.0, 0.0], match f.face { 1 => -90.0, 0 => 90.0, _ => 0.0 }, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - yaw, [0.0; 3]);
        let clear = f.kind == 4;
        if !clear || f.stack.is_empty() {
            draw.push();
            draw.translate([-0.5; 3]);
            let m = lock(&FRAME_MODELS).iter().find(|m| m.0 == f.kind).and_then(|m| m.2.clone());
            if let Some(m) = m { let _ = draw.model(m, 0xFFFFFF); }
            draw.pop();
        }
        if !f.stack.is_empty() && let Some(s) = stack_of(&f.stack) {
            draw.translate([0.0, 0.0, 0.4375]);
            draw.rotate_about([0.0, 0.0, 1.0], f.turn as f32 * 360.0 / if f.fine() { 16.0 } else { 8.0 }, [0.0; 3]);
            draw.scale([if clear { 0.75 } else { 0.5 }; 3]);
            let old = draw.light();
            if f.kind == 2 { draw.set_light(0x00F0_00F0); }
            draw.item(&s, ItemDisplayContext::Fixed, None, e.id as i32);
            draw.set_light(old);
        }
        draw.pop();
        Ok(())
    }
}
pub fn renderers(event: &mut mod_api::RegisterEntityRenderersEvent<'_>) { event.renderers.register(FRAME_ID.into(), Arc::new(DrawFrame)); }

// ------------------------------------------------------------------ soportes de armadura
const STANDS: [&str; 4] = ["bamboo", "bone", "necrotic_bone", "clear"];
const STAND_KIND: &str = "minecraft:armor_stand";
static STAND: OnceLock<AttachmentKey<i32>> = OnceLock::new();
static SEEN: Mutex<Vec<(u32, Option<i32>, bool)>> = Mutex::new(vec![]);
/// Dónde está cada uno, para cambiar lo que suelta al romperse.
static STOOD: Mutex<Vec<(u32, u8)>> = Mutex::new(vec![]);
struct StandItem(u8);
#[mod_api::sunrise_part]
impl ItemPart for StandItem {
    fn use_on(&self, host: HostSide, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.face == [0, -1, 0] { return Some(InteractionResult::Fail); }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let host: &mut dyn ServerHost = &mut *host;
        let p = host.player(event.player)?;
        let level = p.level(host)?;
        let soft = level.block_state(host, event.pos).is_some_and(|b| host.block_states().replaceable(b).unwrap_or(false));
        let at = if soft { event.pos } else { plus(event.pos, event.face) };
        let c = [f64::from(at[0]) + 0.5, f64::from(at[1]), f64::from(at[2]) + 0.5];
        let free = |h: &dyn Host, q: Pos| level.block_state(h, q).is_some_and(|b| h.block_states().replaceable(b).unwrap_or(false) || !h.block_states().is_solid(b).unwrap_or(true));
        if !free(host, at) || !free(host, plus(at, [0, 1, 0])) || !nearby(host, level, [c[0] - 0.25, c[1], c[2] - 0.25], [c[0] + 0.25, c[1] + 1.975, c[2] + 0.25]).is_empty() { return Some(InteractionResult::Fail); }
        let turn = p.entity().rotation(host)?[0] - 180.0;
        let turn = (((turn + 180.0).rem_euclid(360.0) - 180.0 + 22.5) / 45.0).floor() * 45.0;
        let n = nbt::comp([
            ("Rotation", Tag::List(vec![nbt::f(turn), nbt::f(0.0)])), ("Small", nbt::b(self.0 == 0)), ("Invisible", nbt::b(true)), ("ShowArms", nbt::b(self.0 == 1 || self.0 == 2)),
            ("Tags", Tag::List(vec![nbt::s(&format!("tconstruct.stand.{}", STANDS[self.0 as usize]))])),
        ]);
        let e = level.summon(host, STAND_KIND, c, n).ok().flatten()?;
        level.play_sound(host, "minecraft:entity.armor_stand.place", c, SoundSource::Blocks, 0.75, 0.8, None);
        stand(host, e);
        spend(host, p, event.hand, event.stack);
        Some(InteractionResult::SuccessServer)
    }
}
fn stand(host: &mut dyn ServerHost, e: EntityRef) {
    let Some(i) = e.tags(host).and_then(|t| t.iter_utf16().map(String::from_utf16_lossy).find_map(|t| STANDS.iter().position(|s| t.strip_prefix("tconstruct.stand.") == Some(s)))) else { return };
    { let mut a = lock(&STOOD); a.retain(|x| x.0 != e.id()); a.push((e.id(), i as u8)); }
    if let Some(k) = STAND.get() { let _ = k.set(host, Holder::Entity(e.id()), i as i32 + 1); }
}
pub fn joined(host: &mut dyn ServerHost, event: &mod_api::EntityJoinLevelEvent<'_>) {
    if event.kind == STAND_KIND { stand(host, event.subject); return; }
    if event.kind != "minecraft:item" || event.loaded_from_disk || lock(&STOOD).is_empty() { return; }
    let Some(item) = host.item_entity(event.subject) else { return };
    if item.with_stack(host, |s| s.item()).is_none_or(|k| k.id(host).is_none_or(|i| i != STAND_KIND)) { return; }
    let all = lock(&STOOD).clone();
    let near = all.into_iter().filter_map(|(id, k)| Some((k, effects::dist2(host.entity(id)?.position(host)?, event.pos)))).filter(|x| x.1 < 2.5).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((k, _)) = near && let Some(s) = mod_api::Identifier::parse(&format!("tconstruct:{}_armor_stand", STANDS[k as usize])).ok().and_then(|i| host.item_key(&i)).map(ItemStack::of) { let _ = item.set_stack(host, Some(s)); }
}
pub fn left(id: u32) { lock(&STOOD).retain(|x| x.0 != id); lock(&TIMERS).retain(|x| x.0 != id); }
struct Watch;
impl mod_api::EntityRenderStateModifier for Watch { fn modify(&self, _: &dyn ClientHost, _: Option<EntityRef>, s: &mut EntityRenderState) { seen(s); } }
pub fn watch(event: &mut mod_api::RegisterRenderStateModifiersEvent<'_>) {
    if let Err(e) = event.modifiers.register(mod_api::LayerTarget::Entity(STAND_KIND.into()), Arc::new(Watch)) { log::error!("dibujo de soportes: {e}"); }
}
fn seen(s: &EntityRenderState) {
    let worn = s.head_equipment().or(s.chest_equipment()).or(s.legs_equipment()).or(s.feet_equipment()).is_some();
    let mut all = lock(&SEEN);
    if let Some(x) = all.iter_mut().find(|x| x.0 == s.id) { x.2 = worn; return; }
    if all.len() > 128 { all.remove(0); }
    all.push((s.id, None, worn));
}
static LAYERS: Mutex<Option<[Option<ModelPart>; 2]>> = Mutex::new(None);
/// El soporte es invisible, con lo que el juego solo dibuja lo que lleva puesto; esta capa pone el cuerpo con su textura y en la misma postura.
struct Body;
impl mod_api::EntityRenderLayer for Body {
    fn submit(&self, e: &EntityRenderState, model: Option<&dyn mod_api::FrameModel>, d: &mut dyn BlockEntityDrawContext, _stock: &mut dyn mod_api::StockLayerDraw) -> Result<(), String> {
        let Some((kind, worn)) = lock(&SEEN).iter().find(|x| x.0 == e.id).and_then(|x| Some((x.1.filter(|k| *k > 0)? - 1, x.2))) else { return Ok(()) };
        if kind == 3 && worn { return Ok(()); }
        let mut all = lock(&LAYERS);
        let (Some(layers), Some(posed)) = (all.as_mut(), model) else { return Ok(()) };
        let Some(model) = layers[usize::from(kind == 0)].as_mut() else { return Ok(()) };
        for (name, part) in model.children_mut() {
            let Some(p) = posed.part(name) else { continue };
            let [x, y, z, a, b, c, i, j, k] = *p.local_pose;
            part.set_pos(x, y, z);
            part.set_rotation(a, b, c);
            (part.x_scale, part.y_scale, part.z_scale) = (i, j, k);
            part.visible = p.visible;
        }
        d.push();
        d.scale([1.0, -1.0, -1.0]);
        d.translate([0.0, -1.501, 0.0]);
        let old = d.light();
        if kind == 2 { d.set_light(0x00F0_00F0); }
        d.model_part(model, &format!("tconstruct:entity/armorstand/{}", STANDS[kind as usize]), 0xFFFFFF);
        d.set_light(old);
        d.pop();
        Ok(())
    }
}
pub fn layers(event: &mut mod_api::RegisterEntityLayersEvent<'_>) {
    if let Err(e) = event.layers.add(mod_api::LayerTarget::Entity(STAND_KIND.into()), Arc::new(Body)) { log::error!("capa de los soportes: {e}"); }
}

// ------------------------------------------------------------------ tartas, púas, queso y luz
/// (tarta, hambre, saturación, efecto, ticks)
const CAKES: &[(&str, i32, f32, &str, i32)] = &[
    ("earth", 1, 0.3, "tconstruct:bouncy", 600), ("sky", 1, 0.2, "tconstruct:double_jump", 600), ("ichor", 1, 0.3, "tconstruct:antigravity", 600), ("ender", 1, 0.4, "tconstruct:returning", 600),
    ("magma", 2, 0.2, "minecraft:fire_resistance", 600), ("blood", 2, 0.2, "minecraft:regeneration", 150),
];
struct Cake { nutrition: i32, sat: f32, effect: &'static str, ticks: i32, above: bool, add: bool }
#[mod_api::sunrise_part]
impl BlockPart for Cake {
    fn use_without_item(&self, host: HostSide, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let bites: i32 = { let h: &dyn Host = match &host { HostSide::Server(h) => &**h, HostSide::Client(h) => &**h }; h.block_states().property(event.state, "bites").ok().flatten()?.parse().ok()? };
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let host: &mut dyn ServerHost = &mut *host;
        let p = host.player(c.player)?;
        let l = body(host, p)?;
        let f = effects::facts(host);
        let mut left = 0;
        if let Some(k) = f.effect(self.effect) { let _ = l.visit_effects(host, &mut |e| { if e.id == k { left = e.duration; } std::ops::ControlFlow::Continue(()) }); }
        if !self.add && left >= 100 { return Some(InteractionResult::Pass); }
        p.feed(host, self.nutrition, self.sat);
        give_effect(host, l, self.effect, self.ticks + if self.add { left } else { 0 }, 0);
        sound(host, l.entity(), "minecraft:entity.generic.eat", 1.0);
        let level = p.level(host)?;
        if bites < 6 { if let Ok(s) = event.state.with(&host.block_states(), "bites", &(bites + 1).to_string()) { let _ = level.set_block(host, c.pos, s, BlockUpdateFlags::NEIGHBORS | CLIENTS); } }
        else { let _ = level.destroy_block(host, c.pos, false, None, None, false); }
        Some(InteractionResult::SuccessServer)
    }
    fn can_survive(&self, level: LevelSide, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        if !self.above { return None; }
        view(&level, |l| l.block_state([event.pos.x, event.pos.y + 1, event.pos.z]).map(|b| l.block_states().is_solid(b).unwrap_or(false)))
    }
    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::UpdateShapeEvent) -> Option<BlockState> {
        if !self.above { return None; }
        let ok = level.block_states().is_solid(event.neighbour).unwrap_or(true);
        if event.direction == mod_api::Direction::Up && !ok { level.block_state_id("minecraft:air") } else { Some(event.state) }
    }
}
fn view<R>(level: &LevelSide<'_>, f: impl FnOnce(&dyn LevelHost) -> R) -> R { match level { LevelSide::Server(l) => f(*l), LevelSide::Client(l) => f(*l) } }

struct Cheese;
#[mod_api::sunrise_part]
impl BlockPart for Cheese {
    fn block_speed_factor(&self, _context: &dyn mod_api::LoopContext, event: &mut mod_api::BlockSpeedFactorEvent) { event.factor = 0.4; }
    fn block_jump_factor(&self, _context: &dyn mod_api::LoopContext, event: &mut mod_api::BlockJumpFactorEvent) { event.factor = 0.5; }
}
/// El queso quita un efecto al azar, como un sorbo de leche; del bloque sobran tres lingotes. La botella de magma quema.
pub fn eaten(host: &mut dyn ServerHost, id: u32, item: &str) {
    let Some(l) = host.entity(id).and_then(|e| host.living(e)) else { return };
    if item == "tconstruct:magma_bottle" { l.entity().set_remaining_fire_ticks(host, 300); return; }
    let mut all = vec![];
    let _ = l.visit_effects(host, &mut |e| { all.push(e.id); std::ops::ControlFlow::Continue(()) });
    if !all.is_empty() { l.remove_effect(host, all[random_int(all.len() as i64) as usize]); }
    if item == "tconstruct:cheese_block" && let Some(p) = l.player(host) && !p.is_creative(host).unwrap_or(false)
        && let Some(s) = mod_api::Identifier::parse("tconstruct:cheese_ingot").ok().and_then(|i| host.item_key(&i)).map(|k| ItemStack::of(k).times(3))
        && let Ok(Some(rest)) = p.give_stack(host, s) { let _ = l.entity().spawn_at_location(host, rest, 0.0); }
}
struct Glow;
#[mod_api::sunrise_part]
impl BlockPart for Glow {
    fn can_survive(&self, level: LevelSide, event: &mut mod_api::CanSurviveEvent) -> Option<bool> { view(&level, |l| holds(l, [event.pos.x, event.pos.y, event.pos.z], event.state)) }
    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::UpdateShapeEvent) -> Option<BlockState> {
        if holds(level, [event.pos.x, event.pos.y, event.pos.z], event.state) == Some(false) { level.block_state_id("minecraft:air") } else { None }
    }
}
fn holds(l: &dyn LevelHost, p: Pos, s: BlockState) -> Option<bool> {
    let m = l.block_states();
    let f = m.property(s, "facing").ok().flatten()?;
    let i = FACES.iter().position(|x| x.0 == f)?;
    l.block_face_sturdy(plus(p, FACES[i].1), FACES[i ^ 1].2, SupportType::Full)
}
/// Púas: pinchan a quien entra en su mitad del bloque, y más si cae.
struct Punji(BlockKey);
impl Punji {
    /// Hacia dónde están el «norte» y el «este» de una cara.
    fn axes(face: usize) -> (Pos, Pos) {
        match face { 0 => (FACES[2].1, FACES[5].1), 1 => (FACES[3].1, FACES[5].1), 2 => (FACES[1].1, FACES[5].1), 3 => (FACES[1].1, FACES[4].1), 4 => (FACES[1].1, FACES[2].1), _ => (FACES[1].1, FACES[3].1) }
    }
    fn linked(&self, l: &dyn LevelHost, p: Pos, s: BlockState, face: usize) -> Option<BlockState> {
        let m = l.block_states();
        let (n, e) = Self::axes(face);
        let on = |q: Pos| l.block_state(q).is_some_and(|b| b.block() == self.0 && m.property(b, "facing").ok().flatten() == Some(FACES[face].0));
        let up = plus(p, n);
        let mut s = s.with(&m, "facing", FACES[face].0).ok()?;
        for (k, q) in [("north", up), ("east", plus(p, e)), ("northeast", plus(up, e)), ("northwest", plus(up, e.map(|v| -v)))] { s = s.with(&m, k, if on(q) { "true" } else { "false" }).ok()?; }
        Some(s)
    }
}
#[mod_api::sunrise_part]
impl BlockPart for Punji {
    fn state_for_placement(&self, level: LevelSide, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let p = event.context.pos;
        let p = [p.x, p.y, p.z];
        let first = event.context.face as usize ^ 1;
        view(&level, |l| {
            let face = std::iter::once(first).chain((0..6).filter(|f| *f != first)).find(|f| l.block_face_sturdy(plus(p, FACES[*f].1), FACES[f ^ 1].2, SupportType::Full) == Some(true));
            Some(face.and_then(|f| self.linked(l, p, event.state, f)))
        })
    }
    fn can_survive(&self, level: LevelSide, event: &mut mod_api::CanSurviveEvent) -> Option<bool> { view(&level, |l| holds(l, [event.pos.x, event.pos.y, event.pos.z], event.state)) }
    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if holds(level, p, event.state) == Some(false) { return level.block_state_id("minecraft:air"); }
        let f = level.block_states().property(event.state, "facing").ok().flatten().and_then(|f| FACES.iter().position(|x| x.0 == f))?;
        self.linked(level, p, event.state, f)
    }
    fn block_speed_factor(&self, _context: &dyn mod_api::LoopContext, event: &mut mod_api::BlockSpeedFactorEvent) { event.factor = 0.4; }
    fn block_path_type(&self, _level: &dyn LevelHost, _event: &mut mod_api::BlockPathTypeEvent) -> Option<mod_api::PathType> { Some(mod_api::PathType::Damaging) }
    fn entity_inside(&self, _level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::EntityInsideEvent<'_>) {
        let (state, p) = (event.state, [event.pos.x, event.pos.y, event.pos.z]);
        // aquí dentro no se pueden leer las propiedades del estado: la cara se mira al acabar el tick
        event.run_after(mod_api::InsideEffect::Extinguish, move |e| {
            let (id, [lo, hi], fall) = (e.id(), e.bounding_box(), e.fall_distance() as f32);
            later(move |h| {
                let Some(f) = h.block_states().property(state, "facing").ok().flatten().and_then(|f| FACES.iter().position(|x| x.0 == f)) else { return };
                let axis = FACES[f].1.iter().position(|v| *v != 0).unwrap_or(1);
                let mid = f64::from(p[axis]) + 0.5;
                if if FACES[f].1[axis] > 0 { hi[axis] <= mid } else { lo[axis] >= mid } { return; }
                if let Some(e) = h.entity(id).filter(|e| h.living(*e).is_some()) { let _ = e.hurt(h, "minecraft:cactus", 1.0 + if fall > 0.0 { fall + 1.0 } else { 0.0 }, None, None); }
            });
        });
    }
}
