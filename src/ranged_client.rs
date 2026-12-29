//! Dibujo de lo lanzado: el propio objeto, con sus materiales, clavado o girando.
use crate::effects::{lock, ranged::{ENTITY, KEYS, Look}};
use crate::nbt::Get;
use mod_api::{BlockEntityDrawContext, ClientHost, Compound, EntityRenderState, EntityRenderer, ItemDisplayContext, ItemStack, RegisterEntityRenderersEvent};
use std::{collections::HashMap, sync::{Arc, LazyLock, Mutex}};

/// Los objetos ya descifrados. El dibujo no tiene a mano el registro del cliente: pide lo que le falta y se
/// descifra en el fotograma siguiente.
static ITEMS: Mutex<Vec<(Compound, Option<ItemStack>)>> = Mutex::new(vec![]);
pub fn frame(host: &dyn ClientHost) {
    for (id, k) in lock(&FLUIDS).iter_mut().filter(|x| x.1.is_none()) { *k = host.fluid_key(id); }
    for (c, s) in lock(&ITEMS).iter_mut().filter(|x| x.1.is_none()) { *s = ItemStack::from_nbt(host, c); }
}
/// Lo mismo con los líquidos.
static FLUIDS: Mutex<Vec<(String, Option<mod_api::FluidKey>)>> = Mutex::new(vec![]);
fn fluid(id: &str) -> Option<mod_api::FluidKey> {
    let mut all = lock(&FLUIDS);
    if let Some(x) = all.iter().find(|x| x.0 == id) { return x.1; }
    all.push((id.to_owned(), None));
    None
}
/// Las seis gotas de `FluidEffectProjectileRenderer`.
const DROPS: [[f32; 6]; 6] = [[-4., 0., 0., -2., 2., 2.], [0., -4., 0., 2., -2., 2.], [0., 0., -4., 2., 2., -2.], [2., 0., 0., 4., 2., 2.], [0., 0., 0., 2., 4., 2.], [0., 0., 2., 2., 2., 4.]];
fn item(c: &Compound) -> Option<ItemStack> {
    let mut all = lock(&ITEMS);
    if let Some(x) = all.iter().find(|x| x.0 == *c) { return x.1.clone(); }
    if all.len() >= 64 { all.remove(0); }
    all.push((c.clone(), None));
    None
}
static POSE: LazyLock<HashMap<String, [f32; 6]>> = LazyLock::new(|| serde_json::from_str(include_str!("gen/thrown.json")).unwrap_or_default());
struct Draw;
impl EntityRenderer for Draw {
    fn submit(&self, e: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(keys) = KEYS.get() else { return Ok(()) };
        let Some(Look { stack, spin, .. }) = e.attachments.as_ref().and_then(|a| a.get(&keys.look).ok()?.cloned()) else { return Ok(()) };
        if let Some(id) = stack.str("fluid") {
            let Some(k) = fluid(&id) else { return Ok(()) };
            draw.push();
            draw.translate([0.0, 0.15, 0.0]);
            draw.rotate_about([0.0, 1.0, 0.0], e.yaw - 90.0, [0.0; 3]);
            draw.rotate_about([0.0, 0.0, 1.0], e.pitch, [0.0; 3]);
            let mut o = mod_api::FluidBoxOptions::new(true, 0.0);
            o.argb = Some(crate::smeltery_client::tint(&id, 0xFF));
            for b in DROPS { draw.fluid_box(&mod_api::FluidStack::new(k, 1000), b.map(|v| v / 16.0), o); }
            draw.pop();
            return Ok(());
        }
        // las flechas ajenas llevan la punta como la del mod
        let short = stack.str("id").map(|i| i.strip_prefix("tconstruct:").unwrap_or("arrow").to_owned()).unwrap_or_default();
        let Some(stack) = item(&stack) else { return Ok(()) };
        // los dos primeros ticks taparía la cámara
        if e.age < 2.0 && e.distance_to_camera_sq < 12.25 { return Ok(()); }
        let (y, z) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        draw.push();
        if spin {
            draw.rotate_about(y, e.yaw + 90.0, [0.0; 3]);
            draw.rotate_about(z, (e.age * 30.0) % 360.0, [0.0; 3]);
            draw.translate([-0.03125, -0.09375, 0.0]);
            draw.item(&stack, ItemDisplayContext::Ground, None, e.id as i32);
        } else {
            draw.rotate_about(y, e.yaw - 90.0, [0.0; 3]);
            draw.rotate_about(z, e.pitch + 225.0, [0.0; 3]);
            draw.translate([0.2, -0.2, 0.0]);
            let t = POSE.get(&short).copied().unwrap_or([0.0, 180.0, 0.0, 0.0, 0.0, 0.0]);
            draw.translate([t[3] / 16.0, t[4] / 16.0, t[5] / 16.0]);
            for (i, axis) in [[1.0, 0.0, 0.0], y, z].into_iter().enumerate() { if t[i] != 0.0 { draw.rotate_about(axis, t[i], [0.0; 3]); } }
            draw.item(&stack, ItemDisplayContext::None, None, e.id as i32);
        }
        draw.pop();
        Ok(())
    }
}
pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) { event.renderers.register(ENTITY.into(), Arc::new(Draw)); }
