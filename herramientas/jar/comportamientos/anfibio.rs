//! Criaturas de agua que no son peces (cangrejos…): van sobre una plantilla de tierra y aquí se les deja respirar también
//! bajo el agua. La lista la escribe `criaturas.py`.
use mod_api::{Host, LivingBreatheEvent, ServerHost};
use std::sync::OnceLock;

static TODAS: OnceLock<&'static [&'static str]> = OnceLock::new();

pub fn registrar(ids: &'static [&'static str]) {
    let _ = TODAS.set(ids);
}

pub fn respira(host: &mut dyn ServerHost, event: &mut LivingBreatheEvent) {
    let e = event.entity.entity();
    let Some(k) = e.kind(host).and_then(|k| k.id(host)) else { return };
    if TODAS.get().is_some_and(|t| t.contains(&k.as_str())) {
        event.can_breathe = true;
        event.refill = 300;
    }
}
