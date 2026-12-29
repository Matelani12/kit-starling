//! Clic derecho en un bloque: descortezar, allanar, arar, prender y cosechar, con su área.
use super::*;
use mod_api::{ClipBlock, ClipFluid, ClipOutcome, CollisionContext, Hand, BlockState, BlockUpdateFlags, HostSide, InteractionResult, UseOnEvent};

/// Acciones que un modificador permite hacer al objeto, para que el juego lo trate como tijeras o mechero.
pub fn ability(g: &Gear, f: &Facts, ability: &str) -> bool {
    g.modules(f).any(|m| match m.kind {
        "shears" => ability.starts_with("shears_"),
        "place_fire" => ability == "firestarter_light",
        "campfire_extinguish" => ability == "shovel_douse",
        "brush" => ability == "brush_brush",
        "tool_actions" => m.json["tool_actions"].as_array().is_some_and(|a| a.iter().any(|x| x == ability)),
        _ => false,
    })
}

/// Un clic en un bloque, con el botón que sea.
struct Click<'a> { stack: &'a ItemStack, player: u128, hand: Hand, pos: [i32; 3], face: [i32; 3], left: bool }
pub fn use_on(host: &mut HostSide<'_>, event: &UseOnEvent<'_>) -> Option<InteractionResult> {
    // el resultado lo decide el servidor; el cliente no puede previsualizar la transformación
    let HostSide::Server(host) = host else { return None };
    click(&mut **host, &Click { stack: event.stack, player: event.player, hand: event.hand, pos: event.pos, face: event.face, left: false })
}
/// Los bastones y la sartén llevan al clic izquierdo lo que se les diga en la mesa de modificadores.
fn on_side(host: &dyn Host, g: &Gear, id: &str, left: bool) -> bool {
    let dual = g.has(&facts(host), "modifiable/interactable/dual");
    if left { dual && crate::core::worktable::on_attack(&g.tool, id) } else { !dual || !crate::core::worktable::on_attack(&g.tool, id) }
}
pub fn attack_block(host: &mut dyn ServerHost, pos: [i32; 3], face: [i32; 3]) -> bool {
    let Some(p) = host.players().acting_player() else { return false };
    let Some(s) = body(host, p).and_then(|me| me.with_equipment(host, EquipmentSlot::MainHand, |v| v.project()).flatten()) else { return false };
    if !Gear::of(host, &s).is_some_and(|g| g.tool.data.contains_key(crate::core::worktable::LEFT)) { return false; }
    let Some(player) = p.entity().uuid(host) else { return false };
    click(host, &Click { stack: &s, player, hand: Hand::Main, pos, face, left: true }).is_some()
}
/// Clic izquierdo a una criatura con «Splashing» en ese botón.
pub fn attack_entity(host: &mut dyn ServerHost, target: EntityRef) -> bool {
    let Some(me) = host.players().acting_player().and_then(|p| body(host, p)) else { return false };
    let Some(g) = gear(host, me, EquipmentSlot::MainHand) else { return false };
    let level = g.level("splashing");
    level > 0.0 && on_side(host, &g, "tconstruct:splashing", true) && fluids::wash_entity(host, me, EquipmentSlot::MainHand, &g, level, target)
}

