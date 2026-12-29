//! Puente: publica un dato y dos funciones en un registro propio, y lee lo que
//! dejan otros mods. No enlaza el código de ningún otro mod.
use mod_api::{Hooks, HostRegistries, Registrar, RegistrationContext, RegistryKey, RegistryOptions, ServerHost, ServerStartedEvent, ServerStoppedEvent};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

// Contrato v1: solo tipos de std, escritos igual en cada mod.
/// (dato del puente, función de cálculo, qué dejó el mod con ese id)
type Servicios = (
    String,
    Arc<dyn Fn(i64, i64) -> i64 + Send + Sync>,
    Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
);
const SERVICIOS: RegistryKey<Servicios> = RegistryKey::new("puente:servicios_v1");

const DATO: &str = "hola desde el puente";
static RECIBIDO: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[derive(Default)]
struct Puente;

#[mod_api::sunrise_mod]
impl Hooks for Puente {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_registry(SERVICIOS, RegistryOptions::new());
        r.register_entry(
            SERVICIOS,
            "puente:principal",
            (
                DATO.to_owned(),
                Arc::new(|a, b| a * 1000 + b),
                Arc::new(|id: &str| RECIBIDO.lock().ok()?.get(id).cloned()),
            ),
        );
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        let ids: Vec<String> = host.mods().ids().map(str::to_owned).collect();
        let Ok(mut recibido) = RECIBIDO.lock() else { return };
        recibido.clear();
        for id in ids {
            // Cada mod deja su anuncio en `<su id>:puente_v1`.
            let nombre: &'static str = Box::leak(format!("{id}:puente_v1").into_boxed_str());
            let Some(registro) = host.registry(RegistryKey::<String>::new(nombre)) else { continue };
            if let Some((_, _, anuncio)) = registro.iter().next() {
                log::info!("puente: anuncio de {id}: {anuncio}");
                recibido.insert(id, anuncio.clone());
            }
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        if let Ok(mut recibido) = RECIBIDO.lock() {
            recibido.clear();
        }
    }
}
