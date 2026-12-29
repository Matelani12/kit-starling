//! Recetas propias en la mesa de trabajo normal: armadura de viajero y arreglos de una herramienta sin pasar por la estación.
use crate::core::{data::DATA, recipes::{self, Item, Station}, tool::Tags};
use crate::{nbt, stack};
use mod_api::{CraftingGrid, CraftingRecipeKind, Identifier, ItemIdLookup, ItemKey, ItemStack, LoopContext, Registrar, Tag, TagKey};
use serde_json::Value;
use std::{collections::HashMap, sync::OnceLock};

type Keys = HashMap<String, TagKey<ItemKey>>;
static TAGS: OnceLock<Keys> = OnceLock::new();
struct CraftTags<'a>(&'a dyn LoopContext);
impl Tags for CraftTags<'_> {
    fn has(&self, item: &str, tag: &str) -> bool {
        let Some(t) = TAGS.get().and_then(|t| t.get(tag)) else { return false };
        Identifier::parse(item).ok().and_then(|i| self.0.item_key_of(&i)).is_some_and(|i| self.0.is_in_tag(i, *t) == Some(true))
    }
}
/// Nombres de etiqueta que las recetas y los modificadores pueden preguntar.
fn collect(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| collect(x, out)),
        Value::Object(o) => for (k, x) in o { if k == "tag" && let Some(t) = x.as_str() { out.push(t.to_owned()); } collect(x, out); },
        _ => {}
    }
}
fn item(cx: &dyn LoopContext, s: &ItemStack) -> Option<Item> {
    let id = cx.item_id_of(s.item())?.to_owned();
    let tool = id.starts_with("tconstruct:").then(|| stack::read(&id, s)).flatten();
    let material = if tool.is_none() { stack::materials(s).into_iter().next() } else { None };
    // de uno en uno: cada toma gasta una unidad por casilla
    Some(Item { id, count: 1, material, damage: i64::from(s.damage()), max_damage: stack::max_damage(s).unwrap_or(0), tool, ..Item::default() })
}

/// `tconstruct:crafting_shaped_materials`: con patrón, y los materiales salen de lo puesto.
struct Shaped;
impl Shaped {
    fn materials(cx: &dyn LoopContext, r: &Value, grid: &CraftingGrid) -> Option<Vec<String>> {
        let tags = CraftTags(cx);
        let rows: Vec<Vec<char>> = r["pattern"].as_array()?.iter().filter_map(|l| Some(l.as_str()?.chars().collect())).collect();
        let (w, h) = (rows.first()?.len() as i32, rows.len() as i32);
        let (gw, gh) = (grid.width as i32, grid.height as i32);
        if w > gw || h > gh || !grid.cells.iter().any(Option::is_some) { return None; }
        let cells: Vec<Option<Item>> = grid.cells.iter().map(|s| s.as_ref().and_then(|s| item(cx, s))).collect();
        let fits = |c: char, i: &Item| {
            let any = |k: &Value| if k["type"] == "tconstruct:material_value" {
                recipes::worth(i, &tags).is_some_and(|x| (x.value as f64 / x.needed as f64 - k["value"].as_f64().unwrap_or(1.0)).abs() < 1e-3 && recipes::material_predicate(&k["material"], &x.material))
            } else { recipes::matches(k, i, &tags) };
            match &r["key"][c.to_string()] { Value::Array(a) => a.iter().any(any), k => any(k) }
        };
        let place = |dx: i32, dy: i32, flip: bool| -> Option<Vec<String>> {
            let mut found: Vec<Option<String>> = vec![None; r["parts"].as_str()?.len()];
            for y in 0..gh { for x in 0..gw {
                let (px, py) = (x - dx, y - dy);
                let want = if (0..w).contains(&px) && (0..h).contains(&py) { rows[py as usize][if flip { w - 1 - px } else { px } as usize] } else { ' ' };
                match (want, &cells[(y * gw + x) as usize]) {
                    (' ', None) => {}
                    (c, Some(i)) if c != ' ' && fits(c, i) => if let Some(p) = r["parts"].as_str()?.find(c) {
                        let m = recipes::worth(i, &tags)?.material;
                        if found[p].get_or_insert_with(|| m.clone()) != &m { return None; }
                    },
                    _ => return None,
                }
            } }
            found.into_iter().collect()
        };
        (0..=gh - h).flat_map(|dy| (0..=gw - w).flat_map(move |dx| [(dx, dy, false), (dx, dy, true)])).find_map(|(dx, dy, f)| place(dx, dy, f))
    }
}
impl CraftingRecipeKind for Shaped {
    type Value = Value;
    fn decode(&self, json: &str) -> Result<Value, String> { serde_json::from_str(json).map_err(|e| e.to_string()) }
    fn write(&self, v: &Value) -> Result<String, String> { Ok(v.to_string()) }
    fn matches(&self, cx: &dyn LoopContext, v: &Value, grid: CraftingGrid) -> bool { Self::materials(cx, v, &grid).is_some() }
    fn assemble(&self, cx: &dyn LoopContext, v: &Value, grid: CraftingGrid) -> Option<ItemStack> {
        let l = Self::materials(cx, v, &grid)?;
        let mut s = ItemStack::of(cx.item_key_of(&Identifier::parse(v["result"]["item"].as_str()?).ok()?)?);
        // los componentes se calculan al llegar al inventario
        stack::set_custom(&mut s, |c| { c.insert("tc_materials".into(), Tag::List(l.iter().map(|m| nbt::s(m)).collect())); c.insert(crate::treasure::NEW.into(), Tag::Int(0)); });
        Some(s)
    }
}

