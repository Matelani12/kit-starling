//! Puente: conecta mods nativos sin que ninguno enlace el código de otro.
//! Aquí solo se une el juego con el núcleo (ver CONTRATO.md).
mod auto;
mod jei;
mod material;
mod nucleo;

use mod_api::{AddServerReloadListenersEvent, Command, CommandArgumentValue, CommandSource, DataPackFilesEvent, Hooks, HostRegistries, Registrar, RegisterCommandsEvent, RegistrationContext, RegistryKey, RegistryOptions, ReloadContext, ServerHost, ServerStartedEvent, ServerStoppedEvent, TagsUpdateCause, TagsUpdatedEvent, Text};
use nucleo::Puerta;
use std::sync::Arc;

const PUERTA: RegistryKey<Puerta> = RegistryKey::new("puente:puerta_v1");

/// La puerta que cada mod deja en `<su id>:puerta_v1`.
fn buscar_puertas(host: &mut dyn ServerHost) -> Vec<(String, Puerta)> {
    let mut ids: Vec<String> = host.mods().ids().map(str::to_owned).collect();
    ids.sort();
    let mut puertas = Vec::new();
    for id in ids {
        if id == "puente" || !host.on(&id) {
            continue;
        }
        let registro: &'static str = Box::leak(format!("{id}:puerta_v1").into_boxed_str());
        let entrada = format!("{id}:puerta");
        if let Some(puerta) = host
            .registry(RegistryKey::<Puerta>::new(registro))
            .and_then(|r| r.by_id(&entrada).map(|(_, p)| p.clone()))
        {
            puertas.push((id, puerta));
        }
    }
    puertas
}

fn decir(host: &mut dyn ServerHost, source: &CommandSource, lineas: Vec<String>) {
    let CommandSource::Player { player, .. } = source else { return };
    for linea in lineas {
        log::info!("[puente] {linea}");
        if let Err(error) = player.tell(host, Text::literal(linea)) {
            log::warn!("puente: no se pudo escribir en el chat: {error:?}");
        }
    }
}

#[derive(Default)]
struct Puente;

#[mod_api::sunrise_mod]
impl Hooks for Puente {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        log::info!("puente: registrado");
        r.declare_registry(PUERTA, RegistryOptions::new());
        r.register_entry(PUERTA, "puente:puerta", Arc::new(nucleo::puerta));
        jei::publicar(r);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        let mut proveedores = buscar_puertas(host);
        proveedores.push(("puente".to_owned(), Arc::new(material::puerta)));
        let archivos = auto::archivos_de_excepciones(host);
        nucleo::arrancar(host, proveedores, archivos);
    }

    fn add_server_reload_listeners(&self, _: &dyn ReloadContext, event: &mut AddServerReloadListenersEvent<'_>) {
        auto::escuchar_recargas(event);
    }

    fn data_pack_files(&self, host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        event.files.extend(auto::calcular(host));
    }

    fn tags_updated(&self, _: &dyn ReloadContext, event: &mut TagsUpdatedEvent) {
        // Solo cuando carga el servidor; no cuando el cliente recibe sus etiquetas.
        if matches!(event.cause, TagsUpdateCause::ServerDataLoad { .. }) {
            nucleo::recargar();
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        nucleo::parar();
        auto::parar();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("puente").executes(|host: &mut dyn ServerHost, source: &CommandSource, _| {
            let mut lineas = nucleo::informe();
            lineas.extend(auto::resumen());
            decir(host, source, lineas);
            Ok(1)
        }));
        event.commands.push(Command::new("puente auto").executes(|host: &mut dyn ServerHost, source: &CommandSource, _| {
            decir(host, source, auto::lista());
            Ok(1)
        }));
        event.commands.push(Command::new("puente porque").executes(|host: &mut dyn ServerHost, source: &CommandSource, _| {
            decir(host, source, auto::ayuda_de_porque());
            Ok(1)
        }));
        event.commands.push(Command::new("puente porque <objeto:text>").executes(
            |host: &mut dyn ServerHost, source: &CommandSource, command| {
                let texto = match command.argument("objeto") {
                    Some(CommandArgumentValue::String(t)) => t.clone(),
                    _ => String::new(),
                };
                decir(host, source, auto::porque(&texto));
                Ok(1)
            },
        ));
    }
}
