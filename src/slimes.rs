//! Limo del cielo, limo del End y terracubo. Starling no deja declarar un limo propio, así que son limos de vanilla
//! con una etiqueta que dice de qué clase son; la etiqueta se guarda con la entidad y el dibujo viaja en un dato sincronizado.
use crate::{effects::{later, lock, random_teleport, sound}, nbt::{self, Get}};
use mod_api::{
    BlockMetadata as _, Identifier,
    AttachmentCodec, AttachmentDescriptor, AttachmentError, AttachmentKey, AttachmentSyncCodec, ClientHost, CodecContext, Compound, CubeFace, EntityJoinLevelEvent, EntityRef, FinalizeSpawnEvent, Flow, Holder, Host, HostBlockStates,
    HostSide, InteractionResult, ItemDrop, ItemStack, LightLayer, LivingDropsEvent, MobSplitEvent, PotentialSpawnsEvent, Registrar, RenderLivingPreEvent, ServerHost, SpawnEntry, SpawnPlacementOperation, SpawnReason,
};
use std::{collections::HashMap, sync::{Arc, Mutex, OnceLock}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind { #[default] Sky, Ender, Terra }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Look { kind: Kind, metal: bool }
const TAGS: [(&str, Kind); 3] = [("tconstruct.sky_slime", Kind::Sky), ("tconstruct.ender_slime", Kind::Ender), ("tconstruct.terracube", Kind::Terra)];
const METAL: &str = "tconstruct.metal";
const SLIME: &str = "minecraft:slime";
static LOOK: OnceLock<AttachmentKey<Look>> = OnceLock::new();
/// Los que hay en el servidor, por número de entidad: (aspecto, tamaño).
static LIVE: Mutex<Option<HashMap<u32, (Look, i32)>>> = Mutex::new(None);
fn live(id: u32) -> Option<(Look, i32)> { lock(&LIVE).as_ref()?.get(&id).copied() }
fn tag(k: Kind) -> &'static str { TAGS[k as usize].0 }
fn look_of(tags: &[String]) -> Option<Look> { Some(Look { kind: TAGS.iter().find(|t| tags.iter().any(|x| x == t.0))?.1, metal: tags.iter().any(|x| x == METAL) }) }
fn size(host: &dyn Host, e: EntityRef) -> i32 { e.dimensions(host).map_or(1, |d| (d[0] / 0.52).round() as i32).max(1) }

pub fn register(r: &mut dyn Registrar) {
    fn out(l: &Look) -> Compound { nbt::comp([("kind", mod_api::Tag::Int(l.kind as i32)), ("metal", nbt::b(l.metal))]) }
    let load = |c: &Compound, _: &CodecContext| Ok::<_, AttachmentError>(Look { kind: TAGS[(c.int("kind").clamp(0, 2)) as usize].1, metal: c.int("metal") != 0 });
    match r.register_attachment_type(AttachmentDescriptor::new("tconstruct:slime", Look::default).serialize(AttachmentCodec::new(|l: &Look, _: &CodecContext| Ok(Some(out(l))), load)).sync(AttachmentSyncCodec::new(|l, _, _| Ok(Some(out(l))), load))) {
        Ok(k) => { let _ = LOOK.set(k); }
        Err(e) => log::error!("limos: {e:?}"),
    }
    let on = |kind: mod_api::EntityTypeKey, cx: &mut dyn mod_api::SpawnPlacementContext, _: SpawnReason, p: mod_api::BlockPos| {
        let _ = kind;
        let below = p.offset(0, -1, 0);
        ["earth", "sky", "ender"].iter().any(|t| cx.level().block_in_tag(below, &format!("tconstruct:slime_spawn/{t}")))
    };
    let key = r.entity_type_key(SLIME);
    if let Err(e) = r.register_spawn_placement(key, None, None, Arc::new(on), SpawnPlacementOperation::Or) { log::error!("aparición de limos: {e:?}"); }
    for (id, k) in [("sky_slime", Kind::Sky), ("ender_slime", Kind::Ender), ("terracube", Kind::Terra)] {
        let key = r.item_key(&format!("tconstruct:{id}_spawn_egg"));
        r.item_part(key, Egg(k));
    }
}
pub fn forget() { *lock(&LIVE) = None; lock(&SQUISH).clear(); lock(&SEEN).clear(); }
pub fn left(id: u32) { if let Some(m) = lock(&LIVE).as_mut() { m.remove(&id); } }

/// Qué limo sale sobre ese suelo.
fn ground(host: &dyn Host, dimension: &str, pos: [i32; 3]) -> Option<&'static str> {
    let level = host.level(dimension)?;
    let s = level.block_state(host, pos)?;
    let name = host.block_states().name(s.block()).ok()?.strip_prefix("tconstruct:")?.to_owned();
    ["earth", "sky", "ender"].into_iter().find(|f| name.strip_prefix(f).is_some_and(|r| r.ends_with("_slime_grass") || r == "_slime_crystal_block") || name.strip_prefix("budding_").is_some_and(|r| r.starts_with(f)))
}
fn dark(host: &dyn Host, dimension: &str, pos: [i32; 3]) -> bool {
    host.level(dimension).is_some_and(|l| l.brightness(host, LightLayer::Block, pos) == Some(0) && l.brightness(host, LightLayer::Sky, pos).unwrap_or(15) <= 7)
}
/// Limos sobre su hierba, y terracubos en la oscuridad del mundo normal.
pub fn spawns(host: &dyn Host, event: &mut PotentialSpawnsEvent<'_>) {
    if event.category != "monster" { return; }
    let below = [event.pos[0], event.pos[1] - 1, event.pos[2]];
    let entry = |id: &str, weight| SpawnEntry { entity: id.into(), weight, min: 2, max: 4, constant: false };
    if !event.entries.iter().any(|e| e.entity == SLIME && e.min >= 3) && let Some(f) = ground(host, event.dimension, below) && f != "earth" {
        event.entries.push(entry(SLIME, if f == "sky" { 100 } else { 10 }));
    }
    // si hay zombis es un bioma con monstruos corrientes
    if event.dimension == "minecraft:overworld" && event.entries.iter().any(|e| e.entity == "minecraft:zombie") && dark(host, event.dimension, event.pos) { event.entries.push(entry("minecraft:magma_cube", 10)); }
}
pub fn finalize(host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) {
    let wild = matches!(event.reason, SpawnReason::Natural | SpawnReason::ChunkGeneration | SpawnReason::Structure);
    if !wild { return; }
    let at = event.pos.map(|v| v.floor() as i32);
    match event.kind {
        SLIME => {
            let kind = match ground(host, event.dimension, [at[0], at[1] - 1, at[2]]) { Some("sky") => Kind::Sky, Some("ender") => Kind::Ender, _ => return };
            let _ = event.mob.add_tag(tag(kind));
        }
        // en el mundo normal no hay cubos de magma: es el sitio reservado a un terracubo
        "minecraft:magma_cube" if event.dimension == "minecraft:overworld" => {
            event.spawn_cancelled = true;
            if !dark(host, event.dimension, at) { return; }
            let (dimension, pos) = (event.dimension.to_owned(), event.pos);
            later(move |h| if let Some(l) = h.level(&dimension) { spawn(h, l, Kind::Terra, pos, SpawnReason::Event); });
        }
        _ => {}
    }
}
fn spawn(host: &mut dyn ServerHost, level: mod_api::LevelRef, kind: Kind, pos: [f64; 3], reason: SpawnReason) -> Option<EntityRef> {
    let e = level.spawn_mob(host, SLIME, pos, reason)?;
    e.add_tag(host, tag(kind));
    settle(host, e, false);
    Some(e)
}
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) { if event.kind == SLIME { settle(host, event.subject, event.loaded_from_disk); } }
/// Le da lo que su clase tiene de propio. Solo la primera vez: después los atributos se guardan con él.
fn settle(host: &mut dyn ServerHost, e: EntityRef, loaded: bool) {
    let tags: Vec<String> = e.tags(host).map(|t| t.iter_utf16().map(String::from_utf16_lossy).collect()).unwrap_or_default();
    let Some(mut look) = look_of(&tags) else { return };
    let n = size(host, e);
    if !loaded && !tags.iter().any(|t| t == "tconstruct.ready") {
        e.add_tag(host, "tconstruct.ready");
        let mut metal = look.metal;
        if !tags.iter().any(|t| t == "tconstruct.child") && look.kind != Kind::Terra { metal |= e.level(host).and_then(|l| l.with_random(host, |r| r.next_float() < 0.15)).unwrap_or(false); }
        if metal && !look.metal { e.add_tag(host, METAL); look.metal = true; }
        if let Some(l) = host.living(e) {
            // la armadura de estos limos cuenta por cuatro
            if metal { l.set_attribute_base(host, "minecraft:armor", f64::from(n * 4)); }
            if look.kind == Kind::Terra { let a = l.attribute_base(host, "minecraft:attack_damage").unwrap_or(0.0); l.set_attribute_base(host, "minecraft:attack_damage", a + 2.0); }
        }
    }
    lock(&LIVE).get_or_insert_default().insert(e.id(), (look, n));
    if let Some(k) = LOOK.get() && let Err(x) = k.set(host, Holder::Entity(e.id()), look) { log::warn!("limo sin aspecto: {x:?}"); }
}
pub fn split(event: &mut MobSplitEvent<'_>) {
    let Some((look, _)) = live(event.parent) else { return };
    for i in 0..event.children.len() {
        let Some(mut c) = event.children.get_mut(i) else { continue };
        for t in [tag(look.kind), "tconstruct.child"] { let _ = c.add_tag(t); }
        if look.metal { let _ = c.add_tag(METAL); }
    }
}
pub fn jump(event: &mut mod_api::LivingJumpPowerEvent<'_>) {
    if event.kind != SLIME { return; }
    match live(event.entity) { Some((Look { kind: Kind::Sky, .. }, n)) => event.power *= (n as f32).sqrt() / 0.84, Some((Look { kind: Kind::Terra, .. }, _)) => event.power *= 0.5 / 0.42, _ => {} }
}
pub fn fall(event: &mod_api::LivingFallEvent<'_>) -> Flow {
    if event.kind != SLIME { return Flow::Continue; }
    match live(event.entity) {
        Some((Look { kind: Kind::Terra, .. }, _)) => Flow::Cancel,
        Some((Look { kind: Kind::Sky, .. }, _)) => {
            if event.distance > 2.0 {
                let (id, up) = (event.entity, (event.distance * 0.16).sqrt() * 0.9);
                later(move |h| if let Some(e) = h.entity(id) {
                    let v = e.delta_movement(h).unwrap_or_default();
                    let _ = e.set_delta_movement(h, [v[0] / 0.95, up, v[2] / 0.95]);
                    let _ = e.sync_velocity(h);
                    sound(h, e, "tconstruct:slimy_bounce", 1.0);
                });
            }
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}
/// El limo del End manda lejos a quien toca y huye cuando le pegan.
/// Escamas del dragón: cuando un jugador lo hiere con una explosión, hasta cinco y no más de una por corazón.
fn scales(event: &mod_api::LivingDamagePostEvent<'_>) {
    let amount = event.container.new_damage();
    if amount < 2.0 || event.kind != "minecraft:ender_dragon" || !["minecraft:explosion", "minecraft:player_explosion", "minecraft:fireworks", "minecraft:bad_respawn_point"].contains(&event.source.damage_type) { return; }
    let (Ok(who), Ok(from)) = (u32::try_from(event.entity), u32::try_from(event.source.causing)) else { return };
    let n = 1 + crate::effects::random_int(((amount / 2.0) as i64).min(5)) as u32;
    later(move |h| {
        if h.entity(from).and_then(|e| h.living(e)).is_none_or(|l| l.player(h).is_none()) { return; }
        let Some(e) = h.entity(who) else { return };
        let (Some(level), Some(at), Some(k)) = (e.level(h), e.position(h), Identifier::parse("tconstruct:dragon_scale").ok().and_then(|i| h.item_key(&i))) else { return };
        let _ = level.spawn_item(h, at[0], at[1] + 1.0, at[2], { let mut s = ItemStack::of(k); let _ = s.set_count(n); s }, 10);
    });
}
pub fn damaged(event: &mod_api::LivingDamagePostEvent<'_>) {
    scales(event);
    let ender = |id: i32| u32::try_from(id).ok().filter(|i| matches!(live(*i), Some((Look { kind: Kind::Ender, .. }, _))));
    let hit = u32::try_from(event.entity).ok();
    for who in [ender(event.source.direct).and(hit), ender(event.entity)].into_iter().flatten() {
        later(move |h| if let Some(l) = h.entity(who).and_then(|e| h.living(e)).filter(|l| l.health(h).unwrap_or(0.0) > 0.0) { random_teleport(h, l, 16, 16); });
    }
}
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != SLIME { return; }
    let Some((look, n)) = live(event.entity) else { return };
    let Some(e) = host.entity(event.entity) else { return };
    let key = |h: &dyn Host, id: &str| Identifier::parse(id).ok().and_then(|i| h.item_key(&i));
    let ball = key(host, "minecraft:slime_ball");
    if look.kind != Kind::Terra {
        // la tabla de vanilla ya tira lo mismo (0 a 2 más botín, solo del tamaño menor): basta cambiar el objeto
        let id = match (look.kind, look.metal) { (Kind::Sky, false) => "tconstruct:sky_slime_ball", (Kind::Sky, true) => "tconstruct:steel_shard", (_, false) => "tconstruct:ender_slime_ball", _ => "tconstruct:knightmetal_shard" };
        let Some(new) = key(host, id) else { return };
        for d in event.drops.iter_mut().filter(|d| Some(d.stack.item()) == ball) { if let Some(s) = ItemStack::new(new, d.stack.count()) { d.stack = s; } }
        return;
    }
    event.drops.retain(|d| Some(d.stack.item()) != ball);
    let frog = u32::try_from(event.source.causing).ok().and_then(|i| host.entity(i)).and_then(|f| f.kind(host)).and_then(|k| k.id(host).map(|i| i.to_string())).as_deref() == Some("minecraft:frog");
    let Some(level) = e.level(host) else { return };
    let count = if frog { 1 } else if n >= 2 { level.with_random(host, |r| r.next_int_bound(4) - 2).unwrap_or(0) } else { 0 };
    if count <= 0 { return; }
    let id = if frog { "tconstruct:seared_lamp" } else if e.is_on_fire(host) == Some(true) { "minecraft:brick" } else { "minecraft:clay_ball" };
    let (Some(stack), Some(p)) = (key(host, id).map(ItemStack::of), e.position(host)) else { return };
    event.drops.push(ItemDrop::new(stack, p, [0.0, 0.2, 0.0], 10));
}
struct Egg(Kind);
#[mod_api::sunrise_part]
impl mod_api::ItemPart for Egg {
    fn use_on(&self, mut host: HostSide, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = &mut host else { return Some(InteractionResult::Success) };
        let host: &mut dyn ServerHost = &mut **host;
        let p = host.player(event.player)?;
        let level = p.level(host)?;
        let at: [f64; 3] = std::array::from_fn(|i| f64::from(event.pos[i] + event.face[i]) + if i == 1 { 0.0 } else { 0.5 });
        spawn(host, level, self.0, at, SpawnReason::SpawnItemUse)?;
        if p.is_creative(host) != Some(true) && let Some(l) = host.living(p.into()) { let _ = l.set_hand_item(host, event.hand, event.stack.clone().shrink(1)); }
        Some(InteractionResult::SuccessServer)
    }
}

// ------------------------------------------------------------------ dibujo
/// Lo último que se supo de cada limo: su aspecto y su tamaño.
static SEEN: Mutex<Vec<(u32, Option<Look>, f32)>> = Mutex::new(vec![]);
struct Watch;
impl mod_api::EntityRenderStateModifier for Watch {
    fn modify(&self, _: &dyn ClientHost, _: Option<EntityRef>, s: &mut mod_api::EntityRenderState) {
        let (mut all, n) = (lock(&SEEN), (s.size[0] / 0.52).round().max(1.0));
        if let Some(x) = all.iter_mut().find(|x| x.0 == s.id) { x.2 = n; return; }
        if all.len() > 256 { all.remove(0); }
        all.push((s.id, None, n));
    }
}
pub fn watch(event: &mut mod_api::RegisterRenderStateModifiersEvent<'_>) {
    if let Err(e) = event.modifiers.register(mod_api::LayerTarget::Entity(SLIME.into()), Arc::new(Watch)) { log::error!("dibujo de limos: {e}"); }
}
/// El dato sincronizado solo se puede leer fuera del dibujo: aquí, antes de cada fotograma.
pub fn refresh(host: &mut dyn ClientHost) {
    let Some(k) = LOOK.get() else { return };
    let ids: Vec<u32> = lock(&SEEN).iter().map(|x| x.0).collect();
    for id in ids {
        let look = k.get_existing(host, Holder::Entity(id), |l| l.copied()).ok().flatten();
        if let Some(x) = lock(&SEEN).iter_mut().find(|x| x.0 == id) { x.1 = look; }
    }
}
/// Cuánto se aplasta cada limo a la vista: (tick, aplastamiento, el de antes, al que va, estaba en el suelo).
static SQUISH: Mutex<Vec<(u32, i32, f32, f32, f32, bool)>> = Mutex::new(vec![]);
fn squish(id: u32, age: f32, partial: f32, grounded: bool) -> f32 {
    let (mut all, now) = (lock(&SQUISH), age.floor() as i32);
    if all.len() > 256 { all.retain(|x| (now - x.1).abs() < 200); }
    let i = all.iter().position(|x| x.0 == id).unwrap_or_else(|| { all.push((id, now, 0.0, 0.0, 0.0, grounded)); all.len() - 1 });
    let x = &mut all[i];
    if (now - x.1).abs() > 40 { *x = (id, now, 0.0, 0.0, 0.0, grounded); }
    while x.1 < now {
        x.1 += 1;
        x.3 = x.2;
        x.2 += (x.4 - x.2) * 0.5;
        if grounded != x.5 { x.4 = if grounded { -0.5 } else { 1.0 }; x.5 = grounded; }
        x.4 *= 0.6;
    }
    x.3 + (x.2 - x.3) * partial
}
/// Una caja con el reparto de textura de los modelos de vanilla, sobre un dibujo de 64×32.
fn cuboid(d: &mut dyn mod_api::BlockEntityDrawContext, sprite: &str, from: [f32; 3], dims: [f32; 3], uv: [f32; 2]) {
    let [w, h, z] = dims;
    let face = |u: f32, v: f32, fw: f32, fh: f32| Some(CubeFace::new(sprite).with_uv([(uv[0] + u) / 4.0, (uv[1] + v) / 2.0, (uv[0] + u + fw) / 4.0, (uv[1] + v + fh) / 2.0]));
    d.cube(from, [from[0] + w, from[1] + h, from[2] + z], [face(z + w, 0.0, w, z), face(z, 0.0, w, z), face(2.0 * z + w, z, w, h), face(z, z, w, h), face(0.0, z, z, h), face(z + w, z, z, h)], 0xFF_FFFF);
}
pub fn draw( event: &mut RenderLivingPreEvent<'_>) -> Flow {
    if event.entity.kind != SLIME { return Flow::Continue; }
    let id = event.entity.id;
    let Some((look, n)) = lock(&SEEN).iter().find(|x| x.0 == id).and_then(|x| Some((x.1?, x.2))) else { return Flow::Continue };
    let m = event.entity;
    let q = squish(id, m.age, m.partial, m.on_ground);
    let f = 1.0 / (q / (n * 0.5 + 1.0) + 1.0);
    let sprite = match (look.kind, look.metal) {
        (Kind::Sky, false) => "tconstruct:entity/sky_slime", (Kind::Sky, true) => "tconstruct:entity/steel_slime",
        (Kind::Ender, false) => "tconstruct:entity/ender_slime", (Kind::Ender, true) => "tconstruct:entity/knightmetal_slime",
        (Kind::Terra, _) => "tconstruct:entity/terracube",
    };
    let d = &mut *event.draw;
    d.push();
    if m.death_time > 0 { let t = (((m.death_time as f32 + m.partial - 1.0) / 20.0 * 1.6).max(0.0).sqrt()).min(1.0) * 90.0; d.rotate_about([0.0, 0.0, 1.0], t, [0.0; 3]); }
    let s = [f * n * 0.999, n / f * 0.999, f * n * 0.999];
    d.scale(s);
    if look.kind == Kind::Terra {
        let gap = q.max(0.0) * 1.7;
        for i in 0..8 {
            let uv = match i { 2 => [24.0, 10.0], 3 => [24.0, 19.0], _ => [0.0, i as f32] };
            cuboid(d, sprite, [-4.0, 7.0 - i as f32 + (4 - i) as f32 * gap, -4.0], [8.0, 1.0, 8.0], uv);
        }
        cuboid(d, sprite, [-2.0, 2.0, -2.0], [4.0; 3], [0.0, 16.0]);
    } else {
        cuboid(d, sprite, [-3.0, 1.0, -3.0], [6.0; 3], [0.0, 16.0]);
        cuboid(d, sprite, [-3.25, 4.0, 1.5], [2.0; 3], [32.0, 0.0]);
        cuboid(d, sprite, [1.25, 4.0, 1.5], [2.0; 3], [32.0, 4.0]);
        cuboid(d, sprite, [-1.0, 2.0, 2.5], [1.0; 3], [32.0, 8.0]);
        cuboid(d, sprite, [-4.0, 0.0, -4.0], [8.0; 3], [0.0, 0.0]);
    }
    d.pop();
    Flow::Cancel
}
