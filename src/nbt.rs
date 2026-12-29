//! Atajos para leer y escribir NBT.
use mod_api::{Compound, JavaString, Tag};
use serde_json::Value;

pub fn s(v: &str) -> Tag { Tag::String(JavaString::from(v)) }
pub fn f(v: f32) -> Tag { Tag::Float(v.to_bits()) }
pub fn d(v: f64) -> Tag { Tag::Double(v.to_bits()) }
pub fn b(v: bool) -> Tag { Tag::Byte(v.into()) }
pub fn map<const N: usize>(e: [(&str, Tag); N]) -> Tag { Tag::Compound(comp(e)) }
pub fn comp<const N: usize>(e: [(&str, Tag); N]) -> Compound { e.into_iter().map(|(k, v)| (JavaString::from(k), v)).collect() }

pub fn text(t: &Tag) -> Option<String> { match t { Tag::String(x) => Some(x.to_string_lossy()), _ => None } }
pub fn list(t: Option<&Tag>) -> &[Tag] { match t { Some(Tag::List(l)) => l, _ => &[] } }
pub fn num(t: &Tag) -> Option<f64> {
    Some(match t {
        Tag::Byte(v) => f64::from(*v),
        Tag::Short(v) => f64::from(*v),
        Tag::Int(v) => f64::from(*v),
        Tag::Long(v) => *v as f64,
        Tag::Float(v) => f64::from(f32::from_bits(*v)),
        Tag::Double(v) => f64::from_bits(*v),
        _ => return None,
    })
}
pub trait Get {
    fn at(&self, key: &str) -> Option<&Tag>;
    fn int(&self, key: &str) -> i64 { self.at(key).and_then(num).unwrap_or(0.0) as i64 }
    fn str(&self, key: &str) -> Option<String> { self.at(key).and_then(text) }
}
impl Get for Compound { fn at(&self, key: &str) -> Option<&Tag> { self.get(&JavaString::from(key)) } }
impl Get for Tag { fn at(&self, key: &str) -> Option<&Tag> { self.get(key) } }

/// JSON de los datos del mod a NBT.
pub fn from_json(v: &Value) -> Tag {
    match v {
        Value::Null => Tag::End,
        Value::Bool(x) => b(*x),
        Value::Number(n) => n.as_i64().and_then(|i| i32::try_from(i).ok()).map_or_else(|| d(n.as_f64().unwrap_or(0.0)), Tag::Int),
        Value::String(x) => s(x),
        Value::Array(a) => Tag::List(a.iter().map(from_json).collect()),
        Value::Object(o) => Tag::Compound(o.iter().map(|(k, x)| (JavaString::from(k.as_str()), from_json(x))).collect()),
    }
}
