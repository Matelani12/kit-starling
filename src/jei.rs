//! Complemento para Just Enough Items: las categorías del original, con sus dibujos.
//! `jei_api` es la copia de la API de JEI que su autor pide para no depender de él: sin JEI nadie la usa.
use crate::core::{data::DATA, recipes::{self, matches, material_predicate, needed, output, tool_parts, Item}, short, smeltery::{self, time_for, Fluid}, tool::{self, Tags, Tool}, worktable};
use crate::jei_api::{bridge, *, RecipeIngredientRole as Role};
use crate::{nbt, screens, stack::{self, HostTags}, tables, tooltip::{colored, material_name, modifier_color, modifier_name, tr}};
use mod_api::{ClientHost, DrawContext, FluidStack, GuiEntity, GuiEntityLook, GuiEntityView, Host, Identifier, ItemKey, ItemStack, client::hud_layout::PoseOp, RecipeTransferResult, Registrar, ScreenView, TagMembers, Text};
use serde_json::Value;
use std::{cell::RefCell, collections::{BTreeMap, HashMap}, rc::Rc, sync::{Arc, Mutex, OnceLock}};

type Ing = TypedIngredient;
type Rect = [f32; 4];
const GRAY: u32 = 0xFF80_8080;
const MOD: &str = "tconstruct:modifier";
const MAT: &str = "tconstruct:material";
const TIN: &str = "tconstruct:jei/tinker_station";
const CAST: &str = "tconstruct:jei/casting";
const MELT: &str = "tconstruct:jei/melting";
const ALLOY: &str = "tconstruct:jei/alloy";

fn seconds(v: i64, per: i64) -> Text { Text::literal(crate::tooltip::number(v as f32 / per as f32)) }
fn jei(k: &str, args: Vec<Text>) -> Text { Text::translate(format!("jei.tconstruct.{k}"), args) }
fn lit(v: impl ToString) -> Text { Text::literal(v.to_string()) }

// ------------------------------------------------------------- una receta ya montada

