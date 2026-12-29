use serde::Deserialize; use std::collections::{BTreeMap, HashMap}; type Pos=[i32;3];
#[allow(dead_code)]
#[derive(Deserialize, Default)]
pub struct PartNode { #[serde(default = "none")] pub index: i64, #[serde(default)] pub mats: HashMap<String, String> }
fn none() -> i64 { -1 }
#[allow(dead_code)]
#[derive(Deserialize, Default)]
pub struct Node { #[serde(default)] pub parts: Vec<PartNode>, #[serde(default)] pub mods: HashMap<String, String>, #[serde(default)] pub tinted: serde_json::Map<String, serde_json::Value>, #[serde(default)] pub draw: Draw }

/// Un dibujo encima de las piezas: `k` fijo, o uno de `m` según lo que diga `pick`.
#[allow(dead_code)]
#[derive(Deserialize, Default, Clone)]
pub struct Over { #[serde(default)] pub k: String, #[serde(default)] pub pick: String, #[serde(default)] pub m: HashMap<String, String>, #[serde(default)] pub tank: String, #[serde(default, rename = "if")] pub when: Option<(Vec<String>, usize, bool)> }
#[allow(dead_code)]
#[derive(Deserialize, Default, Clone)]
pub struct First { #[serde(default)] pub r#mod: String, pub l: Vec<Over> }
#[allow(dead_code)]
#[derive(Deserialize, Default, Clone)]
pub struct Draw { #[serde(default)] pub first: Vec<First>, #[serde(default)] pub mods: HashMap<String, Vec<Over>> }
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct Shape { pub size: Pos, pub blocks: String }
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct Kind { pub sea: bool, pub palettes: Vec<HashMap<char, String>>, pub trees: Vec<(String, i32)>, pub grasses: Vec<(String, i32)>, pub vines: Option<String> }
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct Islands { pub shapes: Vec<Shape>, pub kinds: BTreeMap<String, Kind> }
