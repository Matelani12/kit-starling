//! Pantallas de las mesas, con las hojas y medidas del original.
use crate::core::{data::DATA, recipes::{self, Arg, Item, Msg, Outcome}, short, tool::{self, Tags}};
use crate::{nbt, stack::{self, HostTags}, tables::{self, ANVIL, BUILDER, CHESTS, WORK, NOTHING, STATION}, tooltip::{self, colored, tr}};
use mod_api::{
    client::{widgets::TextField, hud_layout::PoseOp}, ClientHost, DrawContext, Host, Identifier, ItemStack, MenuRef, MenuScreen, MenuScreenFrame, MenuScreenLayout, MenuScreenOpen, PayloadId, Registrar, ScreenExclusionAreasEvent,
    ScreenInitPostEvent, ScreenMouseScrolledPreEvent, ScreenSlot, SoundPlay, Text, ToServer, Wire,
};
use serde_json::Value;
use std::{sync::{Arc, Mutex, MutexGuard, OnceLock}};

pub const LINKS: usize = 54;
pub const CRAFTING: &str = "tconstruct:crafting_station";
type Rect = [f32; 4];
fn inside(r: Rect, p: [f32; 2]) -> bool { p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3] }

/// Panel de texto con título, líneas y barra, como `InfoPanelScreen`.
#[derive(Default)]
struct Panel { rect: Rect, scale: f32, skin: [f32; 2], slider: f32, caption: Text0, head: Vec<Text>, lines: Vec<(Text, Option<Text>)>, scroll: usize, hidden: usize, shown: Vec<(Rect, Text)> }
type Text0 = Option<Text>;
impl Panel {
    fn new(scale: f32, style: u8) -> Self {
        let (skin, slider) = match style { 0 => ([0.0, 0.0], 0.0), 1 => ([126.0, 0.0], 6.0), _ => ([126.0, 83.0], 12.0) };
        Self { scale, skin, slider, ..Default::default() }
    }
    fn set(&mut self, caption: Option<Text>, lines: Vec<(Text, Option<Text>)>) { self.caption = caption; self.lines = lines; }
    fn track(&self) -> Rect { let r = self.rect; [r[0] + r[2] - 6.0, r[1] + 16.0, 3.0, r[3] - 22.0] }
    fn piece(&self, d: &mut dyn DrawContext, src: Rect, dst: Rect) { d.sprite("tconstruct:panel", [src[0] + self.skin[0], src[1] + self.skin[1], src[2], src[3]], dst, None); }
    fn draw(&mut self, d: &mut dyn DrawContext, mouse: [f32; 2]) {
        let [x, y, w, h] = self.rect;
        let (iw, ih) = (w - 8.0, h - 8.0);
        for (sx, dx, dw) in [(0.0, 0.0, 4.0), (4.0, 4.0, iw), (122.0, w - 4.0, 4.0)] {
            for (sy, dy, dh) in [(0.0, 0.0, 4.0), (4.0, 4.0, ih), (79.0, h - 4.0, 4.0)] {
                let (sw, sh) = (if dx == 4.0 { 118.0 } else { 4.0 }, if dy == 4.0 { 75.0 } else { 4.0 });
                self.piece(d, [sx, sy, sw, sh], [x + dx, y + dy, dw, dh]);
            }
        }
        let line = 9.0 * self.scale;
        let mut top = y + 5.0;
        for (i, t) in self.caption.iter().chain(&self.head).enumerate() {
            let s = if i == 0 { 1.0 } else { self.scale };
            let tw = d.text_width_styled(t) * s;
            let max = w - 10.0;
            let s = if tw > max { s * max / tw } else { s };
            text(d, t, [x + ((w - tw.min(max)) / 2.0).floor(), top], s, 0xFFF0_F0F0);
            top += line.ceil() + 3.0;
        }
        let room = ((y + h - 5.0 - top) / (line + 0.5 * self.scale)).floor().max(0.0) as usize;
        let wrap = |d: &mut dyn DrawContext, width: f32| {
            let mut rows: Vec<(Text, Option<Text>)> = vec![];
            for (t, tip) in &self.lines {
                match d.wrap_text(t, width / self.scale) { Ok(v) if !v.is_empty() => rows.extend(v.into_iter().map(|l| (l, tip.clone()))), _ => rows.push((t.clone(), tip.clone())) }
            }
            rows
        };
        let mut rows = wrap(d, w - 9.0);
        if rows.len() > room { rows = wrap(d, w - 15.0); }
        self.hidden = rows.len().saturating_sub(room);
        self.scroll = self.scroll.min(self.hidden);
        self.shown.clear();
        for (i, (t, tip)) in rows.into_iter().skip(self.scroll).take(room).enumerate() {
            let at = [x + 5.0, top + i as f32 * (line + 0.5 * self.scale)];
            text(d, &t, at, self.scale, 0xFFF0_F0F0);
            if let Some(tip) = tip { self.shown.push(([x, at[1], w - 8.0, line + 0.5], tip)); }
        }
        if self.hidden > 0 {
            let t = self.track();
            let s = self.slider;
            let mut bar = |src: Rect, dst: Rect| { d.sprite("tconstruct:panel", src, dst, None); };
            bar([3.0 + s, 88.0, 3.0, 4.0], [t[0], t[1], 3.0, 4.0]);
            bar([s, 88.0, 3.0, 8.0], [t[0], t[1] + 4.0, 3.0, t[3] - 8.0]);
            bar([3.0 + s, 92.0, 3.0, 4.0], [t[0], t[1] + t[3] - 4.0, 3.0, 4.0]);
            let at = t[1] + 1.0 + (t[3] - 7.0) * self.scroll as f32 / self.hidden as f32;
            bar([if inside(t, mouse) { 3.0 + s } else { s }, 83.0, 3.0, 5.0], [t[0], at.floor(), 3.0, 5.0]);
        }
    }
    /// La barra se maneja tocándola: salta a esa altura.
    fn click(&mut self, p: [f32; 2]) -> bool {
        let t = self.track();
        if self.hidden == 0 || !inside([t[0] - 4.0, t[1], 11.0, t[3]], p) { return false; }
        self.scroll = (((p[1] - t[1]) / t[3]) * self.hidden as f32).round().max(0.0) as usize;
        true
    }
    fn wheel(&mut self, p: [f32; 2], by: f64) -> bool {
        if self.hidden == 0 || !inside(self.rect, p) { return false; }
        self.scroll = if by > 0.0 { self.scroll.saturating_sub(1) } else { (self.scroll + 1).min(self.hidden) };
        true
    }
    fn tip(&self, p: [f32; 2]) -> Option<&Text> { self.shown.iter().find(|(r, _)| inside(*r, p)).map(|(_, t)| t) }
}
fn text(d: &mut dyn DrawContext, t: &Text, at: [f32; 2], scale: f32, color: u32) {
    let _ = d.draw_gui(&mut |g| g.scope(&[PoseOp::Translate(at[0], at[1]), PoseOp::Scale(scale, scale)], None, &mut |g| g.text(t, [0.0, 0.0], color, true)));
}
fn underlined(t: Text) -> Text { let mut s = mod_api::text::TextStyle::default(); s.underlined = Some(true); Text::literal("").with_style(s).append(t) }

