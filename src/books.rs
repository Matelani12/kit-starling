//! Los seis libros. `bin/books.py` los deja aplanados en `src/gen/book_*.json`; aquí se abren, se paginan y se dibujan.
use crate::{core::{data::DATA, recipes, short}, effects::lock, stack, tooltip::{self, colored, tr}};
use mod_api::{client::hud_layout::PoseOp, ClientHost, DrawContext, GuiBlitRegion, GuiCanvas, GuiDrawError, Host, HostSide, Identifier, InteractionResult, ItemPart, ItemStack, Registrar, ScreenView, Text, text::TextStyle};
use serde_json::Value;
use std::{collections::HashMap, sync::{LazyLock, Mutex}, time::Instant};

const BOOKS: [&str; 6] = ["materials_and_you", "puny_smelting", "mighty_smelting", "tinkers_gadgetry", "fantastic_foundry", "encyclopedia"];
static EN: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("gen/book_en_us.json")).expect("book_en_us.json"));
static ES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("gen/book_es_mx.json")).expect("book_es_mx.json"));
const NONE: &Value = &Value::Null;
/// Medidas del original: dos páginas de 206×200 con un hueco útil de 182×176.
const W: f32 = 206.0;
const H: f32 = 200.0;
const PW: f32 = 182.0;
const PH: f32 = 170.0;
type Rect = [f32; 4];
fn inside(r: Rect, p: [f32; 2]) -> bool { p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3] }

pub fn register(r: &mut dyn Registrar) { for (i, b) in BOOKS.iter().enumerate() { let k = r.item_key(&format!("tconstruct:{b}")); r.item_part(k, Book(i)); } }
struct Book(usize);
#[mod_api::sunrise_part]
impl ItemPart for Book {
    fn use_item(&self, host: HostSide, _event: &mut mod_api::UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(h) = host { *lock(&WANT) = Some(self.0); let _ = h; }
        Some(InteractionResult::Success)
    }
}
/// El libro pedido: la pantalla se abre en el fotograma siguiente, fuera del clic que lo pide.
static WANT: Mutex<Option<usize>> = Mutex::new(None);

#[derive(Clone, Copy)]
enum Page { Blank, Contents(usize), Index(usize, usize), Body(usize, usize) }
#[derive(Default)]
struct Open {
    book: Option<&'static Value>, id: usize, pages: Vec<Page>, starts: Vec<usize>, at: i32, back: Vec<i32>,
    items: HashMap<String, Option<ItemStack>>, missing: Vec<String>, titles: HashMap<(usize, usize), String>, flavor: HashMap<String, bool>,
    links: Vec<(Rect, i32)>, cycles: Vec<(Rect, usize)>, recipe: HashMap<usize, usize>,
}
static UI: LazyLock<Mutex<Open>> = LazyLock::new(Default::default);
/// Por dónde iba cada libro.
static LAST: Mutex<[i32; 6]> = Mutex::new([-1; 6]);
static CLOCK: LazyLock<Instant> = LazyLock::new(Instant::now);