#[derive(Clone)]
enum Side { Left, Center(f32), Right(f32) }
#[derive(Clone)]
enum Art {
    /// Trozo de la hoja del original.
    Sheet(&'static str, Rect, [f32; 2], u32),
    /// Flecha que se llena, con lo que tarda cada posible ingrediente de esa ranura.
    Arrow(&'static str, Rect, [f32; 2], usize, Vec<i64>),
    Plain([f32; 2]),
    Text(Text, [f32; 2], Side, u32, bool),
    /// Un texto por cada posible ingrediente de esa ranura.
    Texts(Vec<Text>, usize, [f32; 2], Side, u32, bool),
    /// Tanque: ranuras apiladas de abajo arriba, capacidad, fondo y marcas (hoja, trozo).
    Tank(Vec<usize>, Rect, i64, (&'static str, Rect), Option<Rect>),
    Pattern(String, [f32; 2]),
    Big(ItemStack, [f32; 2], f32),
    Mob(Vec<String>, Rect),
    /** El ingrediente otra vez, cuando su fondo se pinta encima de lo que dibujó JEI. */
    Again(usize),
}
#[derive(Clone, Default)]
struct Card { slots: Vec<RecipeSlot>, links: Vec<Vec<usize>>, hidden: Vec<(Role, Vec<Ing>)>, art: Vec<Art>, tips: Vec<(Rect, Vec<Text>)>, /** herramienta con las piezas que se ven: (ranura de salida, piezas, materiales fijos) */ build: Option<(usize, usize, Vec<String>)> }
impl Card {
    fn slot(&mut self, role: Role, x: i32, y: i32, list: Vec<Ing>) -> usize {
        let mut s = RecipeSlot::new(role, x, y);
        s.ingredients = list;
        self.slots.push(s);
        self.slots.len() - 1
    }
    fn bare(&mut self, role: Role, r: [i32; 4], list: Vec<Ing>) -> usize { let i = self.slot(role, r[0], r[1], list); let s = &mut self.slots[i]; (s.width, s.height, s.draw_background) = (r[2], r[3], false); i }
    fn out(&mut self, x: i32, y: i32, list: Vec<Ing>) -> usize { let i = self.slot(Role::Output, x, y, list); self.slots[i].set_output_background(); i }
    fn tip(&mut self, i: usize, t: Text) { self.slots[i].tooltip_lines.push(colored(t, 0xAAAAAA)); }
    /// Une las ranuras que tienen tantas opciones como la salida.
    fn link(&mut self, all: &[usize]) {
        let n = self.slots[all[0]].ingredients.len();
        let l: Vec<usize> = all.iter().copied().filter(|i| self.slots[*i].ingredients.len() == n).collect();
        if n > 1 && l.len() > 1 { self.links.push(l); }
    }
    fn sheet(&mut self, s: &'static str, src: Rect, at: [f32; 2]) { self.art.push(Art::Sheet(s, src, at, 0xFFFF_FFFF)); }
    fn text(&mut self, t: Text, at: [f32; 2], side: Side, c: u32) { self.art.push(Art::Text(t, at, side, c, false)); }
}

fn inside(r: Rect, p: [f32; 2]) -> bool { p[0] >= r[0] && p[1] >= r[1] && p[0] < r[0] + r[2] && p[1] < r[1] + r[3] }
fn text(d: &mut dyn DrawContext, t: &Text, at: [f32; 2], side: &Side, c: u32, shadow: bool) {
    let w = d.text_width_styled(t);
    let x = at[0] + match side { Side::Left => 0.0, Side::Center(n) => ((n - w) / 2.0).round(), Side::Right(n) => n - w };
    let _ = d.draw_gui(&mut |g| g.scope(&[PoseOp::Translate(x, at[1])], None, &mut |g| g.text(t, [0.0, 0.0], c, shadow)));
}
fn paint(a: &Art, slots: &[RecipeSlot], d: &mut dyn DrawContext, o: [f32; 2], ticks: i32) {
    let which = |s: usize, n: usize| slots.get(s).map_or(0, |s| s.display_index).min(n.saturating_sub(1));
    let at = |p: &[f32; 2]| [o[0] + p[0], o[1] + p[1]];
    match a {
        Art::Sheet(s, r, p, tint) => { let p = at(p); d.sprite(s, *r, [p[0], p[1], r[2], r[3]], (*tint != 0xFFFF_FFFF).then_some(*tint)); }
        Art::Arrow(s, r, p, slot, times) => {
            let t = times.get(which(*slot, times.len())).copied().unwrap_or(100).max(1);
            let w = (r[2] * (i64::from(ticks) % t) as f32 / t as f32).floor();
            let p = at(p);
            if w > 0.0 { d.sprite(s, [r[0], r[1], w, r[3]], [p[0], p[1], w, r[3]], None); }
        }
        Art::Plain(p) => { let p = at(p); d.sprite("jei:recipe_arrow", [0.0, 0.0, 22.0, 16.0], [p[0], p[1], 22.0, 16.0], None); }
        Art::Text(t, p, side, c, shadow) => text(d, t, at(p), side, *c, *shadow),
        Art::Texts(l, slot, p, side, c, shadow) => if let Some(t) = l.get(which(*slot, l.len())) { text(d, t, at(p), side, *c, *shadow); },
        Art::Tank(l, r, cap, (sheet, back), marks) => {
            // JEI ya pintó el líquido como un cuadrado: se tapa con el fondo y se pone a su altura
            let b = [o[0] + r[0], o[1] + r[1], r[2], r[3]];
            // el cuadrado de JEI mide 16: lo que asoma de un tanque estrecho también se repone
            let wide = b[2].max(if b[2] > 6.0 { 16.0 } else { 0.0 });
            d.sprite(sheet, [back[0], back[1], wide, back[3]], [b[0], b[1], wide, b[3]], None);
            let mut y = b[1] + b[3];
            for f in l.iter().filter_map(|i| slots.get(*i)?.ingredients.first()?.as_fluid()) {
                let h = (b[3] * f.amount as f32 / (*cap).max(1) as f32).round().clamp(1.0, y - b[1]);
                y -= h;
                let _ = d.draw_gui(&mut |c| c.fluid(f, [b[0], y, b[2], h]));
            }
            if let Some(m) = marks { d.sprite(sheet, *m, b, None); }
        }
        Art::Again(i) => if let Some(s) = slots.get(*i) {
            let p = [o[0] + s.x as f32, o[1] + s.y as f32];
            match s.ingredients.first() { Some(Ing::Item(i)) => { d.item_stack(i, p, 16.0); } Some(Ing::Custom(c)) if c.type_id.0 == MOD => Mods.draw(d, c, p, 16.0), Some(Ing::Custom(c)) => Mats.draw(d, c, p, 16.0), _ => {} }
        },
        Art::Pattern(id, p) => screens::pattern_icon(d, id, at(p), 16.0),
        Art::Big(s, p, k) => { d.item_stack(s, at(p), 16.0 * k); }
        Art::Mob(l, r) => if let Some(k) = (!l.is_empty()).then(|| &l[(ticks / 30).max(0) as usize % l.len()]) {
            let b = [o[0] + r[0], o[1] + r[1], o[0] + r[0] + r[2], o[1] + r[1] + r[3]];
            let size = match short(k) { "ender_dragon" => 4.0, "ghast" | "happy_ghast" => 5.0, "wither" | "iron_golem" | "elder_guardian" | "ravager" | "warden" | "giant" => 9.0, "enderman" => 10.0, "bee" | "chicken" | "rabbit" | "silverfish" | "endermite" | "cod" | "salmon" | "bat" | "parrot" | "cat" | "fox" => 18.0, _ => 13.0 };
            if let Err(e) = d.entity(&GuiEntity::kind(k.clone()), GuiEntityView::new(b, size, 0.0, GuiEntityLook::Turned { yaw: 30.0, pitch: 0.0 })) { log::warn!("JEI: {k}: {e:?}"); }
        }
    }
}

struct Cat { id: &'static str, title: &'static str, size: [i32; 2], back: Option<(&'static str, Rect)>, icon: Option<CategoryIcon> }
impl RecipeCategory for Cat {
    fn recipe_type(&self) -> RecipeTypeId { kind(self.id) }
    fn title(&self) -> Text { tr(self.title) }
    fn width(&self) -> i32 { self.size[0] }
    fn height(&self) -> i32 { self.size[1] }
    fn icon(&self) -> Option<CategoryIcon> { self.icon.clone() }
    fn set_recipe(&self, b: &mut RecipeLayoutBuilder, r: &RegisteredRecipe, _: &FocusGroup) {
        let Some(c) = r.downcast_ref::<Card>() else { return };
        b.slots.extend(c.slots.iter().cloned());
        for l in &c.links { b.create_focus_link(l.clone()); }
        for (role, l) in &c.hidden { b.add_invisible_ingredients(*role, l.clone()); }
    }
    fn draw_background(&self, d: &mut dyn DrawContext, o: [f32; 2], _: i32) { if let Some((s, r)) = self.back { d.sprite(s, r, [o[0], o[1], r[2], r[3]], None); } }
    fn draw(&self, r: &RegisteredRecipe, slots: &[RecipeSlot], d: &mut dyn DrawContext, o: [f32; 2], _: [f32; 2], ticks: i32) {
        if let Some(c) = r.downcast_ref::<Card>() { for a in &c.art { paint(a, slots, d, o, ticks); } }
    }
    fn tooltip(&self, r: &RegisteredRecipe, slots: &[RecipeSlot], m: [f32; 2]) -> Vec<Text> {
        let Some(c) = r.downcast_ref::<Card>() else { return vec![] };
        let mut out: Vec<Text> = c.tips.iter().filter(|t| inside(t.0, m)).flat_map(|t| t.1.clone()).collect();
        for a in &c.art {
            let Art::Arrow(_, s, p, slot, times) = a else { continue };
            let i = slots.get(*slot).map_or(0, |s| s.display_index).min(times.len().saturating_sub(1));
            if let Some(t) = times.get(i).filter(|_| inside([p[0], p[1], s[2], s[3]], m) && !matches!(self.id, "alloy" | "entity_melting" | "severing")) {
                out.push(jei(if self.id.starts_with("casting") { "casting.time" } else { "melting.time" }, vec![seconds(*t, 20)]));
            }
        }
        out
    }
    /// La herramienta montada con las piezas que se están viendo.
    fn displayed_output(&self, r: &RegisteredRecipe, shown: &[RecipeSlot]) -> Option<(usize, Ing)> {
        let (out, parts, extra) = r.downcast_ref::<Card>()?.build.as_ref()?;
        let mut mats: Vec<String> = (0..*parts).map(|i| shown.get(i)?.ingredients.first()?.as_item().map(stack::materials)?.into_iter().next()).collect::<Option<_>>()?;
        mats.extend(extra.iter().cloned());
        let s = shown.get(*out)?.ingredients.first()?.as_item()?;
        Some((*out, Ing::Item(with_materials(s, &mats))))
    }
}
fn with_materials(s: &ItemStack, mats: &[String]) -> ItemStack {
    let mut s = s.clone();
    stack::set_custom(&mut s, |c| { c.insert("tc_materials".into(), mod_api::Tag::List(mats.iter().map(|m| nbt::s(m)).collect())); });
    s
}
fn kind(id: &str) -> RecipeTypeId { RecipeTypeId::new(if id.contains(':') { id.to_owned() } else { format!("tconstruct:{id}") }) }

// ------------------------------------------------------------- modificadores y materiales como ingredientes

struct Mods;
impl IngredientTypeHandler for Mods {
    fn ingredient_type_id(&self) -> IngredientTypeId { IngredientTypeId::new(MOD) }
    fn tooltip_lines(&self, i: &CustomIngredient) -> Vec<Text> {
        let id = short(&i.id);
        let mut v = vec![colored(jei("modifier_ingredient", vec![i.display_name.clone()]), modifier_color(id))];
        for k in ["flavor", "description"] { v.push(colored(tr(format!("modifier.tconstruct.{id}.{k}")), if k == "flavor" { 0xAAAAAA } else { 0x808080 })); }
        v
    }
    fn draw(&self, d: &mut dyn DrawContext, i: &CustomIngredient, at: [f32; 2], size: f32) {
        let r = [at[0], at[1], size, size];
        if let Some(l) = DATA.ui["icons"][&i.id].as_array() {
            let own: Vec<&str> = l.iter().filter_map(Value::as_str).filter(|s| s.starts_with("tconstruct:")).collect();
            let mut done = !own.is_empty();
            for s in own { d.sprite_whole(&s.replace("tconstruct:gui/", "tconstruct:"), r, None); }
            // las texturas de vanilla son objetos
            for s in i.data.as_ref().and_then(|d| d.downcast_ref::<Vec<ItemStack>>()).into_iter().flatten() { d.item_stack(s, at, size); done = true; }
            if done { return; }
        }
        d.sprite_whole("tconstruct:modifiers/default_pages", r, None);
        d.sprite_whole("tconstruct:modifiers/default_cover", r, Some(0xFF00_0000 | modifier_color(&i.id)));
    }
}
struct Mats;
fn material_tint(m: &str) -> u32 { DATA.render[short(m).split('#').next().unwrap_or("")]["color"].as_str().and_then(|c| u32::from_str_radix(c, 16).ok()).unwrap_or(0xFFFF_FFFF) }
impl IngredientTypeHandler for Mats {
    fn ingredient_type_id(&self) -> IngredientTypeId { IngredientTypeId::new(MAT) }
    fn tooltip_lines(&self, i: &CustomIngredient) -> Vec<Text> { vec![jei("material_ingredient", vec![i.display_name.clone()])] }
    fn draw(&self, d: &mut dyn DrawContext, i: &CustomIngredient, at: [f32; 2], size: f32) { d.sprite_whole("tconstruct:tinker_pattern/ingot", [at[0], at[1], size, size], Some(material_tint(&i.id))); }
}
fn full(id: &str) -> String { if id.contains(':') { id.to_owned() } else { format!("tconstruct:{id}") } }
fn material(m: &str) -> Ing { Ing::Custom(CustomIngredient { type_id: IngredientTypeId::new(MAT), id: full(m), display_name: material_name(m), mod_id: "tconstruct".into(), data: None }) }
static VANILLA_ICONS: OnceLock<HashMap<String, ItemKey>> = OnceLock::new();
fn modifier(id: &str) -> Ing {
    let keys = VANILLA_ICONS.get();
    let items: Vec<ItemStack> = DATA.ui["icons"][full(id)].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|s| keys?.get(s.strip_prefix("minecraft:item/")?).map(|k| ItemStack::of(*k))).collect();
    Ing::Custom(CustomIngredient { type_id: IngredientTypeId::new(MOD), id: full(id), display_name: modifier_name(id, 0.0), mod_id: "tconstruct".into(), data: Some(Arc::new(items)) })
}
/// Qué distingue a dos objetos con el mismo id.
struct Sub(u8);
impl SubtypeInterpreter for Sub {
    fn subtype_uid(&self, i: &Ing, cx: UidContext) -> Option<String> {
        let s = i.as_item()?;
        let c = stack::custom(s);
        let key = |k: &str| c.and_then(|c| nbt::Get::str(c, k));
        match self.0 {
            // las herramientas son la misma en las recetas, con los materiales que sean
            0 => (cx == UidContext::Ingredient).then(|| stack::materials(s).join(",")).filter(|s| !s.is_empty()),
            1 => stack::materials(s).into_iter().next(),
            2 => stack::fluids(c).first().map(|f| f.id.clone()),
            3 => key(crate::crystals::SLOT),
            _ => key(stack::CRYSTAL),
        }
    }
}

// ------------------------------------------------------------- de los datos del mod a las recetas

struct Make<'a> { host: &'a dyn Host, tags: HostTags<'a>, tools: RefCell<HashMap<String, Option<ItemStack>>>, members: RefCell<HashMap<String, Rc<Vec<String>>>>, out: Vec<(&'static str, String, Card)>, name: &'a dyn Fn(&str) -> String, burn: &'a dyn Fn(ItemKey) -> Option<i32>, mob: &'a dyn Fn(&str, &str) -> bool }
impl Make<'_> {
    fn key(&self, id: &str) -> Option<ItemKey> { self.host.item_key(&Identifier::parse(id).ok()?) }
    fn one(&self, id: &str) -> Option<ItemStack> { Some(ItemStack::of(self.key(id)?)) }
    fn tag(&self, tag: &str) -> Rc<Vec<String>> {
        if let Some(v) = self.members.borrow().get(tag) { return v.clone(); }
        let t = self.host.tags();
        let v: Vec<String> = Identifier::parse(tag).ok().and_then(|i| t.key(&i)).and_then(|k| match t.items(k.typed()) { TagMembers::Members(v) => Some(v.iter().filter_map(|k| k.id(self.host).map(str::to_owned)).collect()), _ => None }).unwrap_or_default();
        let v = Rc::new(v);
        self.members.borrow_mut().insert(tag.to_owned(), v.clone());
        v
    }
    /// Los objetos que valen para un ingrediente.
    fn ids(&self, ing: &Value) -> Vec<String> {
        if let Some(a) = ing.as_array() { let mut v: Vec<String> = vec![]; for i in a.iter().flat_map(|i| self.ids(i)) { if !v.contains(&i) { v.push(i); } } return v; }
        if let Some(i) = ing.get("ingredient") { return self.ids(i); }
        let fits = |i: &Value, id: &String| matches(i, &Item { id: id.clone(), count: 99, ..Default::default() }, &self.tags);
        match ing["type"].as_str().unwrap_or("") {
            "forge:intersection" => { let a = ing["children"].as_array().map_or(&[][..], |a| a); return a.first().map(|f| self.ids(f)).unwrap_or_default().into_iter().filter(|i| a[1..].iter().all(|c| fits(c, i))).collect(); }
            "forge:or" => return self.ids(if ing["values"].is_array() { &ing["values"] } else { &ing["children"] }),
            "forge:difference" => return self.ids(&ing["base"]).into_iter().filter(|i| !fits(&ing["subtracted"], i)).collect(),
            "mantle:fluid_container" => return self.ids(&ing["display"]),
            "tconstruct:no_container" if ing.get("match").is_some() => return self.ids(&ing["match"]),
            _ => {}
        }
        match (ing["item"].as_str(), ing["tag"].as_str()) { (Some(i), _) => self.key(i).map(|_| i.to_owned()).into_iter().collect(), (_, Some(t)) => self.tag(t).to_vec(), _ => vec![] }
    }
    fn part(&self, id: &str, m: &str) -> Option<ItemStack> { let mut s = self.one(id)?; stack::part(&mut s, &full(m)); Some(s) }
    /// La herramienta con materiales de muestra, sin sus componentes calculados.
    fn tool(&self, id: &str) -> Option<ItemStack> {
        self.tools.borrow_mut().entry(id.to_owned()).or_insert_with(|| {
            let slots = tool::material_slots(&DATA, short(id));
            let mats: Vec<String> = slots.iter().enumerate().map(|(i, (stat, _))| stack::pick(["iron", "cobalt", "manyullyn", "copper"][i % 4], stat)).collect();
            let s = self.one(id)?;
            Some(if DATA.tools.contains_key(short(id)) { with_materials(&s, &mats) } else { s })
        }).clone()
    }
    /// Lo que enseña un objeto: las piezas y las herramientas necesitan un material.
    fn shown(&self, id: &str) -> Option<ItemStack> {
        if DATA.tools.contains_key(short(id)) && id.starts_with("tconstruct:") { return self.tool(id); }
        let stat = if id.starts_with("tconstruct:") { tool::part_stat(id) } else { "" };
        if !stat.is_empty() && crate::PARTS.contains(&short(id)) { return self.part(id, &stack::pick("iron", stat)); }
        self.one(id)
    }
    fn stacks(&self, ing: &Value) -> Vec<ItemStack> {
        if let Some(a) = ing.as_array() { return a.iter().flat_map(|i| self.stacks(i)).collect(); }
        let n = needed(ing);
        let sized = |mut s: ItemStack| { let _ = s.set_count(n); s };
        if let Some(i) = ing.get("ingredient") { return self.stacks(i).into_iter().map(sized).collect(); }
        if ing["type"] == "tconstruct:material" {
            return self.ids(&serde_json::json!({ "item": ing["item"], "tag": ing["tag"] })).iter().flat_map(|id| self.materials_of(id).into_iter().filter(|m| material_predicate(&ing["material"], m)).filter_map(|m| self.part(id, &m)).collect::<Vec<_>>()).collect();
        }
        self.ids(ing).iter().filter_map(|i| self.shown(i)).map(sized).collect()
    }
    fn items(&self, ing: &Value) -> Vec<Ing> { self.stacks(ing).into_iter().map(Ing::Item).collect() }
    /// Materiales con los que se puede hacer esa pieza.
    fn materials_of(&self, part: &str) -> Vec<String> {
        let stat = tool::part_stat(part);
        let mut l: Vec<(i64, i64, String)> = DATA.materials.iter().filter(|(m, v)| v["def"]["hidden"] != true && DATA.stats(m, stat).is_some()).map(|(m, v)| (v["def"]["tier"].as_i64().unwrap_or(0), v["def"]["sortOrder"].as_i64().unwrap_or(0), full(m))).collect();
        l.sort();
        l.into_iter().map(|e| e.2).collect()
    }
    fn result(&self, v: &Value) -> Vec<Ing> {
        let Some((_, _, n)) = output(v) else { return vec![] };
        let Some(s) = tables::output_stack(self.host, v, n) else { return vec![] };
        let id = s.item().id(self.host).unwrap_or("").to_owned();
        let Some(mut s) = self.shown(&id) else { return vec![] };
        let _ = s.set_count(n);
        vec![Ing::Item(s)]
    }
    fn fluid(&self, id: &str, n: i64) -> Option<Ing> { Some(Ing::Fluid(FluidStack::new(self.host.fluid_key(id)?, n as _))) }
    /// Los líquidos que valen; los que corren no cuentan.
    fn liquids(&self, v: &Value) -> Vec<Ing> {
        let n = v["amount"].as_i64().unwrap_or(0);
        if let Some(a) = v.as_array() { return a.iter().flat_map(|v| self.liquids(v)).collect(); }
        if let Some(f) = v["fluid"].as_str() { return self.fluid(f, n).into_iter().collect(); }
        let t = self.host.tags();
        let Some(k) = v["tag"].as_str().and_then(|t| Identifier::parse(t).ok()).and_then(|i| t.key(&i)) else { return vec![] };
        match t.fluids(k.typed()) { TagMembers::Members(v) => v.iter().filter(|k| k.id(self.host).is_some_and(|i| !short(i).starts_with("flowing_") && !i.ends_with("_flowing"))).filter_map(|k| self.fluid(k.id(self.host)?, n)).collect(), _ => vec![] }
    }
    /// El líquido que sale: uno solo.
    fn poured(&self, v: &Value) -> Vec<Ing> { self.liquids(v).into_iter().take(1).collect() }
    fn add(&mut self, cat: &'static str, id: String, card: Card) {
        // sin entrada o sin salida es la compatibilidad con un mod que no está
        if card.slots.iter().any(|s| matches!(s.role, Role::Input | Role::Output) && s.ingredients.is_empty() && s.slot_name.is_none()) { return; }
        self.out.push((cat, id, card));
    }

    // ---- fundición

    fn cast(&mut self, id: String, table: bool, cast: Vec<Ing>, consumed: bool, fluid: Vec<Ing>, out: Vec<Ing>, times: Vec<i64>) {
        let mut c = Card::default();
        let i = if cast.is_empty() { None } else {
            let i = c.bare(if consumed { Role::Input } else { Role::Catalyst }, [38, 19, 16, 16], cast);
            c.sheet(CAST, if consumed { [141.0, 32.0, 13.0, 11.0] } else { [141.0, 43.0, 13.0, 11.0] }, [63.0, 39.0]);
            c.tips.push(([63.0, 39.0, 13.0, 11.0], vec![jei(if consumed { "casting.cast_consumed" } else { "casting.cast_kept" }, vec![])]));
            Some(i)
        };
        let f = c.bare(Role::Input, [3, 3, 32, 32], fluid);
        let o = c.bare(Role::Output, [93, 18, 16, 16], out);
        c.link(&[o, f, i.unwrap_or(f)]);
        c.sheet(CAST, if table { [117.0, 0.0, 16.0, 16.0] } else { [117.0, 16.0, 16.0, 16.0] }, [38.0, 35.0]);
        c.art.push(Art::Tank(vec![f], [3.0, 3.0, 32.0, 32.0], 810, (CAST, [3.0, 3.0, 32.0, 32.0]), Some([133.0, 0.0, 32.0, 32.0])));
        // el chorro del grifo
        let h = if i.is_some() { 11.0 } else { 27.0 };
        c.art.push(Art::Tank(vec![f], [43.0, 8.0, 6.0, h], 1, (CAST, [43.0, 8.0, 6.0, h]), None));
        c.art.push(Art::Arrow(CAST, [117.0, 32.0, 24.0, 17.0], [58.0, 18.0], f, times));
        self.add(if table { "casting_table" } else { "casting_basin" }, id, c);
    }
    fn casting(&mut self) {
        for (k, table) in [("casting_table", true), ("casting_basin", false), ("retextured_casting_basin", false)] {
            for (id, r) in recipes::list(k) {
                let cast = self.items(&r["cast"]);
                if r.get("cast").is_some() && cast.is_empty() { continue; }
                let (f, o) = (self.liquids(&r["fluid"]), self.result(&r["result"]));
                self.cast(full(id), table, cast, r["cast_consumed"] == true, f, o, vec![r["cooling_time"].as_i64().unwrap_or(20)]);
            }
        }
        for (id, r) in recipes::list("table_duplication") {
            let cast = self.items(&r["cast"]);
            let f = self.liquids(&r["fluid"]);
            self.cast(full(id), true, cast.clone(), false, f, cast, vec![r["cooling_time"].as_i64().unwrap_or(20)]);
        }
        const POTIONS: [&str; 12] = ["swiftness", "healing", "strength", "regeneration", "fire_resistance", "night_vision", "invisibility", "leaping", "water_breathing", "poison", "harming", "slow_falling"];
        for (id, r) in recipes::list("casting_table_potion") {
            let out = POTIONS.iter().filter_map(|p| { let mut s = self.one(r["result"].as_str()?)?; stack::set_potion(&mut s, &format!("minecraft:{p}")); Some(Ing::Item(s)) }).collect();
            let (cast, f) = (self.items(&r["bottle"]), self.poured(&r["fluid"]));
            self.cast(full(id), true, cast, true, f, out, vec![r["cooling_time"].as_i64().unwrap_or(5)]);
        }
        // recipientes: uno por líquido
        for (k, table) in [("table_filling", true), ("basin_filling", false)] {
            for (id, r) in recipes::list(k) {
                let (Some(base), n) = (r["container"].as_str().and_then(|c| self.one(c)), r["fluid_amount"].as_i64().unwrap_or(1)) else { continue };
                let what = stack::item(self.host, &base).unwrap_or_default();
                let (mut f, mut o) = (vec![], vec![]);
                for l in ["minecraft:water".to_owned(), "minecraft:lava".into()].into_iter().chain(DATA.fluids.keys().map(|k| full(k))) {
                    let one = Fluid::new(&l, n);
                    let Some((_, v)) = smeltery::fill_item(&what, &one, &self.tags) else { continue };
                    if let (Some(a), Some(b)) = (self.fluid(&l, n), stack::vessel(self.host, &base, &v, &one)) { f.push(a); o.push(Ing::Item(b)); }
                }
                self.cast(full(id), table, vec![Ing::Item(base)], true, f, o, vec![5]);
            }
        }
        // piezas: un líquido por material; los compuestos bañan otra pieza
        let poured: Vec<&Value> = recipes::list("material_fluid").map(|e| e.1).collect();
        for (k, table) in [("table_casting_material", true), ("table_casting_composite", true), ("table_tool_casting", true), ("basin_tool_casting", false)] {
            for (id, r) in recipes::list(k) {
                let part = r["result"].as_str().or(r["result"]["item"].as_str()).unwrap_or("").to_owned();
                let cost = r["item_cost"].as_i64().unwrap_or(1);
                let is_tool = DATA.tools.contains_key(short(&part));
                let slots = tool::material_slots(&DATA, short(&part));
                let extra: Vec<String> = r["extra_materials"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
                let first = r["cast_purpose"] == "first_material";
                let cast_part = r["cast"]["item"].as_str().unwrap_or("").to_owned();
                // el metal es el segundo material si el primero lo pone la pieza que se baña
                let stat = if is_tool { slots.get(usize::from(first)).map_or("", |s| s.0.as_str()) } else { tool::part_stat(&part) };
                let (mut c, mut f, mut o, mut t) = (vec![], vec![], vec![], vec![]);
                let fixed = self.items(&r["cast"]);
                for m in &poured {
                    let (Some(to), from) = (m["output"].as_str(), m["input"].as_str()) else { continue };
                    if from.is_some() != (k == "table_casting_composite") || DATA.stats(to, stat).is_none() || DATA.material(to).is_none_or(|v| v["def"]["hidden"] == true) { continue; }
                    let amount = m["fluid"]["amount"].as_i64().unwrap_or(1) * cost;
                    let Some(l) = self.liquids(&m["fluid"]).into_iter().next().and_then(|i| Some(FluidStack::new(self.host.fluid_key(&jei_api_id(self.host, i.as_fluid()?))?, amount as _))) else { continue };
                    let made = if is_tool {
                        let mut mats = vec![];
                        if first { let s = tool::part_stat(&cast_part); mats.push(stack::pick("wood", s)); }
                        mats.push(full(to));
                        mats.extend(extra.iter().cloned());
                        if !extra.is_empty() && slots.len() == mats.len() && r["fluid_swapping"] == false { mats.rotate_right(extra.len()); }
                        if mats.iter().zip(&slots).any(|(m, s)| DATA.stats(m, &s.0).is_none()) { mats = slots.iter().map(|s| if DATA.stats(to, &s.0).is_some() { full(to) } else { extra.first().cloned().unwrap_or_else(|| stack::pick("wood", &s.0)) }).collect(); }
                        self.one(&part).map(|s| with_materials(&s, &mats))
                    } else { self.part(&part, to) };
                    let Some(made) = made else { continue };
                    if let Some(from) = from { match self.part(&part, from) { Some(s) => c.push(Ing::Item(s)), None => continue } }
                    f.push(Ing::Fluid(l));
                    o.push(Ing::Item(made));
                    t.push(time_for(m["temperature"].as_i64().unwrap_or(0), amount));
                }
                if o.is_empty() { continue; }
                let consumed = r["cast_consumed"] == true || is_tool || k == "table_casting_composite";
                if c.is_empty() { c = fixed; if c.is_empty() && r.get("cast").is_some() { continue; } }
                self.cast(full(id), table, c, consumed, f, o, t);
            }
        }
        for (id, r) in recipes::list("molding_table") {
            let mut c = Card::default();
            let pattern = self.items(&r["pattern"]);
            let has = r.get("pattern").is_some();
            if has && pattern.is_empty() { continue; }
            c.sheet(CAST, [117.0, 0.0, 16.0, 16.0], [3.0, 40.0]);
            c.sheet(CAST, [117.0, 32.0, 24.0, 17.0], [24.0, 23.0]);
            let m = self.items(&r["material"]);
            let used = r["pattern_consumed"] == true;
            c.bare(Role::Input, [3, 24, 16, 16], m);
            if has {
                c.sheet(CAST, [117.0, 0.0, 16.0, 16.0], [51.0, 40.0]);
                c.bare(if used { Role::Input } else { Role::Catalyst }, [3, 1, 16, 16], pattern.clone());
                if !used { let i = c.bare(Role::RenderOnly, [51, 8, 16, 16], pattern); c.links.push(vec![1, i]); }
            }
            let o = self.result(&r["result"]);
            c.bare(Role::Output, [51, 24, 16, 16], o);
            self.add("molding", full(id), c);
        }
    }
    /// Una receta de fundir en la fundición o el fundidor, y la misma en la refinería con lo que sale de más.
    fn melting(&mut self, id: String, input: Vec<Ing>, fluid: Vec<Ing>, more: Vec<Ing>, temp: i64, times: Vec<i64>, ore: bool) {
        for foundry in [false, true] {
            let mut c = Card::default();
            let i = c.bare(Role::Input, [24, 18, 16, 16], input.clone());
            let solid = temp <= 800;
            let h = if solid { 15.0 } else { 32.0 };
            let fuels: Vec<Ing> = recipes::list("melting_fuel").filter(|(_, r)| r["temperature"].as_i64().unwrap_or(0) >= temp && r.get("fluid").is_some()).flat_map(|(_, r)| self.liquids(&r["fluid"])).collect();
            let mut l = vec![c.bare(Role::Output, [96, 4, 32, 32], fluid.clone())];
            if foundry && !more.is_empty() {
                for m in &more { l.push(c.bare(Role::Output, [96, 4, 32, 32], vec![m.clone()])); }
                let each = 32 / l.len() as i32;
                for (n, s) in l.iter().enumerate() { let s = &mut c.slots[*s]; (s.x, s.width) = (96 + each * n as i32, each); }
            }
            for (n, s) in l.iter().enumerate() {
                let w = 32.0 / l.len() as f32;
                let r = [96.0 + w.floor() * n as f32, 4.0, w.floor(), 32.0];
                c.art.push(Art::Tank(vec![*s], r, 810, (MELT, r), Some([132.0 + r[0] - 96.0, 0.0, r[2], 32.0])));
            }
            if fluid.len() > 1 { c.link(&[l[0], i]); }
            let f = c.bare(Role::RenderOnly, [4, 4, 12, h as i32], fuels);
            c.art.push(Art::Tank(vec![f], [4.0, 4.0, 12.0, h], 50, (MELT, [4.0, 4.0, 12.0, h]), None));
            if solid {
                let l = self.solid().into_iter().map(Ing::Item).collect();
                let s = c.bare(Role::RenderOnly, [2, 22, 16, 16], l);
                c.sheet(MELT, [164.0, 0.0, 18.0, 20.0], [1.0, 19.0]);
                c.art.push(Art::Again(s));
            }
            c.art.push(Art::Arrow(MELT, [150.0, 41.0, 24.0, 17.0], [56.0, 18.0], i, times.iter().map(|t| t * 4).collect()));
            if ore {
                c.sheet(MELT, [132.0, 32.0, 8.0, 8.0], [85.0, 28.0]);
                c.tips.push(([85.0, 28.0, 8.0, 8.0], vec![jei("melting.ore", vec![])]));
            }
            c.text(jei("temperature", vec![lit(temp)]), [0.0, 3.0], Side::Center(113.0), GRAY);
            self.add(if foundry { "foundry" } else { "melting" }, id.clone(), c);
        }
    }
    fn solid(&self) -> Vec<ItemStack> { ["coal", "charcoal", "coal_block", "blaze_rod", "oak_planks", "oak_log", "stick", "dried_kelp_block"].iter().filter_map(|i| self.one(&format!("minecraft:{i}"))).collect() }
    fn smelting(&mut self) {
        for k in ["melting", "ore_melting", "damagable_melting"] {
            for (id, r) in recipes::list(k) {
                let (i, f) = (self.items(&r["ingredient"]), self.poured(&r["result"]));
                let more = r["byproducts"].as_array().into_iter().flatten().filter_map(|b| self.poured(b).into_iter().next()).collect();
                self.melting(full(id), i, f, more, r["temperature"].as_i64().unwrap_or(0), vec![r["time"].as_i64().unwrap_or(10)], k == "ore_melting");
            }
        }
        let mut parts: BTreeMap<String, i64> = BTreeMap::new();
        for (_, r) in recipes::list("table_casting_material") { if let Some(p) = r["result"].as_str().filter(|p| !DATA.tools.contains_key(short(p))) { parts.entry(p.to_owned()).or_insert(r["item_cost"].as_i64().unwrap_or(1)); } }
        for (id, r) in recipes::list("material_melting") {
            let (m, temp) = (r["input"].as_str().unwrap_or(""), r["temperature"].as_i64().unwrap_or(0));
            let (mut i, mut f, mut t) = (vec![], vec![], vec![]);
            for (p, cost) in &parts {
                if DATA.stats(m, tool::part_stat(p)).is_none() { continue; }
                let mut v = r["result"].clone();
                let n = v["amount"].as_i64().unwrap_or(1) * cost;
                v["amount"] = n.into();
                if let (Some(s), Some(l)) = (self.part(p, m), self.poured(&v).pop()) { i.push(Ing::Item(s)); f.push(l); t.push(time_for(temp, n)); }
            }
            self.melting(full(id), i, f, vec![], temp, t, false);
        }
        for (id, r) in recipes::list("melting_fuel") {
            let mut c = Card::default();
            let (t, rate) = (r["temperature"].as_i64().unwrap_or(0), r["rate"].as_i64().unwrap_or(10));
            let (title, last) = if r.get("fluid").is_some() {
                let l = self.liquids(&r["fluid"]);
                let names = l.iter().filter_map(|i| i.as_fluid()).map(|f| Text::literal((self.name)(&jei_api_id(self.host, f)))).collect();
                let n = r["fluid"]["amount"].as_i64().unwrap_or(0);
                let s = c.bare(Role::Input, [4, 4, 12, 32], l);
                c.art.push(Art::Tank(vec![s], [4.0, 4.0, 12.0, 32.0], n, (MELT, [4.0, 4.0, 12.0, 32.0]), None));
                c.art.insert(0, Art::Sheet(MELT, [3.0, 3.0, 14.0, 34.0], [3.0, 3.0], 0xFFFF_FFFF));
                (names, vec![jei("fuel.duration.liquid", vec![seconds(r["duration"].as_i64().unwrap_or(0), 5), lit(n)])])
            } else {
                let l = self.solid();
                let last = l.iter().map(|s| jei("fuel.duration.solid", vec![seconds(i64::from((self.burn)(s.item()).unwrap_or(0)) / 4, 5)])).collect();
                c.slot(Role::Input, 2, 12, l.into_iter().map(Ing::Item).collect());
                (vec![jei("fuel.solid", vec![])], last)
            };
            c.art.push(Art::Texts(title, 0, [21.0, 0.0], Side::Left, 0xFFFF_FFFF, true));
            c.text(jei("temperature", vec![lit(t)]), [21.0, 11.0], Side::Left, GRAY);
            c.text(jei("melting.multiplier", vec![lit(rate as f32 / 10.0)]), [21.0, 21.0], Side::Left, GRAY);
            c.text(jei("fuel.duration.lasts", vec![]), [21.0, 31.0], Side::Left, GRAY);
            c.art.push(Art::Texts(last, 0, [21.0, 31.0], Side::Right(105.0), GRAY, false));
            self.add("fuel", full(id), c);
        }
        for (id, r) in recipes::list("alloy") {
            let ins: Vec<&Value> = r["inputs"].as_array().into_iter().flatten().collect();
            let mut c = Card::default();
            let temp = r["temperature"].as_i64().unwrap_or(0);
            let cap = ins.iter().chain([&&r["result"]]).filter_map(|v| v["amount"].as_i64()).max().unwrap_or(1);
            let w = 48 / ins.len().max(1) as i32;
            for (n, v) in ins.iter().enumerate() {
                let x = 19 + n as i32 * w;
                let w = if n + 1 == ins.len() { 67 - x } else { w };
                let l = self.liquids(v);
                let s = c.bare(if v["catalyst"] == true { Role::Catalyst } else { Role::Input }, [x, 11, w, 32], l);
                if v["catalyst"] == true { c.tip(s, jei("alloy.catalyst", vec![])); }
                let b = [x as f32, 11.0, w as f32, 32.0];
                c.art.push(Art::Tank(vec![s], b, cap, (ALLOY, b), None));
            }
            let l = self.poured(&r["result"]);
            let s = c.bare(Role::Output, [137, 11, 16, 32], l);
            c.art.push(Art::Tank(vec![s], [137.0, 11.0, 16.0, 32.0], cap, (ALLOY, [137.0, 11.0, 16.0, 32.0]), None));
            self.heat(&mut c, temp, [94, 43], ALLOY, [172.0, 17.0, 16.0, 16.0]);
            c.art.push(Art::Arrow(ALLOY, [172.0, 0.0, 24.0, 17.0], [90.0, 21.0], 0, vec![200]));
            c.text(jei("temperature", vec![lit(temp)]), [33.0, 5.0], Side::Center(139.0), GRAY);
            self.add("alloy", full(id), c);
        }
        for (id, r) in recipes::list("entity_melting") {
            let mut c = Card::default();
            self.creature(&mut c, &r["entity"], [19.0, 11.0]);
            let l = self.poured(&r["result"]);
            let s = c.bare(Role::Output, [115, 11, 16, 32], l);
            c.art.push(Art::Tank(vec![s], [115.0, 11.0, 16.0, 32.0], 180, (MELT, [115.0, 52.0, 16.0, 32.0]), None));
            self.heat(&mut c, 1, [75, 43], MELT, [150.0, 74.0, 16.0, 16.0]);
            c.art.push(Art::Arrow(MELT, [150.0, 41.0, 24.0, 17.0], [71.0, 21.0], 0, vec![200]));
            let hearts = r["damage"].as_f64().unwrap_or(2.0) / 2.0;
            c.text(lit(hearts), [0.0, 8.0], Side::Right(84.0), 0xFFFF_0000);
            c.tips.push(([60.0, 4.0, 40.0, 14.0], vec![if hearts == 1.0 { jei("entity_melting.per_heart", vec![]) } else { jei("entity_melting.per_hearts", vec![lit(hearts)]) }]));
            self.add("entity_melting", full(id), c);
        }
        for k in ["severing", "ageable_severing", "mooshroom_demushrooming", "player_beheading", "sheep_shearing", "snow_golem_beheading"] {
            for (id, r) in recipes::list(k) {
                let is = |e: &str, i: &str, n: u32| (serde_json::json!({ "type": format!("minecraft:{e}") }), serde_json::json!({ "item": format!("minecraft:{i}"), "count": n }));
                let (who, out) = match k {
                    "ageable_severing" => (r["entity"].clone(), r["adult_result"].clone()),
                    "mooshroom_demushrooming" => is("mooshroom", "red_mushroom", 5),
                    "player_beheading" => is("player", "player_head", 1),
                    "sheep_shearing" => is("sheep", "white_wool", 2),
                    "snow_golem_beheading" => is("snow_golem", "carved_pumpkin", 1),
                    _ => (r["entity"].clone(), r["result"].clone()),
                };
                let mut c = Card::default();
                self.creature(&mut c, &who, [3.0, 3.0]);
                c.art.push(Art::Plain([42.0, 10.0]));
                let o = self.result(&out);
                c.out(76, 11, o);
                self.add("severing", full(id), c);
            }
        }
    }
    fn heat(&self, c: &mut Card, temp: i64, at: [i32; 2], sheet: &'static str, marks: Rect) {
        let l = recipes::list("melting_fuel").filter(|(_, r)| r["temperature"].as_i64().unwrap_or(0) >= temp && r.get("fluid").is_some()).flat_map(|(_, r)| self.liquids(&r["fluid"])).collect();
        c.bare(Role::RenderOnly, [at[0], at[1], 16, 16], l);
        c.sheet(sheet, marks, [at[0] as f32, at[1] as f32]);
    }
    /// La criatura y su huevo, que es por donde se la busca.
    fn creature(&self, c: &mut Card, e: &Value, at: [f32; 2]) {
        let l: Vec<String> = MOBS.iter().map(|m| if m.contains(':') { (*m).to_owned() } else { format!("minecraft:{m}") }).filter(|m| hit(e, m, self.mob)).collect();
        let eggs: Vec<Ing> = l.iter().filter_map(|m| self.one(&format!("{m}_spawn_egg"))).map(Ing::Item).collect();
        if !eggs.is_empty() { c.hidden.push((Role::Input, eggs)); }
        c.art.push(Art::Mob(l, [at[0], at[1], 32.0, 32.0]));
    }

    // ---- mesas

    const IN: [[i32; 2]; 5] = [[3, 33], [25, 15], [47, 33], [43, 58], [7, 58]];
    fn station(&self, inputs: Vec<Vec<Ing>>, tools: Vec<Ing>, out: Vec<Ing>, made: bool) -> (Card, usize, usize) {
        let mut c = Card::default();
        for (i, p) in Self::IN.iter().enumerate() {
            let l = inputs.get(i).cloned().unwrap_or_default();
            let none = l.is_empty();
            let s = c.slot(Role::Input, p[0], p[1], l);
            c.slots[s].set_slot_name(format!("input_{i}"));
            if none { c.sheet(TIN, [144.0 + i as f32 * 16.0, 0.0, 16.0, 16.0], [p[0] as f32, p[1] as f32]); }
        }
        let t = c.slot(if made { Role::Input } else { Role::Catalyst }, 25, 38, tools);
        let o = c.slot(if made { Role::Output } else { Role::RenderOnly }, 105, 34, out);
        c.slots[o].set_output_background();
        c.link(&[o, t]);
        c.art.push(Art::Plain([71.0, 33.0]));
        (c, t, o)
    }
    fn change(&self, s: &ItemStack, f: &dyn Fn(&mut Tool)) -> Option<ItemStack> {
        let id = s.item().id(self.host)?;
        let mut t = stack::read(id, s)?;
        f(&mut t);
        let mut s = s.clone();
        stack::set_custom(&mut s, |c| stack::put(c, &t));
        Some(s)
    }
    fn modifiers(&mut self) {
        for k in ["modifier", "swappable_modifier", "multilevel_modifier", "incremental_modifier", "multilevel_incremental_modifier"] {
            for (rid, r) in recipes::list(k) {
                let id = r["result"].as_str().or(r["result"]["name"].as_str()).unwrap_or("").to_owned();
                let steps = k.ends_with("incremental_modifier");
                let value = r["result"]["value"].as_str().map(str::to_owned);
                let inputs: Vec<Vec<Ing>> = if steps {
                    // lo que hace falta para un nivel, repartido en montones
                    let l = self.stacks(&r["input"]);
                    let mut left = r["needed_per_level"].as_i64().unwrap_or(1); let per = r["amount_per_item"].as_i64().unwrap_or(1).max(1); left = (left + per - 1) / per;
                    let max = l.first().and_then(|s| self.host.item_default_component(s.item(), "minecraft:max_stack_size").as_ref().and_then(nbt::num)).map_or(64, |n| n as i64).max(1);
                    let mut v = vec![];
                    while left > 0 && v.len() < 5 { let n = left.min(max); left -= n; v.push(l.iter().map(|s| { let mut s = s.clone(); let _ = s.set_count(n as u32); Ing::Item(s) }).collect()); }
                    v
                } else { r["inputs"].as_array().into_iter().flatten().map(|i| self.items(i)).collect() };
                if inputs.is_empty() || inputs.iter().any(Vec::is_empty) { continue; }
                let tools: Vec<ItemStack> = self.ids(&r["tools"]).iter().filter_map(|i| self.tool(i)).collect();
                if tools.is_empty() { continue; }
                let levels: Vec<(&Value, &Value)> = r["levels"].as_array().map_or_else(|| vec![(&r["level"], &r["slots"])], |a| a.iter().map(|l| (&l["level"], &l["slots"])).collect());
                for (n, (level, slots)) in levels.iter().enumerate() {
                    let (min, max) = if level.is_number() { (level.as_i64().unwrap_or(1), level.as_i64()) } else { (level["min"].as_i64().unwrap_or(1), level["max"].as_i64()) };
                    let out = tools.iter().filter_map(|s| self.change(s, &|t| { t.upgrades = vec![(id.clone(), min as f32)]; if let Some(v) = &value { t.data.insert(id.clone(), v.clone()); } })).map(Ing::Item).collect();
                    let (mut c, _, _) = self.station(inputs.clone(), tools.iter().cloned().map(Ing::Item).collect(), out, false);
                    c.hidden.push((Role::Output, crate::crystals::crystal(self.host, &id, 1).map(Ing::Item).into_iter().collect()));
                    let s = c.bare(Role::Output, [2, 1, 16, 16], vec![modifier(&id)]);
                    let _ = s;
                    let name = match &value { Some(v) => Text::literal("").append(modifier_name(&id, 0.0)).append(Text::literal(": ")).append(if r["variant_formatter"].as_str().is_some_and(|f| f.contains("material")) { material_name(v) } else { tr(format!("modifier.tconstruct.{}.{}", short(&id), short(v).replace('/', "."))) }), None => modifier_name(&id, 0.0) };
                    c.art.push(Art::Text(name, [21.0, 4.0], Side::Left, 0xFF00_0000 | modifier_color(&id), true));
                    let l = match (min, *max.iter().next().unwrap_or(&i64::MAX)) {
                        (1, i64::MAX) => None,
                        (1, b) => Some(jei("modifiers.level.max", vec![lit(b)])),
                        (a, i64::MAX) => Some(jei("modifiers.level.min", vec![lit(a)])),
                        (a, b) if a == b => Some(jei("modifiers.level.exact", vec![lit(a)])),
                        (a, b) => Some(jei("modifiers.level.range", vec![lit(a), lit(b)])),
                    };
                    if let Some(l) = l { c.text(l, [43.0, 16.0], Side::Center(85.0), GRAY); }
                    if steps { c.sheet(TIN, [128.0, 33.0, 16.0, 16.0], [83.0, 59.0]); c.tips.push(([83.0, 59.0, 16.0, 16.0], vec![jei("modifiers.incremental", vec![])])); }
                    let need = slots.as_object().and_then(|o| o.iter().next()).and_then(|(k, n)| Some((k.clone(), n.as_u64()? as u32)));
                    let s = match &need { Some((k, n)) => crate::crystals::slot(self.host, k).map(|mut s| { let _ = s.set_count(*n); s }), None => crate::crystals::slot(self.host, "slotless") };
                    if let Some(s) = s {
                        let i = c.bare(Role::RenderOnly, [106, 58, 16, 16], vec![Ing::Item(s)]);
                        let t = match &need { Some((k, n)) => { let name = tr(format!("stat.tconstruct.slot.display.{k}")); if *n == 1 { jei("modifiers.slot", vec![name]) } else { jei("modifiers.slots", vec![lit(n), name]) } } None => jei("modifiers.free", vec![]) };
                        c.tip(i, t);
                    }
                    self.add("modifiers", if n == 0 { full(rid) } else { format!("{}/level_{}", full(rid), n + 1) }, c);
                }
            }
        }
    }
    fn building(&mut self) {
        for (rid, r) in recipes::list("tool_building") {
            let id = r["result"].as_str().unwrap_or("").to_owned();
            let parts: Vec<&str> = r["parts_override"].as_array().map_or_else(|| tool_parts(&id), |a| a.iter().filter_map(Value::as_str).collect());
            let extra = r["extra_requirements"].as_array().map_or(&[][..], |a| a);
            let stats = tool::material_slots(&DATA, short(&id));
            let layout = r["slot_layout"].as_str().map(short).and_then(|l| DATA.layouts.get(l)).or_else(|| DATA.layouts.get(short(&id))).or_else(|| DATA.layouts.get("tinker_station"));
            let spots: Vec<[i32; 2]> = layout.and_then(|l| l["input_slots"].as_array()).into_iter().flatten().map(|s| [s["x"].as_i64().unwrap_or(0) as i32 - 6, s["y"].as_i64().unwrap_or(0) as i32 - 15]).collect();
            if spots.len() < parts.len() + extra.len() { continue; }
            let mut c = Card::default();
            let Some(sample) = self.tool(&id) else { continue };
            c.art.push(Art::Big(sample.clone(), [5.0, 6.5], 3.7));
            c.art.push(Art::Sheet(TIN, [122.0, 77.0, 70.0, 60.0], [5.0, 6.0], 0xD1FF_FFFF));
            for p in &spots { for (src, a) in [([144.0, 59.0, 18.0, 18.0], 0x47FF_FFFF), ([162.0, 59.0, 18.0, 18.0], 0xFFFF_FFFF)] { c.art.push(Art::Sheet(TIN, src, [p[0] as f32 - 1.0, p[1] as f32 - 1.0], a)); } }
            for (i, p) in spots.iter().enumerate() {
                let l = match (parts.get(i), extra.get(i.wrapping_sub(parts.len()))) {
                    (Some(p), _) => self.materials_of(p).into_iter().filter(|m| stats.get(i).is_none_or(|(s, _)| DATA.stats(m, s).is_some())).filter_map(|m| self.part(p, &m)).map(Ing::Item).collect(),
                    (_, Some(e)) => self.items(e),
                    _ => vec![],
                };
                if i < parts.len() + extra.len() { c.bare(Role::Input, [p[0], p[1], 16, 16], l); }
            }
            let mut s = sample;
            let _ = s.set_count(r["result_count"].as_u64().unwrap_or(1) as u32);
            let o = c.out(108, 23, vec![Ing::Item(s)]);
            if !parts.is_empty() { c.build = Some((o, parts.len(), r["extra_materials"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect())); }
            for i in 0..parts.len() + extra.len() { c.art.push(Art::Again(i)); }
            c.art.push(Art::Plain([74.0, 22.0]));
            if parts.len() + extra.len() > 3 { c.sheet(TIN, [128.0, 61.0, 16.0, 16.0], [76.0, 44.0]); c.tips.push(([76.0, 44.0, 16.0, 16.0], vec![jei("tinkering.tool_building.anvil", vec![])])); }
            self.add("tool_building", full(rid), c);
        }
    }
    fn titled(&mut self, id: String, title: Text, inputs: Vec<Vec<Ing>>, tools: Vec<ItemStack>, out: Vec<ItemStack>) {
        if tools.is_empty() || out.is_empty() || inputs.iter().any(Vec::is_empty) { return; }
        let (mut c, _, _) = self.station(inputs, tools.into_iter().map(Ing::Item).collect(), out.into_iter().map(Ing::Item).collect(), true);
        c.art.push(Art::Text(title, [3.0, 3.0], Side::Left, 0xFFFF_FFFF, true));
        self.add("tool_tinkering", id, c);
    }
    fn tinkering(&mut self) {
        for (id, r) in recipes::list("overslime_modifier") {
            let tools: Vec<ItemStack> = self.ids(&r["tools"]).iter().filter_map(|i| self.tool(i)).collect();
            let n = r["restore_amount"].as_i64().unwrap_or(1).to_string();
            let out = tools.iter().filter_map(|s| self.change(s, &|t| { t.upgrades = vec![("tconstruct:overslime".into(), 1.0)]; t.data.insert("tconstruct:overslime".into(), n.clone()); })).collect();
            let i = self.items(&r["ingredient"]);
            self.titled(full(id), Text::literal("").append(modifier_name("tconstruct:overslime", 0.0)).append(Text::literal(format!(" +{n}"))), vec![i], tools, out);
        }
        for (id, r) in recipes::list("fixed_material_swapping") {
            let (at, m) = (r["index"].as_u64().unwrap_or(0) as usize, r["material"].as_str().unwrap_or("").to_owned());
            let tools: Vec<ItemStack> = self.ids(&r["tools"]).iter().filter_map(|i| self.tool(i)).collect();
            let out = tools.iter().filter_map(|s| self.change(s, &|t| if let Some(x) = t.materials.get_mut(at) { *x = m.clone(); })).collect();
            let i = self.items(&r["ingredient"]);
            self.titled(full(id), material_name(&m), vec![i], tools, out);
        }
        // cosméticos: tinte, adorno y estandarte
        let tag = |t: &str| serde_json::json!({ "tag": format!("tconstruct:modifiable/{t}") });
        let kinds = |me: &Self, t: &str| -> Vec<ItemStack> { me.ids(&tag(t)).iter().filter_map(|i| me.tool(i)).collect() };
        let with = |me: &Self, tools: &[ItemStack], id: &str, data: &[(String, String)]| -> Vec<ItemStack> { tools.iter().filter_map(|s| me.change(s, &|t| { t.upgrades = vec![(id.to_owned(), 1.0)]; t.data.extend(data.iter().cloned()); })).collect() };
        let label = |id: &str, data: &[(String, String)]| crate::tooltip::modifier_label(id, 1.0, &data.iter().cloned().collect());
        let (dye, trim, flag) = (kinds(self, "dyeable"), kinds(self, "armor/trim"), kinds(self, "banner"));
        for (n, c) in recipes::DYES {
            let Some(i) = self.one(&format!("minecraft:{n}_dye")) else { continue };
            let data = [(recipes::DYED.to_owned(), c.to_string())];
            self.titled(format!("tconstruct:dyeing/{n}"), label(recipes::DYED, &data), vec![vec![Ing::Item(i)]], dye.clone(), with(self, &dye, recipes::DYED, &data));
            let Some(b) = self.one(&format!("minecraft:{n}_banner")) else { continue };
            self.titled(format!("tconstruct:banner/{n}"), modifier_name(recipes::BANNER, 1.0), vec![vec![Ing::Item(b)]], flag.clone(), with(self, &flag, recipes::BANNER, &[(format!("{}_patterns", recipes::BANNER), format!("base={n}"))]));
        }
        let patterns = self.items(&serde_json::json!({ "tag": "minecraft:trim_templates" }));
        for i in self.ids(&serde_json::json!({ "tag": "minecraft:trim_materials" })) {
            let (Some(m), Some(s)) = (recipes::trim_material(&i), self.one(&i)) else { continue };
            let data = [(format!("{}_material", recipes::TRIM), m), (format!("{}_pattern", recipes::TRIM), "minecraft:coast".to_owned())];
            self.titled(format!("tconstruct:trim/{}", i.replace(':', "/")), label(recipes::TRIM, &data[..1]), vec![patterns.clone(), vec![Ing::Item(s)]], trim.clone(), with(self, &trim, recipes::TRIM, &data));
        }
        // reparar: el objeto que vale por el material de la herramienta
        let worn = |s: &ItemStack| { let mut s = s.clone(); stack::set_custom(&mut s, |_| {}); let _ = s.apply_components(&nbt::comp([("minecraft:max_damage", mod_api::Tag::Int(250)), ("minecraft:damage", mod_api::Tag::Int(200))])); s };
        let mut seen: Vec<&str> = vec![];
        for (id, r) in recipes::list("material") {
            let m = r["material"].as_str().unwrap_or("");
            if m.contains('#') || seen.contains(&m) || DATA.stats(m, "head").is_none() && DATA.stats(m, "tconstruct:head").is_none() { continue; }
            let i = self.items(&r["ingredient"]);
            let Some(p) = self.tool("tconstruct:pickaxe").and_then(|s| self.change(&s, &|t| if let Some(x) = t.materials.first_mut() { *x = full(m); })) else { continue };
            if i.is_empty() { continue; }
            seen.push(m);
            self.titled(format!("{}/repair", full(id)), material_name(m), vec![i], vec![worn(&p)], vec![p]);
        }
    }
    fn parts(&mut self) {
        let keep = |s: &[Ing], me: &Self| !s.is_empty() && s.iter().all(|i| i.as_item().and_then(|s| s.item().id(me.host)).is_some_and(|i| me.tags.has(i, "tconstruct:patterns/reusable")));
        let base = |me: &Self, pattern: Vec<Ing>, icon: &str, cost: i64, input: Vec<Ing>, need: bool, out: Vec<Ing>| {
            let mut c = Card::default();
            let none = input.is_empty() && !need;
            let i = c.slot(Role::Input, 25, 16, input);
            if none { c.slots[i].set_slot_name("material"); c.art.push(Art::Pattern("tconstruct:ingot".into(), [25.0, 16.0])); }
            let k = keep(&pattern, me);
            let p = c.slot(if k { Role::Catalyst } else { Role::Input }, 4, 16, pattern);
            c.tip(p, jei(if k { "part_builder.reusable" } else { "part_builder.consumed" }, vec![]));
            c.sheet(TIN, [45.0, 132.0, 18.0, 18.0], [45.0, 15.0]);
            c.art.push(Art::Pattern(icon.to_owned(), [46.0, 16.0]));
            let mut t = vec![screens::pattern_name(icon)];
            if cost > 0 { t.push(colored(jei("part_builder.cost", vec![lit(cost)]), 0xAAAAAA)); }
            c.tips.push(([45.0, 15.0, 18.0, 18.0], t));
            c.art.push(Art::Plain([66.0, 15.0]));
            let o = c.out(96, 15, out);
            (c, i, o)
        };
        for (id, r) in recipes::list("part_builder") {
            let part = r["result"]["item"].as_str().or(r["result"].as_str()).unwrap_or("");
            let cost = r["cost"].as_i64().unwrap_or(1);
            let (mut i, mut o, mut names, mut tints) = (vec![], vec![], vec![], vec![]);
            for m in self.materials_of(part) {
                if r["allow_uncraftable"] != true && DATA.material(&m).is_none_or(|v| v["def"]["craftable"] != true) { continue; }
                // el objeto que más se ajusta: el de una unidad
                let Some((item, n)) = recipes::list("material").filter(|(_, w)| w["material"].as_str().is_some_and(|x| full(x) == m)).filter_map(|(_, w)| {
                    let (v, need) = (w["value"].as_i64().unwrap_or(1), w["needed"].as_i64().unwrap_or(1));
                    Some(((v - need).abs(), self.stacks(&w["ingredient"]).into_iter().next()?, (cost * need + v.max(1) - 1) / v.max(1)))
                }).min_by_key(|e| e.0).map(|e| (e.1, e.2)) else { continue };
                let (mut item, Some(made)) = (item, self.part(part, &m)) else { continue };
                let _ = item.set_count(n as u32);
                i.push(Ing::Item(item)); o.push(Ing::Item(made)); names.push(material_name(&m)); tints.push(material_tint(&m));
            }
            let pattern = self.items(&r["pattern_item"]);
            let (mut c, a, b) = base(self, pattern, r["pattern"].as_str().unwrap_or(""), cost, i, true, o);
            c.link(&[b, a]);
            let names = names.into_iter().zip(tints).map(|(n, t)| colored(n, t)).collect();
            c.art.push(Art::Texts(names, b, [3.0, 2.0], Side::Left, 0xFFFF_FFFF, true));
            self.add("part_builder", full(id), c);
        }
        for (id, r) in recipes::list("item_part_builder") {
            let m = r["material"].as_str();
            let cost = r["cost"].as_i64().unwrap_or(0);
            let input = m.map(|m| recipes::list("material").filter(|(_, w)| w["material"] == m && w["value"].as_i64().unwrap_or(1) == 1).flat_map(|(_, w)| self.stacks(&w["ingredient"]).into_iter().map(move |mut s| { let _ = s.set_count((cost * w["needed"].as_i64().unwrap_or(1)).max(1) as u32); Ing::Item(s) }).collect::<Vec<_>>()).collect::<Vec<_>>()).unwrap_or_default();
            let (pattern, out) = (self.items(&r["pattern_item"]), self.result(&r["result"]));
            let (mut c, _, _) = base(self, pattern, r["pattern"].as_str().unwrap_or(""), cost, input, m.is_some(), out);
            let t = m.map(material_name).or_else(|| r["title_key"].as_str().map(|k| tr(format!("recipe.{}", k.replace(':', "."))))).unwrap_or_else(|| screens::pattern_name(r["pattern"].as_str().unwrap_or("")));
            c.art.push(Art::Text(t, [3.0, 2.0], Side::Left, 0xFFFF_FFFF, true));
            self.add("part_builder", full(id), c);
        }
        for (id, r) in recipes::list("part_builder_recycling") {
            for (k, v) in r["results"].as_object().into_iter().flatten() {
                let (p, i, o) = (self.items(&r["pattern"]), self.items(&r["tool"]), self.result(v));
                let (mut c, _, _) = base(self, p, k, 0, i, true, o);
                c.art.push(Art::Text(tr("recipe.tconstruct.tool_recycling"), [3.0, 2.0], Side::Left, 0xFFFF_FFFF, true));
                self.add("part_builder", format!("{}/{}", full(id), short(k)), c);
            }
        }
        for (id, r) in recipes::list("part_builder_tool_recycling") {
            let tools: Vec<(String, ItemStack)> = self.ids(&r["tools"]).into_iter().filter_map(|i| Some((i.clone(), self.tool(&i)?))).collect();
            let Some((tid, t)) = tools.first() else { continue };
            let stats = tool::material_slots(&DATA, short(tid));
            let parts: Vec<&str> = r["parts"].as_array().map_or_else(|| tool_parts(tid), |a| a.iter().filter_map(Value::as_str).collect());
            for (n, part) in parts.iter().enumerate() {
                if parts[..n].contains(part) { continue; }
                let at = tool_parts(tid).iter().position(|x| x == part).or_else(|| stats.iter().position(|s| s.0 == tool::part_stat(part))).unwrap_or(0);
                let Some(made) = stack::materials(t).get(at).and_then(|m| self.part(part, m)) else { continue };
                let mut s = t.clone();
                let _ = s.set_count(needed(&r["tools"]));
                let p = self.items(&r["pattern"]);
                let (mut c, _, _) = base(self, p, part, 0, vec![Ing::Item(s)], true, vec![Ing::Item(made)]);
                c.art.push(Art::Text(tr("recipe.tconstruct.tool_recycling"), [3.0, 2.0], Side::Left, 0xFFFF_FFFF, true));
                self.add("part_builder", format!("{}/{}", full(id), short(part)), c);
            }
        }
    }
    fn worktable(&mut self) {
        let all: Vec<&String> = DATA.modifiers.keys().filter(|k| !matches!(k.as_str(), "creative_slot" | "stat_override")).collect();
        for k in ["enchantment_converting", "extract_modifier", "modifier_set_worktable", "modifier_sorting", "remove_modifier", "toggle_interaction"] {
            for (id, r) in recipes::list(k) {
                let mut tools: Vec<ItemStack> = if k == "enchantment_converting" {
                    if r["match_book"] == true { self.one("minecraft:enchanted_book").into_iter().collect() } else { ["diamond_sword", "diamond_pickaxe", "diamond_chestplate", "bow"].iter().filter_map(|i| self.one(&format!("minecraft:{i}"))).map(|mut s| { let _ = s.apply_components(&nbt::comp([("minecraft:enchantment_glint_override", mod_api::Tag::Byte(1))])); s }).collect() }
                } else { self.ids(if k == "modifier_sorting" { &MODIFIABLE } else { &r["tools"] }).iter().filter_map(|i| self.tool(i)).collect() };
                for s in &mut tools { let _ = s.set_count(needed(&r["tools"])); }
                let given = matches!(k, "enchantment_converting" | "extract_modifier");
                let list: Vec<Ing> = match k {
                    "modifier_sorting" => vec![],
                    "enchantment_converting" => { let mut v: Vec<&str> = vec![]; for m in DATA.ui["enchants"].as_object().into_iter().flatten().filter_map(|e| e.1.as_str()) { if worktable::allowed(&r["modifier_predicate"], m) && !v.contains(&m) { v.push(m); } } v.into_iter().map(modifier).collect() }
                    "toggle_interaction" => all.iter().filter(|m| DATA.in_own_tag("modifiers", &full(m), "tconstruct:dual_interaction")).map(|m| modifier(m)).collect(),
                    _ => all.iter().filter(|m| (k != "extract_modifier" || crafted(m)) && worktable::allowed(&r["modifier_predicate"], &full(m))).map(|m| modifier(m)).collect(),
                };
                let mut c = Card::default();
                let t = c.slot(if given { Role::Input } else { Role::Catalyst }, 23, 16, tools.into_iter().map(Ing::Item).collect());
                c.slots[t].set_slot_name("tool");
                for i in 0..2 {
                    let l = worktable::ings(r).get(i).map(|v| self.items(v)).unwrap_or_default();
                    if l.is_empty() { c.sheet(TIN, [[176.0, 0.0, 16.0, 16.0], [208.0, 0.0, 16.0, 16.0]][i], [43.0 + i as f32 * 18.0, 16.0]); }
                    let s = c.slot(Role::Input, 43 + i as i32 * 18, 16, l);
                    c.slots[s].set_slot_name(format!("input_{i}"));
                }
                c.sheet(TIN, [81.0, 181.0, 18.0, 18.0], [81.0, 15.0]);
                let gem = given.then(|| list.iter().filter_map(|m| crate::crystals::crystal(self.host, &m.as_custom()?.id, 1)).map(Ing::Item).collect::<Vec<_>>());
                let s = c.bare(if given { Role::Output } else { Role::Catalyst }, [82, 16, 16, 16], list);
                c.slots[s].set_slot_name("modifier");
                c.art.push(Art::Again(s));
                if let Some(g) = gem { c.hidden.push((Role::Output, g)); }
                let name = r["name"].as_str().unwrap_or("modifiers");
                let key = match k {
                    "enchantment_converting" | "extract_modifier" => format!("recipe.tconstruct.extract_modifier.{name}"),
                    "modifier_set_worktable" => format!("recipe.tconstruct.{}.{}.title", short(r["data_key"].as_str().unwrap_or("")), if r["add_to_set"] == true { "adding" } else { "removing" }),
                    "remove_modifier" => format!("recipe.tconstruct.{k}.{name}"),
                    _ => format!("recipe.tconstruct.{k}.title"),
                };
                c.text(tr(key), [3.0, 2.0], Side::Left, 0xFF40_4040);
                self.add("modifier_worktable", full(id), c);
            }
        }
    }
    fn materials(&mut self) {
        let tools: Vec<String> = DATA.tools.keys().filter(|t| tool_parts(&full(t)).len() > 1).map(|t| full(t)).collect();
        let mut cache: HashMap<String, (Vec<Ing>, Vec<Ing>)> = HashMap::new();
        for k in ["material", "material_fluid"] {
            for (id, r) in recipes::list(k) {
                let poured = k == "material_fluid";
                let m = full(r[if poured { "output" } else { "material" }].as_str().unwrap_or(""));
                let Some(def) = DATA.material(&m).filter(|v| v["def"]["hidden"] != true) else { continue };
                let (parts, whole) = cache.entry(m.clone()).or_insert_with(|| (
                    crate::PARTS.iter().filter(|p| DATA.stats(&m, tool::part_stat(p)).is_some()).filter_map(|p| self.part(&full(p), &m)).map(Ing::Item).collect(),
                    tools.iter().filter_map(|t| { let s = tool::material_slots(&DATA, short(t)); s.iter().all(|s| DATA.stats(&m, &s.0).is_some()).then_some(())?; Some(Ing::Item(with_materials(&self.one(t)?, &vec![m.clone(); s.len()]))) }).collect(),
                )).clone();
                let mut c = Card::default();
                let mut x = 21;
                if poured {
                    let l = self.liquids(&r["fluid"]);
                    let n = r["fluid"]["amount"].as_i64().unwrap_or(1);
                    c.sheet(MELT, [3.0, 3.0, 14.0, 34.0], [3.0, 1.0]);
                    let s = c.bare(Role::Input, [4, 2, 12, 32], l);
                    c.art.push(Art::Tank(vec![s], [4.0, 2.0, 12.0, 32.0], 100, (MELT, [4.0, 4.0, 12.0, 32.0]), None));
                    c.text(jei("materials.amount", vec![lit(n)]), [21.0, 11.0], Side::Left, GRAY);
                    c.tips.push(([21.0, 11.0, 90.0, 9.0], vec![jei("materials.amount.tooltip", vec![])]));
                    if let Some(i) = r["input"].as_str() { let s = c.slot(Role::Input, x, 20, vec![material(i)]); c.tip(s, jei("materials.composite", vec![])); }
                } else {
                    let l = self.stacks(&r["ingredient"]).into_iter().map(|mut s| { let _ = s.set_count(r["needed"].as_u64().unwrap_or(1) as u32); Ing::Item(s) }).collect();
                    c.slot(Role::Input, 2, 9, l);
                    let (v, n) = (r["value"].as_i64().unwrap_or(1), r["needed"].as_i64().unwrap_or(1));
                    c.text(jei("materials.value", vec![lit(crate::tooltip::number(v as f32 / n as f32))]), [21.0, 11.0], Side::Left, GRAY);
                    c.tips.push(([21.0, 11.0, 90.0, 9.0], vec![jei("materials.value.tooltip", vec![])]));
                    let craft = def["def"]["craftable"] == true;
                    c.sheet(MELT, if craft { [182.0, 0.0, 16.0, 16.0] } else { [198.0, 0.0, 16.0, 16.0] }, [21.0, 20.0]);
                    c.tips.push(([21.0, 20.0, 16.0, 16.0], vec![jei(if craft { "materials.craftable" } else { "materials.uncraftable" }, vec![])]));
                    x += 18;
                    let rest = r.get("leftover").map(|l| self.result(l)).unwrap_or_default();
                    if v > 1 && !rest.is_empty() { let s = c.slot(Role::Output, x, 20, rest); c.tip(s, jei("materials.leftover", vec![])); }
                }
                c.art.push(Art::Text(material_name(&m), [21.0, 0.0], Side::Left, material_tint(&m), true));
                c.hidden.push((Role::Output, vec![material(&m)]));
                for (y, l) in [(0, parts), (20, whole)] { if !l.is_empty() { c.slot(Role::RenderOnly, 116, y, l); } }
                self.add("materials", full(id), c);
            }
        }
    }
}
static MODIFIABLE: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::json!({ "tag": "tconstruct:modifiable" }));
/// ¿Se pone con una receta?
fn crafted(m: &str) -> bool {
    static ALL: OnceLock<std::collections::HashSet<String>> = OnceLock::new();
    ALL.get_or_init(|| ["modifier", "swappable_modifier", "multilevel_modifier", "incremental_modifier", "multilevel_incremental_modifier"].iter().flat_map(|k| recipes::list(k)).filter_map(|(_, r)| r["result"].as_str().or(r["result"]["name"].as_str())).map(full).collect()).contains(&full(m))
}
fn jei_api_id(host: &dyn Host, f: &FluidStack) -> String { ingredient::fluid_identity_id(host, &f.fluid) }
fn hit(e: &Value, kind: &str, tag: &dyn Fn(&str, &str) -> bool) -> bool {
    if let Some(a) = e.as_array() { return a.iter().any(|e| hit(e, kind, tag)); }
    if let Some(a) = e["types"].as_array() { return a.iter().any(|t| t == kind); }
    e.as_str().or(e["type"].as_str()) == Some(kind) || e["tag"].as_str().is_some_and(|t| tag(kind, t))
}
const MOBS: &[&str] = &[
    "zombie", "husk", "drowned", "zombie_villager", "skeleton", "stray", "bogged", "wither_skeleton", "creeper", "spider", "cave_spider", "enderman", "blaze", "slime", "magma_cube", "ghast", "phantom", "witch", "guardian", "elder_guardian",
    "shulker", "silverfish", "endermite", "vex", "evoker", "vindicator", "pillager", "ravager", "piglin", "piglin_brute", "zombified_piglin", "hoglin", "zoglin", "warden", "breeze", "creaking", "wither", "ender_dragon", "iron_golem", "copper_golem", "snow_golem",
    "cow", "mooshroom", "pig", "sheep", "chicken", "rabbit", "horse", "donkey", "mule", "skeleton_horse", "zombie_horse", "llama", "trader_llama", "camel", "goat", "wolf", "cat", "ocelot", "fox", "panda", "polar_bear", "bee", "bat", "parrot", "turtle", "frog", "tadpole", "axolotl",
    "squid", "glow_squid", "cod", "salmon", "tropical_fish", "pufferfish", "dolphin", "strider", "allay", "sniffer", "armadillo", "villager", "wandering_trader", "player", "happy_ghast", "nautilus", "zombie_nautilus",
    "tconstruct:sky_slime", "tconstruct:ender_slime", "tconstruct:terracube",
];

// ------------------------------------------------------------- botón «+»

struct Move { menu: &'static str, cat: &'static str }
impl RecipeTransferHandler for Move {
    fn menu_type(&self) -> Option<&str> { Some(self.menu) }
    fn recipe_type(&self) -> RecipeTypeId { kind(self.cat) }
    fn check_transfer(&self, host: &mut dyn ClientHost, r: &RegisteredRecipe, slots: &[RecipeSlot]) -> Result<(), RecipeTransferError> {
        let id = r.id.as_deref().ok_or(RecipeTransferError::Internal)?;
        let own = self.cat.contains(':');
        if !own && self.menu == tables::STATION.menu && slots.iter().filter(|s| s.role == Role::Input && s.ingredients.iter().any(|i| i.as_item().is_some())).count() > tables::STATION.inputs { return Err(RecipeTransferError::UserFacing(Box::new(jei("tinker_station.too_large", vec![])))); }
        let Some(c) = host.transfer_recipe_check(id) else { return Ok(()) };
        match c.result {
            RecipeTransferResult::Moves => Ok(()),
            RecipeTransferResult::NotIntoMenu => Err(RecipeTransferError::Internal),
            _ => {
                let mut l: Vec<usize> = c.missing_cells.iter().map(|i| *i as usize).filter(|i| *i < slots.len()).collect();
                // una mesa de trabajo cuenta casillas: aquí, las ranuras de entrada
                if own { l = slots.iter().enumerate().filter(|(_, s)| s.role == Role::Input).map(|e| e.0).enumerate().filter(|(n, _)| l.contains(n)).map(|e| e.1).collect(); }
                Err(RecipeTransferError::MissingSlots { message: Box::new(tr("jei.tooltip.error.recipe.transfer.missing")), missing_slot_indices: l })
            }
        }
    }
    fn transfer(&self, host: &mut dyn ClientHost, r: &RegisteredRecipe, _: &[RecipeSlot], max: bool) -> Result<(), RecipeTransferError> {
        host.transfer_recipe_id(r.id.as_deref().ok_or(RecipeTransferError::Internal)?, max);
        Ok(())
    }
}
/// El líquido que hay bajo el puntero en las pantallas de la fundición.
struct Tanks;
impl GuiContainerHandler for Tanks {
    fn ingredient_under_mouse(&self, _: &ScreenView<'_>, m: [f32; 2]) -> Option<Ing> { crate::smeltery_client::under(m).map(Ing::Fluid) }
}

#[derive(Default)]
struct Plugin { icons: HashMap<&'static str, ItemKey>, stands: Mutex<Vec<(&'static str, ItemStack)>> }
/// (bloque, categorías).
const STANDS: &[(&str, &[&str])] = &[
    ("crafting_station", &["minecraft:crafting"]), ("part_builder", &["part_builder"]), ("tinker_station", &["modifiers", "tool_building", "tool_tinkering"]), ("tinkers_anvil", &["modifiers", "tool_building", "tool_tinkering"]),
    ("scorched_anvil", &["modifiers", "tool_building", "tool_tinkering"]), ("modifier_worktable", &["modifier_worktable"]), ("seared_melter", &["melting", "fuel"]), ("seared_heater", &["fuel"]),
    ("smeltery_controller", &["melting", "alloy", "entity_melting", "fuel"]), ("foundry_controller", &["foundry", "fuel"]), ("scorched_alloyer", &["alloy", "fuel"]),
    ("seared_table", &["casting_table", "molding"]), ("scorched_table", &["casting_table", "molding"]), ("seared_basin", &["casting_basin"]), ("scorched_basin", &["casting_basin"]),
    ("cleaver", &["severing"]),
];
const AREAS: &[(&str, [i32; 4], &[&str])] = &[
    ("crafting_station", [88, 32, 28, 23], &["minecraft:crafting"]), ("part_builder", [6, 4, 110, 11], &["part_builder"]), ("modifier_worktable", [6, 4, 110, 11], &["modifier_worktable"]),
    ("tinker_station", [78, 38, 24, 16], &["modifiers", "tool_building", "tool_tinkering"]), ("tinkers_anvil", [78, 38, 24, 16], &["modifiers", "tool_building", "tool_tinkering"]),
    ("melter", [6, 4, 110, 11], &["melting", "fuel"]), ("alloyer", [6, 4, 110, 11], &["alloy", "fuel"]), ("heater", [6, 4, 110, 11], &["fuel"]),
    ("smeltery", [6, 4, 110, 11], &["melting", "alloy", "entity_melting", "fuel"]), ("foundry", [6, 4, 110, 11], &["foundry", "fuel"]),
];
const ICONS: &[&str] = &["tconstruct:creative_slot", "tconstruct:modifier_worktable", "tconstruct:part_builder", "tconstruct:pickaxe", "tconstruct:large_plate", "tconstruct:tinker_station", "minecraft:lava_bucket", "tconstruct:foundry_controller", "tconstruct:smeltery_controller", "tconstruct:cleaver"];
impl JeiPlugin for Plugin {
    fn plugin_uid(&self) -> String { "tconstruct:jei_plugin".into() }
    fn register_ingredients(&self, r: &mut IngredientRegistration) {
        r.register(Arc::new(Mods), DATA.modifiers.keys().filter(|m| crafted(m)).filter_map(|m| modifier(m).as_custom().cloned()).collect());
        r.register(Arc::new(Mats), vec![]);
    }
    fn register_item_subtypes(&self, r: &mut SubtypeRegistration<'_>) {
        for t in DATA.tools.keys() { r.register_item_subtype(full(t), Arc::new(Sub(0))); }
        for p in crate::PARTS { r.register_item_subtype(full(p), Arc::new(Sub(1))); }
        for k in ["copper_can", "seared_lantern", "scorched_lantern"].into_iter().map(str::to_owned).chain(["seared", "scorched"].iter().flat_map(|a| ["fuel_tank", "fuel_gauge", "ingot_tank", "ingot_gauge", "casting_tank"].map(|b| format!("{a}_{b}")))) { r.register_item_subtype(full(&k), Arc::new(Sub(2))); }
        r.register_item_subtype("tconstruct:creative_slot", Arc::new(Sub(3)));
        r.register_item_subtype("tconstruct:modifier_crystal", Arc::new(Sub(4)));
    }
    fn register_categories(&self, r: &mut CategoryRegistration) {
        let item = |id: &str, mat: Option<&str>| self.icons.get(id).map(|k| {
            let mut s = ItemStack::of(*k);
            if let Some(m) = mat { let n = tool::material_slots(&DATA, short(id)); if n.is_empty() { stack::part(&mut s, m); } else { s = with_materials(&s, &n.iter().map(|x| stack::pick(short(m), &x.0)).collect::<Vec<_>>()); } }
            if id.ends_with("creative_slot") { crate::crystals::set_slot(&mut s, "upgrades"); }
            CategoryIcon::Ingredient(Ing::Item(s))
        });
        let mut add = |id, title, size, back, icon| r.add_category(Arc::new(Cat { id, title, size, back, icon }));
        add("modifiers", "jei.tconstruct.modifiers.title", [128, 77], None, item("tconstruct:creative_slot", None));
        add("tool_building", "jei.tconstruct.tinkering.tool_building", [134, 66], None, item("tconstruct:pickaxe", Some("tconstruct:iron")));
        add("tool_tinkering", "jei.tconstruct.tool_tinkering.title", [128, 77], None, item("tconstruct:tinker_station", None));
        add("part_builder", "jei.tconstruct.part_builder.title", [121, 36], None, item("tconstruct:part_builder", None));
        add("modifier_worktable", "jei.tconstruct.modifier_worktable.title", [121, 35], None, item("tconstruct:modifier_worktable", None));
        add("materials", "jei.tconstruct.materials.title", [132, 36], None, item("tconstruct:large_plate", Some("tconstruct:cobalt")));
        add("casting_basin", "jei.tconstruct.casting.basin", [117, 54], Some((CAST, [0.0, 0.0, 117.0, 54.0])), self.stand_icon("seared_basin"));
        add("casting_table", "jei.tconstruct.casting.table", [117, 54], Some((CAST, [0.0, 0.0, 117.0, 54.0])), self.stand_icon("seared_table"));
        add("molding", "jei.tconstruct.molding.title", [70, 57], Some((CAST, [0.0, 55.0, 70.0, 57.0])), self.stand_icon("seared_table"));
        add("melting", "jei.tconstruct.melting.title", [132, 40], Some((MELT, [0.0, 0.0, 132.0, 40.0])), item("tconstruct:smeltery_controller", None));
        add("foundry", "jei.tconstruct.foundry.title", [132, 40], Some((MELT, [0.0, 0.0, 132.0, 40.0])), item("tconstruct:foundry_controller", None));
        add("fuel", "jei.tconstruct.fuel.title", [132, 40], None, item("minecraft:lava_bucket", None));
        add("alloy", "jei.tconstruct.alloy.title", [172, 62], Some((ALLOY, [0.0, 0.0, 172.0, 62.0])), self.stand_icon("scorched_alloyer"));
        add("entity_melting", "jei.tconstruct.entity_melting.title", [150, 62], Some((MELT, [0.0, 41.0, 150.0, 62.0])), item("tconstruct:smeltery_controller", None));
        add("severing", "jei.tconstruct.severing.title", [100, 38], None, item("tconstruct:cleaver", Some("tconstruct:iron")));
    }
    fn register_recipes(&self, host: &dyn ClientHost, r: &mut RecipeRegistration) {
        let burn = |k| host.item_burn_time(k);
        let mob = |k: &str, t: &str| host.entity_type_in_tag(k, t);
        let start = std::time::Instant::now();
        let mut m = Make { host, tags: HostTags(host), tools: Default::default(), members: Default::default(), out: vec![], name: &|f: &str| host.fluid_name(f).to_string(), burn: &burn, mob: &mob };
        m.modifiers(); m.building(); m.tinkering(); m.parts(); m.worktable(); m.materials(); m.casting(); m.smelting();
        if let Ok(mut s) = self.stands.lock() { *s = STANDS.iter().flat_map(|(b, l)| l.iter().map(move |c| (b, *c))).filter_map(|(b, c)| Some((c, m.tool(&full(b))?))).collect(); }
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for (cat, id, card) in m.out { *count.entry(cat).or_default() += 1; r.add_recipe_with_id(kind(cat), id, card); }
        log::info!("JEI: {count:?} en {:?}", start.elapsed());
    }
    fn register_recipe_catalysts(&self, r: &mut CatalystRegistration) {
        for (c, s) in self.stands.lock().map(|s| s.clone()).unwrap_or_default() { r.add_item_catalyst(kind(c), s); }
    }
    fn register_recipe_transfer_handlers(&self, r: &mut TransferRegistration) {
        for menu in [tables::STATION.menu, tables::ANVIL.menu] { for cat in ["modifiers", "tool_building", "tool_tinkering"] { r.add_transfer_handler(Arc::new(Move { menu, cat })); } }
        r.add_transfer_handler(Arc::new(Move { menu: tables::BUILDER, cat: "part_builder" }));
        r.add_transfer_handler(Arc::new(Move { menu: tables::WORK, cat: "modifier_worktable" }));
        r.add_transfer_handler(Arc::new(Move { menu: screens::CRAFTING, cat: "minecraft:crafting" }));
    }
    fn register_gui_handlers(&self, r: &mut GuiHandlerRegistration) {
        for m in crate::smeltery_client::MENUS { r.add_gui_container_handler(*m, Arc::new(Tanks)); }
        // la flecha (o el título, donde no hay flecha) abre las recetas: con el dedo no hay teclas
        for (menu, [x, y, w, h], cats) in AREAS {
            let types = cats.iter().map(|c| kind(c)).collect();
            r.add_recipe_click_area(format!("tconstruct:{menu}"), Rect2i { x: *x, y: *y, width: *w, height: *h }, types);
        }
    }
}
impl Plugin {
    fn stand_icon(&self, id: &str) -> Option<CategoryIcon> { self.icons.get(format!("tconstruct:{id}").as_str()).map(|k| CategoryIcon::Ingredient(Ing::Item(ItemStack::of(*k)))) }
}
pub fn register(r: &mut dyn Registrar) {
    let mut icons: HashMap<&'static str, ItemKey> = ICONS.iter().map(|i| (*i, r.item_key(i))).collect();
    for i in ["tconstruct:seared_basin", "tconstruct:seared_table", "tconstruct:scorched_alloyer"] { icons.insert(i, r.item_key(i)); }
    let names: std::collections::BTreeSet<String> = DATA.ui["icons"].as_object().into_iter().flatten().flat_map(|e| e.1.as_array().into_iter().flatten()).filter_map(|s| s.as_str()?.strip_prefix("minecraft:item/").map(str::to_owned)).collect();
    let _ = VANILLA_ICONS.set(names.into_iter().map(|n| { let k = r.item_key(&format!("minecraft:{}", n.trim_end_matches("_16"))); (n, k) }).collect());
    bridge::publish(r, "tconstruct", Arc::new(Plugin { icons, ..Default::default() }));
}
