//! Formas de los JSON de dibujo (`assets`) y de las islas, leídas de `serde_json::Value`. Sin `serde` con `derive`:
//! compila las librerías del juego de otra forma e impide cargar otros mods a la vez.
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

pub trait De: Sized { fn de(v: &Value) -> Result<Self, String>; }
fn want<T>(x: Option<T>, what: &str, v: &Value) -> Result<T, String> { x.ok_or_else(|| format!("se esperaba {what}: {v}")) }
impl De for String { fn de(v: &Value) -> Result<Self, String> { want(v.as_str().map(str::to_owned), "texto", v) } }
impl De for bool { fn de(v: &Value) -> Result<Self, String> { want(v.as_bool(), "sí o no", v) } }
impl De for i64 { fn de(v: &Value) -> Result<Self, String> { want(v.as_i64(), "entero", v) } }
impl De for i32 { fn de(v: &Value) -> Result<Self, String> { want(v.as_i64().and_then(|n| n.try_into().ok()), "entero", v) } }
impl De for usize { fn de(v: &Value) -> Result<Self, String> { want(v.as_u64().and_then(|n| n.try_into().ok()), "índice", v) } }
impl De for char { fn de(v: &Value) -> Result<Self, String> { want(v.as_str().and_then(one), "una letra", v) } }
fn one(s: &str) -> Option<char> { let mut c = s.chars(); c.next().filter(|_| c.next().is_none()) }
impl De for Map<String, Value> { fn de(v: &Value) -> Result<Self, String> { want(v.as_object().cloned(), "objeto", v) } }
impl<T: De> De for Option<T> { fn de(v: &Value) -> Result<Self, String> { if v.is_null() { Ok(None) } else { T::de(v).map(Some) } } }
fn list(v: &Value) -> Result<&Vec<Value>, String> { want(v.as_array(), "lista", v) }
fn exact(v: &Value, n: usize) -> Result<&Vec<Value>, String> { list(v).and_then(|a| want((a.len() == n).then_some(a), "una lista de otro largo", v)) }
impl<T: De> De for Vec<T> { fn de(v: &Value) -> Result<Self, String> { list(v)?.iter().map(T::de).collect() } }
impl De for [i32; 3] { fn de(v: &Value) -> Result<Self, String> { let a = exact(v, 3)?; Ok([i32::de(&a[0])?, i32::de(&a[1])?, i32::de(&a[2])?]) } }
impl<A: De, B: De> De for (A, B) { fn de(v: &Value) -> Result<Self, String> { let a = exact(v, 2)?; Ok((A::de(&a[0])?, B::de(&a[1])?)) } }
impl<A: De, B: De, C: De> De for (A, B, C) { fn de(v: &Value) -> Result<Self, String> { let a = exact(v, 3)?; Ok((A::de(&a[0])?, B::de(&a[1])?, C::de(&a[2])?)) } }
fn object(v: &Value) -> Result<&Map<String, Value>, String> { want(v.as_object(), "objeto", v) }
impl<T: De> De for HashMap<String, T> { fn de(v: &Value) -> Result<Self, String> { object(v)?.iter().map(|(k, v)| Ok((k.clone(), T::de(v)?))).collect() } }
impl<T: De> De for HashMap<char, T> { fn de(v: &Value) -> Result<Self, String> { object(v)?.iter().map(|(k, x)| Ok((want(one(k), "una letra", v)?, T::de(x)?))).collect() } }
impl<T: De> De for BTreeMap<String, T> { fn de(v: &Value) -> Result<Self, String> { object(v)?.iter().map(|(k, v)| Ok((k.clone(), T::de(v)?))).collect() } }
/// Campo obligatorio (los `Option` pueden faltar).
fn req<T: De>(o: &Map<String, Value>, k: &str) -> Result<T, String> { T::de(o.get(k).unwrap_or(&Value::Null)).map_err(|e| format!("{k}: {e}")) }
/// Campo que puede faltar.
fn opt<T: De + Default>(o: &Map<String, Value>, k: &str) -> Result<T, String> { if o.contains_key(k) { req(o, k) } else { Ok(T::default()) } }

pub struct PartNode { pub index: i64, pub mats: HashMap<String, String> }
impl De for PartNode { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(PartNode { index: if o.contains_key("index") { req(o, "index")? } else { -1 }, mats: opt(o, "mats")? }) } }
#[derive(Default)]
pub struct Node { pub parts: Vec<PartNode>, pub mods: HashMap<String, String>, pub tinted: Map<String, Value>, pub draw: Draw }
impl De for Node { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Node { parts: opt(o, "parts")?, mods: opt(o, "mods")?, tinted: opt(o, "tinted")?, draw: opt(o, "draw")? }) } }
/// Un dibujo encima de las piezas: `k` fijo, o uno de `m` según lo que diga `pick`.
#[derive(Default, Clone)]
pub struct Over { pub k: String, pub pick: String, pub m: HashMap<String, String>, pub tank: String, pub when: Option<(Vec<String>, usize, bool)> }
impl De for Over { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Over { k: opt(o, "k")?, pick: opt(o, "pick")?, m: opt(o, "m")?, tank: opt(o, "tank")?, when: opt(o, "if")? }) } }
#[derive(Default, Clone)]
pub struct First { pub r#mod: String, pub l: Vec<Over> }
impl De for First { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(First { r#mod: opt(o, "mod")?, l: req(o, "l")? }) } }
#[derive(Default, Clone)]
pub struct Draw { pub first: Vec<First>, pub mods: HashMap<String, Vec<Over>> }
impl De for Draw { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Draw { first: opt(o, "first")?, mods: opt(o, "mods")? }) } }

pub struct Shape { pub size: [i32; 3], pub blocks: String }
impl De for Shape { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Shape { size: req(o, "size")?, blocks: req(o, "blocks")? }) } }
pub struct Kind { pub sea: bool, pub palettes: Vec<HashMap<char, String>>, pub trees: Vec<(String, i32)>, pub grasses: Vec<(String, i32)>, pub vines: Option<String> }
impl De for Kind { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Kind { sea: req(o, "sea")?, palettes: req(o, "palettes")?, trees: req(o, "trees")?, grasses: req(o, "grasses")?, vines: req(o, "vines")? }) } }
pub struct Islands { pub shapes: Vec<Shape>, pub kinds: BTreeMap<String, Kind> }
impl De for Islands { fn de(v: &Value) -> Result<Self, String> { let o = object(v)?; Ok(Islands { shapes: req(o, "shapes")?, kinds: req(o, "kinds")? }) } }
/// El texto entero a su forma.
pub fn from_str<T: De>(s: &str) -> Result<T, String> { T::de(&serde_json::from_str(s).map_err(|e| e.to_string())?) }
