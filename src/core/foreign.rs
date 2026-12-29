//! Metales que Tinkers' no conoce y que otro mod anuncia por el puente (`puente:material`): fundido y moldeo
//! con las cantidades propias de este mod. Sin nada del juego.
use super::data::DATA;
use super::recipes::{list, Item};
use super::smeltery::{time_for, Cast, Fluid, Made, Melt, Rate, INGOT, NUGGET};
use super::tool::Tags;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, LazyLock, RwLock};

const BLOCK: i64 = 9 * INGOT;
/// La temperatura que se admite; fuera de aquí ningún combustible tiene sentido.
const TEMPERATURES: std::ops::RangeInclusive<i64> = 1..=3000;
/// Formas del contrato: (nombre, mB al fundir, veces el tiempo de un lingote si es mineral).
const FORMS: [(&str, i64, Option<f32>); 5] = [("nugget", NUGGET, None), ("ingot", INGOT, None), ("storage_block", BLOCK, None), ("raw_material", INGOT, Some(1.5)), ("ore", 2 * INGOT, Some(2.5))];

#[derive(Debug, Default, PartialEq)]
pub struct Metal {
    pub name: String,
    pub fluid: String,
    pub temperature: i64,
    /// Objeto -> forma (índice de `FORMS`).
    pub inputs: BTreeMap<String, usize>,
    /// Lo que sale al moldear: pepita, lingote y bloque.
    pub outputs: [Option<String>; 3],
}

static METALS: RwLock<Option<Arc<Vec<Metal>>>> = RwLock::new(None);
fn metals() -> Arc<Vec<Metal>> { METALS.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone().unwrap_or_default() }
pub fn set(m: Vec<Metal>) { *METALS.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(m)); }
pub fn is_fluid(id: &str) -> bool { metals().iter().any(|m| m.fluid == id) }

/// Etiquetas de metal que ya usan las recetas del mod: `c:ingots/x` y `c:molten_x`.
static USED: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    fn walk(v: &'static Value, out: &mut HashSet<&'static str>) {
        match v {
            Value::Object(o) => for (k, v) in o { if k == "tag" && let Some(t) = v.as_str() { out.insert(t); } else if k != "_cond" { walk(v, out); } },
            Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = HashSet::new();
    DATA.recipes.values().for_each(|v| walk(v, &mut out));
    out.retain(|t| t.starts_with("c:ingots/") || t.starts_with("c:molten_"));
    out
});
fn known(name: &str) -> bool { USED.contains(format!("c:ingots/{name}").as_str()) || USED.contains(format!("c:molten_{name}").as_str()) }

/// Lo que hace falta saber del juego para creer un anuncio.
pub trait World: Tags {
    fn item(&self, id: &str) -> bool;
    fn has_fluid(&self, id: &str) -> bool;
}

/// ¿Lo funde ya alguna receta del mod?
fn already_melts(id: &str, world: &dyn World) -> bool {
    let i = Item { id: id.into(), count: 1, ..Default::default() };
    ["melting", "ore_melting", "damagable_melting"].iter().any(|k| list(k).any(|(_, r)| super::recipes::matches(&r["ingredient"], &i, world)))
}

/// Las entradas de `puente:material`, ya en orden de preferencia, a metales. Lo que no cuadra se descarta y se cuenta en `log`.
pub fn read(entries: &[Value], world: &dyn World, log: &mut Vec<String>) -> Vec<Metal> {
    let mut by_name: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for e in entries { if let Some(id) = e["id"].as_str().filter(|n| !known(n)) { by_name.entry(id).or_default().push(e); } }
    let mut out = vec![];
    for (name, entries) in by_name {
        // el primero que trae un fluido válido fija fluido, temperatura y lo que se moldea
        let Some((owner, mut m)) = entries.iter().find_map(|e| Some((*e, fluid_of(name, e, world, log)?))) else { continue };
        for e in entries {
            let origin = e["origen"].as_str().unwrap_or("");
            let value = &e["valor"];
            let formas = value["formas"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((FORMS.iter().position(|f| f.0 == k)?, v)));
            let items = value["items"].as_array().into_iter().flatten().map(|v| (1, v));
            for (form, v) in formas.chain(items) {
                let Some(item) = v.as_str() else { log.push(format!("{name} de {origin}: un objeto no es un texto: {v}")); continue };
                // lo que anuncia un mod tiene que ser suyo; lo de las etiquetas lo pone el módulo del puente
                if origin != "puente" && item.split_once(':').map(|x| x.0) != Some(origin) { log.push(format!("{name} de {origin}: {item} no es de ese mod")); continue; }
                if !world.item(item) { log.push(format!("{name} de {origin}: no existe el objeto {item}")); continue; }
                if already_melts(item, world) { log.push(format!("{name} de {origin}: {item} ya se funde en Tinkers'")); continue; }
                match m.inputs.get(item) {
                    // `items` repite como lingote lo que `formas` ya clasificó
                    Some(&f) if f != form && form != 1 => { log.push(format!("{name}: {item} aparece con dos formas")); m.inputs.insert(item.into(), FORMS.len()); }
                    Some(_) => {}
                    None => { m.inputs.insert(item.into(), form); }
                }
                if std::ptr::eq(e, owner) && form < 3 { m.outputs[form].get_or_insert_with(|| item.into()); }
            }
        }
        out.push(m);
    }
    reject_shared(&mut out, log);
    out
}

