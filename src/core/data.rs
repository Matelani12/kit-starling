//! Los datos del mod, leídos una sola vez.
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub type Obj = Map<String, Value>;

fn load(text: &str) -> Obj {
    serde_json::from_str(text).expect("datos generados por bin/conv.py")
}

pub struct Data {
    pub materials: Obj,
    pub modifiers: Obj,
    pub tools: Obj,
    pub layouts: Obj,
    pub recipes: Obj,
    pub fluids: Obj,
    pub render: Obj,
    pub own_tags: Obj,
    /// Colores e iconos de los modificadores y encantamiento al que equivale cada uno.
    pub ui: Value,
}

pub static DATA: LazyLock<Data> = LazyLock::new(|| Data {
    materials: load(include_str!("../gen/materials.json")),
    modifiers: load(include_str!("../gen/modifiers.json")),
    tools: load(include_str!("../gen/tool_definitions.json")),
    layouts: load(include_str!("../gen/station_layouts.json")),
    recipes: load(include_str!("../gen/recipes.json")),
    fluids: load(include_str!("../gen/fluids.json")),
    render: load(include_str!("../gen/material_render.json")),
    own_tags: load(include_str!("../gen/own_tags.json")),
    ui: Value::Object(load(include_str!("../gen/ui.json"))),
});

/// La parte sin variante: `wood#oak` -> `wood`.
pub fn base_material(id: &str) -> &str {
    super::short(id).split('#').next().unwrap_or("")
}

impl Data {
    pub fn material(&self, id: &str) -> Option<&Value> {
        self.materials.get(base_material(id))
    }
    pub fn stats(&self, material: &str, stat: &str) -> Option<&Value> {
        self.material(material)?.get("stats")?.get(stat)
    }
    pub fn tier(&self, material: &str) -> i64 {
        self.material(material).and_then(|m| m["def"]["tier"].as_i64()).unwrap_or(0)
    }
    /// Rasgos de un material para un tipo de estadística, con el respaldo por categoría del original.
    pub fn traits(&self, material: &str, stat: &str) -> Vec<(String, f32)> {
        let Some(t) = self.material(material).and_then(|m| m.get("traits")) else { return vec![] };
        let per = t.get("perStat");
        let list = per
            .and_then(|p| p.get(stat))
            .or_else(|| per.and_then(|p| p.get(category(stat)?)))
            .or_else(|| t.get("default"));
        entries(list)
    }
    pub fn modules(&self, modifier: &str) -> &[Value] {
        self.modifiers.get(super::short(modifier)).and_then(|m| m["modules"].as_array()).map_or(&[], Vec::as_slice)
    }
    pub fn priority(&self, modifier: &str) -> i64 {
        self.modifiers.get(super::short(modifier)).and_then(|m| m["priority"].as_i64()).or_else(|| self.modules(modifier).iter().find_map(module_priority)).unwrap_or(100)
    }
    /// Etiquetas propias de `modifiers` y `materials`, que no son registros del juego.
    pub fn in_own_tag(&self, kind: &str, id: &str, tag: &str) -> bool {
        self.own_tags[kind][tag].as_array().is_some_and(|a| a.iter().any(|v| v == id))
    }
    /// Lo que hace falta para dibujar un material: la variante, o su material base.
    pub fn render(&self, material: &str) -> Option<&Value> {
        self.render.get(&super::short(material).replace('#', "/")).or_else(|| self.render.get(base_material(material)))
    }
    /// Color ARGB de un material.
    pub fn color(&self, material: &str) -> u32 {
        self.render(material).and_then(|r| u32::from_str_radix(r["color"].as_str()?, 16).ok()).unwrap_or(u32::MAX)
    }
    /// Los módulos de una herramienta de un tipo dado.
    pub fn tool_modules<'a>(&'a self, tool: &str, kind: &'a str) -> impl Iterator<Item = &'a Value> + 'a {
        let list: &[Value] = self.tools.get(super::short(tool)).and_then(|t| t["modules"].as_array()).map_or(&[], Vec::as_slice);
        list.iter().filter(move |m| m["type"].as_str().map(super::short) == Some(kind))
    }
}

/// Prioridad que pide un módulo cuando su modificador no fija ninguna (`getPriority` de cada clase).
fn module_priority(m: &Value) -> Option<i64> {
    Some(match super::short(m["type"].as_str()?) {
        "inventory_menu" => 75,
        "projectile_explosion" => 25,
        "conditional_power" | "conditional_melee_damage" | "conditional_mining_speed" | "conditional_stat" => return m["percent"].as_bool()?.then_some(75),
        "swappable_slot" | "swappable_bonus_slot" | "modifier_slot" | "stat_copy" | "blocking" | "smashing" => 50,
        "throwing" | "projectile_bounce" => 110,
        "zoom" | "restore_lost_health" => 10,
        "minimap" => 30,
        _ => return None,
    })
}

fn category(stat: &str) -> Option<&'static str> {
    Some(match super::short(stat) {
        "head" | "handle" | "binding" => "tconstruct:melee_harvest",
        "limb" | "grip" | "bowstring" => "tconstruct:ranged",
        "arrow_head" | "arrow_shaft" | "fletching" => "tconstruct:ammo",
        s if s.starts_with("plating_") || matches!(s, "maille" | "shield_core" | "cuirass" | "slime" | "skull" | "shell" | "laces") => "tconstruct:armor",
        _ => return None,
    })
}

pub fn entries(v: Option<&Value>) -> Vec<(String, f32)> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|e| Some((e["name"].as_str()?.to_owned(), e["level"].as_f64().unwrap_or(1.0) as f32))).collect())
        .unwrap_or_default()
}

pub type Slots = BTreeMap<String, i64>;
