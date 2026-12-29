//! La fundición en el cliente: pantallas con las hojas y medidas del original, y líquidos y objetos dentro de los bloques.
use crate::core::smeltery::{Fluid, INGOT};
use crate::smeltery::{self as srv, step, Kind, ALLOYER, BIG, BUCKET, DUCT, HEAD, HEATER, MELTER, NO_HEAT, NO_RECIPE, NO_SPACE, SIDES, SLOTS};
use crate::{nbt::{self, Get}, stack, tables::NOTHING, tooltip::{colored, tr}};
use mod_api::{
    FluidBoxOptions, BlockEntityDrawContext, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent, ClientHost, Compound, DrawContext, FluidStack, Host, ItemDisplayContext, ItemStack, MenuScreen, MenuScreenFrame, MenuScreenLayout,
    MenuScreenOpen, Registrar, ScreenSlot, Text,
};
use std::sync::{Arc, Mutex, MutexGuard};

type Rect = [f32; 4];
fn inside(r: Rect, p: [f32; 2]) -> bool { p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3] }

// ------------------------------------------------------------- dibujo en el mundo

/// Color de un líquido con esa opacidad; los que se tiñen llevan aquí su tinte.
pub fn tint(id: &str, alpha: u32) -> u32 {
    alpha << 24 | match id { "minecraft:water" | "tconstruct:potion" => 0x3F76E4, _ => TINTS.iter().find(|t| id.ends_with(t.0)).map_or(0xFF_FFFF, |t| t.1) }
}
include!("gen/tints.rs");
fn boxed(host: &dyn Host, d: &mut dyn BlockEntityDrawContext, f: &Fluid, from: [f32; 3], to: [f32; 3], alpha: u32) {
    let Some(k) = host.fluid_key(&f.id) else { return };
    let mut o = FluidBoxOptions::new(true, 0.0);
    o.argb = Some(tint(&f.id, alpha));
    d.fluid_box(&FluidStack::new(k, 1000), [from[0] / 16.0, from[1] / 16.0, from[2] / 16.0, to[0] / 16.0, to[1] / 16.0, to[2] / 16.0], o);
}
fn shown(host: &dyn ClientHost, c: &Compound) -> Vec<Option<ItemStack>> {
    nbt::list(c.at("show")).iter().map(|t| match t { mod_api::Tag::Compound(c) if !c.is_empty() => ItemStack::from_nbt(host, c), _ => None }).collect()
}
/// Alturas de cada líquido, con un mínimo visible (`GuiSmelteryTank.calcLiquidHeights`).
pub fn heights(l: &[Fluid], capacity: i64, height: i32, min: i32) -> Vec<i32> {
    let mut out: Vec<i32> = l.iter().map(|f| min.max((f.amount as f32 / capacity.max(1) as f32 * height as f32).ceil() as i32)).collect();
    let total: i64 = l.iter().map(|f| f.amount).sum();
    let max = if total < capacity { height - min } else { height };
    while out.iter().sum::<i32>() > max {
        let Some(m) = out.iter_mut().max() else { break };
        if *m == 0 { break; }
        *m -= 1;
    }
    out
}
const TURN: [f32; 6] = [0.0, 0.0, 0.0, 180.0, 90.0, 270.0];
pub fn submit(kind: Kind, host: &dyn ClientHost, e: &mut BlockEntitySubmitEvent<'_>) {
    let c = e.entity.nbt();
    let l = stack::fluids(Some(c));
    let cap = kind.capacity(c);
    let prop = |k: &str| srv::prop(host, e.state, k);
    let facing = srv::side_named(&prop("facing"));
    let d = &mut *e.draw;
    let part = l.first().map_or(0.0, |f| (f.amount as f32 / cap.max(1) as f32).min(1.0));
    let turned = |d: &mut dyn BlockEntityDrawContext, side: usize| { d.push(); d.rotate_about([0.0, 1.0, 0.0], TURN[side], [0.5; 3]); };
    match kind {
        Kind::Tank(50) => if let Some(f) = l.first() { let y = if prop("hanging") == "true" { 2.0 } else { 1.0 }; boxed(host, d, f, [5.05, y, 5.05], [10.95, y + 5.0 * part, 10.95], 255); },
        Kind::Tank(_) => if let Some(f) = l.first() { boxed(host, d, f, [0.08; 3], [15.92, 0.08 + 15.84 * part, 15.92], 255); },
        Kind::Alloyer => if let Some(f) = l.first() { boxed(host, d, f, [0.08, 5.08, 0.08], [15.92, 5.08 + 10.84 * part, 15.92], 255); },
        Kind::Melter => {
            if let Some(f) = l.first() { boxed(host, d, f, [0.08, 8.08, 0.08], [15.92, 8.08 + 7.84 * part, 15.92], 255); }
            turned(d, facing);
            for (s, at) in shown(host, c).iter().zip([[8.0, 12.0], [4.0, 4.0], [12.0, 4.0]]) { let z = if at[0] == 8.0 { 12.0 } else { at[1] }; if let Some(s) = s { item(d, s, [at[0], 12.0, z], 7.5, ItemDisplayContext::None, 255); } }
            d.pop();
        }
        Kind::CastingTank => {
            if let Some(f) = l.first() { boxed(host, d, f, [0.08; 3], [15.92, 0.08 + 10.84 * part, 15.92], 255); }
            turned(d, facing);
            if let Some(s) = shown(host, c).iter().rev().flatten().next() { flat(d, s, 14.0, 255); }
            d.pop();
        }
        Kind::Cast { table, .. } => {
            let (timer, cool) = (c.int("timer"), c.int("cool"));
            let grade = if timer > 0 && cool > 0 { (1020 * timer / cool) as i32 } else { 0 };
            let alpha = if grade > 765 { (1020 - grade).clamp(0, 255) } else { 255 } as u32;
            turned(d, facing);
            let mut items = shown(host, c);
            items.resize(2, None);
            let mut out = items[1].take().map(|s| (s, 255));
            if out.is_none() && grade > 0 && let Some(mod_api::Tag::Compound(t)) = c.at("out") { out = ItemStack::from_nbt(host, t).map(|s| (s, (grade / 4).clamp(0, 255) as u32)); }
            for (s, a, more) in items[0].take().map(|s| (s, 255, 0.0)).into_iter().chain(out.map(|(s, a)| (s, a, 0.1))) {
                if table { flat(d, &s, 14.0 + more, a); } else { item(d, &s, [8.0, 10.0, 8.0], 11.95 + more, ItemDisplayContext::None, a); }
            }
            d.pop();
            if let Some(f) = l.first() {
                // lleno se vuelve translúcido para ver lo que cuaja dentro
                let (a, b) = if table { ([1.0, 15.0, 1.0], [15.0, 15.0 + 0.9 * part, 15.0]) } else { ([2.1, 4.0, 2.1], [13.9, 4.0 + 11.9 * part, 13.9]) };
                boxed(host, d, f, a, b, alpha);
            }
        }
        Kind::Faucet => {
            let Some(f) = l.first().filter(|_| c.int("on") != 0) else { return };
            let end = c.int("end") as f32;
            if facing == 0 { boxed(host, d, f, [6.0, 0.0, 6.0], [10.0, 16.0, 10.0], 255); pour(host, d, f, end, [6.0, 6.0, 10.0, 10.0]); return; }
            turned(d, facing);
            // sale del bloque de atrás y cae por la boca
            boxed(host, d, f, [6.0, 6.0, 8.0], [10.0, 9.0, 16.0], 255);
            boxed(host, d, f, [6.0, 0.0, 8.0], [10.0, 6.0, 10.0], 255);
            pour(host, d, f, end, [6.0, 8.0, 10.0, 10.0]);
            d.pop();
        }
        Kind::Channel => {
            let Some(f) = l.first() else { return };
            let runs = c.int("runs");
            boxed(host, d, f, [6.0, 6.0, 6.0], [10.0, 8.0, 10.0], 255);
            for i in 2..6 {
                if prop(SIDES[i].2) == "none" || runs & (1 << i) == 0 { continue; }
                let v = SIDES[i].1;
                let (mut a, mut b) = ([6.0, 6.0, 6.0], [10.0, 8.0, 10.0]);
                for k in [0, 2] { if v[k] < 0 { a[k] = 0.0; b[k] = 6.0; } else if v[k] > 0 { a[k] = 10.0; b[k] = 16.0; } }
                boxed(host, d, f, a, b, 255);
            }
            if prop("down") == "true" && runs & 1 != 0 { boxed(host, d, f, [6.0, 0.0, 6.0], [10.0, 6.0, 10.0], 255); pour(host, d, f, c.int("end") as f32, [6.0, 6.0, 10.0, 10.0]); }
        }
        Kind::Smeltery | Kind::Foundry => {
            if prop("in_structure") != "true" { return; }
            let Some((lo, hi)) = bounds(c) else { return };
            let off: [f32; 3] = std::array::from_fn(|i| (lo[i] - e.pos[i]) as f32);
            let size: [i32; 3] = std::array::from_fn(|i| hi[i] - lo[i] + 1);
            d.push();
            d.translate(off);
            let hs = heights(&l, cap, size[1] * 1000 - 10, 100);
            let mut y = 0.08;
            for (f, h) in l.iter().zip(hs) { let up = h as f32 * 0.016; boxed(host, d, f, [0.08, y, 0.08], [size[0] as f32 * 16.0 - 0.08, y + up, size[2] as f32 * 16.0 - 0.08], 255); y += up; }
            let layer = (size[0] * size[2]).max(1) as usize;
            for (i, s) in shown(host, c).iter().enumerate() {
                let (Some(s), h, k) = (s, i / layer, i % layer) else { continue };
                let at = [k % size[0] as usize, h, k / size[0] as usize].map(|v| v as f32 * 16.0 + 8.0);
                d.push();
                d.translate(at.map(|v| v / 16.0));
                d.rotate_about([0.0, 1.0, 0.0], TURN[facing], [0.0; 3]);
                d.scale([0.9375; 3]);
                d.item(s, ItemDisplayContext::None, None, i as i32);
                d.pop();
            }
            d.pop();
        }
        Kind::Heater | Kind::Drain | Kind::Duct | Kind::Chute => {}
    }
}
/// El chorro dentro del bloque de abajo, hasta `end` dieciseisavos de su suelo.
fn pour(host: &dyn Host, d: &mut dyn BlockEntityDrawContext, f: &Fluid, end: f32, r: [f32; 4]) { if end < 16.0 { boxed(host, d, f, [r[0], end - 16.0, r[1]], [r[2], 0.0, r[3]], 255); } }
fn item(d: &mut dyn BlockEntityDrawContext, s: &ItemStack, at: [f32; 3], size: f32, how: ItemDisplayContext, alpha: u32) {
    d.push();
    d.translate(at.map(|v| v / 16.0));
    d.scale([size / 16.0; 3]);
    if alpha == 255 { d.item(s, how, None, 0); } else { d.item_tinted(s, how, None, 0, alpha << 24 | 0xFF_FFFF); }
    d.pop();
}
/// Tumbado sobre la mesa.
fn flat(d: &mut dyn BlockEntityDrawContext, s: &ItemStack, size: f32, alpha: u32) {
    d.push();
    d.translate([0.5, 15.5 / 16.0, 0.5]);
    d.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
    d.rotate_about([1.0, 0.0, 0.0], 270.0, [0.0; 3]);
    d.scale([size / 16.0; 3]);
    if alpha == 255 { d.item(s, ItemDisplayContext::Fixed, None, 0); } else { d.item_tinted(s, ItemDisplayContext::Fixed, None, 0, alpha << 24 | 0xFF_FFFF); }
    d.pop();
}
/// Hueco de la estructura, de esquina a esquina.
fn bounds(c: &Compound) -> Option<([i32; 3], [i32; 3])> {
    let p = |k: &str| { let l = nbt::list(c.at(k)); (l.len() == 3).then(|| std::array::from_fn::<i32, 3, _>(|i| nbt::num(&l[i]).unwrap_or(0.0) as i32)) };
    let (a, b) = (p("min")?, p("max")?);
    Some(([a[0] + 1, a[1] + 1, a[2] + 1], [b[0] - 1, b[1], b[2] - 1]))
}
pub fn bounding(kind: Kind, e: &mut BlockEntityRenderBoundingBoxEvent<'_>) {
    match kind {
        Kind::Smeltery | Kind::Foundry => if let Some((lo, hi)) = bounds(e.entity.nbt()) { for i in 0..3 { e.bounds[i] = e.bounds[i].min((lo[i] - e.pos[i]) as f32); e.bounds[i + 3] = e.bounds[i + 3].max((hi[i] - e.pos[i] + 1) as f32); } },
        Kind::Faucet | Kind::Channel => e.bounds[1] = -1.0,
        _ => {}
    }
}