/// Todo lo que las pantallas recuerdan mientras una está abierta.
#[derive(Default)]
struct Ui {
    menu: String, origin: [f32; 2], key: Vec<Option<ItemStack>>, layout: usize, data: Vec<i32>, fresh: bool,
    layouts: Vec<&'static Value>, icons: Vec<Option<ItemStack>>, metal: bool, inputs: usize,
    options: Vec<(String, f32)>, stacks: std::collections::HashMap<String, Option<ItemStack>>, patterns: Vec<(String, i64)>, scroll: usize, rows: usize, main: Panel, second: Panel, extra: Vec<Rect>, side: Rect, side_scroll: usize, result: bool, title: Option<Text>,
}
fn ui() -> MutexGuard<'static, Ui> { static UI: OnceLock<Mutex<Ui>> = OnceLock::new(); UI.get_or_init(Default::default).lock().unwrap_or_else(std::sync::PoisonError::into_inner) }
fn menu(host: &dyn ClientHost) -> Option<MenuRef> { host.local_player()?.container_menu(host) }
fn slots(host: &dyn ClientHost, from: usize, n: usize) -> Vec<Option<ItemStack>> { let m = menu(host); (from..from + n).map(|i| m.and_then(|m| m.slot(host, i)).flatten()).collect() }
fn click_sound(host: &dyn ClientHost, id: &str) { host.play_local_sound(&SoundPlay::ui(id), 0); }
pub fn pattern_icon(d: &mut dyn DrawContext, id: &str, at: [f32; 2], size: f32) { d.sprite_whole(&format!("tconstruct:tinker_pattern/{}", short(id)), [at[0], at[1], size, size], None); }
pub fn pattern_name(id: &str) -> Text { tr(format!("pattern.{}", id.replace(':', "."))) }
fn at(x: f32, y: f32) -> Option<ScreenSlot> { Some(ScreenSlot { position: [x, y], no_item_icon: None }) }

pub fn message(m: &Msg) -> Text {
    let args = m.1.iter().map(|a| match a {
        Arg::Num(n) => Text::literal(n.to_string()),
        Arg::Modifier(id, l) => tooltip::modifier_name(id, *l),
        Arg::Slot(s) => tr(format!("stat.tconstruct.slot.display.{s}")),
    }).collect();
    Text::translate(m.0.clone(), args)
}

// ------------------------------------------------------------- estación y yunque

