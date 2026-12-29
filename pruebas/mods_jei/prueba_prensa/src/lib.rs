//! Mod inventado: una prensa con su tipo de receta. No conoce ningún otro mod.
use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Prensa;

#[mod_api::sunrise_mod]
impl Hooks for Prensa {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_recipe_type("prueba_prensa:pressing");
        r.register_raw_recipe_serializer("prueba_prensa:pressing", "prueba_prensa:pressing");
    }
}
