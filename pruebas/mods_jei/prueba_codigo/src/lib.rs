//! Mod inventado: sus recetas solo existen en el código. No conoce ningún mod:
//! publica `prueba_codigo:recetas_v1`, con el formato de CONTRATO.md.
use mod_api::{Hooks, Registrar, RegistrationContext, RegistryKey, RegistryOptions};

const RECETAS: RegistryKey<String> = RegistryKey::new("prueba_codigo:recetas_v1");

#[derive(Default)]
struct Codigo;

#[mod_api::sunrise_mod]
impl Hooks for Codigo {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_registry(RECETAS, RegistryOptions::new());
        r.register_entry(RECETAS, "prueba_codigo:altar_estrella", r#"{"estacion": "prueba_codigo:altar", "titulo": "Altar (prueba)", "entradas": [{"item": "minecraft:glowstone_dust", "cantidad": 2}, {"etiqueta": "c:ingots/iron"}, {"fluido": "minecraft:lava", "mb": 250}], "salidas": [{"item": "prueba_codigo:esencia", "cantidad": 3}]}"#.to_owned());
        r.register_entry(RECETAS, "prueba_codigo:altar_azar", r#"{"estacion": "prueba_codigo:altar", "titulo": "Altar (prueba)", "entradas": [{"etiqueta": "minecraft:planks", "cantidad": 4}], "salidas": [{"item": "prueba_codigo:esencia", "probabilidad": 0.25}, {"fluido": "minecraft:water", "mb": 500}]}"#.to_owned());
        r.register_entry(RECETAS, "prueba_codigo:mala", r#"{"estacion": "prueba_codigo:altar", "titulo": "Altar (prueba)", "entradas": [{"item": "prueba_codigo:no_existe"}], "salidas": [{"item": "prueba_codigo:esencia"}]}"#.to_owned());
        r.register_entry(RECETAS, "prueba_codigo:repetida", r#"{"estacion": "prueba_codigo:altar", "titulo": "Altar (prueba)", "entradas": [{"item": "minecraft:clay_ball", "cantidad": 4}], "salidas": [{"item": "minecraft:clay"}]}"#.to_owned());
        r.register_entry(RECETAS, "prueba_codigo:repetida_tipo", r#"{"estacion": "prueba_codigo:altar", "titulo": "Altar (prueba)", "entradas": [{"item": "minecraft:magma_block"}], "salidas": [{"fluido": "minecraft:lava", "mb": 500}]}"#.to_owned());
    }
}