fn arr(v: &'static Value) -> &'static [Value] { v.as_array().map_or(&[], |a| &a[..]) }
fn stack_of(host: &dyn Host, code: &str) -> Option<ItemStack> {
    let (code, n) = code.split_once('*').map_or((code, 1), |(a, n)| (a, n.parse().unwrap_or(1)));
    let (id, m) = code.split_once('|').unwrap_or((code, ""));
    let own = id.strip_prefix("tconstruct:");
    let mats: Vec<String> = m.split(',').filter(|x| !x.is_empty() && !x.contains('=')).map(|x| format!("tconstruct:{x}")).collect();
    let mut s = match own {
        Some(o) if DATA.tools.contains_key(o) => if mats.is_empty() || !mats.iter().all(|m| stack::known_material(m)) { stack::with_material(host, o, "iron") } else { stack::make(host, o, mats, vec![]) }?,
        _ => {
            let mut s = ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?);
            if own.is_some() && !mats.is_empty() { stack::part(&mut s, mats.first().map_or("tconstruct:iron", |m| if stack::known_material(m) { m } else { "tconstruct:iron" })); }
            s
        }
    };
    if let Some(v) = m.strip_prefix("slot=") { crate::crystals::set_slot(&mut s, v); }
    let _ = s.set_count(n);
    Some(s)
}
impl Open {
    fn section(&self, s: usize) -> &'static Value { self.book.map_or(NONE, |b| &b["s"][s]) }
    fn body(&self, s: usize, i: usize) -> &'static Value { &self.section(s)["p"][i] }
    fn start(&mut self, host: &dyn ClientHost, id: usize) {
        let es = host.client_session().client_language().is_some_and(|l| l.starts_with("es"));
        let b = &(if es { &*ES } else { &*EN })[BOOKS[id]];
        *self = Open { book: Some(b), id, at: lock(&LAST)[id], ..Default::default() };
        let secs = arr(&b["s"]);
        for i in 0..secs.len().div_ceil(9) { self.pages.push(Page::Contents(i)); }
        for (s, v) in secs.iter().enumerate() {
            if self.pages.len() % 2 == 1 { self.pages.push(Page::Blank); }
            self.starts.push(self.pages.len());
            for (i, p) in arr(&v["p"]).iter().enumerate() { let t = title(host, p); if !t.is_empty() { self.titles.insert((s, i), t); } }
            if v["noidx"] != 1 { for i in 0..self.index(s).len() { self.pages.push(Page::Index(s, i)); } }
            for (i, p) in arr(&v["p"]).iter().enumerate() { if p["k"].is_string() { self.pages.push(Page::Body(s, i)); } }
            if let Some(t) = v["ic"][0].as_str() { self.missing.push(t.into()); }
            for m in arr(&v["p"]).iter().filter(|p| p["k"] == "mat") {
                let (m, g) = (m["m"].as_str().unwrap_or(""), m["g"].as_str().unwrap_or(""));
                for k in flavors(m, g) { self.flavor.insert(k.clone(), host.translate(&k).is_some()); }
            }
        }
        if self.at * 2 >= self.pages.len() as i32 { self.at = -1; }
    }
    /// Las páginas de índice de una sección, cada una con lo que enseña.
    fn index(&self, s: usize) -> Vec<Vec<usize>> {
        let v = self.section(s);
        let icons = v["icons"] == 1;
        let all: Vec<usize> = arr(&v["p"]).iter().enumerate().filter(|(i, p)| p["h"].is_string() || p["skip"] != true && self.titles.contains_key(&(s, *i))).map(|x| x.0).collect();
        let first = if v["sub"].is_string() { if icons { 45 } else { 22 } } else if icons { 63 } else { 30 };
        let mut out = vec![all[..all.len().min(first)].to_vec()];
        out.extend(all[all.len().min(first)..].chunks(if icons { 63 } else { 30 }).map(<[usize]>::to_vec));
        out
    }
    fn page_of(&self, s: usize, i: usize) -> Option<i32> { self.pages.iter().position(|p| matches!(p, Page::Body(a, b) if *a == s && *b == i)).map(|p| p as i32 / 2) }
    fn go(&mut self, to: i32) {
        let last = (self.pages.len() as i32 - 1) / 2;
        let to = to.clamp(-1, last);
        if to != self.at { self.at = to; lock(&LAST)[self.id] = to; }
    }
    fn jump(&mut self, to: i32) { self.back.push(self.at); self.go(to); }
    fn item(&mut self, code: &str) -> Option<ItemStack> {
        match self.items.get(code) { Some(s) => s.clone(), None => { if !self.missing.iter().any(|m| m == code) { self.missing.push(code.into()); } None } }
    }
}
fn flavors(m: &str, g: &str) -> [String; 4] { let b = format!("material.tconstruct.{}", m.replace(['#', '/'], ".")); [format!("{b}.encyclopedia.{g}"), format!("{b}.encyclopedia"), format!("{b}.flavor.{g}"), format!("{b}.flavor")] }
fn title(host: &dyn ClientHost, p: &Value) -> String {
    if let Some(t) = p["t"].as_str().filter(|t| !t.is_empty()) { return t.into(); }
    let t = match p["k"].as_str().unwrap_or("") {
        "tool" => tr(format!("item.{}", p["i"].as_str().unwrap_or("").replace(':', "."))),
        "mod" => tooltip::modifier_name(p["m"].as_str().unwrap_or(""), 0.0),
        "mat" => { let t = tooltip::material_name(p["m"].as_str().unwrap_or("")); match p["suf"].as_str() { Some(s) => t.append(Text::literal(" ")).append(tr(s)), None => t } }
        "fluid" => { let m = p["m"].as_str().unwrap_or(""); let k = p["i"][0].as_str().unwrap_or("").trim_end_matches("_bucket").replace(':', "."); return [format!("fluid.{k}"), format!("fluid_type.{k}"), format!("block.{k}"), format!("fluid.tconstruct.{m}"), format!("item.{k}_bucket")].iter().find_map(|k| host.translate(k)).unwrap_or_else(|| m.replace('_', " ")); }
        _ => return String::new(),
    };
    host.text_string(&t).trim_end_matches(" 0").trim().to_owned()
}
pub fn frame(host: &mut dyn ClientHost) {
    if let Some(id) = lock(&WANT).take() { lock(&UI).start(host, id); host.mod_screen_open("tconstruct"); }
    let mut u = lock(&UI);
    if u.missing.is_empty() { return; }
    for code in std::mem::take(&mut u.missing) { let s = stack_of(host, &code); u.items.insert(code, s); }
}
/// El juego de la última escena se olvida al cambiar de idioma o de mundo.
pub fn forget() { *lock(&UI) = Open::default(); }

