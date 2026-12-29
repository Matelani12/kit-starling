//! Mod inventado: nombres que engañan. No conoce ningún otro mod.
use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Inventado;

#[mod_api::sunrise_mod]
impl Hooks for Inventado {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_recipe_type("prueba_trampa:pulir");
        r.register_raw_recipe_serializer("prueba_trampa:pulir", "prueba_trampa:pulir");
        r.register_recipe_type("prueba_trampa:moler");
        r.register_raw_recipe_serializer("prueba_trampa:moler", "prueba_trampa:moler");
        r.register_recipe_type("prueba_trampa:prensar");
        r.register_raw_recipe_serializer("prueba_trampa:prensar", "prueba_trampa:prensar");
        r.register_recipe_type("prueba_trampa:lavar");
        r.register_raw_recipe_serializer("prueba_trampa:lavar", "prueba_trampa:lavar");
    }
}
