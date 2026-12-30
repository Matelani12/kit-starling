//! Cambia con herramienta: al tocar el bloque con una de cierto tipo (pico, pala…) una propiedad pasa de sí a no, y al
//! revés, con su sonido y gastando la herramienta.
//!
//! Portado de `EngravedBlock` y `FlattenedBlock` de Macaw's Paths and Pavings (Sketch Macaw, licencia MIT).
use mod_api::{
    BlockMetadata, BlockPart, BlockUpdateFlags, EquipmentSlot, Hand, Host, HostBlockStates, HostSide, Identifier, InteractionResult,
    SoundSource, UseItemOnEvent,
};

pub struct CambiaConHerramienta {
    /// Etiqueta de objetos que sirven (`minecraft:pickaxes`).
    pub etiqueta: &'static str,
    /// Propiedad de sí o no que cambia (`engraved`).
    pub propiedad: &'static str,
    pub sonido: &'static str,
    /// Si cada uso gasta la herramienta.
    pub gasta: bool,
}

#[mod_api::sunrise_part]
impl BlockPart for CambiaConHerramienta {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let sirve = {
            let h: &dyn Host = match &host {
                HostSide::Server(h) => &**h,
                HostSide::Client(h) => &**h,
            };
            let clave = Identifier::parse(self.etiqueta).ok().and_then(|i| h.tags().key(&i));
            c.stack.zip(clave).is_some_and(|(s, k)| h.tags().is_in_tag(s.item(), k.typed()) == Some(true))
        };
        if !sirve {
            return Some(InteractionResult::Pass);
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let jugador = host.player(c.player)?;
        let nivel = jugador.level(host)?;
        let nuevo = {
            let m = host.block_states();
            let si = m.property(event.state, self.propiedad).ok()?? == "true";
            event.state.with(&m, self.propiedad, if si { "false" } else { "true" }).ok()?
        };
        nivel.play_sound(host, self.sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.95, None);
        let _ = nivel.set_block(host, c.pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        if self.gasta {
            // En creativo no gasta: lo mira el propio juego.
            let mano = if c.hand == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
            if let Some(vivo) = host.living(jugador.entity()) {
                vivo.hurt_and_break(host, mano, 1);
            }
        }
        Some(InteractionResult::Success)
    }
}
