//! Experimento (no forma parte del puente): al cargar o con `/reload`, lee las recetas
//! de todos y añade una receta y una etiqueta calculadas a partir de ellas.
use mod_api::{AddServerReloadListenersEvent, DataPackFilesEvent, FileToIdConverter, Hooks, Identifier, PackType, ReloadContext, ReloadResourceError, ServerHost, ServerReloadContext, ServerReloadListener};
use mod_api::serde_json::{self, Value, json};
use std::sync::{Arc, Mutex};

/// Productos vistos en recetas de tipos que no son de vanilla.
static PRODUCTOS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Lector;

impl ServerReloadListener for Lector {
    fn prepare(&self, context: &ServerReloadContext) -> Result<Box<dyn FnOnce() + Send + 'static>, ReloadResourceError> {
        let mut productos = Vec::new();
        let ids: Vec<Identifier> = context.list().cloned().collect();
        for id in &ids {
            let Some(receta) = context.read(id).and_then(|b| serde_json::from_slice::<Value>(b).ok()) else { continue };
            let propia = receta["type"].as_str().is_some_and(|t| !t.starts_with("minecraft:"));
            if propia && let Some(producto) = receta["result"]["id"].as_str() {
                productos.push(producto.to_owned());
            }
        }
        productos.sort();
        productos.dedup();
        log::info!("exp_generador: prepare ve {} recetas; productos propios: {productos:?}", ids.len());
        // Se guarda ya aquí: el juego pide los archivos (`data_pack_files`) después de
        // `prepare` y antes de aplicar (visto en el juego).
        *PRODUCTOS.lock().unwrap() = productos;
        Ok(Box::new(|| log::info!("exp_generador: apply")))
    }
}

#[derive(Default)]
struct Generador;

#[mod_api::sunrise_mod]
impl Hooks for Generador {
    fn add_server_reload_listeners(&self, _: &dyn ReloadContext, event: &mut AddServerReloadListenersEvent<'_>) {
        let id = Identifier::parse("exp_generador:lector").unwrap();
        let recetas = FileToIdConverter::json("recipe").unwrap();
        if let Err(error) = event.listeners.add_listener(id, recetas, Arc::new(Lector)) {
            log::warn!("exp_generador: {error:?}");
        }
    }

    fn data_pack_files(&self, host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        // Para saber si en este momento ya se pueden leer los archivos sin un lector.
        let vistas = host.list_resources(PackType::ServerData, "recipe", ".json").len();
        let cortadoras = host.recipes_of_type("minecraft:stonecutting").len();
        log::info!("exp_generador: en data_pack_files se ven {vistas} archivos y {cortadoras} cortapiedras");
        let productos = PRODUCTOS.lock().unwrap();
        log::info!("exp_generador: data_pack_files con {} productos", productos.len());
        let files = &mut event.files;
        for (n, producto) in productos.iter().enumerate() {
            // Algo que un mod ajeno entiende sin saber nada: una receta de cortapiedras.
            let receta = json!({"type": "minecraft:stonecutting", "ingredient": producto, "result": {"id": "minecraft:paper", "count": 7}});
            files.push((format!("recipe/exp_generador:de_{n}"), receta.to_string().into_bytes()));
        }
        let etiqueta = json!({"values": *productos});
        files.push(("tags/exp_generador:item/productos".to_owned(), etiqueta.to_string().into_bytes()));
    }
}
