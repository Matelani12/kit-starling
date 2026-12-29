//! Mod inventado (CC0): Prensa (lingote y molde) y aleador (cuenta cantidades). No conoce ningún otro mod ni al puente.
use mod_api::{Command, CommandSource, Hooks, RegisterCommandsEvent, Registrar, RegistrationContext, ServerHost};

#[derive(Default)]
struct Inventado;

#[mod_api::sunrise_mod]
impl Hooks for Inventado {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_recipe_type("prensa");
        r.register_raw_recipe_serializer("prensa", "prueba_fundicion:prensa");
        r.register_recipe_type("aleador");
        r.register_raw_recipe_serializer("aleador", "prueba_fundicion:aleador");
    }

    /// `/fundicion`: las recetas que el juego le da a cada máquina.
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("fundicion").executes(|host: &mut dyn ServerHost, _: &CommandSource, _| {
            for tipo in ["prueba_fundicion:prensa", "prueba_fundicion:aleador"] {
                for receta in host.recipes_of_type(tipo).iter() {
                    log::info!("[fundicion] {tipo} {} {}", receta.id, receta.json);
                }
            }
            Ok(1)
        }));
    }
}
