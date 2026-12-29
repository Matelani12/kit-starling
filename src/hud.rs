//! Lo que enseñan en pantalla los modificadores: mapa y marcos del casco, siguiente escudo, mangas, catalejo y contorno del picado en área.
use crate::effects::{self, facts, lock, mining, more, ranged, Gear, Snap};
use crate::inventory;
use crate::stack;
use mod_api::{
    HostBlockStates as _, SubmitCustomGeometryEvent,
    ClientHost, ComputeFovModifierEvent, CrosshairTarget, DrawContext, GuiBlitRegion, GuiLayerPlacement, Hand, Host, Identifier, ItemStack, PlayerRef, RegisterGuiLayersEvent, Registrar, 
    WorldDepth, WorldLine,
};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

struct Seen { map: Option<i32>, frames: Vec<ItemStack>, shield: Option<ItemStack>, sleeve: Option<ItemStack>, fov: f32, off_empty: bool, left_handed: bool, at: [f64; 3], yaw: f32, lines: Vec<WorldLine> }
static SEEN: Mutex<Seen> = Mutex::new(Seen { map: None, frames: vec![], shield: None, sleeve: None, fov: 1.0, off_empty: true, left_handed: false, at: [0.0; 3], yaw: 0.0, lines: vec![] });
/// El último mapa recibido: identificador, centro, escala y si su textura ya existe.
struct Map { id: i32, center: [i32; 2], scale: i32, made: bool }
static MAP: Mutex<Map> = Mutex::new(Map { id: -1, center: [0; 2], scale: 0, made: false });
static COMING: Mutex<Option<more::MapView>> = Mutex::new(None);
fn texture() -> Option<Identifier> { Identifier::parse("tconstruct:minimap").ok() }

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let t = payloads.registrar("1").play_to_client_typed::<more::MapView>(mod_api::PayloadId("tconstruct:map".into()), |v, _| { *lock(&COMING) = Some(v); Ok(()) });
    let _ = more::TO_CLIENT.set(t);
}
pub fn layers(event: &mut RegisterGuiLayersEvent<'_>) {
    event.layers.register("tconstruct:modifiers".into(), GuiLayerPlacement::Above("minecraft:hotbar".into()), Box::new(|h, d| draw(h, d)));
}

