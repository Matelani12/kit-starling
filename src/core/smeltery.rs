//! Fundición: fundir, combustible, aleaciones, moldes y la forma de la estructura. Sin nada del juego.
use super::data::{base_material, DATA};
use super::recipes::{list, material_predicate, matches, repair_factor, validate, Item};
use super::short;
use super::tool::{self, build, Tags, Tool};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const INGOT: i64 = 90;
pub const NUGGET: i64 = 10;
pub const BUCKET: i64 = 1000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fluid { pub id: String, pub amount: i64, pub potion: Option<String> }
impl Fluid {
    pub fn new(id: &str, amount: i64) -> Self { Fluid { id: id.into(), amount, potion: None } }
    pub fn same(&self, o: &Fluid) -> bool { self.id == o.id && self.potion == o.potion }
    pub fn with(&self, amount: i64) -> Self { Fluid { amount, ..self.clone() } }
}

/// Un ingrediente líquido acepta ese fluido; devuelve cuánto pide.
pub fn fluid_amount(ing: &Value, id: &str, tags: &dyn Tags) -> Option<i64> {
    if let Some(a) = ing.as_array() { return a.iter().find_map(|i| fluid_amount(i, id, tags)); }
    let ok = ing["fluid"].as_str().is_some_and(|f| f == id) || ing["tag"].as_str().is_some_and(|t| tags.fluid(id, t));
    ok.then(|| ing["amount"].as_i64().unwrap_or(0))
}
fn fluid_out(v: &Value, tags: &dyn Tags) -> Option<Fluid> {
    let id = v["fluid"].as_str().map(str::to_owned).or_else(|| tags.fluid_of(v["tag"].as_str()?))?;
    Some(Fluid::new(&id, v["amount"].as_i64()?))
}

/// `IMeltingRecipe.calcTimeForAmount`
pub fn time_for(temperature: i64, amount: i64) -> i64 {
    let factor = (amount as f32 / INGOT as f32).sqrt();
    (((temperature + 300) as f64).powf(f64::from(0.585f32)) * f64::from(factor) + 0.5).floor() as i64
}

// ------------------------------------------------------------- recipientes