// ------------------------------------------------------------- pantallas

#[derive(Default)]
struct Ui { menu: String, pos: Option<[i32; 3]>, side: Rect, scroll: usize, hidden: usize, tips: Vec<(Rect, Vec<Text>)>, liquids: Vec<(Rect, mod_api::FluidStack)> }
static UI: Mutex<Option<Ui>> = Mutex::new(None);
fn ui() -> MutexGuard<'static, Option<Ui>> { UI.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
fn data(host: &dyn ClientHost, p: [i32; 3]) -> Option<(Kind, Compound)> {
    let e = host.block_entity(host.local_player()?.level(host)?, p)?;
    Some((srv::kind_of(e.kind(host)?.id(host)?)?, e.data(host)?))
}
/// Cantidad en las unidades de ese líquido: lingotes, gemas, bolas…
fn amount(host: &dyn Host, id: Option<&str>, mut n: i64) -> Vec<Text> {
    use crate::core::tool::Tags;
    let tags = stack::HostTags(host);
    let units: &[(&str, i64)] = match id {
        None => &[("ingot", INGOT)],
        Some(id) if crate::core::foreign::is_fluid(id) => &[("block", 810), ("ingot", 90), ("nugget", 10)],
        Some(id) => [
            ("metal", &[("block", 810), ("ingot", 90), ("nugget", 10)][..]), ("gem_large", &[("block", 900), ("gem", 100), ("shard", 25)]), ("gem_small", &[("block", 400), ("gem", 100), ("shard", 25)]),
            ("slime", &[("block", 2250), ("slimeball", 250), ("drop", 50)]), ("glass", &[("block", 1000), ("pane", 250)]), ("clay", &[("block", 1000), ("brick", 250)]), ("bottle", &[("bucket", 1000), ("bottle", 250), ("drop", 50)]),
        ].into_iter().find(|(t, _)| tags.fluid(id, &format!("tconstruct:tooltips/{t}"))).map_or(&[("bucket", 1000)], |u| u.1),
    };
    let mut out = vec![];
    let mut line = |k: &str, v: i64| if v > 0 { out.push(colored(Text::translate(format!("gui.tconstruct.fluid.{k}"), vec![Text::literal(v.to_string())]), 0xAAAAAA)); };
    for (k, v) in units { line(k, n / v); n %= v; }
    line("millibucket", n);
    out
}
fn about(host: &dyn ClientHost, f: &Fluid) -> Vec<Text> { let mut v = vec![Text::literal(host.fluid_name(&f.id))]; v.extend(amount(host, Some(&f.id), f.amount)); v }
fn liquid(host: &dyn ClientHost, d: &mut dyn DrawContext, id: &str, r: Rect) {
    if r[3] <= 0.0 { return; }
    let Some(k) = host.fluid_key(id) else { return };
    let one = mod_api::FluidStack::new(k, 1000);
    let _ = d.draw_gui(&mut |c| c.fluid(&one, r));
}
/// Tanque de una pantalla con sus líquidos apilados: deja los textos y dice qué líquido hay bajo el puntero.
fn tank(host: &dyn ClientHost, d: &mut dyn DrawContext, u: &mut Ui, l: &[Fluid], cap: i64, r: Rect, mouse: [f32; 2]) {
    let mut y = r[1] + r[3];
    for (f, h) in l.iter().zip(heights(l, cap, r[3] as i32, 3)) {
        y -= h as f32;
        let b = [r[0], y, r[2], h as f32];
        liquid(host, d, &f.id, b);
        if inside(b, mouse) { d.fill(b, 0x80FF_FFFF); }
        if let Some(k) = host.fluid_key(&f.id) { u.liquids.push((b, mod_api::FluidStack::new(k, f.amount as _))); }
        u.tips.push((b, about(host, f)));
    }
    let used: i64 = l.iter().map(|f| f.amount).sum();
    let mut t = vec![];
    for (k, n) in [("capacity", cap), ("available", cap - used), ("used", used)] { if n > 0 { t.push(tr(format!("gui.tconstruct.melting.{k}"))); t.extend(amount(host, None, n)); } }
    let free = [r[0], r[1], r[2], y - r[1]];
    if inside(free, mouse) { d.fill(free, 0x80FF_FFFF); }
    u.tips.push((free, t));
}
fn fire(d: &mut dyn DrawContext, sheet: &str, data: &[i32], at: [f32; 2]) {
    let (Some(f), Some(q)) = (data.first().copied(), data.get(1).copied()) else { return };
    if f <= 0 || q <= 0 { return; }
    let h = (14 * f / q).clamp(0, 14) as f32;
    d.sprite(sheet, [176.0, 136.0 + 14.0 - h, 14.0, h], [at[0], at[1] + 14.0 - h, 14.0, h], None);
}
/// Barra de calor de una ranura; devuelve la queja si no avanza.
fn bar(d: &mut dyn DrawContext, sheet: &str, code: i32, at: [f32; 2]) -> Option<Text> {
    let (u, h, why) = match code { NO_HEAT => (179.0, 16.0, Some("no_heat")), NO_SPACE => (182.0, 16.0, Some("no_space")), NO_RECIPE => (185.0, 16.0, Some("no_recipe")), n => (176.0, (n as f32 * 16.0 / 100.0).ceil(), None) };
    if h > 0.0 { d.sprite(sheet, [u, 150.0 + 16.0 - h, 3.0, h], [at[0] - 4.0, at[1] + 16.0 - h, 3.0, h], None); }
    why.map(|w| tr(format!("gui.tconstruct.melting.{w}")))
}
fn celsius(t: i64) -> Text { colored(Text::translate("gui.tconstruct.melting.fuel.temperature", vec![Text::literal(t.to_string())]), 0xAAAAAA) }
/// Depósito de combustible de la pantalla.
fn fuel(host: &dyn ClientHost, d: &mut dyn DrawContext, u: &mut Ui, at: Option<[i32; 3]>, r: Rect, mouse: [f32; 2]) {
    let tip = match at.and_then(|p| data(host, p)) {
        Some((k, c)) if k != Kind::Heater => match stack::fluids(Some(&c)).first() {
            Some(f) => {
                let h = (r[3] * f.amount as f32 / k.capacity(&c).max(1) as f32).ceil().min(r[3]);
                liquid(host, d, &f.id, [r[0], r[1] + r[3] - h, r[2], h]);
                let mut t = about(host, f);
                t.insert(1, crate::core::smeltery::fuel(&f.id, &stack::HostTags(host)).map_or_else(|| colored(tr("gui.tconstruct.melting.fuel.invalid"), 0xFF5555), |f| celsius(f.temperature)));
                t
            }
            None => vec![tr("gui.tconstruct.melting.fuel.empty")],
        },
        Some(_) => return,
        None => vec![tr("gui.tconstruct.melting.fuel.no_tank")],
    };
    if inside(r, mouse) { d.fill(r, 0x80FF_FFFF); }
    u.tips.push((r, tip));
}
fn pointer(f: &MenuScreenFrame<'_>) -> [f32; 2] { [f.pointer[0] as f32, f.pointer[1] as f32] }
fn slot(host: &dyn ClientHost, i: usize) -> bool { host.local_player().and_then(|p| p.container_menu(host)).and_then(|m| m.slot(host, i)).flatten().is_some() }
fn sheet(d: &mut dyn DrawContext, s: &str, src: Rect, o: [f32; 2], at: [f32; 2]) { d.sprite(s, src, [o[0] + at[0], o[1] + at[1], src[2], src[3]], None); }

fn draw_small(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let mut g = ui();
    let Some(u) = g.as_mut() else { return };
    let melter = u.menu == MELTER;
    let (s, o, m) = (if melter { "tconstruct:melter" } else { "tconstruct:alloyer" }, f.origin, pointer(&f));
    u.tips.clear(); u.liquids.clear();
    sheet(d, s, [0.0, 0.0, 176.0, 166.0], o, [0.0, 0.0]);
    let Some((kind, c)) = u.pos.and_then(|p| data(host, p)) else { return };
    let r = if melter { [90.0, 16.0, 52.0, 52.0] } else { [114.0, 16.0, 34.0, 52.0] };
    let near = u.pos.map(|p| step(p, 0));
    let heater = near.and_then(|p| data(host, p)).is_some_and(|b| b.0 == Kind::Heater);
    let _ = heater.then(|| sheet(d, s, [176.0, 52.0, 18.0, 36.0], o, [150.0, 31.0]));
    if !heater { sheet(d, s, [194.0, 52.0, 14.0, 38.0], o, [152.0, 31.0]); }
    fire(d, s, f.data, [o[0] + 152.0, o[1] + 15.0]);
    if heater {
        let t = i64::from(f.data.get(2).copied().unwrap_or(0));
        u.tips.push(([o[0] + 150.0, o[1] + 49.0, 18.0, 18.0], if t > 0 { vec![tr("gui.tconstruct.melting.fuel.solid"), celsius(t)] } else { vec![tr("gui.tconstruct.melting.fuel.empty")] }));
    } else { fuel(host, d, u, near, [o[0] + 153.0, o[1] + 32.0, 12.0, 36.0], m); }
    tank(host, d, u, &stack::fluids(Some(&c)), kind.capacity(&c), [o[0] + r[0], o[1] + r[1], r[2], r[3]], m);
    sheet(d, s, [176.0, 0.0, r[2], r[3]], o, [r[0], r[1]]);
    if melter {
        for i in 0..3 {
            let at = [o[0] + 22.0, o[1] + 16.0 + 18.0 * i as f32];
            if slot(host, i) && let Some(t) = bar(d, s, f.data.get(HEAD + i).copied().unwrap_or(0), at) { u.tips.push(([at[0] - 5.0, at[1] - 1.0, 4.0, 18.0], vec![t])); }
        }
        let _ = host.set_screen_slot(&u.menu, 3, heater.then_some([151.0, 32.0]));
    } else if let Some(p) = u.pos {
        // los tanques de alrededor de los que bebe
        let mut n = 0;
        for i in 1..6 {
            let Some((k @ (Kind::Tank(_) | Kind::Melter | Kind::Alloyer), c)) = data(host, step(p, i)) else { continue };
            let x = [54.0, 22.0, 38.0, 70.0, 6.0][n];
            n += 1;
            sheet(d, s, [208.0, 52.0, 16.0, 54.0], o, [x - 1.0, 15.0]);
            tank(host, d, u, &stack::fluids(Some(&c)), k.capacity(&c), [o[0] + x, o[1] + 16.0, 14.0, 52.0], m);
        }
    }
}
const ROWS: usize = 9;
fn draw_big(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    const S: &str = "tconstruct:heating_structure";
    let mut g = ui();
    let Some(u) = g.as_mut() else { return };
    let (o, m) = (f.origin, pointer(&f));
    u.tips.clear(); u.liquids.clear();
    sheet(d, S, [0.0, 0.0, 176.0, 220.0], o, [0.0, 0.0]);
    // ranuras de fundir, a la izquierda
    let n = usize::try_from(f.data.get(3).copied().unwrap_or(0)).unwrap_or(0).min(SLOTS);
    let room = (((o[0] - 14.0) / 22.0).floor() as usize).max(1);
    let cols = n.div_ceil(7).clamp(1, 4).min(room);
    let rows = n.div_ceil(cols);
    let seen = rows.min(ROWS);
    u.hidden = rows - seen;
    u.scroll = u.scroll.min(u.hidden);
    let w = cols as f32 * 22.0 + 8.0 + if u.hidden > 0 { 6.0 } else { 0.0 };
    u.side = [o[0] - w, o[1], if n > 0 { w } else { 0.0 }, seen as f32 * 18.0 + 8.0];
    if n > 0 { d.gui_nine_slice("minecraft:popup/background", u.side, 0xFFFF_FFFF); d.fill([u.side[0] + 3.0, u.side[1] + 3.0, w - 6.0, u.side[3] - 6.0], 0xFFC6_C6C6); }
    for i in 0..SLOTS {
        let r = (i / cols).wrapping_sub(u.scroll);
        let at = (i < n && r < seen).then(|| [u.side[0] + 9.0 + (i % cols) as f32 * 22.0, o[1] + 5.0 + r as f32 * 18.0]);
        if let Some(p) = at {
            d.fill([p[0] - 5.0, p[1] - 1.0, 5.0, 18.0], 0xFF8B_8B8B);
            d.sprite_whole("minecraft:container/slot", [p[0] - 1.0, p[1] - 1.0, 18.0, 18.0], None);
            if slot(host, i) && let Some(t) = bar(d, S, f.data.get(HEAD + i).copied().unwrap_or(0), p) { u.tips.push(([p[0] - 5.0, p[1] - 1.0, 4.0, 18.0], vec![t])); }
        }
        let _ = host.set_screen_slot(&u.menu, i, at.map(|p| [p[0] - o[0], p[1] - o[1]]));
    }
    if u.hidden > 0 {
        let t = [u.side[0] + w - 9.0, o[1] + 4.0, 5.0, u.side[3] - 8.0];
        d.fill(t, 0xFF8B_8B8B);
        d.fill([t[0], (t[1] + (t[3] - 15.0) * u.scroll as f32 / u.hidden as f32).floor(), 5.0, 15.0], if inside(t, m) { 0xFFFF_FFFF } else { 0xFF37_3737 });
    }
    fire(d, S, f.data, [o[0] + 153.0, o[1] + 15.0]);
    if !slot(host, BUCKET) { sheet(d, S, [208.0, 186.0, 16.0, 16.0], o, [125.0, 46.0]); }
    let button = [o[0] + 124.0, o[1] + 69.0, 18.0, 18.0];
    if inside(button, m) { sheet(d, S, [176.0, 202.0, 18.0, 18.0], o, [124.0, 69.0]); }
    let mode = f.data.get(4).copied().unwrap_or(0).clamp(0, 2);
    let name = ["auto", "empty_item", "fill_item"][mode as usize];
    sheet(d, S, [176.0 + 16.0 * mode as f32, 186.0, 16.0, 16.0], o, [125.0, 70.0]);
    u.tips.push((button, vec![tr(format!("gui.tconstruct.tank.bucket.{name}.title")), colored(tr(format!("gui.tconstruct.tank.bucket.{name}.description")), 0xAAAAAA), colored(tr("gui.tconstruct.tank.bucket.clickable"), 0xAAAAAA)]));
    let Some((_, c)) = u.pos.and_then(|p| data(host, p)) else { return };
    let at = { let l = nbt::list(c.at("at")); (l.len() == 3).then(|| std::array::from_fn(|i| nbt::num(&l[i]).unwrap_or(0.0) as i32)) };
    fuel(host, d, u, at, [o[0] + 152.0, o[1] + 32.0, 16.0, 90.0], m);
    tank(host, d, u, &stack::fluids(Some(&c)), c.int("cap"), [o[0] + 8.0, o[1] + 16.0, 106.0, 106.0], m);
    sheet(d, S, [176.0, 0.0, 80.0, 106.0], o, [8.0, 16.0]);
    d.sprite(S, [176.0, 0.0, 26.0, 106.0], [o[0] + 88.0, o[1] + 16.0, 26.0, 106.0], None);
}
/// Clic en un tanque o en el botón del cubo, con el número que entiende el servidor.
fn click(host: &dyn ClientHost, f: &MenuScreenFrame<'_>, right: bool) -> Option<i32> {
    let mut g = ui();
    let u = g.as_mut()?;
    let (p, o) = (pointer(f), f.origin);
    let at = |x: f32, y: f32, w: f32, h: f32| inside([o[0] + x, o[1] + y, w, h], p);
    let big = BIG.contains(&u.menu.as_str());
    if big && inside(u.side, p) && u.hidden > 0 && p[0] > u.side[0] + u.side[2] - 10.0 { u.scroll = ((p[1] - u.side[1] - 8.0) / (u.side[3] - 16.0) * u.hidden as f32).round().clamp(0.0, u.hidden as f32) as usize; return Some(NOTHING); }
    if big && at(124.0, 69.0, 18.0, 18.0) { host.play_local_sound(&mod_api::SoundPlay::ui("minecraft:ui.button.click"), 0); return Some(0); }
    if (big && at(151.0, 31.0, 18.0, 92.0)) || (!big && at(152.0, 31.0, 14.0, 38.0) && !(u.menu == MELTER && heated(host, u))) { return Some(if right { 2 } else { 1 }); }
    let r = if big { [8.0, 16.0, 106.0, 106.0] } else if u.menu == MELTER { [90.0, 16.0, 52.0, 52.0] } else { [114.0, 16.0, 34.0, 52.0] };
    if !at(r[0], r[1], r[2], r[3]) { return None; }
    if right { return Some(3); }
    let (k, c) = data(host, u.pos?)?;
    let l = stack::fluids(Some(&c));
    let mut y = o[1] + r[1] + r[3];
    for (i, h) in heights(&l, k.capacity(&c), r[3] as i32, 3).into_iter().enumerate() { y -= h as f32; if p[1] >= y { return Some(4 + i as i32); } }
    None
}
fn heated(host: &dyn ClientHost, u: &Ui) -> bool { u.pos.and_then(|p| data(host, step(p, 0))).is_some_and(|b| b.0 == Kind::Heater) }
fn tips(f: &MenuScreenFrame<'_>, s: Option<u32>, lines: &mut Vec<(Text, u32)>) {
    if s.is_some() { return; }
    let p = pointer(f);
    if let Some(u) = ui().as_ref() && let Some((_, t)) = u.tips.iter().find(|(r, _)| inside(*r, p)) { lines.extend(t.iter().map(|t| (t.clone(), 0xFFFF_FFFF))); }
}
pub fn wheel(menu: Option<&str>, p: [f32; 2], by: f64) -> bool {
    let mut g = ui();
    let Some(u) = g.as_mut().filter(|u| menu == Some(u.menu.as_str())) else { return false };
    if u.hidden == 0 || by == 0.0 || !inside(u.side, p) { return false; }
    u.scroll = if by > 0.0 { u.scroll.saturating_sub(1) } else { (u.scroll + 1).min(u.hidden) };
    true
}
pub fn area(menu: Option<&str>) -> Option<Rect> { ui().as_ref().filter(|u| menu == Some(u.menu.as_str()) && u.side[2] > 0.0).map(|u| u.side) }
fn at(x: f32, y: f32) -> Option<ScreenSlot> { Some(ScreenSlot { position: [x, y], no_item_icon: None }) }
fn open(o: &MenuScreenOpen<'_>, height: f32, slots: Vec<Option<ScreenSlot>>) -> MenuScreenLayout {
    *ui() = Some(Ui { menu: o.menu.to_owned(), pos: o.pos, ..Default::default() });
    MenuScreenLayout { width: 176.0, height, slots, inventory_x: 8.0, inventory_y: height - 82.0, title_label: Some([8.0, 6.0]), own_background: true, ..Default::default() }
}
/// Un cubo o una lata, para que el modelo sepa qué líquido dibujar y con qué tinte.
struct Vessel(Option<mod_api::FluidKey>);
#[mod_api::sunrise_part]
impl mod_api::ItemPart for Vessel {
    fn contained_fluid(&self, host: &dyn ClientHost, event: &mut mod_api::ContainedFluidEvent<'_>) {
        *event.fluid = self.0.or_else(|| stack::fluids(stack::custom(event.stack)).first().and_then(|f| host.fluid_key(&f.id)));
    }
}
/// Pantallas con tanques y el líquido que tienen bajo un punto, para JEI.
pub const MENUS: &[&str] = &[MELTER, ALLOYER, BIG[0], BIG[1]];
pub fn under(p: [f32; 2]) -> Option<mod_api::FluidStack> { ui().as_ref()?.liquids.iter().find(|l| inside(l.0, p)).map(|l| l.1.clone()) }
pub fn register(r: &mut dyn Registrar) {
    let can = r.item_key("tconstruct:copper_can");
    r.item_part(can, Vessel(None));
    for (f, _) in TINTS { let (i, k) = (r.item_key(&format!("tconstruct{f}_bucket")), r.fluid_key(&format!("tconstruct{f}"))); r.item_part(i, Vessel(Some(k))); }
    let mut add = |menu: &str, f: Arc<dyn mod_api::MenuScreenFactory>| if let Err(e) = r.register_menu_screen(menu, f) { log::error!("pantalla {menu}: {e}"); };
    let small = |slots: Vec<Option<ScreenSlot>>| move |_: &dyn ClientHost, o: MenuScreenOpen<'_>| Some(MenuScreen::new(open(&o, 166.0, slots.clone())).with_draw(draw_small).with_click(|h, f, r| click(h, &f, r)).with_tooltip(|_, f, s, l| tips(&f, s, l)));
    add(MELTER, Arc::new(small(vec![at(22.0, 16.0), at(22.0, 34.0), at(22.0, 52.0), None])));
    add(ALLOYER, Arc::new(small(vec![])));
    for menu in BIG {
        add(menu, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
            let mut slots = vec![None; SLOTS];
            slots.extend([at(125.0, 46.0), at(125.0, 104.0)]);
            Some(MenuScreen::new(open(&o, 220.0, slots)).with_draw(draw_big).with_click(|h, f, r| click(h, &f, r)).with_tooltip(|_, f, s, l| tips(&f, s, l)))
        }));
    }
    for (menu, name) in [(HEATER, "tconstruct:heater"), (DUCT, "tconstruct:duct")] {
        add(menu, Arc::new(move |_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
            Some(MenuScreen::new(open(&o, 133.0, vec![at(80.0, 20.0)])).with_draw(move |_, f, d| sheet(d, name, [0.0, 0.0, 176.0, 133.0], f.origin, [0.0, 0.0])))
        }));
    }
}