// ------------------------------------------------------------------ dibujo
struct Pen<'a, 'd> { d: &'a mut (dyn DrawContext + 'd), o: [f32; 2], mouse: [f32; 2], tip: Option<Vec<Text>>, slot: u32 }
fn styled(t: Text, bold: bool, under: bool) -> Text { let mut s = TextStyle::default(); s.bold = bold.then_some(true); s.underlined = under.then_some(true); Text::literal("").with_style(s).append(t) }
impl Pen<'_, '_> {
    fn canvas(&mut self, f: &mut dyn FnMut(&mut dyn GuiCanvas) -> Result<(), GuiDrawError>) { let o = self.o; let _ = self.d.draw_gui(&mut |g| g.scope(&[PoseOp::Translate(o[0], o[1])], None, f)); }
    fn text(&mut self, t: &Text, at: [f32; 2], scale: f32, color: u32) { let shadow = false; self.canvas(&mut |g| g.scope(&[PoseOp::Translate(at[0], at[1]), PoseOp::Scale(scale, scale)], None, &mut |g| g.text(t, [0.0, 0.0], color, shadow))); }
    fn over(&self, r: Rect) -> bool { inside([r[0] + self.o[0], r[1] + self.o[1], r[2], r[3]], self.mouse) }
    fn picture(&mut self, name: &str, dst: Rect, size: [i32; 2]) {
        let Ok(id) = Identifier::parse(&format!("tconstruct:textures/book/{name}.png")) else { return };
        self.canvas(&mut |g| g.texture(&id, dst, GuiBlitRegion::new([0.0, 0.0], size, size), 0xFFFF_FFFF));
    }
    fn lines(&self, paras: &[Text], w: f32, scale: f32) -> Vec<(Text, f32)> {
        let mut out = vec![];
        for p in paras { for (i, l) in self.d.wrap_text(p, w / scale).unwrap_or_default().into_iter().enumerate() { out.push((l, if i == 0 { 1.0 } else { 0.0 })); } }
        out
    }
    /// Párrafos en una caja: si no caben a tamaño normal, la letra encoge. Devuelve lo que ocupan.
    fn block(&mut self, paras: &[(Text, f32)], r: Rect, color: u32) -> f32 {
        let mut scale = 1.0f32;
        loop {
            let mut all = vec![];
            let mut y = 0.0;
            for (i, (p, gap)) in paras.iter().enumerate() {
                if i > 0 { y += gap * scale; }
                for l in self.d.wrap_text(p, r[2] / scale).unwrap_or_default() { all.push((l, y)); y += 9.0 * scale; }
            }
            if y <= r[3] || scale < 0.52 { for (l, y) in all { self.text(&l, [r[0], r[1] + y], scale, color); } return y; }
            scale -= 0.05;
        }
    }
    fn item(&mut self, s: &ItemStack, at: [f32; 2], size: f32) {
        let k = size / 16.0;
        self.canvas(&mut |g| g.scope(&[PoseOp::Translate(at[0], at[1]), PoseOp::Scale(k, k)], None, &mut |g| { g.item(s, [0.0, 0.0], 0)?; g.item_decorations(s, [0.0, 0.0], None) }));
    }
    fn slot(&mut self, u: &mut Open, codes: &'static [Value], at: [f32; 2], size: f32) {
        let c = 0xFF00_0000 | self.slot;
        let r = [at[0] - 1.0, at[1] - 1.0, size + 2.0, size + 2.0];
        self.canvas(&mut |g| { g.fill(r, 0x60_000000)?; g.fill([r[0] + 1.0, r[1] + 1.0, size, size], c & 0x70FF_FFFF) });
        self.show(u, codes, at, size);
    }
    fn show(&mut self, u: &mut Open, codes: &'static [Value], at: [f32; 2], size: f32) {
        if codes.is_empty() { return; }
        // cada segundo y medio, el siguiente de los que valen
        let n = (CLOCK.elapsed().as_millis() / 1500) as usize;
        let Some(code) = codes[n % codes.len()].as_str() else { return };
        let Some(s) = u.item(code) else { return };
        self.item(&s, at, size);
        if self.over([at[0], at[1], size, size]) { self.tip = Some(vec![Text::literal("\u{0}")]); TIP.with(|t| *t.borrow_mut() = Some(s)); }
    }
}
thread_local! { static TIP: std::cell::RefCell<Option<ItemStack>> = const { std::cell::RefCell::new(None) }; }
fn paras(v: &'static Value) -> Vec<(Text, f32)> { arr(v).iter().filter_map(Value::as_str).map(|s| match s.strip_prefix('¶') { Some(s) => (Text::literal(s), 6.0), None => (Text::literal(s), 1.0) }).collect() }
fn bullets(v: &'static Value) -> Vec<(Text, f32)> { arr(v).iter().filter_map(Value::as_str).map(|s| (Text::literal(format!("● {s}")), 1.0)).collect() }

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    if screen.mod_screen != Some("tconstruct") { return; }
    let mut u = lock(&UI);
    let u = &mut *u;
    let Some(book) = u.book else { return };
    u.links.clear();
    u.cycles.clear();
    let size = d.size();
    let mouse = screen.mouse;
    d.fill([0.0, 0.0, size[0], size[1]], 0xB010_1010);
    let (cx, top) = ((size[0] / 2.0).floor(), ((size[1] - H) / 2.0).floor());
    let mut pen = Pen { d, o: [0.0, 0.0], mouse, tip: None, slot: book["slot"].as_u64().unwrap_or(0xFFFFFF) as u32 & 0xFF_FFFF };
    if u.at < 0 {
        pen.picture(book["cover"].as_str().unwrap_or(""), [cx - W / 2.0, top, W, H], [206, 200]);
        u.links.push(([cx - W / 2.0, top, W, H], 0));
        return;
    }
    pen.picture(book["pages"].as_str().unwrap_or(""), [cx - W, top, W * 2.0, H], [412, 200]);
    for side in 0..2 {
        let i = u.at as usize * 2 + side;
        let Some(p) = u.pages.get(i).copied() else { continue };
        pen.o = [if side == 0 { cx - W + 12.0 } else { cx + 14.0 }, top + 12.0];
        page(host, &mut pen, u, p, i);
        if !matches!(p, Page::Blank) { let n = Text::literal(i.to_string()); let w = pen.d.text_width_styled(&n); pen.text(&n, [(PW - w) / 2.0, PH + 5.0], 1.0, 0xFFAA_AAAA); }
    }
    // flechas, volver e índice
    pen.o = [0.0, 0.0];
    let last = (u.pages.len() as i32 - 1) / 2;
    let y = top + H + 3.0;
    for (s, x, to, on) in [("◀", cx - W + 4.0, u.at - 1, true), ("▶", cx + W - 18.0, u.at + 1, u.at < last), ("⌂", cx - 7.0, 0, u.at != 0), ("↩", cx - 27.0, -9, !u.back.is_empty())] {
        if !on { continue; }
        let r = [x, y.min(size[1] - 14.0), 14.0, 12.0];
        let hot = pen.over(r);
        pen.d.fill(r, if hot { 0xE0_6B4A2B } else { 0xC0_3A2A1A });
        let w = pen.d.text_width(s);
        pen.d.text(s, [r[0] + (14.0 - w) / 2.0, r[1] + 2.0], 0xFFFF_FFFF, false);
        u.links.push((r, to));
    }
    if let Some(t) = pen.tip.take() {
        let t = if let Some(s) = TIP.with(|t| t.borrow_mut().take()) { host.hover_name(&s).into_iter().collect() } else { t };
        let _ = d.gui_tooltip(&t, mouse);
    }
}
fn heading(p: &mut Pen<'_, '_>, t: Text, color: u32) {
    let t = styled(t, false, true);
    let w = p.d.text_width_styled(&t);
    let k = (PW / w.max(1.0)).min(1.0);
    p.text(&t, [((PW - w * k) / 2.0).max(0.0), 0.0], k, 0xFF00_0000 | color);
}
fn link(p: &mut Pen<'_, '_>, u: &mut Open, r: Rect, to: i32) -> bool { u.links.push(([r[0] + p.o[0], r[1] + p.o[1], r[2], r[3]], to)); p.over(r) }
fn page(host: &dyn ClientHost, p: &mut Pen<'_, '_>, u: &mut Open, which: Page, at: usize) {
    match which {
        Page::Blank => {}
        Page::Contents(n) => {
            let secs = arr(&u.book.unwrap_or(NONE)["s"]);
            for (k, (s, v)) in secs.iter().enumerate().skip(n * 9).take(9).enumerate() {
                let (x, y) = ((k % 3) as f32 * 62.0, (k / 3) as f32 * 56.0 + 2.0);
                let to = u.starts[s] as i32 / 2;
                let hot = link(p, u, [x, y, 56.0, 52.0], to);
                if hot { p.canvas(&mut |g| g.fill([x, y, 56.0, 52.0], 0x3080_5020)); }
                p.show(u, arr(&v["ic"]), [x + 16.0, y + 2.0], 24.0);
                let t = Text::literal(v["t"].as_str().unwrap_or(""));
                let mut k = 0.75;
                let mut l = p.lines(std::slice::from_ref(&t), 56.0, k);
                while l.len() as f32 * 9.0 * k > 24.0 && k > 0.45 { k -= 0.05; l = p.lines(std::slice::from_ref(&t), 56.0, k); }
                for (i, (t, _)) in l.into_iter().enumerate() { let w = p.d.text_width_styled(&t) * k; p.text(&t, [x + (56.0 - w) / 2.0, y + 29.0 + i as f32 * 9.0 * k], k, if hot { 0xFFC0_4000 } else { 0xFF00_0000 }); }
            }
        }
        Page::Index(s, n) => {
            let v = u.section(s);
            heading(p, Text::literal(v["t"].as_str().unwrap_or("")), 0);
            let mut y = 14.0;
            if n == 0 && let Some(t) = v["sub"].as_str() { y += p.block(&[(Text::literal(t), 0.0)], [2.0, y, PW - 4.0, 42.0], 0xFF00_0000) + 5.0; }
            let list = u.index(s).get(n).cloned().unwrap_or_default();
            if v["icons"] == 1 {
                for (k, i) in list.into_iter().enumerate() {
                    let q = u.body(s, i);
                    let (x, y) = ((k % 9) as f32 * 20.0 + 2.0, y + (k / 9) as f32 * 20.0);
                    let Some(to) = u.page_of(s, i) else { continue };
                    let hot = link(p, u, [x, y, 18.0, 18.0], to);
                    p.slot(u, arr(if q["k"] == "mat" { &q["ic"] } else { &q["i"] }), [x + 1.0, y + 1.0], 16.0);
                    if hot { TIP.with(|t| t.borrow_mut().take()); p.tip = Some(vec![Text::literal(u.titles.get(&(s, i)).cloned().unwrap_or_default())]); }
                }
                return;
            }
            let rows = list.len().div_ceil(2).max(12);
            let step = ((PH - y - 2.0) / rows as f32).min(11.0);
            for (k, i) in list.into_iter().enumerate() {
                let (x, y) = ((k / rows) as f32 * 93.0, y + (k % rows) as f32 * step);
                if let Some(h) = u.body(s, i)["h"].as_str() { let t = styled(Text::literal(h), true, false); let w = p.d.text_width_styled(&t); p.text(&t, [x, y], (88.0 / w).min(0.95), 0xFF00_0000); continue; }
                let Some(to) = u.page_of(s, i) else { continue };
                let hot = link(p, u, [x, y - 1.0, 90.0, step], to);
                let t = Text::literal(format!("{}{}", if hot { "➤ " } else { "• " }, u.titles.get(&(s, i)).cloned().unwrap_or_default()));
                let w = p.d.text_width_styled(&t);
                p.text(&t, [x + 3.0, y], (85.0 / w).min(0.95), if hot { 0xFFC0_4000 } else { 0xFF30_2010 });
            }
        }
        Page::Body(s, i) => {
            let v = u.body(s, i);
            let t = Text::literal(u.titles.get(&(s, i)).cloned().unwrap_or_default());
            let top = 13.0;
            match v["k"].as_str().unwrap_or("") {
                "text" => { heading(p, t, 0); p.block(&paras(&v["x"]), [3.0, top, PW - 6.0, PH - top], 0xFF00_0000); }
                "image" => {
                    heading(p, t, 0);
                    let im = &v["im"];
                    let (w, h) = (im[1].as_f64().unwrap_or(1.0) as f32, im[2].as_f64().unwrap_or(1.0) as f32);
                    let k = (PW / w).min(100.0 / h);
                    p.picture(im[0].as_str().unwrap_or(""), [(PW - w * k) / 2.0, top, w * k, h * k], [w as i32, h as i32]);
                    let y = top + h * k + 5.0;
                    p.block(&paras(&v["x"]), [3.0, y, PW - 6.0, PH - y], 0xFF00_0000);
                }
                "show" => {
                    heading(p, t, 0);
                    p.show(u, arr(&v["i"]), [PW / 2.0 - 20.0, top + 2.0], 40.0);
                    p.block(&paras(&v["x"]), [3.0, top + 48.0, PW - 6.0, PH - top - 48.0], 0xFF00_0000);
                }
                "craft" => {
                    heading(p, t, 0);
                    let cells = arr(&v["i"]);
                    let w = v["w"].as_u64().unwrap_or(3).max(1) as usize;
                    let rows = cells.len().div_ceil(w);
                    let x0 = (PW - (w as f32 * 20.0 + 48.0)) / 2.0;
                    for (k, c) in cells.iter().enumerate() { p.slot(u, arr(c), [x0 + (k % w) as f32 * 20.0 + 1.0, top + (k / w) as f32 * 20.0 + 5.0], 16.0); }
                    let my = top + 4.0 + rows as f32 * 10.0;
                    p.text(&Text::literal("➡"), [x0 + w as f32 * 20.0 + 4.0, my - 8.0], 1.6, 0xFF60_5040);
                    p.slot(u, arr(&v["r"]), [x0 + w as f32 * 20.0 + 26.0, my - 11.0], 22.0);
                    let y = top + rows as f32 * 20.0 + 12.0;
                    p.block(&paras(&v["x"]), [3.0, y, PW - 6.0, PH - y], 0xFF00_0000);
                }
                "tool" => {
                    heading(p, t, 0);
                    let id = v["i"].as_str().unwrap_or("");
                    let fall = [(tr(format!("item.{}.description", id.replace(':', "."))), 0.0)];
                    let x = paras(&v["x"]);
                    let h = p.block(if v["fb"] == 1 { &fall } else { &x }, [3.0, top, PW - 6.0, 76.0], 0xFF00_0000);
                    let y = top + h.max(40.0) + 6.0;
                    let list = bullets(&v["p"]);
                    if !list.is_empty() { p.text(&styled(tr("book.tconstruct.tool.properties"), false, true), [3.0, y], 0.9, 0xFF00_0000); p.block(&list, [3.0, y + 12.0, 104.0, PH - y - 12.0], 0xFF00_0000); }
                    let (cx, cy) = (147.0, 104.0);
                    p.slot(u, std::slice::from_ref(&v["i"]), [cx - 12.0, cy - 26.0], 24.0);
                    if v["c"].is_array() {
                        let w = v["w"].as_u64().unwrap_or(3).max(1) as usize;
                        for (k, c) in arr(&v["c"]).iter().enumerate() { p.slot(u, arr(c), [cx - w as f32 * 9.5 + (k % w) as f32 * 19.0 + 1.0, cy + 6.0 + (k / w) as f32 * 19.0], 16.0); }
                    } else {
                        let l = recipes::tool_parts(short(id));
                        let w = match l.len() { 1 => 1, 2 | 4 => 2, _ => 3 };
                        for (k, part) in l.iter().enumerate() {
                            let m = ["ui_render#head", "ui_render#handle", "ui_render#extra", "ui_render#large", "ui_render#extra_large"][k.min(4)];
                            let code = format!("tconstruct:{}|{m}", short(part));
                            let r = [cx - w as f32 * 9.5 + (k % w) as f32 * 19.0 + 1.0, cy + 6.0 + (k / w) as f32 * 19.0];
                            p.slot(u, &[], r, 16.0);
                            if let Some(s) = u.item(&code) { p.item(&s, r, 16.0); if p.over([r[0], r[1], 16.0, 16.0]) { p.tip = Some(vec![]); TIP.with(|t| *t.borrow_mut() = Some(s)); } }
                        }
                    }
                }
                "mod" => {
                    let id = v["m"].as_str().unwrap_or("");
                    let c = host.translate(&format!("modifier.tconstruct.{}.description", short(id)));
                    heading(p, t, 0x3A_2A1A);
                    let x = if v["fb"] == 1 { vec![(Text::literal(c.unwrap_or_default()), 0.0)] } else { paras(&v["x"]) };
                    let h = p.block(&x, [3.0, top, PW - 6.0, if v["big"] == 1 { 84.0 } else { 58.0 }], 0xFF00_0000);
                    let y = top + h.max(38.0) + 6.0;
                    let list = bullets(&v["p"]);
                    if !list.is_empty() { p.text(&styled(tr("book.tconstruct.modifiers.effect"), false, true), [3.0, y], 0.9, 0xFF00_0000); p.block(&list, [3.0, y + 12.0, 104.0, PH - y - 12.0], 0xFF00_0000); }
                    let all = arr(&v["r"]);
                    if all.is_empty() { return; }
                    let n = u.recipe.get(&at).copied().unwrap_or(0) % all.len();
                    let r = &all[n];
                    let (cx, cy) = (147.0, 108.0);
                    p.slot(u, arr(&r["t"]), [cx - 12.0, cy - 26.0], 24.0);
                    let l = arr(&r["i"]);
                    let w = match l.len() { 1 => 1, 2 | 4 => 2, _ => 3 };
                    for (k, c) in l.iter().enumerate() {
                        let in_row = if k / w == l.len().div_ceil(w) - 1 && l.len() % w != 0 { l.len() % w } else { w };
                        p.slot(u, arr(c), [cx - in_row as f32 * 9.5 + (k % w) as f32 * 19.0 + 1.0, cy + 6.0 + (k / w) as f32 * 19.0], 16.0);
                    }
                    if all.len() > 1 {
                        let b = [cx - 13.0, PH - 10.0, 26.0, 10.0];
                        let hot = p.over(b);
                        p.canvas(&mut |g| g.fill(b, if hot { 0xE0_6B4A2B } else { 0xA0_3A2A1A }));
                        p.text(&Text::literal(format!("{}/{} ▶", n + 1, all.len())), [b[0] + 2.0, b[1] + 1.5], 0.8, 0xFFFF_FFFF);
                        u.cycles.push(([b[0] + p.o[0], b[1] + p.o[1], b[2], b[3]], at));
                        if hot { p.tip = Some(vec![tr("gui.tconstruct.manual.cycle.recipes")]); }
                    }
                }
                "mat" => material(p, u, v, t),
                "fluid" => {
                    heading(p, t, 0);
                    p.show(u, arr(&v["i"]), [PW / 2.0 - 14.0, top + 1.0], 28.0);
                    let mut y = top + 33.0;
                    let x = paras(&v["x"]);
                    let x = if x.is_empty() { host.translate(&format!("fluid.tconstruct.{}.fluid_effect", v["m"].as_str().unwrap_or(""))).map_or(vec![], |t| vec![(Text::literal(t), 0.0)]) } else { x };
                    y += p.block(&x, [3.0, y, PW - 6.0, 44.0], 0xFF00_0000) + 5.0;
                    for (k, key) in [("e", "entity"), ("b", "block")] {
                        let own = bullets(&v[k]);
                        let l = if own.is_empty() { crate::effects::fluids::describe_all(v["m"].as_str().unwrap_or(""), key).into_iter().map(|t| (Text::literal("● ").append(t), 1.0)).collect() } else { own };
                        if l.is_empty() { continue; }
                        p.text(&styled(tr(format!("book.tconstruct.fluid_effects.{key}")), false, true), [3.0, y], 0.9, 0xFF00_0000);
                        y += 11.0;
                        y += p.block(&l, [5.0, y, PW - 8.0, (PH - y).max(20.0) / if k == "e" { 1.8 } else { 1.0 }], 0xFF00_0000) + 5.0;
                    }
                }
                "struct" => {
                    heading(p, t, 0);
                    let n = |k: usize| v["s"][k].as_u64().unwrap_or(1) as usize;
                    let (sx, sy, sz) = (n(0), n(1), n(2));
                    // una capa cada dos segundos, de abajo arriba
                    let y = (CLOCK.elapsed().as_millis() / 2000) as usize % sy;
                    let c = (150.0 / sx.max(sz) as f32).min(22.0);
                    let (g, pal) = (arr(&v["g"]), arr(&v["pal"]));
                    for z in 0..sz { for x in 0..sx {
                        let r = [(PW - sx as f32 * c) / 2.0 + x as f32 * c, top + 8.0 + z as f32 * c];
                        p.canvas(&mut |q| q.fill([r[0], r[1], c - 1.0, c - 1.0], 0x3000_0000));
                        if let Some(b) = g[(y * sz + z) * sx + x].as_i64().filter(|b| *b >= 0) && let Some(s) = pal.get(b as usize) && s != "" { p.show(u, std::slice::from_ref(s), [r[0] + 0.5, r[1] + 0.5], c - 2.0); }
                    } }
                    p.text(&Text::literal(format!("Y {}/{}", y + 1, sy)), [2.0, PH - 8.0], 1.0, 0xFF60_5040);
                }
                _ => {}
            }
        }
    }
}
fn material(p: &mut Pen<'_, '_>, u: &mut Open, v: &'static Value, t: Text) {
    let m = v["m"].as_str().unwrap_or("");
    let c = DATA.color(m);
    // los colores claros no se leen sobre el papel
    let dim = |s: u32| { let v = c >> s & 255; (v * 5 / 8) << s };
    heading(p, t, dim(16) | dim(8) | dim(0));
    p.slot(u, arr(&v["ic"]), [PW - 19.0, 14.0], 16.0);
    let stats: Vec<&str> = arr(&v["st"]).iter().filter_map(Value::as_str).collect();
    let rows = stats.len().div_ceil(2);
    let k = if rows > 2 { 0.68 } else { 0.8 };
    let mut y = 14.0;
    for pair in stats.chunks(2) {
        let mut low = y;
        for (i, st) in pair.iter().enumerate() {
            let (x, mut y) = (2.0 + i as f32 * 82.0, y);
            let full = format!("tconstruct:{st}");
            p.text(&styled(tr(format!("stat.tconstruct.{st}")), true, true), [x, y], k, 0xFF00_0000);
            y += 10.0 * k + 1.0;
            // un salto de color claro por línea sería ilegible: las líneas van en su color, oscurecidas por la sombra
            for l in tooltip::material_stats(&full, m, 1.0) { let w = p.d.text_width_styled(&l) * k; p.text(&l, [x, y], k * (80.0 / w).min(1.0), 0xFF00_0000); y += 9.5 * k; }
            for (id, l) in DATA.traits(m, &full) {
                let t = styled(tooltip::modifier_name(&id, l), false, true);
                let k = k * (78.0 / (p.d.text_width_styled(&t) * k)).min(1.0);
                p.text(&t, [x, y], k, 0xFF55_5555);
                let w = p.d.text_width_styled(&t) * k;
                if p.over([x, y, w, 9.0 * k]) { let d = tr(format!("modifier.tconstruct.{}.description", short(&id))); p.tip = Some(std::iter::once(tooltip::modifier_name(&id, l)).chain(p.d.wrap_text(&colored(d, 0xAAAAAA), 180.0).unwrap_or_default()).collect()); }
                y += 9.5 * k;
            }
            low = low.max(y);
        }
        y = low + 4.0;
    }
    let keys = flavors(m, v["g"].as_str().unwrap_or(""));
    if let Some(key) = keys.iter().skip(if v["d"] == 1 { 0 } else { 2 }).find(|k| u.flavor.get(*k) == Some(&true)) {
        let t = tr(key.as_str());
        p.block(&[(if v["d"] == 1 { t } else { Text::literal("\"").append(t).append(Text::literal("\"")) }, 0.0)], [3.0, y + 3.0, PW - 6.0, (PH - y - 3.0).max(12.0)], 0xFF30_2010);
    }
}

// ------------------------------------------------------------------ manejo
pub fn click(screen: &ScreenView<'_>, button: i32) -> bool {
    if screen.mod_screen != Some("tconstruct") { return false; }
    let mut u = lock(&UI);
    if button == 1 || button == 3 { if let Some(b) = u.back.pop() { u.go(b); } return true; }
    if let Some(i) = u.cycles.iter().find(|c| inside(c.0, screen.mouse)).map(|c| c.1) { *u.recipe.entry(i).or_default() += 1; return true; }
    if let Some(to) = u.links.iter().rev().find(|l| inside(l.0, screen.mouse)).map(|l| l.1) {
        let at = u.at;
        if to == -9 { if let Some(b) = u.back.pop() { u.go(b); } } else if (to - at).abs() == 1 { u.go(to); } else { u.jump(to); }
    }
    true
}
pub fn key(screen: &ScreenView<'_>, key: &str) -> bool {
    if screen.mod_screen != Some("tconstruct") { return false; }
    let mut u = lock(&UI);
    let at = u.at;
    match key { "key.keyboard.left" | "key.keyboard.a" | "key.keyboard.page.up" => u.go(at - 1), "key.keyboard.right" | "key.keyboard.d" | "key.keyboard.page.down" => u.go(at + 1), "key.keyboard.home" => u.jump(0), _ => return false }
    true
}
pub fn wheel(screen: &ScreenView<'_>, by: f64) -> bool {
    if screen.mod_screen != Some("tconstruct") { return false; }
    let mut u = lock(&UI);
    let at = u.at;
    u.go(if by > 0.0 { at - 1 } else { at + 1 });
    true
}