/// Capacidad de un objeto que guarda líquido; `true` si solo se llena o vacía entero.
pub fn container(id: &str) -> Option<(i64, bool)> {
    Some(match id {
        "minecraft:bucket" => (BUCKET, true),
        "minecraft:glass_bottle" | "minecraft:bowl" => (250, true),
        _ => match id.strip_prefix("tconstruct:")? {
            "copper_can" => (INGOT, false),
            n if n.ends_with("_fuel_tank") || n.ends_with("_fuel_gauge") || n.ends_with("_casting_tank") || n == "end_fluid_cannon" => (4 * BUCKET, false),
            n if n.ends_with("_ingot_tank") || n.ends_with("_ingot_gauge") => (48 * INGOT, false),
            n if n.ends_with("_fluid_cannon") => (2 * BUCKET, false),
            "seared_lantern" | "scorched_lantern" => (50, false),
            _ => return None,
        },
    })
}
/// Vasijas llenas que son otro objeto: (llena, vacía, fluido, cantidad).
const FILLED: &[(&str, &str, &str, i64)] = &[
    ("minecraft:water_bucket", "minecraft:bucket", "minecraft:water", 1000),
    ("minecraft:lava_bucket", "minecraft:bucket", "minecraft:lava", 1000),
    ("minecraft:powder_snow_bucket", "minecraft:bucket", "tconstruct:powdered_snow", 1000),
    ("minecraft:milk_bucket", "minecraft:bucket", "minecraft:milk", 1000),
    ("minecraft:honey_bottle", "minecraft:glass_bottle", "tconstruct:honey", 250),
    ("tconstruct:venom_bottle", "minecraft:glass_bottle", "tconstruct:venom", 250),
    ("tconstruct:earth_slime_bottle", "minecraft:glass_bottle", "tconstruct:earth_slime", 250),
    ("tconstruct:sky_slime_bottle", "minecraft:glass_bottle", "tconstruct:sky_slime", 250),
    ("tconstruct:ender_slime_bottle", "minecraft:glass_bottle", "tconstruct:ender_slime", 250),
    ("tconstruct:ichor_slime_bottle", "minecraft:glass_bottle", "tconstruct:ichor", 250),
    ("tconstruct:magma_bottle", "minecraft:glass_bottle", "tconstruct:magma", 250),
    ("minecraft:beetroot_soup", "minecraft:bowl", "tconstruct:beetroot_soup", 250),
    ("minecraft:mushroom_stew", "minecraft:bowl", "tconstruct:mushroom_stew", 250),
    ("minecraft:rabbit_stew", "minecraft:bowl", "tconstruct:rabbit_stew", 250),
    ("tconstruct:meat_soup", "minecraft:bowl", "tconstruct:meat_soup", 250),
];
/// Lo que lleva dentro una vasija que cambia de objeto, y la vasija vacía.
pub fn filled(id: &str) -> Option<(Fluid, &'static str)> {
    if let Some((_, e, f, n)) = FILLED.iter().find(|v| v.0 == id) { return Some((Fluid::new(f, *n), e)); }
    let f = id.strip_prefix("tconstruct:")?.strip_suffix("_bucket")?;
    DATA.fluids.contains_key(f).then(|| (Fluid::new(&format!("tconstruct:{f}"), BUCKET), "minecraft:bucket"))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Vessel { Item(String), Holds(Option<Fluid>) }
/// Lo que cabe en un objeto: las herramientas con depósito lo sacan de sus modificadores.
pub fn room_of(item: &Item, tags: &dyn Tags) -> Option<(i64, bool)> {
    if let Some(t) = &item.tool { let n = super::tool::build(t, tags).stat("tank_capacity") as i64; return (n > 0).then_some((n, false)); }
    container(&item.id)
}
/// Llena un recipiente con hasta `f.amount`: cuánto entra y cómo queda.
pub fn fill_item(item: &Item, f: &Fluid, tags: &dyn Tags) -> Option<(i64, Vessel)> {
    let (cap, whole) = room_of(item, tags)?;
    if whole {
        if f.amount < cap || item.fluid.is_some() { return None; }
        if item.id == "minecraft:glass_bottle" && f.id == "tconstruct:potion" { return Some((cap, Vessel::Item("minecraft:potion".into()))); }
        let id = FILLED.iter().find(|v| v.1 == item.id && v.2 == f.id).map(|v| v.0.to_owned())
            .or_else(|| (item.id == "minecraft:bucket" && short(&f.id) != "potion" && DATA.fluids.contains_key(short(&f.id))).then(|| format!("{}_bucket", f.id)))?;
        return Some((cap, Vessel::Item(id)));
    }
    let has = item.fluid.as_ref().map_or(0, |x| x.amount);
    if has > 0 && !item.fluid.as_ref().is_some_and(|x| x.same(f)) { return None; }
    let n = f.amount.min(cap - has);
    (n > 0).then(|| (n, Vessel::Holds(Some(f.with(has + n)))))
}
/// Vacía hasta `max` de un recipiente: qué sale y cómo queda.
pub fn drain_item(item: &Item, max: i64, tags: &dyn Tags) -> Option<(Fluid, Vessel)> {
    if item.id == "minecraft:potion" { return (max >= 250).then(|| (Fluid { id: "tconstruct:potion".into(), amount: 250, potion: item.potion.clone() }, Vessel::Item("minecraft:glass_bottle".into()))); }
    if let Some((f, empty)) = filled(&item.id) { return (max >= f.amount).then(|| (f, Vessel::Item(empty.into()))); }
    room_of(item, tags)?;
    let f = item.fluid.as_ref().filter(|f| f.amount > 0)?;
    let n = f.amount.min(max);
    (n > 0).then(|| (f.with(n), Vessel::Holds((f.amount > n).then(|| f.with(f.amount - n)))))
}

// ------------------------------------------------------------- fundir

/// Cuánto rinde un mineral: (metal en pepitas por 9, gema en esquirlas por 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rate(pub i64, pub i64);
pub const MELTER: Rate = Rate(12, 8);
pub const SMELTERY: Rate = Rate(12, 8);
pub const FOUNDRY: Rate = Rate(9, 4);
pub const BYPRODUCT: Rate = Rate(3, 4);
impl Rate {
    pub(super) fn apply(self, kind: &str, n: i64) -> i64 { match kind { "metal" => n * self.0 / 9, "gem" => n * self.1 / 4, _ => n } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Melt { pub temperature: i64, pub time: i64, pub output: Fluid, pub byproducts: Vec<Fluid> }

/// Lingotes que cuesta una pieza, según las recetas de moldeo.
static COSTS: LazyLock<HashMap<&'static str, i64>> = LazyLock::new(|| {
    let mut out: HashMap<&'static str, i64> = HashMap::new();
    for k in ["table_casting_material", "basin_casting_material", "table_casting_composite", "basin_casting_composite"] {
        for (_, r) in list(k) {
            let (Some(id), Some(c)) = (r["result"].as_str().or(r["result"]["item"].as_str()), r["item_cost"].as_i64()) else { continue };
            out.entry(id).and_modify(|v| *v = (*v).min(c)).or_insert(c);
        }
    }
    out
});
/// `MaterialVariantId.matchesVariant`: sin variante vale cualquiera.
fn same_material(want: &str, have: &str) -> bool {
    base_material(want) == base_material(have) && want.split_once('#').is_none_or(|(_, v)| have.split_once('#').is_some_and(|(_, h)| h == v))
}
fn scale(n: i64, i: &Item, unit: i64) -> i64 {
    if i.max_damage <= 0 { return n; }
    let a = n * (i.max_damage - i.damage) / i.max_damage;
    if a <= unit { unit.max(1) } else { a - a % unit.max(1) }
}
/// ¿Se puede fundir ese objeto?
pub fn melts(id: &str, tags: &dyn Tags) -> bool { melt(&Item { id: id.into(), count: 1, ..Default::default() }, MELTER, tags).is_some() }
pub fn melt(i: &Item, rate: Rate, tags: &dyn Tags) -> Option<Melt> {
    let t = |r: &Value| (r["temperature"].as_i64().unwrap_or(0), r["time"].as_i64().unwrap_or(0));
    let extra = |r: &'static Value| r["byproducts"].as_array().into_iter().flatten().filter_map(|b| Some((b, fluid_out(b, tags)?))).collect::<Vec<_>>();
    if let Some(m) = &i.material && let Some(cost) = COSTS.get(i.id.as_str()) {
        for (_, r) in list("material_melting").filter(|(_, r)| r["input"].as_str().is_some_and(|w| same_material(w, m))) {
            let Some(o) = fluid_out(&r["result"], tags) else { continue };
            let temperature = r["temperature"].as_i64().unwrap_or(0);
            let output = o.with(o.amount * cost);
            return Some(Melt { temperature, time: time_for(temperature, output.amount), output, byproducts: extra(r).into_iter().map(|(_, f)| f.with(f.amount * cost)).collect() });
        }
    }
    for kind in ["melting", "ore_melting", "damagable_melting"] {
        for (_, r) in list(kind).filter(|(_, r)| matches(&r["ingredient"], i, tags)) {
            let Some(o) = fluid_out(&r["result"], tags) else { continue };
            let (temperature, time) = t(r);
            let ore = r["rate"].as_str().unwrap_or("none");
            let unit = r["result"]["unit_size"].as_i64().unwrap_or(1);
            let (output, byproducts) = match kind {
                "ore_melting" => (o.with(rate.apply(ore, o.amount)), extra(r).into_iter().map(|(b, f)| f.with(BYPRODUCT.apply(b["rate"].as_str().filter(|x| *x != "default").unwrap_or(ore), f.amount))).collect()),
                "damagable_melting" => (o.with(scale(o.amount, i, unit)), extra(r).into_iter().map(|(b, f)| f.with(scale(f.amount, i, b["unit_size"].as_i64().unwrap_or(1)))).collect()),
                _ => (o, extra(r).into_iter().map(|(_, f)| f).collect()),
            };
            return Some(Melt { temperature, time, output, byproducts });
        }
    }
    super::foreign::melt(i, rate)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fuel { pub amount: i64, pub duration: i64, pub temperature: i64, pub rate: i64 }
pub fn fuel(id: &str, tags: &dyn Tags) -> Option<Fuel> {
    list("melting_fuel").filter(|(_, r)| r.get("fluid").is_some()).find_map(|(_, r)| Some(fuel_of(r, fluid_amount(&r["fluid"], id, tags)?)))
}
/// Combustible sólido: dura un cuarto de lo que arde en un horno.
pub fn solid_fuel(burn: i64) -> Option<Fuel> {
    let (_, r) = list("melting_fuel").find(|(_, r)| r.get("fluid").is_none())?;
    (burn / 4 > 0).then(|| Fuel { duration: burn / 4, ..fuel_of(r, 0) })
}
fn fuel_of(r: &Value, amount: i64) -> Fuel {
    let n = |k: &str| r[k].as_i64().unwrap_or(0);
    Fuel { amount, duration: n("duration"), temperature: n("temperature"), rate: n("rate") }
}

/// Lo que da una criatura dentro de la fundición: líquido y daño. `is` dice si es de ese tipo o etiqueta.
pub fn entity(is: &dyn Fn(&str, bool) -> bool, tags: &dyn Tags) -> (Fluid, f32) {
    fn hit(e: &Value, is: &dyn Fn(&str, bool) -> bool) -> bool {
        if let Some(a) = e.as_array() { return a.iter().any(|e| hit(e, is)); }
        if let Some(a) = e["types"].as_array() { return a.iter().filter_map(Value::as_str).any(|t| is(t, false)); }
        e.as_str().or(e["type"].as_str()).is_some_and(|t| is(t, false)) || e["tag"].as_str().is_some_and(|t| is(t, true))
    }
    list("entity_melting").filter(|(_, r)| hit(&r["entity"], is)).find_map(|(_, r)| Some((fluid_out(&r["result"], tags)?, r["damage"].as_f64().unwrap_or(2.0) as f32)))
        .unwrap_or((Fluid::new("tconstruct:liquid_soul", 50), 2.0))
}

// ------------------------------------------------------------- tanque y aleaciones

/// El tanque de la fundición: varios líquidos, el primero es el de abajo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tank { pub fluids: Vec<Fluid>, pub capacity: i64, pub single: bool }
impl Tank {
    pub fn one(capacity: i64, f: Option<Fluid>) -> Self { Tank { fluids: f.into_iter().filter(|f| f.amount > 0).collect(), capacity, single: true } }
    pub fn used(&self) -> i64 { self.fluids.iter().map(|f| f.amount).sum() }
    pub fn space(&self) -> i64 { (self.capacity - self.used()).max(0) }
    /// Cuánto entraría.
    pub fn fits(&self, f: &Fluid) -> i64 {
        if self.single && self.fluids.first().is_some_and(|x| !x.same(f)) { return 0; }
        f.amount.min(self.space()).max(0)
    }
    pub fn fill(&mut self, f: &Fluid) -> i64 {
        let n = self.fits(f);
        if n > 0 { match self.fluids.iter_mut().find(|x| x.same(f)) { Some(x) => x.amount += n, None => self.fluids.push(f.with(n)) } }
        n
    }
    pub fn drain(&mut self, f: &Fluid) -> i64 {
        let Some(i) = self.fluids.iter().position(|x| x.same(f)) else { return 0 };
        let n = f.amount.min(self.fluids[i].amount).max(0);
        self.fluids[i].amount -= n;
        if self.fluids[i].amount <= 0 { self.fluids.remove(i); }
        n
    }
}

pub struct Alloy { inputs: &'static [Value], pub temperature: i64, pub output: Fluid }
/// Todas las aleaciones que tienen salida en este juego.
pub fn alloys(tags: &dyn Tags) -> Vec<Alloy> {
    list("alloy").filter_map(|(_, r)| Some(Alloy { inputs: r["inputs"].as_array()?, temperature: r["temperature"].as_i64()?, output: fluid_out(&r["result"], tags)? })).collect()
}
impl Alloy {
    /// Lo que gasta de cada líquido, si hay de todo y suficiente.
    pub fn uses(&self, have: &[Fluid], temperature: i64, tags: &dyn Tags) -> Option<Vec<(usize, i64)>> {
        if temperature < self.temperature { return None; }
        let (mut used, mut out) = (vec![false; have.len()], vec![]);
        for ing in self.inputs {
            let ask = ing.get("match").unwrap_or(ing);
            let (i, n) = have.iter().enumerate().filter(|(i, _)| !used[*i]).find_map(|(i, f)| fluid_amount(ask, &f.id, tags).filter(|n| f.amount >= *n).map(|n| (i, n)))?;
            used[i] = true;
            if ing["catalyst"] != true { out.push((i, n)); }
        }
        Some(out)
    }
}
/// Una pasada de aleaciones en el tanque de la fundición, en el orden que dé `order`.
pub fn alloy_tank(t: &mut Tank, list: &[Alloy], order: &[usize], temperature: i64, tags: &dyn Tags) -> bool {
    let mut any = false;
    for a in order.iter().filter_map(|i| list.get(*i)) {
        let Some(u) = a.uses(&t.fluids, temperature, tags) else { continue };
        let removed: i64 = u.iter().map(|x| x.1).sum();
        if a.output.amount - removed > t.space() { continue; }
        for f in u.iter().map(|(i, n)| t.fluids[*i].with(*n)).collect::<Vec<_>>() { t.drain(&f); }
        t.fill(&a.output);
        any = true;
    }
    any
}

// ------------------------------------------------------------- moldes

#[derive(Clone, Debug, PartialEq)]
pub enum Made {
    /// Salida de la receta, con textura del molde si `true`.
    Item(&'static Value, bool),
    Part { id: &'static str, material: String },
    Tool { tool: Tool, damage: i64 },
    /// Copia del molde.
    Copy,
    /// El molde relleno.
    Filled(Vessel),
    /// Poción (`minecraft:potion`, flecha…) con lo que diga el líquido.
    Potion(&'static str),
    /// Un objeto de un metal anunciado por el puente.
    Id(String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Cast { pub amount: i64, pub time: i64, pub consumed: bool, pub switch: bool, pub made: Made }

struct Flow { material: &'static str, temperature: i64, amount: i64, composite: bool }
fn flow(f: &str, tags: &dyn Tags) -> Option<Flow> {
    list("material_fluid").filter(|(_, r)| r.get("input").is_none() && DATA.material(r["output"].as_str().unwrap_or("")).is_some()).find_map(|(_, r)| to_flow(r, f, false, tags))
}
fn composite(f: &str, from: &str, tags: &dyn Tags) -> Option<Flow> {
    list("material_fluid").filter(|(_, r)| r["input"].as_str().is_some_and(|i| same_material(i, from)) && DATA.material(r["output"].as_str().unwrap_or("")).is_some()).find_map(|(_, r)| to_flow(r, f, true, tags))
}
fn to_flow(r: &'static Value, f: &str, composite: bool, tags: &dyn Tags) -> Option<Flow> {
    Some(Flow { material: r["output"].as_str()?, temperature: r["temperature"].as_i64()?, amount: fluid_amount(&r["fluid"], f, tags)?, composite })
}
fn stat_ok(m: &str, stat: &str) -> bool { DATA.stats(m, stat).is_some() }
/// Las estadísticas de una pieza de relleno (`fake_*`) no existen: valen todos los materiales.
fn part_ok(part: &str, m: &str) -> bool { short(part).starts_with("fake_") || stat_ok(m, tool::part_stat(part)) }

/// Qué se moldea al verter ese líquido con ese molde. `table`: mesa; si no, cuenca.
pub fn cast(table: bool, mold: Option<&Item>, f: &Fluid, tags: &dyn Tags) -> Option<Cast> {
    // un fluido anunciado no aparece en ninguna receta: solo da sus propias formas
    if let Some(c) = super::foreign::cast(table, mold, f, tags) { return Some(c); }
    let empty = Item::default();
    let m = mold.unwrap_or(&empty);
    let on = |t: &'static str, b: &'static str| if table { t } else { b };
    let allowed = |r: &Value, id: &str| r.get("allowed_materials").is_none_or(|p| material_predicate(p, id));
    let fits = |r: &Value| match r.get("cast") { None => mold.is_none(), Some(c) => mold.is_some() && matches(c, m, tags) };
    let made = |fl: &Flow, cost: i64, consumed: bool, switch: bool, made: Made| Cast { amount: fl.amount * cost, time: time_for(fl.temperature, fl.amount * cost), consumed, switch, made };
    // piezas y herramientas primero: sus moldes también valen para otras cosas
    if let Some(from) = &m.material {
        for (_, r) in list(on("table_casting_composite", "basin_casting_composite")).filter(|(_, r)| r["result"] == m.id.as_str()) {
            let Some(fl) = composite(&f.id, from, tags).filter(|c| part_ok(&m.id, c.material) && allowed(r, c.material)) else { continue };
            if r["casting_stat_conflict"].as_str().is_some_and(|s| flow(&f.id, tags).is_some_and(|x| stat_ok(x.material, s))) { continue; }
            let id = r["result"].as_str()?;
            let material = fl.material.to_owned();
            return Some(made(&fl, r["item_cost"].as_i64()?, true, false, Made::Part { id, material }));
        }
    }
    if let Some(t) = &m.tool {
        let swaps = list(on("table_casting_part_swapping", "basin_casting_part_swapping")).filter(|(_, r)| matches(&r["tools"], m, tags)).map(|(_, r)| (r, r["index"].as_i64().unwrap_or(0)));
        let own = list(on("table_tool_casting", "basin_tool_casting")).filter(|(_, r)| r["fluid_swapping"] != false && r["result"] == m.id.as_str()).map(|(_, r)| (r, purpose_index(r)));
        for (r, index) in swaps.chain(own) {
            if let Some((fl, tool, damage)) = swap(m, t, index, r["item_cost"].as_i64().unwrap_or(1), f, &|x| allowed(r, x), tags) {
                return Some(made(&fl, r["item_cost"].as_i64()?, true, false, Made::Tool { tool, damage }));
            }
        }
        for (kind, tip) in [("casting_table_tipping", true), ("casting_table_tipped_clearing", false)] {
            if !table { break; }
            for (_, r) in list(kind).filter(|(_, r)| matches(&r["tools"], m, tags)) {
                let Some(amount) = fluid_amount(&r["fluid"], &f.id, tags) else { continue };
                let id = r["modifier"].as_str()?;
                if tip != f.potion.is_some() || build(t, tags).level(id) <= 0.0 { continue; }
                let mut new = t.clone();
                let old = match &f.potion { Some(p) => new.data.insert(id.to_owned(), p.clone()), None => new.data.remove(id) };
                if old == f.potion { continue; }
                return Some(Cast { amount, time: r["cooling_time"].as_i64().unwrap_or(20), consumed: true, switch: false, made: Made::Tool { tool: new, damage: m.damage } });
            }
        }
    }
    for (_, r) in list(on("table_tool_casting", "basin_tool_casting")).filter(|(_, r)| fits(r)) {
        let id = r["result"].as_str()?;
        let stats = tool::material_slots(&DATA, id);
        let purpose = r["cast_purpose"].as_str().unwrap_or("maybe_material");
        let at = if purpose == "maybe_material" { stats.len() as i64 - 1 } else { purpose_index(r) };
        let Some(fl) = flow(&f.id, tags).filter(|x| allowed(r, x.material) && stats.get(at.max(0) as usize).is_some_and(|(s, _)| stat_ok(x.material, s))) else { continue };
        let extra: Vec<String> = r["extra_materials"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let offset = usize::from(purpose == "consumed_offset" && !extra.is_empty());
        let mut mats: Vec<String> = extra[..offset].to_vec();
        if purpose == "second_material" { mats.push(fl.material.into()); }
        if matches!(purpose, "first_material" | "second_material") || (purpose == "maybe_material" && stats.len() > 1) { mats.push(m.material.clone()?); }
        if purpose != "second_material" { mats.push(fl.material.into()); }
        mats.extend_from_slice(&extra[offset..]);
        let tool = Tool { id: short(id).into(), materials: mats, ..Default::default() };
        return Some(made(&fl, r["item_cost"].as_i64()?, purpose != "catalyst", false, Made::Tool { tool, damage: 0 }));
    }
    if let Some(fl) = flow(&f.id, tags) {
        for (_, r) in list(on("table_casting_material", "basin_casting_material")).filter(|(_, r)| fits(r) && allowed(r, fl.material)) {
            let id = r["result"].as_str().or(r["result"]["item"].as_str())?;
            if !part_ok(id, fl.material) { continue; }
            return Some(made(&fl, r["item_cost"].as_i64()?, r["cast_consumed"] == true, r["switch_slots"] == true, Made::Part { id, material: fl.material.into() }));
        }
    }
    let fixed = |r: &'static Value, amount: i64, x: Made| Cast { amount, time: r["cooling_time"].as_i64().unwrap_or(0), consumed: r["cast_consumed"] == true, switch: r["switch_slots"] == true, made: x };
    for (kind, retexture) in [(on("casting_table", "casting_basin"), false), (on("retextured_casting_table", "retextured_casting_basin"), true)] {
        for (_, r) in list(kind).filter(|(_, r)| fits(r)) {
            if r["result"]["tag"].as_str().is_some_and(|t| tags.item_of(t).is_none()) { continue; }
            if let Some(n) = fluid_amount(&r["fluid"], &f.id, tags) { return Some(fixed(r, n, Made::Item(&r["result"], retexture))); }
        }
    }
    mold?;
    if table {
        for (_, r) in list("table_duplication").filter(|(_, r)| fits(r)) {
            if let Some(n) = fluid_amount(&r["fluid"], &f.id, tags) { return Some(fixed(r, n, Made::Copy)); }
        }
        if f.potion.is_some() {
            for (_, r) in list("casting_table_potion").filter(|(_, r)| matches(&r["bottle"], m, tags)) {
                let Some(n) = fluid_amount(&r["fluid"], &f.id, tags) else { continue };
                return Some(Cast { amount: n, time: r["cooling_time"].as_i64().unwrap_or(5), consumed: true, switch: false, made: Made::Potion(r["result"].as_str()?) });
            }
        }
    }
    list(on("table_filling", "basin_filling")).filter(|(_, r)| r["container"] == m.id.as_str()).find_map(|(_, r)| {
        let (n, v) = fill_item(m, &f.with(r["fluid_amount"].as_i64()?), tags)?;
        Some(Cast { amount: n, time: 5, consumed: true, switch: false, made: Made::Filled(v) })
    })
}
fn purpose_index(r: &Value) -> i64 {
    match r["cast_purpose"].as_str().unwrap_or("maybe_material") { "maybe_material" => -1, "first_material" | "consumed_offset" => 1, _ => 0 }
}
/// Cambia el material de una pieza de la herramienta con metal fundido; si no es un compuesto, además repara.
fn swap(m: &Item, t: &Tool, index: i64, cost: i64, f: &Fluid, allowed: &dyn Fn(&str) -> bool, tags: &dyn Tags) -> Option<(Flow, Tool, i64)> {
    let stats = tool::material_slots(&DATA, &t.id);
    let i = if index < 0 { stats.len() as i64 + index } else { index } as usize;
    let (stat, _) = stats.get(i)?;
    let now = t.materials.get(i)?;
    let fl = flow(&f.id, tags).filter(|x| allowed(x.material) && x.material != now && stat_ok(x.material, stat))
        .or_else(|| composite(&f.id, now, tags).filter(|x| allowed(x.material) && stat_ok(x.material, stat)))?;
    let mut new = t.clone();
    new.materials[i] = fl.material.into();
    let b = validate(&new, tags).ok()?;
    let s = short(stat);
    let per = if fl.composite || !(matches!(s, "head" | "limb" | "skull" | "slime") || s.starts_with("plating_")) { 0.0 } else { DATA.stats(fl.material, stat)?["durability"].as_f64().unwrap_or(0.0) as f32 };
    let fix = if per > 0.0 && m.damage > 0 { repair_factor(&b, per * cost as f32 / 3.0) as i64 } else { 0 };
    Some((fl, new, (m.damage - fix.max(0)).clamp(0, b.stat("durability") as i64)))
}

/// Moldear arena o clic con algo en la mano: receta con ese material y ese patrón (puede no haber).
pub fn molding(table: bool, material: &Item, pattern: Option<&Item>, tags: &dyn Tags) -> Option<(&'static Value, bool)> {
    list(if table { "molding_table" } else { "molding_basin" }).find(|(_, r)| {
        matches(&r["material"], material, tags) && match (r.get("pattern"), pattern) { (None, None) => true, (Some(p), Some(i)) => matches(p, i, tags), _ => false }
    }).map(|(_, r)| (&r["result"], r.get("pattern").is_some() && r["pattern_consumed"] == true))
}

// ------------------------------------------------------------- estructura

pub type Pos = [i32; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Floor, Wall }
/// Lo que la detección pregunta al mundo.
pub trait Site {
    /// Hueco válido (aire, o algo que cabe dentro).
    fn inner(&self, p: Pos) -> bool;
    /// Bloque de la fundición que vale ahí; `Some(true)` si es un tanque de combustible.
    fn part(&self, p: Pos, role: Role) -> Option<bool>;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Structure { pub min: Pos, pub max: Pos, pub tanks: Vec<Pos> }
#[derive(Clone, Debug, PartialEq)]
pub struct Fault { pub at: Option<Pos>, pub key: &'static str, pub size: Option<(i32, i32)> }
const LIMIT: i32 = 14;
const HEIGHT: i32 = 64;

impl Structure {
    /// Tamaño del hueco: x, y, z.
    pub fn inner(&self) -> (i64, i64, i64) { (i64::from(self.max[0] - self.min[0] - 1), i64::from(self.max[1] - self.min[1]), i64::from(self.max[2] - self.min[2] - 1)) }
    pub fn contains(&self, p: Pos) -> bool { (0..3).all(|i| p[i] >= self.min[i] && p[i] <= self.max[i]) }
}
fn fault(at: Pos, key: &'static str) -> Fault { Fault { at: Some(at), key, size: None } }
fn layer(s: &dyn Site, frame: bool, a: Pos, b: Pos, tanks: &mut Vec<Pos>) -> Result<(), Fault> {
    let y = a[1];
    for x in a[0] + 1..b[0] { for z in a[2] + 1..b[2] { if !s.inner([x, y, z]) { return Err(fault([x, y, z], "invalid_inner_block")); } } }
    let mut found = vec![];
    let mut test = |p: Pos, key| match s.part(p, Role::Wall) { None => Err(fault(p, key)), Some(t) => { if t { found.push(p); } Ok(()) } };
    if frame { for p in [a, [a[0], y, b[2]], [b[0], y, a[2]], b] { test(p, "invalid_wall_frame")?; } }
    for x in a[0] + 1..b[0] { test([x, y, a[2]], "invalid_wall_block")?; test([x, y, b[2]], "invalid_wall_block")?; }
    for z in a[2] + 1..b[2] { test([a[0], y, z], "invalid_wall_block")?; test([b[0], y, z], "invalid_wall_block")?; }
    tanks.extend(found);
    Ok(())
}
fn floor(s: &dyn Site, frame: bool, a: Pos, b: Pos, tanks: &mut Vec<Pos>) -> Result<(), Fault> {
    let y = a[1];
    if frame {
        for x in a[0]..=b[0] { for z in a[2]..=b[2] {
            if x != a[0] && x != b[0] && z != a[2] && z != b[2] { continue; }
            // el marco del suelo admite lo mismo que una pared
            match s.part([x, y, z], Role::Wall) { None => return Err(fault([x, y, z], "invalid_floor_frame")), Some(true) => tanks.push([x, y, z]), _ => {} }
        } }
    }
    for z in a[2] + 1..b[2] { for x in a[0] + 1..b[0] { if s.part([x, y, z], Role::Floor).is_none() { return Err(fault([x, y, z], "invalid_floor_block")); } } }
    Ok(())
}
/// Busca la estructura detrás del controlador, que mira hacia `facing` (dx, dz). El segundo valor es por qué no crece.
pub fn detect(s: &dyn Site, controller: Pos, facing: (i32, i32), frame: bool) -> Result<(Structure, Option<Fault>), Fault> {
    let mut c = [controller[0] - facing.0, controller[1], controller[2] - facing.1];
    let mut low = false;
    if !s.inner(c) {
        // el controlador puede estar en el marco del suelo
        if !frame { return Err(fault(c, "invalid_inner_block")); }
        c[1] += 1;
        low = true;
        if !s.inner(c) { return Err(fault(c, "invalid_inner_block")); }
    }
    let reach = |dx: i32, dz: i32| { let mut n = 0; while n <= LIMIT && s.inner([c[0] + dx * n, c[1], c[2] + dz * n]) { n += 1; } n };
    let (n, so, e, w) = (reach(0, -1), reach(0, 1), reach(1, 0), reach(-1, 0));
    let (xd, zd) = (e + w - 1, n + so - 1);
    if xd > LIMIT || zd > LIMIT { return Err(Fault { at: None, key: "too_large", size: Some((xd, zd)) }); }
    let (a, b) = ([c[0] - w, c[1], c[2] - n], [c[0] + e, c[1], c[2] + so]);
    let up = |p: Pos, d: i32| [p[0], p[1] + d, p[2]];
    let mut tanks = vec![];
    layer(s, frame, a, b, &mut tanks)?;
    let mut left = HEIGHT - 1;
    let mut bottom = -1;
    if !low { while bottom > -left && layer(s, frame, up(a, bottom), up(b, bottom), &mut tanks).is_ok() { bottom -= 1; } }
    left += bottom + 1;
    floor(s, frame, up(a, bottom), up(b, bottom), &mut tanks)?;
    let mut top = 1;
    let mut why = None;
    while top < left { match layer(s, frame, up(a, top), up(b, top), &mut tanks) { Ok(()) => top += 1, Err(f) => { why = Some(f); break; } } }
    Ok((Structure { min: up(a, bottom), max: up(b, top - 1), tanks }, why))
}
/// ¿Se puede añadir una capa encima?
pub fn can_grow(s: &dyn Site, st: &Structure, frame: bool) -> bool {
    let y = st.max[1] + 1;
    st.max[1] - st.min[1] < HEIGHT && layer(s, frame, [st.min[0], y, st.min[2]], [st.max[0], y, st.max[2]], &mut vec![]).is_ok()
}
/// Lo que mide la fundición (o la fundidora): huecos, capacidad y gasto por pulso.
pub fn measure(st: &Structure, foundry: bool) -> (usize, i64, i64) {
    let (x, y, z) = st.inner();
    let n = (x * y * z) as usize;
    if foundry { (n, INGOT * 8 * (x + 2) * (y + 1) * (z + 2), 1 + (2 * ((x + 2) * y) + 2 * (y * z) + (x + 2) * (z + 2)) / 18) } else { (n, INGOT * 12 * x * y * z, 1 + (2 * (x * y) + 2 * (y * z) + x * z) / 15) }
}
