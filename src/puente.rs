//! La puerta del mod puente (contrato v1), sin depender de él: si no está, nada de esto hace nada.
use crate::core::{foreign, tool::Tags};
use crate::stack::HostTags;
use serde_json::{json, Value};
use mod_api::{HostRegistries, Identifier, Registrar, RegistryKey, RegistryOptions, ServerHost};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// Contrato v1: copiado a mano, igual en cada mod.
type Puerta = Arc<dyn Fn(&mut dyn ServerHost, &str, &str) -> Result<String, String> + Send + Sync>;
const PUERTA: RegistryKey<Puerta> = RegistryKey::new("tconstruct:puerta_v1");
const PUENTE: RegistryKey<Puerta> = RegistryKey::new("puente:puerta_v1");

/// El puente ya avisó: a partir de ahí sus datos se pueden pedir.
static READY: AtomicBool = AtomicBool::new(false);
/// Hay que volver a leer `puente:material`.
static STALE: AtomicBool = AtomicBool::new(false);

fn door(_: &mut dyn ServerHost, op: &str, input: &str) -> Result<String, String> {
    match op {
        // no ofrece datos: nadie los usaría todavía
        "anuncio" => Ok(json!({"contrato": [1, 0], "mod": "tconstruct", "version": env!("CARGO_PKG_VERSION"), "datos": [], "servicios": [], "escucha": ["puente:listo"]}).to_string()),
        "aviso" => {
            let v: Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
            if v["tipo"] == "puente:listo" { READY.store(true, Ordering::SeqCst); STALE.store(true, Ordering::SeqCst); }
            Ok("{}".to_owned())
        }
        _ => Err(format!("no conozco «{op}»")),
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.declare_registry(PUERTA, RegistryOptions::new());
    r.register_entry(PUERTA, "tconstruct:puerta", Arc::new(door));
}

/// Etiquetas o recargas nuevas: se relee en el siguiente tick, cuando el puente ya ha olvidado su copia.
pub fn reloaded() { if READY.load(Ordering::SeqCst) { STALE.store(true, Ordering::SeqCst); } }
pub fn stopped() { crate::core::prefer(vec![]); READY.store(false, Ordering::SeqCst); STALE.store(false, Ordering::SeqCst); foreign::set(vec![]); }

struct Game<'a>(&'a dyn mod_api::Host);
impl Tags for Game<'_> {
    fn has(&self, item: &str, tag: &str) -> bool { HostTags(self.0).has(item, tag) }
    fn fluid(&self, id: &str, tag: &str) -> bool { HostTags(self.0).fluid(id, tag) }
    fn fluid_of(&self, tag: &str) -> Option<String> { HostTags(self.0).fluid_of(tag) }
    fn item_of(&self, tag: &str) -> Option<String> { HostTags(self.0).item_of(tag) }
}
impl foreign::World for Game<'_> {
    fn item(&self, id: &str) -> bool { Identifier::parse(id).ok().is_some_and(|i| self.0.item_key(&i).is_some()) }
    fn has_fluid(&self, id: &str) -> bool { self.0.fluid_key(id).is_some() }
}

pub fn tick(host: &mut dyn ServerHost) {
    if !STALE.swap(false, Ordering::SeqCst) { return; }
    let Some(bridge) = host.registry(PUENTE).and_then(|r| r.by_id("puente:puerta").map(|(_, p)| p.clone())) else { return };
    // un puente anterior a 0.2.2 no la dice: queda el orden fijo
    let preferred = bridge(host, "mods", "{}").ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let preferred = preferred.iter().flat_map(|v| v["preferencia"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect();
    crate::core::prefer(preferred);
    let answer = bridge(host, "datos", &json!({"tipo": "puente:material", "version": [1, 0]}).to_string())
        .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
    let entries = match answer {
        Ok(mut v) => match v["entradas"].take() { Value::Array(a) => a, _ => return log::warn!("puente: respuesta sin entradas") },
        Err(e) => return log::warn!("puente: {e}"),
    };
    let mut skipped = vec![];
    let metals = foreign::read(&entries, &Game(host), &mut skipped);
    skipped.iter().for_each(|l| log::warn!("puente: ignorado: {l}"));
    log::info!("puente: metales nuevos: {:?}", metals.iter().map(|m| format!("{} ({} objetos)", m.name, m.inputs.len())).collect::<Vec<_>>());
    foreign::set(metals);
    crate::smeltery::forget_melts();
}