fn icon_stack(host: &dyn Host, icon: &Value) -> Option<ItemStack> {
    let mut s = ItemStack::of(host.item_key(&Identifier::parse(icon["item"].as_str()?).ok()?)?);
    let mats: Vec<_> = icon["nbt"].as_str().unwrap_or("").split('"').filter(|p| p.starts_with("tconstruct:")).map(nbt::s).collect();
    if !mats.is_empty() { stack::set_custom(&mut s, |c| { c.insert("tc_materials".into(), mod_api::Tag::List(mats)); }); }
    Some(s)
}
fn icon(d: &mut dyn DrawContext, layout: &Value, stack: Option<&ItemStack>, at: [f32; 2], size: f32) {
    if let Some(p) = layout["icon"]["pattern"].as_str() { pattern_icon(d, p, at, size); } else if let Some(s) = stack { d.item_stack(s, at, size); }
}
/// Rectángulo de cada botón de disposición, en columnas a la izquierda.
fn buttons(u: &Ui) -> Vec<Rect> {
    let cols = (((u.origin[0] - 4.0) / 22.0).floor()).clamp(1.0, 6.0);
    let left = u.origin[0] - (cols * 22.0 - 4.0) - 2.0;
    (0..u.layouts.len()).map(|i| [left + (i as f32 % cols) * 22.0, u.origin[1] + 9.0 + (i as f32 / cols).floor() * 22.0, 18.0, 18.0]).collect()
}
fn place(host: &dyn ClientHost, u: &Ui) {
    let layout = u.layouts[u.layout];
    let mut left = 0.0;
    for i in 0..=u.inputs {
        let pos = match tables::slot_of(layout, i) {
            Some(s) => Some([s["x"].as_f64().unwrap_or(0.0) as f32, s["y"].as_f64().unwrap_or(0.0) as f32]),
            None if u.key.get(i).is_some_and(Option::is_some) => { left += 1.0; Some([112.0 - 18.0 * (left - 1.0), 62.0]) }
            None => None,
        };
        let _ = host.set_screen_slot(&u.menu, i, pos);
    }
}
fn modifier_lines(b: &tool::Built, t: &tool::Tool) -> Vec<(Text, Option<Text>)> {
    b.modifiers.iter().filter(|(m, _)| tooltip::shown(m, true))
        .map(|(m, l)| (tooltip::modifier_label(m, *l, &t.data), Some(tr(format!("modifier.tconstruct.{}.description", short(m)))))).collect()
}
fn show_station(host: &dyn ClientHost, u: &mut Ui) {
    let result: Result<Option<(Outcome, ItemStack)>, Msg> = tables::station_result(host, &u.key);
    let layout = u.layouts[u.layout];
    u.result = matches!(result, Ok(Some(_)));
    if let Err(m) = &result {
        u.main.set(Some(underlined(tr("gui.tconstruct.error"))), vec![(message(m), None)]);
        u.second.set(None, vec![]);
        return;
    }
    let tags = HostTags(host);
    let shown = result.ok().flatten().map(|(_, s)| s).or_else(|| u.key[0].clone());
    let tool = shown.and_then(|s| { let id = s.item().id(host)?.to_owned(); let t = stack::read(&id, &s)?; Some((id, t, s)) });
    if let Some((id, t, s)) = tool {
        let b = tool::build(&t, &tags);
        let name = tooltip::name(&id, &s).unwrap_or_else(|| tr(format!("item.tconstruct.{}", short(&id))));
        u.main.set(Some(underlined(name)), tooltip::stats(&id, &b, &tags, i64::from(s.damage())).into_iter().map(|t| (t, None)).collect());
        let mods = modifier_lines(&b, &t);
        let mods = if mods.is_empty() { vec![(tr("gui.tconstruct.tinker_station.no_traits"), None)] } else { mods };
        u.second.set(Some(underlined(tr("gui.tconstruct.tinker_station.modifiers"))), mods);
        return;
    }
    let key = layout["translation_key"].as_str().unwrap_or("");
    u.main.set(Some(underlined(tr(key))), vec![(tr(format!("{key}.description")), None)]);
    let parts: Vec<_> = (0..=u.inputs).filter_map(|i| {
        let k = tables::slot_of(layout, i)?["translation_key"].as_str()?;
        let ok = u.key[i].as_ref().and_then(|s| stack::item(host, s)).is_some_and(|it| tables::accepts(layout, i, &it, &tags));
        let t = Text::literal(" * ").append(tr(k));
        Some((if ok { t } else { colored(t, 0xFF5555) }, None))
    }).collect();
    if parts.is_empty() {
        let art = ["", "", "       .", "     /( _________", "     |  >:=========`", "     )(  ", "     \"\""];
        u.second.set(None, art.iter().map(|l| (Text::literal(*l), None)).collect());
    } else { u.second.set(Some(underlined(tr("gui.tconstruct.tinker_station.components"))), parts); }
}
fn draw_station(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let u = &mut *ui();
    let mouse = [f.pointer[0] as f32, f.pointer[1] as f32];
    u.origin = f.origin;
    let now = slots(host, 0, u.inputs + 1);
    let chosen = f.data.first().copied().unwrap_or(0).max(0) as usize;
    if u.fresh || now != u.key || chosen != u.layout {
        u.fresh = false;
        u.key = now;
        u.layout = chosen.min(u.layouts.len() - 1);
        show_station(host, u);
    }
    if u.icons.len() != u.layouts.len() { u.icons = u.layouts.iter().map(|l| icon_stack(host, &l["icon"])).collect(); }
    place(host, u);
    const T: &str = "tconstruct:tinker";
    let o = f.origin;
    let s = |d: &mut dyn DrawContext, src: Rect, x: f32, y: f32, tint: Option<u32>| { d.sprite(T, src, [x, y, src[2], src[3]], tint); };
    s(d, [0.0, 0.0, 176.0, 184.0], o[0], o[1], None);
    let layout = u.layouts[u.layout];
    icon(d, layout, u.icons[u.layout].as_ref(), [o[0] + 12.5, o[1] + 22.0], 16.0 * 3.7);
    s(d, [176.0, 18.0, 70.0, 64.0], o[0] + 7.0, o[1] + 18.0, Some(0xD1FF_FFFF));
    let mut left = 0.0;
    for i in 0..=u.inputs {
        let slot = tables::slot_of(layout, i);
        let filled = u.key[i].is_some();
        let p = match slot {
            Some(v) => [v["x"].as_f64().unwrap_or(0.0) as f32, v["y"].as_f64().unwrap_or(0.0) as f32],
            None if filled => { left += 1.0; [112.0 - 18.0 * (left - 1.0), 62.0] }
            None => continue,
        };
        let (x, y) = (o[0] + p[0], o[1] + p[1]);
        if slot.is_some() { s(d, [176.0, 0.0, 18.0, 18.0], x - 1.0, y - 1.0, Some(0x47FF_FFFF)); }
        s(d, [194.0, 0.0, 18.0, 18.0], x - 1.0, y - 1.0, None);
        if !filled { if let Some(p) = slot.and_then(|v| v["icon"].as_str()) { pattern_icon(d, p, [x, y], 16.0); } }
    }
    // vigas, botones y paneles
    let k = if u.metal { 7.0 } else { 0.0 };
    let n = if u.metal { 2.0 } else { 1.0 };
    let all = buttons(u);
    let (first, last) = (all.iter().fold(f32::MAX, |a, r| a.min(r[0])), o[0] - 2.0);
    let px = o[0] + 178.0;
    let pw = (f.gui_size[0] as f32 - px - 1.0).clamp(80.0, 126.0);
    for (x, w) in [(first, last - first), (px, pw)] {
        s(d, [0.0, 202.0 + k, 2.0, 7.0], x - 2.0, o[1], None);
        d.sprite(T, [2.0, 202.0 + k, 129.0, 7.0], [x, o[1], w, 7.0], None);
        s(d, [131.0, 202.0 + k, 2.0, 7.0], x + w, o[1], None);
    }
    for (i, r) in all.iter().enumerate() {
        s(d, [18.0 * n, 198.0, 18.0, 2.0], r[0], r[1] - 2.0, None);
        if all.iter().any(|b| b[0] == r[0] && b[1] > r[1]) { s(d, [18.0 * n, 196.0, 18.0, 2.0], r[0], r[1] + 18.0, None); }
        let col = if i == u.layout { 144.0 } else if inside(*r, mouse) { 216.0 } else { 180.0 };
        // `Icons.BUTTON` baja una fila por estilo: madera −2, metal −1
        d.sprite("tconstruct:icons", [col, 216.0 - if u.metal { 18.0 } else { 36.0 }, 18.0, 18.0], *r, None);
        icon(d, u.layouts[i], u.icons[i].as_ref(), [r[0] + 1.0, r[1] + 1.0], 16.0);
    }
    u.main.rect = [px, o[1] + 11.0, pw, 83.0];
    u.second.rect = [px, o[1] + 98.0, pw, 83.0];
    for p in [u.main.rect, u.second.rect] {
        s(d, [18.0 * n, 196.0, 5.0, 4.0], p[0] + 5.0, p[1] - 4.0, None);
        s(d, [9.0 + 18.0 * n, 196.0, 9.0, 4.0], p[0] + p[2] - 14.0, p[1] - 4.0, None);
    }
    u.main.draw(d, mouse);
    u.second.draw(d, mouse);
    // el título va antes que el campo del nombre, que tapa lo que no quepa
    if let Some(t) = &u.title { let _ = d.draw_gui(&mut |c| c.text(t, [o[0] + 8.0, o[1] + 8.0], 0xFF40_4040, false)); }
    if u.result { s(d, [0.0, 244.0, 90.0, 12.0], o[0] + 79.0, o[1] + 5.0, None); }
    u.extra = all;
    u.extra.extend([u.main.rect, u.second.rect]);
}
fn click_station(host: &dyn ClientHost, f: MenuScreenFrame<'_>) -> Option<i32> {
    let u = &mut *ui();
    let p = [f.pointer[0] as f32, f.pointer[1] as f32];
    if let Some(i) = buttons(u).iter().position(|r| inside(*r, p)) { click_sound(host, "minecraft:ui.button.click"); return Some(i as i32); }
    if u.main.click(p) || u.second.click(p) || inside(u.main.rect, p) || inside(u.second.rect, p) { return Some(NOTHING); }
    None
}

