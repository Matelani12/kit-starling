#[path = "/home/user/tinkers2/src/core/shapes.rs"] mod new;
mod old;
use serde_json::{Value, json};
use new::De;
trait Eqv<N> { fn eqv(&self, n: &N) -> bool; }
impl Eqv<new::PartNode> for old::PartNode { fn eqv(&self, n: &new::PartNode) -> bool { self.index == n.index && self.mats == n.mats } }
impl Eqv<new::Over> for old::Over { fn eqv(&self, n: &new::Over) -> bool { self.k == n.k && self.pick == n.pick && self.m == n.m && self.tank == n.tank && self.when == n.when } }
impl Eqv<new::First> for old::First { fn eqv(&self, n: &new::First) -> bool { self.r#mod == n.r#mod && self.l.eqv(&n.l) } }
impl<O: Eqv<N>, N> Eqv<Vec<N>> for Vec<O> { fn eqv(&self, n: &Vec<N>) -> bool { self.len() == n.len() && self.iter().zip(n).all(|(a, b)| a.eqv(b)) } }
impl Eqv<new::Draw> for old::Draw { fn eqv(&self, n: &new::Draw) -> bool { self.first.eqv(&n.first) && self.mods.len() == n.mods.len() && self.mods.iter().all(|(k, v)| n.mods.get(k).is_some_and(|x| v.eqv(x))) } }
impl Eqv<new::Node> for old::Node { fn eqv(&self, n: &new::Node) -> bool { self.parts.eqv(&n.parts) && self.mods == n.mods && self.tinted == n.tinted && self.draw.eqv(&n.draw) } }
impl Eqv<new::Shape> for old::Shape { fn eqv(&self, n: &new::Shape) -> bool { self.size == n.size && self.blocks == n.blocks } }
impl Eqv<new::Kind> for old::Kind { fn eqv(&self, n: &new::Kind) -> bool { self.sea == n.sea && self.palettes == n.palettes && self.trees == n.trees && self.grasses == n.grasses && self.vines == n.vines } }
impl Eqv<new::Islands> for old::Islands { fn eqv(&self, n: &new::Islands) -> bool { self.shapes.eqv(&n.shapes) && self.kinds.len() == n.kinds.len() && self.kinds.iter().all(|(k, v)| n.kinds.get(k).is_some_and(|x| v.eqv(x))) } }
static mut LIST: u64 = 0;
static mut OK: (u64, u64) = (0, 0);
fn check<O: for<'a> serde::Deserialize<'a> + Eqv<N>, N: De>(v: &Value) {
    let s = v.to_string();
    match (serde_json::from_str::<O>(&s), new::from_str::<N>(&s)) {
        (Ok(a), Ok(b)) => { assert!(a.eqv(&b), "distinto: {s}"); unsafe { OK.0 += 1 } }
        (Err(_), Err(_)) => unsafe { OK.1 += 1 },
        // `derive` admite además un objeto escrito como lista (campos por orden); ningún archivo lo usa. Se cuenta aparte.
        (Ok(_), Err(e)) if e.contains("se esperaba objeto: [") => unsafe { LIST += 1 },
        (a, b) => panic!("uno falla y el otro no: viejo ok={} nuevo ok={} {s}", a.is_ok(), b.is_ok()),
    }
}
/// Copias estropeadas: cada campo quitado, a null o de otro tipo, en cualquier profundidad.
fn mutants(v: &Value, out: &mut Vec<Value>) {
    let wrong = [Value::Null, json!(7), json!(-1), json!(1.5), json!("x"), json!("xy"), json!([]), json!({}), json!(true), json!([1, 2]), json!([["a"], 0, true]), json!(3000000000u64)];
    match v {
        Value::Object(o) => for (k, x) in o.iter().take(40) {
            let mut c = o.clone(); c.remove(k); out.push(Value::Object(c));
            for w in &wrong { let mut c = o.clone(); c.insert(k.clone(), w.clone()); out.push(Value::Object(c)); }
            let mut c = o.clone(); let y = c.remove(k).unwrap(); c.insert("zz".into(), y); out.push(Value::Object(c));
            let mut sub = vec![]; mutants(x, &mut sub);
            for m in sub.into_iter().step_by(3) { let mut c = o.clone(); c.insert(k.clone(), m); out.push(Value::Object(c)); }
        },
        Value::Array(a) => for (i, x) in a.iter().take(4).enumerate() {
            for w in &wrong { let mut c = a.clone(); c[i] = w.clone(); out.push(Value::Array(c)); }
            let mut c = a.clone(); c.remove(i); out.push(Value::Array(c));
            let mut sub = vec![]; mutants(x, &mut sub);
            for m in sub.into_iter().step_by(3) { let mut c = a.clone(); c[i] = m; out.push(Value::Array(c)); }
        },
        _ => {}
    }
}
fn nodes(v: &Value, out: &mut Vec<Value>) {
    if let Some(o) = v.as_object() {
        if o.get("type").and_then(Value::as_str) == Some("tconstruct:tool") { out.push(v.clone()); if let Some(s) = o.get("states").and_then(Value::as_object) { out.extend(s.values().cloned()); } }
        o.values().for_each(|x| nodes(x, out));
    } else if let Some(a) = v.as_array() { a.iter().for_each(|x| nodes(x, out)); }
}
fn walk(d: &std::path::Path, out: &mut Vec<Value>) {
    for e in std::fs::read_dir(d).unwrap() { let p = e.unwrap().path(); if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "json") { nodes(&serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap(), out) } }
}
fn main() {
    let mut all = vec![]; walk("/home/user/tinkers2/assets".as_ref(), &mut all);
    for n in &all { check::<old::Node, new::Node>(n); }
    let real = unsafe { OK };
    println!("nodos de modelo: {} -> iguales {} , error en ambos {}", all.len(), real.0, real.1);
    let islands: Value = serde_json::from_str(&std::fs::read_to_string("/home/user/tinkers2/src/gen/islands.json").unwrap()).unwrap();
    check::<old::Islands, new::Islands>(&islands);
    println!("islands.json: iguales ({} formas, {} tipos)", islands["shapes"].as_array().unwrap().len(), islands["kinds"].as_object().unwrap().len());
    let before = unsafe { OK };
    for n in all.iter().step_by(3) { let mut m = vec![]; mutants(n, &mut m); for x in m { check::<old::Node, new::Node>(&x); } }
    let mut m = vec![];
    let mut small = islands.clone(); small["shapes"].as_array_mut().unwrap().truncate(2);
    mutants(&small, &mut m); for x in m { check::<old::Islands, new::Islands>(&x); }
    let after = unsafe { OK };
    println!("estropeados: {} iguales, {} error en ambos, {} objeto-como-lista (solo el viejo lo acepta), ninguna otra diferencia", after.0 - before.0, after.1 - before.1, unsafe { LIST });
}
