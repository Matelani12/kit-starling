//! Puerta doble: hojas que se unen por arriba, abajo y los lados, y se abren todas a la vez.
//!
//! Portado de `DoubleGate` de Macaw's Fences and Walls (Sketch Macaw, licencia MIT). Sirve para cualquier
//! bloque con `facing`, `hinge` (left, right), `open` y una propiedad de parte con `bottom` y `top`.
use mod_api::{
    BlockKey, BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, Direction, Host, HostBlockStates, HostSide, InteractionResult, LevelHost, LevelRef, LevelSide,
    LevelTicksHost, PlacementSource, ServerHost, SetPlacedByEvent, SoundSource, StateForPlacementEvent, UpdateShapeEvent, UseItemOnEvent,
};
use std::collections::HashSet;

/// Hojas que puede mover un toque: en el original no hay tope, y una pared enorme pararía el juego.
const TOPE: usize = 1024;

pub struct PuertaDoble {
    pub bloque: BlockKey,
    /// Id del bloque, que es también el de su objeto.
    pub id: &'static str,
    /// Nombre de la propiedad de parte (`fencepart`).
    pub parte: &'static str,
}

fn sumar(p: [i32; 3], x: i32, y: i32, z: i32) -> [i32; 3] {
    [p[0] + x, p[1] + y, p[2] + z]
}

/// Hacia dónde mira quien coloca (`Direction.fromYRot`), con su paso en x y z.
fn mirada(origen: &PlacementSource) -> (&'static str, i32, i32) {
    let lados = [("south", 0, 1), ("west", -1, 0), ("north", 0, -1), ("east", 1, 0)];
    match origen {
        PlacementSource::Player { yaw, .. } => lados[((f64::from(*yaw) / 90.0 + 0.5).floor() as i64).rem_euclid(4) as usize],
        PlacementSource::Directional { direction } => match direction {
            Direction::South => lados[0],
            Direction::West => lados[1],
            Direction::East => lados[3],
            _ => lados[2],
        },
        _ => lados[0],
    }
}

/// `getHinge`: la bisagra sale de la mitad del bloque que se toca.
fn bisagra(paso: (i32, i32), x: f64, z: f64) -> &'static str {
    let derecha = (paso.0 < 0 && z < 0.5) || (paso.0 > 0 && z > 0.5) || (paso.1 < 0 && x > 0.5) || (paso.1 > 0 && x < 0.5);
    if derecha { "right" } else { "left" }
}

impl PuertaDoble {
    fn parte_segun(&self, arriba: Option<BlockState>) -> &'static str {
        if arriba.is_some_and(|s| s.block() == self.bloque) { "bottom" } else { "top" }
    }

    fn colocada(&self, nivel: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<BlockState> {
        let c = event.context;
        let p = [c.pos.x, c.pos.y, c.pos.z];
        let (lado, dx, dz) = mirada(&c.source);
        let mano = bisagra((dx, dz), c.hit[0] - f64::from(p[0]), c.hit[2] - f64::from(p[2]));
        let m = nivel.block_states();
        let s = event.state.with(&m, "facing", lado).ok()?.with(&m, "hinge", mano).ok()?;
        s.with(&m, self.parte, self.parte_segun(nivel.block_state(sumar(p, 0, 1, 0)))).ok()
    }

    /// `fenceGate`: abre o cierra esta hoja y todas las que la tocan, también en diagonal, si miran igual.
    fn mover(&self, host: &mut dyn ServerHost, nivel: LevelRef, inicio: [i32; 3], estado: BlockState) -> Option<bool> {
        let (abrir, lado) = {
            let m = host.block_states();
            (m.property(estado, "open").ok()?? != "true", m.property(estado, "facing").ok()??.to_owned())
        };
        let destino = if abrir { "true" } else { "false" };
        let (mut cola, mut vistas) = (vec![inicio], HashSet::from([inicio]));
        let mut movidas = 0;
        while let Some(p) = cola.pop() {
            let Some(s) = nivel.block_state(host, p).filter(|s| s.block() == self.bloque) else { continue };
            let nuevo = {
                let m = host.block_states();
                if m.property(s, "facing").ok().flatten() != Some(lado.as_str()) || m.property(s, "open").ok().flatten() == Some(destino) {
                    continue;
                }
                s.with(&m, "open", destino).ok()?
            };
            let _ = nivel.set_block(host, p, nuevo, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            movidas += 1;
            if movidas >= TOPE {
                break;
            }
            for (x, y, z) in (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| (x, y, z)))) {
                let q = sumar(p, x, y, z);
                if vistas.insert(q) {
                    cola.push(q);
                }
            }
        }
        Some(abrir)
    }
}

#[mod_api::sunrise_part]
impl BlockPart for PuertaDoble {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let nivel: &dyn LevelHost = match &level {
            LevelSide::Server(l) => *l,
            LevelSide::Client(l) => *l,
        };
        self.colocada(nivel, event).map(Some)
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if event.direction != Direction::Up {
            return Some(event.state);
        }
        event.state.with(&level.block_states(), self.parte, self.parte_segun(Some(event.neighbour))).ok()
    }

    /// Una hoja puesta sobre otra toma su bisagra.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(abajo) = event.level.block_state(host, sumar(event.pos, 0, -1, 0)).filter(|s| s.block() == self.bloque) else { return };
        let Some(aqui) = event.level.block_state(host, event.pos).filter(|s| s.block() == self.bloque) else { return };
        let nuevo = {
            let m = host.block_states();
            m.property(abajo, "hinge").ok().flatten().and_then(|b| aqui.with(&m, "hinge", b).ok())
        };
        if let Some(n) = nuevo.filter(|n| *n != aqui) {
            let _ = event.level.set_block(host, event.pos, n, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }

    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let c = event.click;
        let misma = {
            let h: &dyn Host = match &host {
                HostSide::Server(h) => &**h,
                HostSide::Client(h) => &**h,
            };
            c.stack.is_some_and(|s| s.item().id(h) == Some(self.id))
        };
        // Con otra hoja en la mano se coloca, no se abre.
        if misma {
            return Some(InteractionResult::Pass);
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let nivel = host.player(c.player)?.level(host)?;
        let abierta = self.mover(host, nivel, c.pos, event.state)?;
        let sonido = if abierta { "minecraft:block.wooden_door.open" } else { "minecraft:block.wooden_door.close" };
        nivel.play_sound(host, sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 1.0, 1.0, None);
        Some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn jugador(yaw: f32) -> PlacementSource {
        PlacementSource::Player { yaw, pitch: 0.0, sneaking: false, rotation: None }
    }
    #[test]
    fn mira_como_el_jugador() {
        let lado = |y| mirada(&jugador(y)).0;
        assert_eq!([lado(0.0), lado(90.0), lado(180.0), lado(-90.0), lado(-180.0), lado(44.9), lado(45.1)], ["south", "west", "north", "east", "north", "south", "west"]);
    }
    #[test]
    fn dos_hojas_juntas_tienen_bisagras_opuestas() {
        assert_eq!(bisagra((0, 1), 0.9, 0.5), "left");
        assert_eq!(bisagra((0, 1), 0.1, 0.5), "right");
        assert_eq!(bisagra((0, -1), 0.9, 0.5), "right");
        assert_eq!(bisagra((-1, 0), 0.5, 0.1), "right");
        assert_eq!(bisagra((1, 0), 0.5, 0.1), "left");
    }
}
