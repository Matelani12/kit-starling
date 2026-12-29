//! Mod inventado: recetas de vanilla y un tipo propio confuso. No conoce ningún otro mod.
use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Mezcla;

#[mod_api::sunrise_mod]
impl Hooks for Mezcla {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_recipe_type("prueba_mezcla:crafting");
        r.register_raw_recipe_serializer("prueba_mezcla:crafting", "prueba_mezcla:crafting");
    }
}
