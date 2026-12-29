//! Puente: conecta mods nativos sin que ninguno enlace el código de otro.
//! Aquí solo se une el juego con el núcleo (ver CONTRATO.md).
mod jei;
mod material;
mod nucleo;

use mod_api::{Command, CommandSource, Hooks, HostRegistries, Registrar, RegisterCommandsEvent, RegistrationContext, RegistryKey, RegistryOptions, ReloadContext, ServerHost, ServerStartedEvent, ServerStoppedEvent, TagsUpdateCause, TagsUpdatedEvent, Text};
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
        // El segundo se puede editar desde Archivos en el teléfono.
        let archivos = vec![
            host.config_dir().join("puente").join("excepciones.json"),
            host.instance_dir().join("sunrise-mods").join("puente-excepciones.json"),
        ];
        nucleo::arrancar(host, proveedores, archivos);
    }

    fn tags_updated(&self, _: &dyn ReloadContext, event: &mut TagsUpdatedEvent) {
        // Solo cuando carga el servidor; no cuando el cliente recibe sus etiquetas.
        if matches!(event.cause, TagsUpdateCause::ServerDataLoad { .. }) {
            nucleo::recargar();
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        nucleo::parar();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("puente").executes(
            |host: &mut dyn ServerHost, source: &CommandSource, _| {
                if let CommandSource::Player { player, .. } = source {
                    for linea in nucleo::informe() {
                        log::info!("[puente] {linea}");
                        if let Err(error) = player.tell(host, Text::literal(linea)) {
                            log::warn!("puente: no se pudo escribir en el chat: {error:?}");
                        }
                    }
                }
                Ok(1)
            },
        ));
    }
}
