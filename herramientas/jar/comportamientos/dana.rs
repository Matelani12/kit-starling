//! Daña: hace daño a quien lo toca, como el alambre de Macaw's Fences and Walls (Sketch Macaw, licencia MIT).
use mod_api::{BlockPart, EntityInsideEvent, InsideEffect, LevelRandomHost};

pub struct Dana {
    /// Tipo de daño (`minecraft:cactus`).
    pub tipo: &'static str,
    pub cantidad: f32,
}

#[mod_api::sunrise_part]
impl BlockPart for Dana {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let (tipo, cantidad) = (self.tipo, self.cantidad);
        event.run_after(InsideEffect::FireIgnite, move |quien| {
            quien.hurt(tipo, cantidad);
        });
    }
}