const BUCKET: i64 = 1000;
/// Vierte un cubo del depósito en el bloque tocado o en el de al lado.
fn pour(host: &mut dyn ServerHost, p: PlayerRef, me: LivingRef, slot: EquipmentSlot, event: &Click<'_>) -> bool {
    let Some(f) = fluids::held(host, me, slot).filter(|f| f.amount >= BUCKET) else { return false };
    let (Some(level), Some(key)) = (me.entity().level(host), host.fluid_key(&f.id)) else { return false };
    for at in [event.pos, [0, 1, 2].map(|i| event.pos[i] + event.face[i])] {
        let done = host.transaction(|h, tx| level.place_fluid(h, at, key, Some(p), true, tx));
        if matches!(done, Ok(true)) { fluids::spend(host, me, slot, BUCKET); return true; }
    }
    false
}
/// Recoge la fuente de líquido que se mira.
pub fn scoop(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let slot = hand_slot(hand);
    let Some(p) = host.player(player) else { return false };
    let Some(me) = body(host, p) else { return false };
    let Some(g) = gear(host, me, slot) else { return false };
    let old = fluids::held(host, me, slot);
    if g.built.stat("tank_capacity") as i64 - old.as_ref().map_or(0, |f| f.amount) < BUCKET || old.as_ref().is_some_and(|f| *f != crate::core::smeltery::Fluid { id: f.id.clone(), amount: f.amount, ..Default::default() }) { return false; }
    let reach = me.attribute_value(host, "minecraft:block_interaction_range").unwrap_or(4.5);
    let e = me.entity();
    let (Some(level), Some(eye), Some(look)) = (e.level(host), e.eye_position(host), e.view_vector(host)) else { return false };
    let Ok(ClipOutcome::Hit(hit)) = level.clip(host, eye, [0, 1, 2].map(|i| eye[i] + look[i] * reach), ClipBlock::Outline, ClipFluid::SourceOnly, CollisionContext::Entity(e)) else { return false };
    let at = hit.block;
    let Some(state) = level.fluid_state(host, at) else { return false };
    if !state.source { return false; }
    let id = state.fluid.id(host).unwrap_or("").to_owned();
    if id.is_empty() || old.as_ref().is_some_and(|f| f.id != id) { return false; }
    let got = host.transaction(|h, tx| level.pickup_fluid(h, at, Some(p), tx));
    if !matches!(got, Ok(Some(_))) { return false; }
    fluids::fill(host, me, slot, &id, BUCKET);
    true
}

