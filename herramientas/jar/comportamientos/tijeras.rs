//! Tijeras de un mod: hacen todo lo que las normales (`ShearsItem`). El juego pregunta por cada acción (`can_perform_action`);
//! el botín de Minecraft mira el objeto `minecraft:shears`, así que al cargar las tablas se añaden las del mod.
use mod_api::serde_json::{json, Value};
use mod_api::{CanPerformActionEvent, ItemAbilityContext, ItemPart, LootTableLoadEvent};

const HACE: [&str; 6] = ["shears_carve", "shears_dig", "shears_disarm", "shears_harvest", "shears_remove_armor", "shears_trim"];

pub struct Tijeras;

#[mod_api::sunrise_part]
impl ItemPart for Tijeras {
    fn can_perform_action(&self, _: &ItemAbilityContext<'_>, event: &mut CanPerformActionEvent<'_>) {
        if HACE.contains(&event.ability) {
            event.can_perform = true;
        }
    }
}

/// Donde una tabla pide las tijeras normales, valen también `mias` (como `MatchToolShears` en Java).
pub fn botin(event: &mut LootTableLoadEvent<'_>, mias: &[&str]) {
    cambia(event.table, mias);
}
fn cambia(v: &mut Value, mias: &[&str]) {
    // El juego solo mira un objeto (o una etiqueta) por condición: una para cada tijera.
    let modelo = match &*v {
        Value::String(s) if s == "minecraft:tool/can_shear" => Some(json!({"type": "minecraft:match_tool", "predicate": {"items": ""}})),
        Value::Object(o) if ["type", "condition"].iter().any(|k| o.get(*k).and_then(Value::as_str) == Some("minecraft:match_tool")) => {
            // Las que lo piden escrito allí mismo.
            let que = o.get("predicate").and_then(|p| p.get("items"));
            let normal = |x: &Value| x == "minecraft:shears";
            if !que.is_some_and(|q| normal(q) || q.as_array().is_some_and(|a| a.iter().any(normal))) {
                return;
            }
            Some(v.clone())
        }
        _ => None,
    };
    if let Some(modelo) = modelo {
        let mut todas = vec![v.clone()];
        for x in mias {
            let mut otra = modelo.clone();
            otra["predicate"]["items"] = Value::from(*x);
            todas.push(otra);
        }
        *v = json!({"type": "minecraft:any_of", "terms": todas});
        return;
    }
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| cambia(x, mias)),
        Value::Object(o) => o.values_mut().for_each(|x| cambia(x, mias)),
        _ => {}
    }
}