/// Una vez por tick: lee lo puesto y deja listo lo que se dibuja en cada fotograma.
pub fn tick(host: &mut dyn ClientHost, zooming: bool) {
    if let Some(v) = lock(&COMING).take() { receive(host, v); }
    let Some(p) = host.local_player() else { return };
    let new = look(&*host, p, zooming).unwrap_or(Seen { map: None, frames: vec![], shield: None, sleeve: None, fov: 1.0, off_empty: true, left_handed: false, at: [0.0; 3], yaw: 0.0, lines: vec![] });
    *lock(&SEEN) = new;
}
fn receive(host: &mut dyn ClientHost, v: more::MapView) {
    let (Some(id), &[x, z]) = (texture(), &v.center[..]) else { return };
    let states = host.block_states();
    let mut rgba = Vec::with_capacity(128 * 128 * 4);
    for c in &v.colors { rgba.extend(states.map_color_rgba(*c).unwrap_or([0; 4])); }
    let mut m = lock(&MAP);
    let r = if m.made { host.update_dynamic_texture(&id, 128, 128, &rgba) } else { host.create_dynamic_texture(&id, 128, 128, 1, &rgba) };
    if let Err(e) = r { log::warn!("mapa del casco sin textura: {e:?}"); m.made = false; return; }
    *m = Map { id: v.id, center: [x, z], scale: v.scale, made: true };
}
/// Ticks que se lleva usando un objeto: el juego solo da los que quedan en el servidor.
static USING: AtomicU32 = AtomicU32::new(0);
fn look(host: &dyn Host, p: PlayerRef, zooming: bool) -> Option<Seen> {
    let me = effects::body(host, p)?;
    let f = facts(host);
    let item = |slot: u32| p.with_inventory(host, |v| v.get(slot).and_then(|s| s.project())).flatten();
    let read = |slot: u32| { let s = item(slot)?; if stack::is_broken(&s) { return None; } let g = Gear::of(host, &s)?; Some((s, g)) };
    let e = me.entity();
    let mut out = Seen { map: None, frames: vec![], shield: None, sleeve: None, fov: 1.0, off_empty: item(40).is_none(), left_handed: e.main_arm(host).is_some_and(|a| a == mod_api::MainHand::Left), at: e.position(host)?, yaw: e.rotation(host).map_or(0.0, |r| r[0]), lines: vec![] };
    let main = p.selected_slot(host).unwrap_or(0) as u32;
    let using = me.used_item_hand(host);
    if using.is_some() { USING.fetch_add(1, Ordering::Relaxed); } else { USING.store(0, Ordering::Relaxed); }
    for slot in [main, 40, 36, 37, 38, 39] {
        let Some((s, g)) = read(slot) else { continue };
        let held = slot == main || slot == 40;
        for m in g.modules(&f) {
            match m.kind {
                // en la mano, las piezas que se llevan puestas no cuentan
                "fov" if !held || !g.has(&f, "armor/worn") => { let v = mod_leveling(m.json, m.level); out.fov *= if m.text("action") == "decrease" { 1.0 / (1.0 + v) } else { 1.0 + v }; }
                "zoom" => {
                    let mine = using.is_some_and(|h| (h == Hand::Off) == (slot == 40)) && held;
                    match m.text("style") {
                        "spyglass" if slot == 39 && zooming || mine && ranged_none(&g, &f) => out.fov *= 0.1,
                        "scope" if mine => {
                            let time = USING.load(Ordering::Relaxed) as f32;
                            let full = ranged::drawtime(host, &g, &f, Snap::of(host, me).as_ref());
                            out.fov *= 1.0 - 0.6 * (time / full.max(1.0)).min(1.0);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        for b in inventory::bags(&g, &f) {
            let at = |k: &str| g.stored(k) as usize;
            match (slot, b.modifier.as_str()) {
                (39, "tconstruct:minimap") => out.map = inventory::load(host, &s, &b).into_iter().nth(at(more::MAP)).flatten().and_then(|x| more::map_id(&x)),
                (39, "tconstruct:item_frame") => out.frames = inventory::load(host, &s, &b).into_iter().flatten().collect(),
                (37, "tconstruct:shield_strap") => out.shield = inventory::load(host, &s, &b).into_iter().next().flatten(),
                (38, "tconstruct:sleeves") => out.sleeve = inventory::load(host, &s, &b).into_iter().nth(at(inventory::SLEEVE)).flatten(),
                _ => {}
            }
        }
    }
    Some(out)
}
fn mod_leveling(j: &serde_json::Value, level: f32) -> f32 { crate::core::formula::leveling(j, level) }
/// El catalejo solo se usa con el clic si la herramienta no hace otra cosa con él.
fn ranged_none(g: &Gear, f: &effects::Facts) -> bool { !g.has(f, "ranged") }

// ------------------------------------------------------------------ contorno de los bloques que caerán a la vez
pub fn outline(host: &mut dyn ClientHost) {
    let lines = extra(&*host).unwrap_or_default();
    lock(&SEEN).lines = lines;
}
fn extra(host: &dyn ClientHost) -> Option<Vec<WorldLine>> {
    let Some(CrosshairTarget::Block { pos, state, hit }) = host.crosshair_target() else { return None };
    let p = host.local_player()?;
    let h: &dyn Host = host;
    let me = effects::body(h, p)?;
    let s = me.with_equipment(h, mod_api::EquipmentSlot::MainHand, |v| v.project()).flatten()?;
    let at = [pos.x, pos.y, pos.z];
    let list = mining::preview(h, me, &s, at, state, hit.face)?;
    let level = me.entity().level(h)?;
    let states = h.block_states();
    let mut out = vec![];
    for b in list.into_iter().take(60) {
        let Some(boxes) = level.block_state(h, b).and_then(|x| x.outline(&states).map(<[_]>::to_vec)) else { continue };
        for x in boxes {
            let c = |i: usize, far: bool| f64::from(b[i]) + if far { x[i + 3] + 0.002 } else { x[i] - 0.002 };
            for axis in 0..3 {
                for (u, v) in [(false, false), (false, true), (true, false), (true, true)] {
                    let (mut from, mut to) = ([0.0; 3], [0.0; 3]);
                    let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
                    (from[axis], to[axis]) = (c(axis, false), c(axis, true));
                    (from[i], to[i], from[j], to[j]) = (c(i, u), c(i, u), c(j, v), c(j, v));
                    out.push(WorldLine::new(from, to, 0x6600_0000, 2.5, WorldDepth::Tested));
                }
            }
        }
    }
    Some(out)
}
pub fn lines(event: &mut SubmitCustomGeometryEvent<'_>) {
    let seen = lock(&SEEN);
    if !seen.lines.is_empty() && let Err(e) = event.draw.lines(&seen.lines) { log::debug!("contorno sin dibujar: {e:?}"); }
}
pub fn fov(event: &mut ComputeFovModifierEvent) { event.modifier *= lock(&SEEN).fov; }

// ------------------------------------------------------------------ dibujo
const SLOT: f32 = 22.0;
fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    let _ = host;
    let v = lock(&SEEN);
    if v.map.is_none() && v.frames.is_empty() && v.shield.is_none() && v.sleeve.is_none() { return; }
    let [w, h] = d.size();
    let Ok(icons) = Identifier::parse("tconstruct:textures/gui/icons.png") else { return };
    let mut slot = |d: &mut dyn DrawContext, x: f32, y: f32, u: f32, s: Option<&ItemStack>| {
        let _ = d.draw_gui(&mut |c| c.texture(&icons, [x - 3.0, y - 3.0, SLOT, SLOT], GuiBlitRegion::new([u, 0.0], [22, 22], [256, 256]), 0xFFFF_FFFF));
        if let Some(s) = s { d.item_stack(s, [x, y], 16.0); if s.count() > 1 { let t = s.count().to_string(); let tw = d.text_width(&t); d.text(&t, [x + 17.0 - tw, y + 9.0], 0xFFFF_FFFF, true); } }
    };
    let mid = (w / 2.0).floor();
    if let Some(s) = &v.shield { slot(d, mid + if v.left_handed { 101.0 } else { -117.0 }, h - 38.0, if v.off_empty { 211.0 } else { 189.0 }, Some(s)); }
    if let Some(s) = &v.sleeve { slot(d, mid + if v.left_handed { 120.0 } else { -136.0 }, h - 19.0, if v.off_empty { 211.0 } else if v.left_handed { 123.0 } else { 145.0 }, Some(s)); }
    let mut top = 0.0;
    let m = lock(&MAP);
    if let Some(id) = v.map {
        const K: f32 = 0.75;
        let ready = m.made && m.id == id;
        let pad = 7.0 * K;
        let back = Identifier::parse(if ready { "minecraft:textures/map/map_background_checkerboard.png" } else { "minecraft:textures/map/map_background.png" }).ok();
        let all = 142.0 * K;
        if let Some(b) = back { let _ = d.draw_gui(&mut |c| c.texture(&b, [0.0, 0.0, all, all], GuiBlitRegion::new([0.0, 0.0], [64, 64], [64, 64]), 0xFFFF_FFFF)); }
        if ready {
            if let Some(t) = texture() { let _ = d.draw_gui(&mut |c| c.texture(&t, [pad, pad, 128.0 * K, 128.0 * K], GuiBlitRegion::new([0.0, 0.0], [128, 128], [128, 128]), 0xFFFF_FFFF)); }
            // la flecha del jugador, girada como en los mapas
            let step = f64::from(1 << m.scale);
            let at = [0, 1].map(|i| ((v.at[i * 2] - f64::from(m.center[i])) / step + 64.0).clamp(0.0, 128.0) as f32 * K + pad);
            let (sin, cos) = v.yaw.to_radians().sin_cos();
            let dir = [-sin, cos];
            for (back, size, color) in [(-1.0, 5.0, 0xFF00_0000u32), (-1.0, 3.0, 0xFFFF_FFFF), (1.5, 2.0, 0xFFFF_FFFF)] {
                let c = [at[0] + dir[0] * back, at[1] + dir[1] * back];
                d.fill([c[0] - size / 2.0, c[1] - size / 2.0, size, size], color);
            }
        }
        top = all;
    }
    for (i, s) in v.frames.iter().enumerate() { slot(d, 3.0 + (i % 5) as f32 * SLOT, top + 3.0 + (i / 5) as f32 * SLOT, 167.0, Some(s)); }
}
