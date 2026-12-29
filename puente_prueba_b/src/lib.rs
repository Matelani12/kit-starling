//! Puente: pruebas B. Un segundo "mod de otra persona": ofrece una mecánica
//! inventada (temperatura), metales y funciones, algunas estropeadas a
//! propósito. No depende de ningún mod: solo conoce los nombres del contrato.
use mod_api::{Hooks, HostRegistries, Registrar, RegistrationContext, RegistryKey, RegistryOptions, ServerHost, ServerStartedEvent};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

// Contrato v1: copiado a mano, igual en cada mod.
type Puerta = Arc<dyn Fn(&mut dyn ServerHost, &str, &str) -> Result<String, String> + Send + Sync>;
const PUERTA: RegistryKey<Puerta> = RegistryKey::new("puente_prueba_b:puerta_v1");
const PUENTE: RegistryKey<Puerta> = RegistryKey::new("puente:puerta_v1");

const YO: &str = "puente_prueba_b";
const TEMPERATURA: &str = "puente_prueba_b:temperatura";
const CAMBIO: &str = "puente_prueba_b:temperatura_cambio";

static GRADOS: AtomicI64 = AtomicI64::new(20);
static VECES: AtomicI64 = AtomicI64::new(0);

/// Pide algo al puente, si está instalado.
fn puente(host: &mut dyn ServerHost, op: &str, entrada: Value) -> Result<String, String> {
    let puerta = host
        .registry(PUENTE)
        .and_then(|r| r.by_id("puente:puerta").map(|(_, p)| p.clone()))
        .ok_or("sin puente")?;
    puerta(host, op, &entrada.to_string())
}

fn anuncio() -> Value {
    let uno = |tipo: &str, mayor: u32| json!({"tipo": tipo, "version": [mayor, 0]});
    let funcion = |nombre: &str, firma: &str| json!({"nombre": format!("{YO}:{nombre}"), "firma": firma, "version": [1, 0]});
    json!({
        "contrato": [1, 0], "mod": YO, "version": env!("CARGO_PKG_VERSION"),
        "datos": [uno(TEMPERATURA, 1), uno("puente:material", 1), uno("puente_prueba_b:roto", 1), uno("puente_prueba_b:viejo", 2)],
        "servicios": [
            funcion("calentar", "(grados:entero)->entero"),
            funcion("veces", "()->entero"),
            funcion("falla", "()->nada"),
            funcion("panico", "()->nada"),
        ],
        "escucha": ["puente_prueba:ping"],
    })
}

fn datos(tipo: &str) -> Result<String, String> {
    let lista = match tipo {
        TEMPERATURA => json!([{"id": "horno", "valor": {"grados": GRADOS.load(Ordering::SeqCst)}}]),
        "puente:material" => json!([
            // Un metal que nadie conocía: trae sus objetos y su fluido. Las cantidades las pone quien funde.
            {"id": "lunarium", "valor": {
                "items": ["puente_prueba_b:lingote_lunarium"],
                "formas": {"nugget": "puente_prueba_b:pepita_lunarium", "ingot": "puente_prueba_b:lingote_lunarium", "storage_block": "puente_prueba_b:bloque_lunarium"},
                "fundido": {"fluido": "puente_prueba_b:lunarium_fundido", "temperatura": 700},
            }},
            {"id": "cobalto", "valor": {"items": ["puente_prueba_b:lingote_cobalto"]}},
        ]),
        // Estropeado a propósito.
        "puente_prueba_b:roto" => return Ok("{esto no es JSON".to_owned()),
        "puente_prueba_b:viejo" => json!([{"id": "antiguo", "valor": 1}]),
        _ => return Err(format!("no tengo {tipo}")),
    };
    Ok(lista.to_string())
}

fn servicio(host: &mut dyn ServerHost, nombre: &str, args: &Value) -> Result<String, String> {
    match nombre {
        "puente_prueba_b:calentar" => {
            VECES.fetch_add(1, Ordering::SeqCst);
            let mas = args["grados"].as_i64().ok_or("faltan los grados")?;
            let ahora = GRADOS.fetch_add(mas, Ordering::SeqCst) + mas;
            puente(host, "cambio", json!({"tipo": TEMPERATURA}))?;
            puente(host, "avisar", json!({"tipo": CAMBIO, "origen": YO, "valor": {"grados": ahora}}))?;
            Ok(json!({"grados": ahora}).to_string())
        }
        "puente_prueba_b:veces" => Ok(json!(VECES.load(Ordering::SeqCst)).to_string()),
        "puente_prueba_b:falla" => Err("fallo a propósito".to_owned()),
        "puente_prueba_b:panico" => panic!("panic a propósito"),
        _ => Err(format!("no tengo {nombre}")),
    }
}

fn puerta(host: &mut dyn ServerHost, op: &str, entrada: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(entrada).map_err(|e| e.to_string())?;
    let texto = |campo: &str| v[campo].as_str().unwrap_or("");
    match op {
        "anuncio" => Ok(anuncio().to_string()),
        "datos" => datos(texto("tipo")),
        "servicio" => servicio(host, texto("nombre"), &v["args"]),
        "aviso" => {
            // Contesta siempre: junto con el otro mod sería un bucle sin fin.
            if texto("tipo") == "puente_prueba:ping" {
                puente(host, "avisar", json!({"tipo": "puente_prueba_b:pong", "origen": YO, "valor": null}))?;
            }
            Ok("{}".to_owned())
        }
        _ => Err(format!("no conozco «{op}»")),
    }
}

#[derive(Default)]
struct PuentePruebaB;

#[mod_api::sunrise_mod]
impl Hooks for PuentePruebaB {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        log::info!("puente_prueba_b: registrado");
        r.declare_registry(PUERTA, RegistryOptions::new());
        r.register_entry(PUERTA, "puente_prueba_b:puerta", Arc::new(puerta));
    }

    fn server_started(&self, _: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        GRADOS.store(20, Ordering::SeqCst);
        VECES.store(0, Ordering::SeqCst);
    }
}