// ------------------------------------------------------------- constructor de piezas

const STATS: &[&str] = &["head", "handle", "binding", "limb", "grip", "bowstring", "plating_helmet", "plating_chestplate", "plating_leggings", "plating_boots", "plating_shield", "maille", "shield_core", "arrow_head", "arrow_shaft", "fletching"];
/// Estadísticas y rasgos de un material, parte por parte.
fn material_lines(m: &str) -> Vec<(Text, Option<Text>)> {
    let mut out: Vec<(Text, Option<Text>)> = vec![];
    for stat in STATS {
        let full = format!("tconstruct:{stat}");
        if DATA.stats(m, &full).is_none() { continue; }
        let info = tooltip::material_stats(&full, m, 1.0);
        let traits = DATA.traits(m, &full);
        if info.is_empty() && traits.is_empty() { continue; }
        if !out.is_empty() { out.push((Text::literal(""), None)); }
        out.push((underlined(tr(format!("stat.tconstruct.{stat}"))), None));
        out.extend(info.into_iter().map(|t| (t, None)));
        out.extend(traits.into_iter().map(|(id, l)| (tooltip::modifier_name(&id, l), Some(tr(format!("modifier.tconstruct.{}.description", short(&id)))))));
    }
    out
}
fn show_builder(host: &dyn ClientHost, u: &mut Ui, chosen: Option<usize>) {
    let (list, pattern, input) = tables::builder_patterns(host, &u.key);
    let tags = HostTags(host);
    let worth = input.as_ref().and_then(|i| recipes::worth(i, &tags));
    let uncraftable_ok = pattern.as_ref().is_some_and(|p: &Item| tags.has(&p.id, "tconstruct:patterns/reusable"));
    u.patterns = list.iter().map(|p| (p.id.to_owned(), p.cost)).collect();
    let cost = chosen.and_then(|i| list.get(i)).map(|p| p.cost);
    let mut head = vec![];
    if let Some(c) = cost.filter(|c| *c > 0) { head.push(colored(Text::translate("gui.tconstruct.part_builder.cost", vec![Text::literal(c.to_string())]), 0xFFAA00)); }
    match (&worth, &input) {
        (Some(w), Some(i)) => {
            let v = w.value as f32 * i.count as f32 / w.needed as f32;
            let n = Text::literal(tooltip::number(v));
            let n = if cost.is_some_and(|c| v < c as f32) { colored(n, 0xAA0000) } else { n };
            head.push(colored(Text::translate("gui.tconstruct.part_builder.material_value", vec![n]), 0x7FFFFF));
            let mut lines = vec![];
            if !uncraftable_ok && DATA.material(&w.material).is_some_and(|m| m["def"]["craftable"] != true) {
                lines.push((colored(tr("gui.tconstruct.part_builder.uncraftable"), 0xAA0000), Some(tr("gui.tconstruct.part_builder.uncraftable.tooltip"))));
                lines.push((Text::literal(""), None));
            }
            lines.extend(material_lines(&w.material));
            u.main.set(Some(underlined(colored(tooltip::material_name(&w.material), DATA.color(&w.material)))), lines);
        }
        _ => u.main.set(Some(underlined(tr("gui.tconstruct.part_builder"))), vec![(tr("gui.tconstruct.part_builder.info"), None)]),
    }
    // reciclar tiene su propio texto
    if let Some(p) = chosen.and_then(|i| list.get(i)).filter(|p| p.kind.ends_with("recycling")) {
        let k = if p.kind == "part_builder_recycling" { "recipe.tconstruct.part_builder.recycling" } else { "recipe.tconstruct.tool_recycling" };
        u.main.set(Some(underlined(tr(k))), vec![(tr(format!("{k}.info")), None)]);
    }
    u.main.head = head;
}
fn builder_button(u: &Ui, i: usize) -> Rect { let r = i - u.scroll * 4; [u.origin[0] + 51.0 + (r % 4) as f32 * 18.0, u.origin[1] + 15.0 + (r / 4) as f32 * 18.0, 18.0, 18.0] }
fn builder_visible(u: &Ui) -> std::ops::Range<usize> { u.scroll * 4..(u.scroll * 4 + 16).min(u.patterns.len()) }
fn draw_builder(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let u = &mut *ui();
    let mouse = [f.pointer[0] as f32, f.pointer[1] as f32];
    u.origin = f.origin;
    let now = slots(host, 0, 2);
    if u.fresh || now != u.key || f.data != u.data {
        u.fresh = false;
        u.key = now;
        u.data = f.data.to_vec();
        show_builder(host, u, u.data.first().and_then(|i| usize::try_from(*i).ok()));
    }
    let o = f.origin;
    const T: &str = "tconstruct:part_builder";
    d.sprite(T, [0.0, 0.0, 176.0, 184.0], [o[0], o[1], 176.0, 184.0], None);
    u.rows = u.patterns.len().div_ceil(4).saturating_sub(4);
    u.scroll = u.scroll.min(u.rows);
    let bar = if u.rows > 0 { (57.0 * u.scroll as f32 / u.rows as f32).floor() } else { 0.0 };
    d.sprite(T, [if u.rows > 0 { 176.0 } else { 188.0 }, 0.0, 12.0, 15.0], [o[0] + 126.0, o[1] + 15.0 + bar, 12.0, 15.0], None);
    let chosen = u.data.first().copied().unwrap_or(-1);
    for i in builder_visible(u) {
        let r = builder_button(u, i);
        let v = if i as i32 == chosen { 33.0 } else if inside(r, mouse) { 51.0 } else { 15.0 };
        d.sprite(T, [176.0, v, 18.0, 18.0], r, None);
        pattern_icon(d, &u.patterns[i].0, [r[0] + 1.0, r[1] + 1.0], 16.0);
    }
    for (i, (p, src)) in [([8.0, 43.0], [0.0, 216.0]), ([29.0, 43.0], [54.0, 234.0])].into_iter().enumerate() {
        if u.key[i].is_none() { d.sprite("tconstruct:icons", [src[0], src[1], 18.0, 18.0], [o[0] + p[0] - 1.0, o[1] + p[1] - 1.0, 18.0, 18.0], None); }
    }
    let pw = (f.gui_size[0] as f32 - o[0] - 179.0).clamp(80.0, 126.0);
    u.main.rect = [o[0] + 176.0, o[1], pw, 184.0];
    u.main.draw(d, mouse);
    u.extra = vec![u.main.rect];
    side(host, u, u.data.get(1).copied().unwrap_or(0), 3, d, mouse);
}
fn click_builder(host: &dyn ClientHost, f: MenuScreenFrame<'_>) -> Option<i32> {
    let u = &mut *ui();
    let p = [f.pointer[0] as f32, f.pointer[1] as f32];
    if let Some(i) = builder_visible(u).find(|i| inside(builder_button(u, *i), p)) { click_sound(host, "minecraft:ui.stonecutter.select_recipe"); return Some(i as i32); }
    if inside([u.origin[0] + 124.0, u.origin[1] + 15.0, 16.0, 72.0], p) && u.rows > 0 { u.scroll = ((p[1] - u.origin[1] - 22.0) / 57.0 * u.rows as f32).round().clamp(0.0, u.rows as f32) as usize; return Some(NOTHING); }
    if u.main.click(p) || inside(u.main.rect, p) || side_click(u, p) { return Some(NOTHING); }
    None
}

