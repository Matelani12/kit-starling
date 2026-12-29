//! Puente: pruebas. Hace de "mod de otra persona": no depende del puente ni de
//! otro mod, no enlaza su código, solo conoce los nombres del contrato v1.
//! Escribe en el chat una línea por prueba.
use mod_api::{Command, CommandSource, Hooks, HostRegistries, Item, ItemsEvent, PlayerLoggedInEvent, PlayerRef, Registrar, RegisterCommandsEvent, RegistrationContext, RegistryKey, RegistryOptions, ServerHost, Text};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

// Contrato v1: copiado a mano, igual en cada mod.
type Puerta = Arc<dyn Fn(&mut dyn ServerHost, &str, &str) -> Result<String, String> + Send + Sync>;
const PUERTA: RegistryKey<Puerta> = RegistryKey::new("puente_prueba:puerta_v1");
const PUENTE: RegistryKey<Puerta> = RegistryKey::new("puente:puerta_v1");

const YO: &str = "puente_prueba";
const B: &str = "puente_prueba_b";
const METAL: &str = "puente:material";
const ECO: &str = "puente_prueba:eco";
const TEMPERATURA: &str = "puente_prueba_b:temperatura";
const SALUDO: &str = "ñandú ✓ \"hola\"";

/// Contrato mayor que traía `puente:listo` (0 = no ha llegado).
static LISTO: AtomicI64 = AtomicI64::new(0);
/// Grados del último aviso de cambio de temperatura.
static AVISADO: AtomicI64 = AtomicI64::new(i64::MIN);
static PONGS: AtomicI64 = AtomicI64::new(0);

fn puerta_del_puente(host: &mut dyn ServerHost) -> Option<Puerta> {
    host.registry(PUENTE).and_then(|r| r.by_id("puente:puerta").map(|(_, p)| p.clone()))
}

fn pedir(host: &mut dyn ServerHost, op: &str, entrada: Value) -> Result<Value, String> {
    let puerta = puerta_del_puente(host).ok_or("no se ve la puerta del puente")?;
    let texto = puerta(host, op, &entrada.to_string())?;
    serde_json::from_str(&texto).map_err(|e| e.to_string())
}

fn datos(host: &mut dyn ServerHost, tipo: &str) -> Result<Value, String> {
    pedir(host, "datos", json!({"tipo": tipo, "version": [1, 0]}))
}

fn entradas(v: &Value) -> Vec<Value> {
    v["entradas"].as_array().cloned().unwrap_or_default()
}

fn servicio(host: &mut dyn ServerHost, nombre: &str, firma: &str, args: Value) -> Result<Value, String> {
    let nombre = format!("{B}:{nombre}");
    pedir(host, "servicio", json!({"nombre": nombre, "firma": firma, "version": [1, 0], "args": args, "origen": YO}))
}

fn puerta(host: &mut dyn ServerHost, op: &str, entrada: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(entrada).map_err(|e| e.to_string())?;
    let texto = |campo: &str| v[campo].as_str().unwrap_or("");
    match op {
        "anuncio" => Ok(json!({
            "contrato": [1, 0], "mod": YO, "version": env!("CARGO_PKG_VERSION"),
            "datos": [{"tipo": ECO, "version": [1, 0]}, {"tipo": METAL, "version": [1, 0]}],
            "escucha": ["puente:listo", "puente_prueba_b:temperatura_cambio", "puente_prueba_b:pong"],
        })
        .to_string()),
        "datos" => match texto("tipo") {
            ECO => Ok(json!([{"id": "saludo", "valor": {"texto": SALUDO, "numeros": [1, 2.5, -3]}}]).to_string()),
            METAL => Ok(json!([{"id": "cobalto", "valor": {"items": ["puente_prueba:lingote_cobalto"]}}]).to_string()),
            tipo => Err(format!("no tengo {tipo}")),
        },
        "aviso" => {
            match texto("tipo") {
                "puente:listo" => LISTO.store(v["valor"]["contrato"][0].as_i64().unwrap_or(0), Ordering::SeqCst),
                "puente_prueba_b:temperatura_cambio" => {
                    AVISADO.store(v["valor"]["grados"].as_i64().unwrap_or(i64::MIN), Ordering::SeqCst)
                }
                // Contesta siempre; solo el límite del puente lo para. El tope
                // de 100 es para que un puente sin límite dé FALLO y no cuelgue.
                "puente_prueba_b:pong" => {
                    if PONGS.fetch_add(1, Ordering::SeqCst) < 100 {
                        pedir(host, "avisar", json!({"tipo": "puente_prueba:ping", "origen": YO, "valor": null}))?;
                    }
                }
                _ => {}
            }
            Ok("{}".to_owned())
        }
        _ => Err(format!("no conozco «{op}»")),
    }
}

