//! Plantilla para conectarse con el puente. Cambia `mi_mod` por el id de tu mod en todo el
//! archivo. No depende del puente: si no está instalado, tu mod funciona igual.
use mod_api::{Hooks, HostRegistries, Registrar, RegistrationContext, RegistryKey, RegistryOptions, ServerHost};
use serde_json::{Value, json};
use std::sync::Arc;

// Contrato v1: copia estas líneas tal cual; el tipo no cambia nunca.
type Puerta = Arc<dyn Fn(&mut dyn ServerHost, &str, &str) -> Result<String, String> + Send + Sync>;
const PUERTA: RegistryKey<Puerta> = RegistryKey::new("mi_mod:puerta_v1");
const PUENTE: RegistryKey<Puerta> = RegistryKey::new("puente:puerta_v1");

/// Pide algo al puente. Da error si no está instalado; eso no es un fallo de tu mod.
fn puente(host: &mut dyn ServerHost, op: &str, entrada: Value) -> Result<Value, String> {
    // La puerta se copia antes de llamarla: así `host` queda libre.
    let puerta = host
        .registry(PUENTE)
        .and_then(|r| r.by_id("puente:puerta").map(|(_, p)| p.clone()))
        .ok_or("el puente no está instalado")?;
    let texto = puerta(host, op, &entrada.to_string())?;
    serde_json::from_str(&texto).map_err(|e| e.to_string())
}

/// Lo que tu mod responde. Solo `anuncio` es obligatorio.
fn puerta(host: &mut dyn ServerHost, op: &str, entrada: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(entrada).map_err(|e| e.to_string())?;
    match op {
        // 1. Quién eres y qué ofreces.
        "anuncio" => Ok(json!({
            "contrato": [1, 0], "mod": "mi_mod", "version": env!("CARGO_PKG_VERSION"),
            "datos": [{"tipo": "mi_mod:temperatura", "version": [1, 0]}],
            "servicios": [{"nombre": "mi_mod:sumar", "firma": "(a:entero,b:entero)->entero", "version": [1, 0]}],
            "escucha": ["puente:listo"],
        })
        .to_string()),
        // 2. Tus datos, para que otros mods los lean.
        "datos" if v["tipo"] == "mi_mod:temperatura" => {
            Ok(json!([{"id": "minecraft:lava", "valor": {"grados": 1000}}]).to_string())
        }
        // 3. Tus funciones, para que otros mods las usen.
        "servicio" if v["nombre"] == "mi_mod:sumar" => {
            let numero = |n: &str| v["args"][n].as_i64().ok_or(format!("falta {n}"));
            let suma = numero("a")?.checked_add(numero("b")?).ok_or("número demasiado grande")?;
            Ok(json!({"suma": suma}).to_string())
        }
        // 4. Todos los mods están leídos: ya puedes pedir datos de los demás.
        "aviso" if v["tipo"] == "puente:listo" => {
            let materiales = puente(host, "datos", json!({"tipo": "puente:material", "version": [1, 0]}))?;
            let cuantos = materiales["entradas"].as_array().map_or(0, Vec::len);
            log::info!("mi_mod: el puente conoce {cuantos} entradas de materiales");
            Ok("{}".to_owned())
        }
        "aviso" => Ok("{}".to_owned()),
        _ => Err(format!("no conozco «{op}»")),
    }
}

#[derive(Default)]
struct MiMod;

#[mod_api::sunrise_mod]
impl Hooks for MiMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_registry(PUERTA, RegistryOptions::new());
        r.register_entry(PUERTA, "mi_mod:puerta", Arc::new(puerta));
    }
}