// ------------------------------------------------------------- mesa de modificadores

/// El dibujo de un modificador: sus capas, o el librito teñido de su color.
fn modifier_icon(host: &dyn ClientHost, stacks: &mut std::collections::HashMap<String, Option<ItemStack>>, d: &mut dyn DrawContext, id: &str, at: [f32; 2]) {
    let r = [at[0], at[1], 16.0, 16.0];
    if let Some(l) = DATA.ui["icons"][id].as_array() {
        for i in l.iter().filter_map(Value::as_str) {
            if let Some(v) = i.strip_prefix("minecraft:item/") {
                // las texturas de vanilla no se copian: se dibuja el objeto
                let s = stacks.entry(v.to_owned()).or_insert_with(|| Some(ItemStack::of(host.item_key(&Identifier::parse(&format!("minecraft:{v}")).ok()?)?)));
                if let Some(s) = s { d.item_stack(s, at, 16.0); }
            } else { d.sprite_whole(&i.replace("tconstruct:gui/", "tconstruct:"), r, None); }
        }
        return;
    }
    d.sprite_whole("tconstruct:modifiers/default_pages", r, None);
    d.sprite_whole("tconstruct:modifiers/default_cover", r, Some(0xFF00_0000 | tooltip::modifier_color(id)));
}
fn show_work(host: &dyn ClientHost, u: &mut Ui, chosen: i32) {
    let w = tables::work(host, &u.key, chosen);
    u.result = matches!(w.result, Ok(Some(_)));
    let title = w.found.as_ref().map_or("gui.tconstruct.modifier_worktable.title".to_owned(), |f| f.title.clone());
    let mut say = |t: Text| { u.main.set(Some(underlined(tr(title.clone()))), vec![(t, None)]); u.second.set(None, vec![]); };
    match (&w.found, &w.result) {
        (None, _) => say(tr("gui.tconstruct.modifier_worktable.info")),
        (_, Err(m)) => say(message(m)),
        (Some(f), Ok(None)) => say(match &f.text { Ok(k) => tr(k.clone()), Err(k) => colored(tr(k.clone()), 0xFF5555) }),
        (Some(_), Ok(Some((w, s)))) => match &w.made {
            crate::core::worktable::Made::Tool(t) => {
                let tags = HostTags(host);
                let b = tool::build(t, &tags);
                let id = format!("tconstruct:{}", short(&t.id));
                let name = tooltip::name(&id, s).unwrap_or_else(|| tr(format!("item.tconstruct.{}", short(&id))));
                u.main.set(Some(underlined(name)), tooltip::stats(&id, &b, &tags, i64::from(s.damage())).into_iter().map(|t| (t, None)).collect());
                let mods = modifier_lines(&b, t);
                u.second.set(Some(underlined(tr("gui.tconstruct.tinker_station.modifiers"))), if mods.is_empty() { vec![(tr("gui.tconstruct.tinker_station.no_traits"), None)] } else { mods });
            }
            crate::core::worktable::Made::Crystal(m, _) => {
                say(Text::literal(""));
                u.second.set(Some(underlined(tr("gui.tconstruct.tinker_station.modifiers"))), vec![(tooltip::modifier_name(m, 0.0), Some(tr(format!("modifier.tconstruct.{}.description", short(m)))))]);
            }
        },
    }
    u.options = w.found.map(|f| f.options).unwrap_or_default();
}
fn work_button(u: &Ui, i: usize) -> Rect { let r = i - u.scroll * 4; [u.origin[0] + 28.0 + (r % 4) as f32 * 18.0, u.origin[1] + 15.0 + (r / 4) as f32 * 18.0, 18.0, 18.0] }
fn work_visible(u: &Ui) -> std::ops::Range<usize> { u.scroll * 4..(u.scroll * 4 + 16).min(u.options.len()) }
fn draw_work(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let u = &mut *ui();
    let mouse = [f.pointer[0] as f32, f.pointer[1] as f32];
    u.origin = f.origin;
    let now = slots(host, 0, 3);
    let chosen = f.data.first().copied().unwrap_or(-1);
    if u.fresh || now != u.key || f.data != u.data { u.fresh = false; u.key = now; u.data = f.data.to_vec(); show_work(host, u, chosen); }
    let o = f.origin;
    const T: &str = "tconstruct:worktable";
    d.sprite(T, [0.0, 0.0, 176.0, 184.0], [o[0], o[1], 176.0, 184.0], None);
    u.rows = u.options.len().div_ceil(4).saturating_sub(4);
    u.scroll = u.scroll.min(u.rows);
    let bar = if u.rows > 0 { (59.0 * u.scroll as f32 / u.rows as f32).floor() } else { 0.0 };
    d.sprite(T, [if u.rows > 0 { 176.0 } else { 188.0 }, 0.0, 12.0, 15.0], [o[0] + 103.0, o[1] + 15.0 + bar, 12.0, 15.0], None);
    for i in work_visible(u) {
        let r = work_button(u, i);
        let v = if i as i32 == chosen { 33.0 } else if inside(r, mouse) { 51.0 } else { 15.0 };
        d.sprite(T, [176.0, v, 18.0, 18.0], r, None);
        modifier_icon(host, &mut u.stacks, d, &u.options[i].0, [r[0] + 1.0, r[1] + 1.0]);
    }
    for (i, (y, p)) in [(21.0, "pickaxe"), (45.0, "ingot"), (67.0, "quartz")].into_iter().enumerate() { if u.key[i].is_none() { pattern_icon(d, p, [o[0] + 8.0, o[1] + y], 16.0); } }
    let px = o[0] + 178.0;
    let pw = (f.gui_size[0] as f32 - px - 1.0).clamp(80.0, 126.0);
    (u.main.rect, u.second.rect) = ([px, o[1], pw, 90.0], [px, o[1] + 94.0, pw, 90.0]);
    u.main.draw(d, mouse);
    u.second.draw(d, mouse);
    u.extra = vec![u.main.rect, u.second.rect];
}
fn click_work(host: &dyn ClientHost, f: MenuScreenFrame<'_>) -> Option<i32> {
    let u = &mut *ui();
    let p = [f.pointer[0] as f32, f.pointer[1] as f32];
    if let Some(i) = work_visible(u).find(|i| inside(work_button(u, *i), p)) { click_sound(host, "minecraft:ui.stonecutter.select_recipe"); return Some(i as i32); }
    if inside([u.origin[0] + 101.0, u.origin[1] + 15.0, 16.0, 72.0], p) && u.rows > 0 { u.scroll = ((p[1] - u.origin[1] - 22.0) / 57.0 * u.rows as f32).round().clamp(0.0, u.rows as f32) as usize; return Some(NOTHING); }
    if u.main.click(p) || u.second.click(p) || inside(u.main.rect, p) || inside(u.second.rect, p) { return Some(NOTHING); }
    None
}

