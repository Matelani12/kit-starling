//! Mod inventado: nombres que engañan. No conoce ningún otro mod.
use mod_api::Hooks;

#[derive(Default)]
struct Inventado;

#[mod_api::sunrise_mod]
impl Hooks for Inventado {}