fn fluid_of(name: &str, e: &Value, world: &dyn World, log: &mut Vec<String>) -> Option<Metal> {
    let v = e["valor"].get("fundido")?;
    let origin = e["origen"].as_str().unwrap_or("");
    let mut no = |why: String| { log.push(format!("{name} de {origin}: {why}")); None };
    let Some(fluid) = v["fluido"].as_str() else { return no("«fundido» sin fluido".into()) };
    let Some(temperature) = v["temperatura"].as_i64().filter(|t| TEMPERATURES.contains(t)) else { return no(format!("temperatura absurda: {}", v["temperatura"])) };
    if fluid.split_once(':').map(|x| x.0) != Some(origin) || matches!(origin, "minecraft" | "tconstruct") { return no(format!("el fluido {fluid} no es de ese mod")); }
    if !world.has_fluid(fluid) { return no(format!("no existe el fluido {fluid}")); }
    if let Some(t) = USED.iter().find(|t| t.starts_with("c:molten_") && world.fluid(fluid, t)) { return no(format!("el fluido {fluid} ya está en {t}")); }
    Some(Metal { name: name.into(), fluid: fluid.into(), temperature, ..Default::default() })
}

/// Un objeto o un fluido que reclaman dos metales no es de ninguno: si no, se cambiaría uno por otro.
fn reject_shared(metals: &mut Vec<Metal>, log: &mut Vec<String>) {
    let (mut seen, mut fluids): (BTreeMap<String, u32>, BTreeMap<String, u32>) = Default::default();
    for m in metals.iter() { *fluids.entry(m.fluid.clone()).or_default() += 1; for i in m.inputs.keys() { *seen.entry(i.clone()).or_default() += 1; } }
    metals.retain(|m| { let ok = fluids[&m.fluid] == 1; if !ok { log.push(format!("{}: el fluido {} es de dos metales", m.name, m.fluid)); } ok });
    for m in metals.iter_mut() {
        m.inputs.retain(|i, f| { let ok = seen[i] == 1 && *f < FORMS.len(); if seen[i] > 1 { log.push(format!("{}: {i} está en dos metales", m.name)); } ok });
        let inputs = &m.inputs;
        for (form, o) in m.outputs.iter_mut().enumerate() { if o.as_ref().is_some_and(|o| inputs.get(o) != Some(&form)) { *o = None; } }
    }
}

pub fn melt(i: &Item, rate: Rate) -> Option<Melt> {
    let all = metals();
    let (m, form) = all.iter().find_map(|m| Some((m, *m.inputs.get(&i.id)?)))?;
    let (_, amount, ore) = FORMS[form];
    // como las recetas de estaño: el mineral y el metal en bruto crecen con la máquina y tardan más
    let time = ore.map_or_else(|| time_for(m.temperature, amount), |f| ((f64::from(m.temperature as i32 + 300)).powf(f64::from(0.585f32)) * f64::from(f) + 0.5).floor() as i64);
    let amount = if ore.is_some() { rate.apply("metal", amount) } else { amount };
    Some(Melt { temperature: m.temperature, time, output: Fluid::new(&m.fluid, amount), byproducts: vec![] })
}

/// Con los mismos moldes y gasto que las recetas de estaño: lingote y pepita en la mesa, bloque en la cuenca.
pub fn cast(table: bool, mold: Option<&Item>, f: &Fluid, tags: &dyn Tags) -> Option<Cast> {
    let all = metals();
    let m = all.iter().find(|m| m.fluid == f.id)?;
    let (form, consumed) = match (table, mold) {
        (false, None) => (2, false),
        (true, Some(mold)) => [1, 0].into_iter().find_map(|form| {
            let is = |use_: &str| tags.has(&mold.id, &format!("tconstruct:casts/{use_}_use/{}", FORMS[form].0));
            if is("multi") { Some((form, false)) } else { is("single").then_some((form, true)) }
        })?,
        _ => return None,
    };
    let amount = FORMS[form].1;
    Some(Cast { amount, time: time_for(m.temperature, amount), consumed, switch: false, made: Made::Id(m.outputs[form].clone()?) })
}
