//! Mete objeto: el bloque guarda un objeto de una lista (una flor), que se ve en su dibujo. Con la mano vacía, o con el
//! mismo objeto, se recupera. Algunos además crecen con polvo de hueso y se recortan con tijeras.
//!
//! Portado de `Trellis` y `HangingPot` de Beautify (suel_ki, licencia MIT).
use mod_api::{
    BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, EquipmentSlot, Hand, Host, HostBlockStates, HostSide, InteractionResult, ItemKey,
    ItemStack, SoundSource, UseItemOnEvent,
};

pub struct MeteObjeto {
    pub propiedad: &'static str,
    /// Cada objeto en el lugar de su valor; el 0 es «nada».
    pub objetos: Vec<ItemKey>,
    /// Propiedad de sí o no de haber crecido, o vacío; y lo que la hace crecer y lo que la recorta.
    pub crece: &'static str,
    pub polvo: ItemKey,
    pub tijeras: ItemKey,
    pub pone: &'static str,
    pub quita: &'static str,
}

#[mod_api::sunrise_part]
impl BlockPart for MeteObjeto {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        if c.hand != Hand::Main {
            return Some(InteractionResult::Consume);
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let jugador = host.player(c.player)?;
        let nivel = jugador.level(host)?;
        let vivo = host.living(jugador.entity())?;
        let (dentro, crecida) = {
            let m = host.block_states();
            let n: usize = m.property(event.state, self.propiedad).ok()??.parse().ok()?;
            (n, !self.crece.is_empty() && m.property(event.state, self.crece).ok()?? == "true")
        };
        let gratis = jugador.has_infinite_materials(host) == Some(true);
        let tiene = c.stack.map(|s| s.item());
        let con = |host: &dyn Host, n: usize, g: bool| -> Option<BlockState> {
            let m = host.block_states();
            let s = event.state.with(&m, self.propiedad, &n.to_string()).ok()?;
            if self.crece.is_empty() { Some(s) } else { s.with(&m, self.crece, if g { "true" } else { "false" }).ok() }
        };
        let gasta = || if gratis { c.stack.cloned() } else { c.stack.cloned().and_then(|s| s.shrink(1)) };
        let guardado = self.objetos.get(dentro).copied().filter(|_| dentro > 0);
        // Lo que queda en la mano (si cambia), el bloque nuevo, el sonido y lo que cae al suelo.
        let (mano, nuevo, sonido, cae) = if guardado.is_some() && !self.crece.is_empty() && tiene == Some(self.polvo) && !crecida {
            nivel.level_event(host, 1505, c.pos, 0);
            (Some(gasta()), con(host, dentro, true)?, "", None)
        } else if crecida && tiene == Some(self.tijeras) {
            (None, con(host, dentro, false)?, "minecraft:entity.sheep.shear", guardado)
        } else if let Some(g) = guardado {
            let cuantos = if crecida { 2 } else { 1 };
            let nueva = match c.stack {
                None => ItemStack::new(g, cuantos)?,
                Some(s) if s.item() == g => {
                    let mut s = s.clone();
                    if s.grow(cuantos).is_err() {
                        return Some(InteractionResult::Consume);
                    }
                    s
                }
                _ => return Some(InteractionResult::Consume),
            };
            (Some(Some(nueva)), con(host, 0, false)?, self.quita, None)
        } else {
            let Some(n) = tiene.and_then(|t| self.objetos.iter().skip(1).position(|o| *o == t)) else {
                return Some(InteractionResult::Consume);
            };
            (Some(gasta()), con(host, n + 1, false)?, self.pone, None)
        };
        if let Some(m) = mano {
            let _ = vivo.set_equipment(host, EquipmentSlot::MainHand, m);
        }
        let _ = nivel.set_block(host, c.pos, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        if let Some(o) = cae {
            let _ = nivel.pop_resource(host, c.pos, ItemStack::of(o));
        }
        if !sonido.is_empty() {
            nivel.play_sound(host, sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None);
        }
        Some(InteractionResult::Success)
    }
}