// ------------------------------------------------------------- cofre de al lado

const SIDE_ROWS: usize = 9;
/// El cofre vecino, a la izquierda de la mesa, en `n` ranuras enlazadas desde `from`.
fn side(host: &dyn ClientHost, u: &mut Ui, n: i32, from: usize, d: &mut dyn DrawContext, mouse: [f32; 2]) {
    let n = usize::try_from(n).unwrap_or(0).min(LINKS);
    let room = (((u.origin[0] - 14.0) / 18.0).floor() as usize).max(1);
    let cols = ((n.max(1) - 1) / 9 + 1).clamp(3, 6).min(room);
    let rows = n.div_ceil(cols);
    let shown = rows.min(SIDE_ROWS);
    u.side_scroll = u.side_scroll.min(rows - shown);
    let w = cols as f32 * 18.0 + 8.0 + if rows > shown { 5.0 } else { 0.0 };
    u.side = if n == 0 { [0.0; 4] } else { [u.origin[0] - w, u.origin[1], w, shown as f32 * 18.0 + 8.0] };
    if n > 0 {
        d.gui_nine_slice("minecraft:popup/background", u.side, 0xFFFF_FFFF);
        d.fill([u.side[0] + 3.0, u.side[1] + 3.0, u.side[2] - 6.0, u.side[3] - 6.0], 0xFFC6_C6C6);
        u.extra.push(u.side);
    }
    for i in 0..LINKS {
        let r = (i / cols).wrapping_sub(u.side_scroll);
        let pos = (i < n && r < shown).then(|| [u.side[0] - u.origin[0] + 5.0 + (i % cols) as f32 * 18.0, 5.0 + r as f32 * 18.0]);
        if let Some(p) = pos { d.sprite_whole("minecraft:container/slot", [u.origin[0] + p[0] - 1.0, u.origin[1] + p[1] - 1.0, 18.0, 18.0], None); }
        let _ = host.set_screen_slot(&u.menu, from + i, pos);
    }
    if rows > shown && n > 0 { bar(d, side_track(u), u.side_scroll, rows - shown, mouse); }
}
fn side_track(u: &Ui) -> Rect { [u.side[0] + u.side[2] - 8.0, u.side[1] + 4.0, 4.0, u.side[3] - 8.0] }
fn bar(d: &mut dyn DrawContext, t: Rect, at: usize, hidden: usize, mouse: [f32; 2]) {
    d.fill(t, 0xFF8B_8B8B);
    let h = 15.0_f32.min(t[3]);
    d.fill([t[0], (t[1] + (t[3] - h) * at as f32 / hidden as f32).floor(), t[2], h], if inside(t, mouse) { 0xFFFF_FFFF } else { 0xFF37_3737 });
}
fn side_click(u: &mut Ui, p: [f32; 2]) -> bool {
    if !inside(u.side, p) { return false; }
    let t = side_track(u);
    if p[0] >= t[0] { u.side_scroll = ((p[1] - t[1]) / t[3] * LINKS as f32 / 3.0).max(0.0) as usize; }
    true
}
fn draw_crafting(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let u = &mut *ui();
    u.origin = f.origin;
    u.extra.clear();
    d.sprite("minecraft:gui/container/crafting_table", [0.0, 0.0, 176.0, 166.0], [f.origin[0], f.origin[1], 176.0, 166.0], None);
    side(host, u, f.data.first().copied().unwrap_or(0), 10, d, [f.pointer[0] as f32, f.pointer[1] as f32]);
}

