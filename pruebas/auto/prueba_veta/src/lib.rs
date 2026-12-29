//! Mod inventado: un metal y una madera sin etiquetas. No conoce ningún otro mod.
use mod_api::Hooks;

#[derive(Default)]
struct Inventado;

#[mod_api::sunrise_mod]
impl Hooks for Inventado {}