fn click(host: &mut dyn ServerHost, event: &Click<'_>) -> Option<InteractionResult> {
    let p = host.player(event.player)?;
    let me = body(host, p)?;
    let g = Gear::of(host, event.stack)?;
    let f = facts(host);
    let level = me.entity().level(host)?;
    let slot = hand_slot(event.hand);
    let sneak = me.entity().is_crouching(host).unwrap_or(false);
    let look = me.entity().rotation(host).unwrap_or([0.0, 0.0]);
    let expanded = g.built.flags.get("tconstruct:expanded").copied().unwrap_or(0) as i32;
    for m in g.modules(&f) {
        if !on_side(host, &g, m.id, event.left) { continue; }
        let vanilla = match (m.kind, m.text("tool_action")) {
            ("tool_action_transform", "axe_strip" | "axe_scrape" | "axe_wax_off") => "minecraft:iron_axe",
            ("tool_action_transform", "shovel_flatten") => "minecraft:iron_shovel",
            ("tool_action_transform", "till") => "minecraft:iron_hoe",
            ("place_fire", _) => { if fire(host, level, event.pos, event.face) { finish(host, me, slot, m.id); return Some(InteractionResult::Success); } continue }
            ("place_glow", _) => {
                let at = [0, 1, 2].map(|i| event.pos[i] + event.face[i]);
                if !ranged::glow(host, level, at, event.face.map(|v| -v)) { continue; }
                level.play_sound(host, "minecraft:block.wool.place", at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None);
                wear::damage(host, me, slot, m.json["tool_damage"].as_i64().unwrap_or(0) as i32, m.id);
                return Some(InteractionResult::Success);
            }
            ("bucket", _) => {
                if if sneak { pour(host, p, me, slot, event) } else { event.left && scoop(host, event.player, event.hand) } { return Some(InteractionResult::Success); }
                continue
            }
            ("splashing", _) => {
                let list = { let h: &dyn Host = host; mining::area(h, &g.tool.id, expanded, level, event.pos, event.face, look, &|_, s: BlockState| !h.block_states().is_air(s).unwrap_or(true)) };
                if fluids::wash_block(host, me, slot, &g, m.leveled("strength", m.level, m.level), event.pos, event.face, list) { return Some(InteractionResult::Success); }
                continue
            }
            ("harvest", _) => { if !sneak && crops(host, level, &g, event, look, expanded) { finish(host, me, slot, m.id); return Some(InteractionResult::Success); } continue }
            _ => continue,
        };
        let ground = m.json["require_ground"] == true;
        if sneak || (ground && event.face == [0, -1, 0]) { continue; }
        let Some(tool) = Identifier::parse(vanilla).ok().and_then(|i| host.item_key(&i)).map(ItemStack::of) else { continue };
        let change = |h: &mut dyn ServerHost, at: [i32; 3], loud: bool| -> bool {
            let up = [at[0], at[1] + 1, at[2]];
            if ground && !level.block_state(h, up).and_then(|s| h.block_states().replaceable(s)).unwrap_or(false) { return false; }
            let Some(t) = level.block_transform(h, p, event.hand, &tool, at, mining::hit(at, event.face)) else { return false };
            if loud { level.play_sound(h, &t.sound, at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None); }
            let action = m.text("tool_action");
            let id = match action { "axe_scrape" => 3005, "axe_wax_off" => 3004, _ => 0 };
            if id != 0 { level.level_event(h, id, at, 0); }
            let _ = level.set_block(h, at, t.state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            if ground { let _ = level.destroy_block(h, up, true, None, None, false); }
            true
        };
        // el tipo de acción que toca: con `axe_strip` no se rasca el óxido
        if !kind_fits(host, level, event.pos, m.text("tool_action")) || !change(host, event.pos, true) { continue; }
        wear::damage(host, me, slot, 1, m.id);
        let list = { let h: &dyn Host = host; mining::area(h, &g.tool.id, expanded, level, event.pos, event.face, look, &|_, s: BlockState| !h.block_states().is_air(s).unwrap_or(true)) };
        let mut n = 0;
        for at in list {
            if gear(host, me, slot).is_none() { break; }
            if kind_fits(host, level, at, m.text("tool_action")) && change(host, at, n < 40) { n += 1; wear::damage(host, me, slot, 1, m.id); }
        }
        return Some(InteractionResult::Success);
    }
    None
}
fn finish(host: &mut dyn ServerHost, me: LivingRef, slot: EquipmentSlot, cause: &str) { wear::damage(host, me, slot, 1, cause); }
fn kind_fits(host: &dyn Host, level: LevelRef, at: [i32; 3], action: &str) -> bool {
    let Some(s) = level.block_state(host, at) else { return false };
    let id = s.block().id(host).unwrap_or("");
    let waxed = id.contains(":waxed_");
    let rusty = ["exposed_", "weathered_", "oxidized_"].iter().any(|p| id.split(':').next_back().unwrap_or("").starts_with(p));
    match action { "axe_wax_off" => waxed, "axe_scrape" => rusty && !waxed, "axe_strip" => !waxed && !rusty, _ => true }
}

pub fn fire(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], face: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, at) else { return false };
    let to = [0, 1, 2].map(|i| at[i] + face[i]);
    // hogueras y velas
    let states = host.block_states();
    if state.property(&states, "lit") == Ok(Some("false")) && state.property(&states, "waterlogged") != Ok(Some("true")) && !state.block().id(host).unwrap_or("").contains("furnace") {
        let Ok(on) = state.with(&states, "lit", "true") else { return false };
        let _ = level.set_block(host, at, on, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        level.play_sound(host, "minecraft:item.flintandsteel.use", at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.8 + random() * 0.4, None);
        return true;
    }
    let free = level.block_state(host, to).and_then(|s| host.block_states().is_air(s)).unwrap_or(false);
    let below = level.block_state(host, [to[0], to[1] - 1, to[2]]);
    let solid = below.and_then(|s| host.block_states().collision_is_full_block(s)).unwrap_or(false);
    let id = state.block().id(host).unwrap_or("").to_owned();
    let burns = ["log", "wood", "planks", "leaves", "wool", "bookshelf"].iter().any(|w| id.contains(w));
    if !free || !(solid || burns) || id.contains("campfire") || id.contains("candle") { return false; }
    let soul = below.is_some_and(|s| s.block().id(host).is_some_and(|b| b == "minecraft:soul_sand" || b == "minecraft:soul_soil"));
    let Some(f) = host.block_key(if soul { "minecraft:soul_fire" } else { "minecraft:fire" }).and_then(|b| BlockState::of(&host.block_states(), b, &[]).ok()) else { return false };
    if level.set_block(host, to, f, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) != Ok(true) { return false; }
    level.play_sound(host, "minecraft:item.flintandsteel.use", to.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.8 + random() * 0.4, None);
    true
}

