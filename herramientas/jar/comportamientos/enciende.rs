//! Enciende y apaga una propiedad de sí o no: con la mano, con un mechero o con redstone.
//!
//! Portado de `AbstractLamp` y `LampCandelabra` de Beautify (suel_ki, licencia MIT).
use mod_api::{
    BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, EquipmentSlot, Hand, Host, HostBlockStates, HostSide, InteractionResult, ItemKey,
    LevelWriteHost, NeighborChangedEvent, ServerHost, SoundSource, UseItemOnEvent, UseWithoutItemEvent,
};

pub struct Enciende {
    pub propiedad: &'static str,
    pub mano: bool,
    pub mechero: Option<ItemKey>,
    /// Sigue a la redstone. `testigo` guarda si había corriente (`powered`, o la misma propiedad que se enciende).
    pub redstone: bool,
    pub testigo: &'static str,
    /// Sonido y tono al encender y al apagar (sin sonido, texto vacío).
    pub si: (&'static str, f32),
    pub no: (&'static str, f32),
    pub volumen: f32,
}

fn vale(host: &dyn Host, s: BlockState, p: &str) -> Option<bool> {
    Some(host.block_states().property(s, p).ok()?? == "true")
}

impl Enciende {
    fn pon(&self, host: &mut dyn ServerHost, jugador: u128, pos: [i32; 3], s: BlockState, on: bool) -> Option<()> {
        let nivel = host.player(jugador)?.level(host)?;
        let nuevo = s.with(&host.block_states(), self.propiedad, if on { "true" } else { "false" }).ok()?;
        let _ = nivel.set_block(host, pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        let (sonido, tono) = if on { self.si } else { self.no };
        if !sonido.is_empty() {
            nivel.play_sound(host, sonido, pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, self.volumen, tono, None);
        }
        Some(())
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Enciende {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if !self.mano {
            return None;
        }
        if let HostSide::Server(host) = host {
            let on = vale(&*host, event.state, self.propiedad)?;
            self.pon(host, event.click.player, event.click.pos, event.state, !on)?;
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let mechero = self.mechero?;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let c = event.click;
        if vale(&*host, event.state, "waterlogged") == Some(true) {
            return Some(InteractionResult::Pass);
        }
        let on = vale(&*host, event.state, self.propiedad)?;
        let jugador = host.player(c.player)?;
        if on && c.stack.is_none() && jugador.entity().is_shift_key_down(host) != Some(true) {
            self.pon(host, c.player, c.pos, event.state, false)?;
        } else if !on && c.stack.is_some_and(|s| s.item() == mechero) {
            self.pon(host, c.player, c.pos, event.state, true)?;
            let mano = if c.hand == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
            if let Some(vivo) = host.living(jugador.entity()) {
                vivo.hurt_and_break(host, mano, 1);
            }
        }
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        if !self.redstone {
            return;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let hay = level.has_neighbor_signal(pos) == Some(true);
        let nuevo = {
            let m = level.block_states();
            let antes = m.property(event.state, self.testigo).ok().flatten().is_some_and(|v| v == "true");
            if antes == hay {
                return;
            }
            let v = if hay { "true" } else { "false" };
            event.state.with(&m, self.testigo, v).and_then(|s| s.with(&m, self.propiedad, v))
        };
        if let Ok(nuevo) = nuevo {
            let _ = level.set_block(pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }
}