/// Una herramienta y otra cosa: kit de reparación, botella de slime o tocino. La cuenta es la de la estación.
struct Fix;
impl Fix {
    fn outcome(cx: &dyn LoopContext, r: &Value, grid: &CraftingGrid) -> Option<(ItemStack, recipes::Outcome)> {
        let full: Vec<&ItemStack> = grid.cells.iter().flatten().collect();
        let [a, b] = full[..] else { return None };
        let (ia, ib) = (item(cx, a)?, item(cx, b)?);
        let (s, tool, other) = if ia.tool.is_some() { (a, ia, ib) } else { (b, ib, ia) };
        let tags = CraftTags(cx);
        if tool.tool.is_none() || !tags.has(&tool.id, "tconstruct:modifiable/durability") || !recipes::matches(&r["ingredient"], &other, &tags) { return None; }
        let out = recipes::station(&Station { tool: Some(&tool), inputs: &[Some(other)] }, &tags).ok()??;
        Some((s.clone(), out))
    }
}
impl CraftingRecipeKind for Fix {
    type Value = Value;
    fn decode(&self, json: &str) -> Result<Value, String> { serde_json::from_str(json).map_err(|e| e.to_string()) }
    fn write(&self, v: &Value) -> Result<String, String> { Ok(v.to_string()) }
    fn matches(&self, cx: &dyn LoopContext, v: &Value, grid: CraftingGrid) -> bool { Self::outcome(cx, v, &grid).is_some() }
    fn assemble(&self, cx: &dyn LoopContext, v: &Value, grid: CraftingGrid) -> Option<ItemStack> {
        let (mut s, out) = Self::outcome(cx, v, &grid)?;
        stack::set_custom(&mut s, |c| {
            stack::put(c, &out.tool);
            c.insert(crate::treasure::NEW.into(), Tag::Int(0));
        });
        let _ = s.set_count(1);
        s.set_damage(out.damage.max(0) as u32);
        Some(s)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let mut names = vec!["tconstruct:modifiable/durability".to_owned()];
    for o in [&DATA.recipes, &DATA.modifiers, &DATA.tools] { o.values().for_each(|v| collect(v, &mut names)); }
    names.sort();
    names.dedup();
    let keys = names.into_iter().filter(|t| Identifier::parse(t).is_ok()).map(|t| { let k = r.tag_key(&t).typed(); (t, k) }).collect();
    let _ = TAGS.set(keys);
    r.register_crafting_recipe_serializer("tconstruct:crafting_shaped_materials", Shaped);
    r.register_crafting_recipe_serializer("tconstruct:crafting_tool", Fix);
}
