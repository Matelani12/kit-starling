//! Cambia de dibujo: tocarlo pasa al siguiente valor de una propiedad de número, y tras el último vuelve al primero.
//!
//! Portado de `BookStack` y `PictureFrame` de Beautify (suel_ki, licencia MIT).
use mod_api::{BlockMetadata, BlockPart, BlockUpdateFlags, HostBlockStates, HostSide, InteractionResult, SoundSource, UseWithoutItemEvent};

pub struct CambiaDibujo {
    pub propiedad: &'static str,
    pub tope: u32,
    /// Solo agachado.
    pub agachado: bool,
    pub sonido: &'static str,
}

#[mod_api::sunrise_part]
impl BlockPart for CambiaDibujo {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let c = event.click;
            let jugador = host.player(c.player)?;
            if self.agachado && jugador.entity().is_shift_key_down(host) != Some(true) {
                return Some(InteractionResult::Success);
            }
            let nivel = jugador.level(host)?;
            let nuevo = {
                let m = host.block_states();
                let n: u32 = m.property(event.state, self.propiedad).ok()??.parse().ok()?;
                event.state.with(&m, self.propiedad, &(if n >= self.tope { 0 } else { n + 1 }).to_string()).ok()?
            };
            let _ = nivel.set_block(host, c.pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            if !self.sonido.is_empty() {
                nivel.play_sound(host, self.sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None);
            }
        }
        Some(InteractionResult::Success)
    }
}
