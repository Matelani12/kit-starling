//! Rellena: se llena a pasos con un objeto, y con la mano vacía se recupera lo que lleva.
//!
//! Portado de `LampJar` de Beautify (suel_ki, licencia MIT).
use mod_api::{
    BlockMetadata, BlockPart, BlockUpdateFlags, EquipmentSlot, Hand, HostBlockStates, HostSide, InteractionResult, ItemKey, ItemStack,
    SoundSource, UseItemOnEvent,
};

pub struct Rellena {
    pub propiedad: &'static str,
    pub objeto: ItemKey,
    pub paso: u32,
    pub tope: u32,
    pub pone: &'static str,
    pub quita: &'static str,
}

#[mod_api::sunrise_part]
impl BlockPart for Rellena {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let jugador = host.player(c.player)?;
        let nivel = jugador.level(host)?;
        let vivo = host.living(jugador.entity())?;
        let hay: u32 = host.block_states().property(event.state, self.propiedad).ok()??.parse().ok()?;
        let (mano, queda, sonido) = match c.stack {
            None if hay > 0 => (ItemStack::new(self.objeto, hay / self.paso), 0, self.quita),
            Some(s) if s.item() == self.objeto && hay + self.paso <= self.tope => {
                let gratis = jugador.has_infinite_materials(host) == Some(true);
                (if gratis { Some(s.clone()) } else { s.clone().shrink(1) }, hay + self.paso, self.pone)
            }
            _ => return Some(InteractionResult::Success),
        };
        let nuevo = event.state.with(&host.block_states(), self.propiedad, &queda.to_string()).ok()?;
        let lado = if c.hand == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
        let _ = vivo.set_equipment(host, lado, mano);
        let _ = nivel.set_block(host, c.pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        if !sonido.is_empty() {
            nivel.play_sound(host, sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 0.5, 0.5, None);
        }
        Some(InteractionResult::Success)
    }
}