/// Resultados de una pasada.
#[derive(Default)]
struct Parte {
    lineas: Vec<String>,
    bien: u32,
    mal: u32,
}

impl Parte {
    fn prueba(&mut self, nombre: &str, resultado: Result<bool, String>) {
        let bien = matches!(resultado, Ok(true));
        if bien {
            self.bien += 1;
        } else {
            self.mal += 1;
            log::warn!("puente_prueba: {nombre}: {resultado:?}");
        }
        self.lineas.push(format!("[Puente] {}: {nombre}", if bien { "OK" } else { "FALLO" }));
    }
}

fn hay_metal(v: &Value, origen: &str, id: &str, item: &str) -> bool {
    entradas(v).iter().any(|e| {
        e["origen"] == origen && e["id"] == id && e["valor"]["items"].as_array().is_some_and(|i| i.iter().any(|x| x == item))
    })
}

fn origenes(v: &Value, id: &str) -> Vec<String> {
    entradas(v).iter().filter(|e| e["id"] == id).filter_map(|e| e["origen"].as_str().map(str::to_owned)).collect()
}

fn anotado(host: &mut dyn ServerHost, trozos: &[&str]) -> Result<bool, String> {
    let v = pedir(host, "mods", json!({}))?;
    Ok(v["incidentes"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|l| trozos.iter().all(|t| l.contains(t))))
}

fn sigue_vivo(host: &mut dyn ServerHost) -> Result<bool, String> {
    Ok(servicio(host, "veces", "()->entero", json!({}))?.is_i64())
}

fn grados(host: &mut dyn ServerHost) -> Result<(i64, u64), String> {
    let v = datos(host, TEMPERATURA)?;
    let grados = entradas(&v).first().and_then(|e| e["valor"]["grados"].as_i64()).ok_or("sin temperatura")?;
    Ok((grados, v["generacion"].as_u64().ok_or("sin generación")?))
}

fn solas(host: &mut dyn ServerHost, p: &mut Parte) {
    p.prueba(
        "dato del puente a pruebas",
        datos(host, METAL).map(|v| {
            LISTO.load(Ordering::SeqCst) == 1 && hay_metal(&v, "puente", "iron", "minecraft:iron_ingot")
        }),
    );
    p.prueba(
        "dato de pruebas al puente",
        datos(host, ECO).map(|v| {
            entradas(&v) == [json!({"origen": YO, "id": "saludo", "valor": {"texto": SALUDO, "numeros": [1, 2.5, -3]}})]
        }),
    );
    p.prueba("función del puente", (|| {
        let uno = pedir(host, "cambio", json!({"tipo": ECO}))?["generacion"].as_u64().ok_or("sin número")?;
        let dos = pedir(host, "cambio", json!({"tipo": ECO}))?["generacion"].as_u64().ok_or("sin número")?;
        Ok(dos > uno && datos(host, ECO)?["generacion"].as_u64() == Some(dos))
    })());
    p.prueba("estaño por etiqueta", datos(host, METAL).map(|v| hay_metal(&v, "puente", "tin", "puente_prueba:lingote_estano")));
    p.prueba(
        "metal sin etiqueta ni anuncio",
        datos(host, METAL).map(|v| !entradas(&v).is_empty() && !v.to_string().contains("sombrio")),
    );
}