// ------------------------------------------------------------- cofres propios

fn draw_chest(host: &dyn ClientHost, f: MenuScreenFrame<'_>, d: &mut dyn DrawContext) {
    let u = &mut *ui();
    u.origin = f.origin;
    let o = f.origin;
    d.sprite("tconstruct:blank_extra_row", [0.0, 0.0, 176.0, 184.0], [o[0], o[1], 176.0, 184.0], None);
    let grows = u.inputs > 64;
    let filled = if grows { slots(host, 0, u.inputs).iter().rposition(Option::is_some).map_or(1, |i| i + 2).min(u.inputs) } else { u.inputs };
    let rows = filled.div_ceil(8);
    u.rows = rows.saturating_sub(4);
    u.scroll = u.scroll.min(u.rows);
    for i in 0..u.inputs {
        let r = (i / 8).wrapping_sub(u.scroll);
        let pos = (i < filled && r < 4).then(|| [8.0 + (i % 8) as f32 * 18.0, 21.0 + r as f32 * 18.0]);
        if let Some(p) = pos { d.sprite_whole("minecraft:container/slot", [o[0] + p[0] - 1.0, o[1] + p[1] - 1.0, 18.0, 18.0], None); }
        let _ = host.set_screen_slot(&u.menu, i, pos);
    }
    if u.rows > 0 { bar(d, [o[0] + 156.0, o[1] + 20.0, 10.0, 72.0], u.scroll, u.rows, [f.pointer[0] as f32, f.pointer[1] as f32]); }
}
fn click_chest(f: MenuScreenFrame<'_>) -> Option<i32> {
    let u = &mut *ui();
    if u.rows == 0 || !inside([154.0, 20.0, 14.0, 72.0], f.at) { return None; }
    u.scroll = ((f.at[1] - 27.0) / 57.0 * u.rows as f32).round().clamp(0.0, u.rows as f32) as usize;
    Some(NOTHING)
}

// ------------------------------------------------------------- comunes

pub fn wheel(event: &mut ScreenMouseScrolledPreEvent<'_>) -> bool {
    let u = &mut *ui();
    if event.screen.menu != Some(u.menu.as_str()) || u.menu.is_empty() { return false; }
    let (p, by) = (event.screen.mouse, event.scroll[1]);
    if by == 0.0 { return false; }
    let step = |v: usize, max: usize| if by > 0.0 { v.saturating_sub(1) } else { (v + 1).min(max) };
    if u.main.wheel(p, by) || u.second.wheel(p, by) { return true; }
    if inside(u.side, p) { u.side_scroll = step(u.side_scroll, LINKS); return true; }
    if u.rows > 0 && inside([u.origin[0], u.origin[1], 176.0, 96.0], p) { u.scroll = step(u.scroll, u.rows); return true; }
    false
}
pub fn areas(event: &mut ScreenExclusionAreasEvent<'_>) {
    let u = ui();
    if event.screen.menu == Some(u.menu.as_str()) { event.areas.extend(u.extra.iter().copied()); }
}
fn tips(f: &MenuScreenFrame<'_>, slot: Option<u32>, lines: &mut Vec<(Text, u32)>) {
    if slot.is_some() { return; }
    let u = &*ui();
    let p = [f.pointer[0] as f32, f.pointer[1] as f32];
    if let Some(t) = u.main.tip(p).or_else(|| u.second.tip(p)) { lines.push((t.clone(), 0xFFFF_FFFF)); return; }
    if !u.layouts.is_empty() {
        if let Some(i) = buttons(u).iter().position(|r| inside(*r, p)) { lines.push((tr(u.layouts[i]["translation_key"].as_str().unwrap_or("")), 0xFFFF_FFFF)); }
    } else if u.menu == WORK {
        if let Some(i) = work_visible(u).find(|i| inside(work_button(u, *i), p)) { let (m, l) = &u.options[i]; lines.push((colored(tooltip::modifier_name(m, *l), tooltip::modifier_color(m)), 0xFFFF_FFFF)); }
    } else if u.menu == BUILDER {
        if let Some(i) = builder_visible(u).find(|i| inside(builder_button(u, *i), p)) { lines.push((pattern_name(&u.patterns[i].0), 0xFFFF_FFFF)); }
    }
}

