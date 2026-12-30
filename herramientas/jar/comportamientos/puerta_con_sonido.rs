//! Puerta normal con un sonido propio al abrirla y cerrarla a mano. Lo demás (dos mitades, bisagra, redstone) lo hace
//! la puerta de Minecraft que lleva de base; con redstone suena la de esa base.
//!
//! Portado de `JapaneseDoors` de Macaw's Doors (Sketch Macaw, licencia MIT).
use mod_api::{
    BlockKey, BlockMetadata, BlockPart, BlockUpdateFlags, HostBlockStates, HostSide, InteractionResult, SoundSource, UseWithoutItemEvent,
};

pub struct PuertaConSonido {
    pub bloque: BlockKey,
    pub sonido: &'static str,
}

#[mod_api::sunrise_part]
impl BlockPart for PuertaConSonido {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let nivel = host.player(c.player)?.level(host)?;
        let (nuevo, otra) = {
            let m = host.block_states();
            let abrir = m.property(event.state, "open").ok()?? != "true";
            let baja = m.property(event.state, "half").ok()?? == "lower";
            (event.state.with(&m, "open", if abrir { "true" } else { "false" }).ok()?, if baja { 1 } else { -1 })
        };
        let _ = nivel.set_block(host, c.pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        // La otra mitad la copia la puerta de Minecraft; si no lo hizo, se pone aquí.
        let q = [c.pos[0], c.pos[1] + otra, c.pos[2]];
        if let Some(s) = nivel.block_state(host, q).filter(|s| s.block() == self.bloque) {
            let igual = {
                let m = host.block_states();
                m.property(nuevo, "open").ok().flatten().and_then(|v| s.with(&m, "open", v).ok())
            };
            if let Some(n) = igual.filter(|n| *n != s) {
                let _ = nivel.set_block(host, q, n, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            }
        }
        nivel.play_sound(host, self.sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 0.95, None);
        Some(InteractionResult::Success)
    }
}