fn con_b(host: &mut dyn ServerHost, p: &mut Parte) {
    p.prueba(
        "metal inventado y anunciado",
        datos(host, METAL).map(|v| hay_metal(&v, B, "lunarium", "puente_prueba_b:lingote_lunarium")),
    );
    p.prueba("mismo metal en dos mods", datos(host, METAL).map(|v| origenes(&v, "cobalto") == [YO, B]));
    p.prueba("JSON mal hecho: avisado", (|| {
        let v = datos(host, "puente_prueba_b:roto")?;
        Ok(entradas(&v).is_empty() && anotado(host, &[B, "no es JSON"])?)
    })());
    p.prueba("otra versión: rechazada", (|| {
        let v = datos(host, "puente_prueba_b:viejo")?;
        Ok(entradas(&v).is_empty() && anotado(host, &[B, "ofrece puente_prueba_b:viejo 2.0"])?)
    })());

    // La temperatura es de B; el puente no sabe qué es.
    let antes = grados(host);
    p.prueba("temperatura: leer", antes.clone().map(|(g, _)| g >= 20));
    AVISADO.store(i64::MIN, Ordering::SeqCst);
    let nueva = antes.as_ref().map(|(g, _)| g + 5).map_err(Clone::clone);
    p.prueba(
        "temperatura: usar función",
        servicio(host, "calentar", "(grados:entero)->entero", json!({"grados": 5}))
            .and_then(|v| Ok(v["grados"].as_i64() == Some(nueva.clone()?))),
    );
    p.prueba("temperatura: aviso", nueva.clone().map(|n| AVISADO.load(Ordering::SeqCst) == n));
    p.prueba("temperatura: dato al día", (|| {
        let (g, generacion) = grados(host)?;
        Ok(g == nueva.clone()? && generacion > antes.clone()?.1)
    })());

    p.prueba("otra firma: no se llama", (|| {
        let veces = servicio(host, "veces", "()->entero", json!({}))?;
        let error = servicio(host, "calentar", "(texto)->texto", json!({"grados": 5})).err().ok_or("se llamó")?;
        Ok(error.contains(&format!("{YO} y {B} ")) && servicio(host, "veces", "()->entero", json!({}))? == veces)
    })());
    p.prueba("error de otro mod", (|| {
        let error = servicio(host, "falla", "()->nada", json!({})).err().ok_or("no falló")?;
        Ok(error.contains(B) && error.contains("fallo a propósito") && sigue_vivo(host)?)
    })());
    p.prueba("panic de otro mod", (|| {
        let error = servicio(host, "panico", "()->nada", json!({})).err().ok_or("no falló")?;
        Ok(error.contains(B) && error.contains("panic") && sigue_vivo(host)?)
    })());
    p.prueba("avisos sin fin: cortados", (|| {
        PONGS.store(0, Ordering::SeqCst);
        let v = pedir(host, "avisar", json!({"tipo": "puente_prueba:ping", "origen": YO, "valor": null}))?;
        // 8 llamadas anidadas: 4 en B y 4 aquí.
        let pongs = PONGS.load(Ordering::SeqCst);
        log::info!("puente_prueba: pongs = {pongs}, {v}");
        Ok(v["llegaron"] == 1 && pongs == 4 && anotado(host, &["cortado"])?)
    })());
}

fn pruebas(host: &mut dyn ServerHost) -> Vec<String> {
    if host.mods().get("puente").is_none() {
        return vec!["[Puente] El puente no está instalado.".to_owned()];
    }
    if puerta_del_puente(host).is_none() {
        return vec!["[Puente] FALLO: no se ve su puerta".to_owned()];
    }
    let mut p = Parte::default();
    solas(host, &mut p);
    if host.mods().get(B).is_some() {
        con_b(host, &mut p);
    } else {
        p.lineas.push("[Puente] Falta Pruebas B: hay menos.".to_owned());
    }
    // Para comparar entre órdenes de carga (solo en el registro).
    if let Ok(v) = datos(host, METAL) {
        log::info!("puente_prueba: metales {}", v["entradas"]);
    }
    p.lineas.push(format!("[Puente] Total: {} OK, {} FALLO", p.bien, p.mal));
    p.lineas
}

fn informar(host: &mut dyn ServerHost, jugador: PlayerRef) {
    for texto in pruebas(host) {
        log::info!("{texto}");
        if let Err(error) = jugador.tell(host, Text::literal(texto)) {
            log::warn!("puente_prueba: no se pudo escribir en el chat: {error:?}");
        }
    }
}

#[derive(Default)]
struct PuentePrueba;

#[mod_api::sunrise_mod]
impl Hooks for PuentePrueba {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        log::info!("puente_prueba: registrado");
        r.declare_registry(PUERTA, RegistryOptions::new());
        r.register_entry(PUERTA, "puente_prueba:puerta", Arc::new(puerta));
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        // El estaño lleva la etiqueta c:ingots/tin; el sombrío, nada.
        for id in ["puente_prueba:lingote_estano", "puente_prueba:lingote_sombrio"] {
            if let Err(error) = event.register(Item::new(id, "minecraft:iron_ingot")) {
                log::warn!("puente_prueba: {id}: {error:?}");
            }
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(jugador) = host.player(event.player) {
            informar(host, jugador);
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("puente_prueba").executes(
            |host: &mut dyn ServerHost, source: &CommandSource, _| {
                if let CommandSource::Player { player, .. } = source {
                    informar(host, *player);
                }
                Ok(1)
            },
        ));
    }
}