/// Nombre escrito en la estación, del cliente al servidor.
#[derive(Wire)]
struct Rename { pos: [i32; 3], name: String }
static RENAME: OnceLock<ToServer<Rename>> = OnceLock::new();
static POS: Mutex<Option<[i32; 3]>> = Mutex::new(None);

pub fn init(event: &mut ScreenInitPostEvent<'_>) {
    if !event.screen.menu.is_some_and(|m| m == STATION.menu || m == ANVIL.menu) { return; }
    let r = event.screen.rect;
    event.widgets.add_text_field(TextField::new([r[0] + 80.0, r[1] + 7.0, 82.0, 9.0], 50).bordered(false).on_change(|t, host| {
        let Some(pos) = POS.lock().ok().and_then(|p| *p) else { return };
        if let Some(tok) = RENAME.get() { let _ = tok.send(host, &Rename { pos, name: t.to_owned() }); }
    }));
}

fn open(o: &MenuScreenOpen<'_>, height: f32, slots: Vec<Option<ScreenSlot>>) -> MenuScreenLayout {
    let mut u = ui();
    *u = Ui { menu: o.menu.to_owned(), fresh: true, main: Panel::new(7.0 / 9.0, 0), ..Default::default() };
    if let Ok(mut p) = POS.lock() { *p = o.pos; }
    MenuScreenLayout { width: 176.0, height, slots, inventory_x: 8.0, inventory_y: height - 82.0, title_label: Some([8.0, 6.0]), own_background: true, ..Default::default() }
}
pub fn register(r: &mut dyn Registrar) {
    let mut add = |menu: &str, f: Arc<dyn mod_api::MenuScreenFactory>| if let Err(e) = r.register_menu_screen(menu, f) { log::error!("pantalla {menu}: {e}"); };
    for bench in [&STATION, &ANVIL] {
        add(bench.menu, Arc::new(move |_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
            let mut slots = vec![None; bench.inputs + 1];
            slots.push(at(114.0, 38.0));
            let l = open(&o, 184.0, slots);
            let u = &mut *ui();
            u.title = o.title.cloned();
            let style = if bench.inputs > 3 { 2 } else { 1 };
            (u.metal, u.inputs, u.layouts) = (bench.inputs > 3, bench.inputs, tables::layouts(o.block.unwrap_or(bench.menu), bench.inputs));
            (u.main, u.second) = (Panel::new(8.0 / 9.0, style), Panel::new(7.0 / 9.0, style));
            Some(MenuScreen::new(MenuScreenLayout { armor_x: 152.0, armor_y: 20.0, offhand_x: 132.0, offhand_y: 74.0, title_label: Some([-9999.0, 8.0]), ..l })
                .with_draw(draw_station).with_click(|h, f, right| if right { None } else { click_station(h, f) }).with_tooltip(|_, f, s, l| tips(&f, s, l)))
        }));
    }
    add(BUILDER, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
        let l = open(&o, 184.0, vec![at(8.0, 43.0), at(29.0, 43.0), at(148.0, 42.0)]);
        Some(MenuScreen::new(l).with_draw(draw_builder).with_click(|h, f, right| if right { None } else { click_builder(h, f) }).with_tooltip(|_, f, s, l| tips(&f, s, l)))
    }));
    add(WORK, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
        let l = open(&o, 184.0, vec![at(8.0, 21.0), at(8.0, 45.0), at(8.0, 67.0), at(125.0, 42.0)]);
        ui().second = Panel::new(7.0 / 9.0, 0);
        Some(MenuScreen::new(MenuScreenLayout { armor_x: 152.0, armor_y: 16.0, offhand_x: 132.0, offhand_y: 70.0, title_label: Some([8.0, 6.0]), ..l }).with_draw(draw_work).with_click(|h, f, right| if right { None } else { click_work(h, f) }).with_tooltip(|_, f, s, l| tips(&f, s, l)))
    }));
    add(CRAFTING, Arc::new(|_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
        let mut slots: Vec<_> = (0..9).map(|i| at(30.0 + (i % 3) as f32 * 18.0, 17.0 + (i / 3) as f32 * 18.0)).collect();
        slots.push(at(124.0, 35.0));
        let l = open(&o, 166.0, slots);
        Some(MenuScreen::new(MenuScreenLayout { title_label: Some([29.0, 6.0]), ..l }).with_draw(draw_crafting).with_click(|_, f, _| side_click(&mut ui(), [f.pointer[0] as f32, f.pointer[1] as f32]).then_some(NOTHING)))
    }));
    for (id, n, ..) in CHESTS {
        add(&format!("tconstruct:{id}"), Arc::new(move |_: &dyn ClientHost, o: MenuScreenOpen<'_>| {
            let l = open(&o, 184.0, vec![None; *n]);
            ui().inputs = *n;
            Some(MenuScreen::new(l).with_draw(draw_chest).with_click(|_, f, _| click_chest(f)))
        }));
    }
    let mut payloads = r.payload_handlers();
    let tok = payloads.registrar("1").play_to_server_typed::<Rename>(PayloadId("tconstruct:rename".into()), |v, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        tables::rename(cx.server_host().map_err(|e| format!("{e:?}"))?, player, v.pos, &v.name);
        Ok(())
    });
    let _ = RENAME.set(tok);
}
