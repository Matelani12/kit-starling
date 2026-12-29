//! Módulo de materiales, fuera del núcleo: ofrece `puente:material` a partir de
//! las etiquetas `c:ingots/<metal>`. Entra por la misma puerta que un mod.
use mod_api::{Identifier, ServerHost, TagMembers};
use serde_json::{Value, json};

pub const TIPO: &str = "puente:material";
const PREFIJO: &str = "c:ingots/";

pub fn puerta(host: &mut dyn ServerHost, op: &str, _: &str) -> Result<String, String> {
    match op {
        "anuncio" => Ok(json!({
            "contrato": [1, 0], "mod": "puente", "version": env!("CARGO_PKG_VERSION"),
            "datos": [{"tipo": TIPO, "version": [1, 0]}],
        })
        .to_string()),
        "datos" => Ok(Value::Array(metales(host)?).to_string()),
        "aviso" => Ok("{}".to_owned()),
        _ => Err(format!("el módulo de materiales no conoce «{op}»")),
    }
}

/// Un metal por cada etiqueta `c:ingots/<metal>` que tenga algún objeto.
fn metales(host: &mut dyn ServerHost) -> Result<Vec<Value>, String> {
    let objetos = Identifier::parse("minecraft:item").map_err(|_| "registro de objetos")?;
    let tags = host.tags();
    let mut nombres: Vec<String> = tags
        .registry_tag_names(&objetos)
        .ok_or("las etiquetas aún no están cargadas")?
        .iter()
        .map(ToString::to_string)
        .filter(|n| n.starts_with(PREFIJO))
        .collect();
    nombres.sort();
    let mut salida = Vec::new();
    for etiqueta in nombres {
        let Ok(id) = Identifier::parse(&etiqueta) else { continue };
        let TagMembers::Members(miembros) = tags.registry_tag(&objetos, &id) else { continue };
        if miembros.is_empty() {
            continue;
        }
        let mut items: Vec<String> = miembros.iter().map(ToString::to_string).collect();
        items.sort();
        salida.push(json!({"id": &etiqueta[PREFIJO.len()..], "valor": {"etiqueta": etiqueta, "items": items}}));
    }
    Ok(salida)
}
