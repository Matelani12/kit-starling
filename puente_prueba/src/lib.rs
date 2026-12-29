//! Puente: pruebas. Hace de "mod de otra persona": no depende del puente ni
//! enlaza su código, solo conoce los nombres y tipos del contrato v1.
use mod_api::{Command, CommandSource, Hooks, HostRegistries, PlayerLoggedInEvent, PlayerRef, Registrar, RegisterCommandsEvent, RegistrationContext, RegistryKey, RegistryOptions, ServerHost, Text};
use std::sync::Arc;

// Contrato v1: copiado del puente a mano, igual.
type Servicios = (
    String,
    Arc<dyn Fn(i64, i64) -> i64 + Send + Sync>,
    Arc<dyn Fn(&str) -> Option<String> + Send + Sync>,
);
const SERVICIOS: RegistryKey<Servicios> = RegistryKey::new("puente:servicios_v1");
const ANUNCIO: RegistryKey<String> = RegistryKey::new("puente_prueba:puente_v1");

const DATO_PROPIO: &str = "hola desde el mod de prueba";
const DATO_ESPERADO: &str = "hola desde el puente";

fn linea(bien: bool, texto: &str) -> String {
    format!("[Puente] {}: {texto}", if bien { "OK" } else { "FALLO" })
}

fn pruebas(host: &mut dyn ServerHost) -> Vec<String> {
    if host.mods().get("puente").is_none() {
        return vec!["[Puente] El puente no está instalado.".to_owned()];
    }
    let principal = host.registry(SERVICIOS).and_then(|registro| {
        registro
            .by_id("puente:principal")
            .map(|(_, (dato, calcular, recibido))| (dato.clone(), calcular.clone(), recibido.clone()))
    });
    let Some((dato, calcular, recibido)) = principal else {
        return vec![linea(false, "el puente está instalado pero no se ve su registro")];
    };
    let llegado = recibido("puente_prueba");
    let resultado = calcular(6, 7);
    vec![
        linea(dato == DATO_ESPERADO, &format!("dato del puente al mod de prueba ({dato})")),
        linea(
            llegado.as_deref() == Some(DATO_PROPIO),
            &format!("dato del mod de prueba al puente ({})", llegado.as_deref().unwrap_or("nada")),
        ),
        linea(resultado == 6007, &format!("función del puente, calcular(6, 7) = {resultado}")),
    ]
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
        r.declare_registry(ANUNCIO, RegistryOptions::new());
        r.register_entry(ANUNCIO, "puente_prueba:anuncio", DATO_PROPIO.to_owned());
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