/// Cosecha los cultivos maduros y los vuelve a plantar.
fn crops(host: &mut dyn ServerHost, level: LevelRef, g: &Gear, event: &Click<'_>, look: [f32; 2], expanded: i32) -> bool {
    let mut list = vec![event.pos];
    { let h: &dyn Host = host; list.extend(mining::area(h, &g.tool.id, expanded, level, event.pos, event.face, look, &|_, s: BlockState| !h.block_states().is_air(s).unwrap_or(true))); }
    let mut any = false;
    for at in list {
        let Some(state) = level.block_state(host, at) else { continue };
        let Some(young) = ripe(host, state) else { continue };
        let seed = Identifier::parse(match state.block().id(host).unwrap_or("") { "minecraft:wheat" => "minecraft:wheat_seeds", "minecraft:carrots" => "minecraft:carrot", "minecraft:potatoes" => "minecraft:potato", "minecraft:beetroots" => "minecraft:beetroot_seeds", "minecraft:cocoa" => "minecraft:cocoa_beans", x => x }).ok().and_then(|i| host.item_key(&i));
        let Ok(Some(mut drops)) = level.destroy_block(host, at, true, Some(event.stack), None, true) else { continue };
        // una semilla se queda plantada
        if let Some(i) = drops.iter().position(|d| Some(d.item()) == seed) { let d = drops.remove(i); if let Some(d) = d.clone().shrink(1) { drops.push(d); } }
        let _ = level.set_block(host, at, young, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        for d in drops { let _ = level.pop_resource(host, at, d); }
        any = true;
    }
    if any { level.play_sound(host, "minecraft:block.crop.break", event.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None); }
    any
}
fn ripe(host: &dyn Host, s: BlockState) -> Option<BlockState> {
    let id = s.block().id(host)?;
    if !["minecraft:wheat", "minecraft:carrots", "minecraft:potatoes", "minecraft:beetroots", "minecraft:nether_wart", "minecraft:cocoa"].contains(&id) { return None; }
    let states = host.block_states();
    let data = states.metadata()?;
    let last = states.definition(s.block())?.iter().find(|p| p.name == "age")?.values.last()?.clone();
    if s.property(&*data, "age").ok()?? != last.as_str() { return None; }
    s.with(&*data, "age", "0").ok()
}

/// Salpicar a una criatura.
pub fn on_mob(host: HostSide<'_>, event: &mod_api::ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else { return None };
    let host: &mut dyn ServerHost = &mut *host;
    let g = Gear::of(host, event.stack)?;
    let level = g.level("splashing");
    if level <= 0.0 || stack::is_broken(event.stack) || !on_side(host, &g, "tconstruct:splashing", false) { return None; }
    let (target, slot) = (host.entity(event.entity as u32)?, hand_slot(event.hand));
    let me = fluids::user(host, target, event.stack, slot)?;
    fluids::wash_entity(host, me, slot, &g, level, target).then_some(InteractionResult::Success)
}
