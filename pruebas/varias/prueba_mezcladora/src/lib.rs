//! Mod inventado (CC0): Mezcladora que repite ingredientes en vez de contarlos. No conoce ningún otro mod ni al puente.
use mod_api::{Command, CommandSource, Hooks, RegisterCommandsEvent, Registrar, RegistrationContext, ServerHost};

#[derive(Default)]
struct Inventado;

#[mod_api::sunrise_mod]
impl Hooks for Inventado {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_recipe_type("mezclar");
        r.register_raw_recipe_serializer("mezclar", "prueba_mezcladora:mezclar");
    }

    /// `/mezcladora`: las recetas que el juego le da a cada máquina.
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("mezcladora").executes(|host: &mut dyn ServerHost, _: &CommandSource, _| {
            for tipo in ["prueba_mezcladora:mezclar"] {
                for receta in host.recipes_of_type(tipo).iter() {
                    log::info!("[mezcladora] {tipo} {} {}", receta.id, receta.json);
                }
            }
            Ok(1)
        }));
    }
}
