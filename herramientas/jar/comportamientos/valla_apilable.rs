//! Valla apilable: cambia de dibujo según tenga otra igual encima y debajo.
//!
//! Portado de `MetalFence` y `MetalFenceMiddle` de Macaw's Fences and Walls (Sketch Macaw, licencia MIT). Sirve para
//! cualquier valla con una propiedad de parte con `bottom`, `top` y, si la tiene, `middle`.
use mod_api::{
    BlockKey, BlockPart, BlockState, BlockUpdateFlags, ConnectsToEvent, Direction, HostBlockStates, Identifier, LevelHost,
    LevelTicksHost, ServerHost, SetPlacedByEvent, UpdateShapeEvent,
};

pub struct VallaApilable {
    pub bloque: BlockKey,
    /// Nombre de la propiedad de parte (`fencepart`).
    pub parte: &'static str,
    /// Si tiene dibujo propio para las del medio.
    pub medio: bool,
}

/// `getConnectionStatus`: manda la de encima; la de debajo solo distingue la del medio.
fn parte_segun(medio: bool, encima: bool, debajo: bool) -> &'static str {
    match (encima, debajo) {
        (false, _) => "top",
        (true, true) if medio => "middle",
        _ => "bottom",
    }
}

#[mod_api::sunrise_part]
impl BlockPart for VallaApilable {
    /// Arriba y abajo decide la parte; a los lados sigue la valla normal, que pregunta a `connects_to`.
    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if !matches!(event.direction, Direction::Up | Direction::Down) {
            return None;
        }
        let igual = |y: i32| level.block_state([event.pos.x, event.pos.y + y, event.pos.z]).is_some_and(|s| s.block() == self.bloque);
        // El vecino que avisa se lee del aviso, por si el mundo aún guarda el de antes.
        let vecino = event.neighbour.block() == self.bloque;
        let (encima, debajo) = if event.direction == Direction::Up { (vecino, igual(-1)) } else { (igual(1), vecino) };
        event.state.with(&level.block_states(), self.parte, parte_segun(self.medio, encima, debajo)).ok().filter(|s| *s != event.state)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let [x, y, z] = event.pos;
        let en = |y: i32| event.level.block_state(host, [x, y, z]).filter(|s| s.block() == self.bloque);
        let Some(aqui) = en(y) else { return };
        let parte = parte_segun(self.medio, en(y + 1).is_some(), en(y - 1).is_some());
        let nuevo = aqui.with(&host.block_states(), self.parte, parte).ok();
        if let Some(n) = nuevo.filter(|n| *n != aqui) {
            let _ = event.level.set_block(host, event.pos, n, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }

    /// `canConnect`: además de lo normal, se une a cualquier valla, muro o puerta de valla.
    fn connects_to(&self, level: &dyn LevelHost, event: &mut ConnectsToEvent) {
        let unida = |id: &str| {
            let t = level.tags();
            let clave = Identifier::parse(id).ok().and_then(|i| t.key(&i));
            clave.is_some_and(|k| t.block_in_tag(event.neighbour.block(), k.typed()) == Some(true))
        };
        event.connected = event.connected || ["minecraft:fences", "minecraft:walls", "minecraft:fence_gates"].into_iter().any(unida);
    }
}
