//! Puerta enrollable (garaje, rastrillo): cuelga del bloque de arriba. Al abrir recoge las hojas de debajo; al cerrar
//! las despliega hasta el suelo. Las columnas vecinas se mueven a la vez.
//!
//! Portado de `GarageDoor` de Macaw's Doors (Sketch Macaw, licencia MIT). Sirve para cualquier bloque con `facing`,
//! `open`, `powered` y una propiedad de parte con `middle` y `top`.
use mod_api::{
    BlockKey, BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, Direction, Host, HostBlockStates, HostSide, InteractionResult,
    LevelHost, LevelRef, LevelSide, LevelWriteHost, NeighborChangedEvent, PlacementSource, ServerHost, SoundSource, StateForPlacementEvent,
    UseItemOnEvent,
};

/// Bloques que puede mover un toque: el original no tiene tope y sobre el vacío no acabaría nunca.
const TOPE: usize = 2048;

pub struct PuertaEnrollable {
    pub bloque: BlockKey,
    pub aire: BlockKey,
    /// Id del bloque, que es también el de su objeto.
    pub id: &'static str,
    /// Nombre de la propiedad de parte (`part`).
    pub parte: &'static str,
    pub sonido: &'static str,
}

/// Lo que hace falta del mundo, lo pida un toque o la redstone.
trait Mundo {
    fn leer(&self, p: [i32; 3]) -> Option<BlockState>;
    fn poner(&mut self, p: [i32; 3], s: BlockState) -> bool;
    fn datos<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R;
}
struct PorToque<'a>(&'a mut dyn ServerHost, LevelRef);
impl Mundo for PorToque<'_> {
    fn leer(&self, p: [i32; 3]) -> Option<BlockState> {
        self.1.block_state(self.0, p)
    }
    fn poner(&mut self, p: [i32; 3], s: BlockState) -> bool {
        self.1.set_block(self.0, p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false)
    }
    fn datos<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R {
        f(&self.0.block_states())
    }
}
struct PorRedstone<'a>(&'a mut dyn LevelWriteHost);
impl Mundo for PorRedstone<'_> {
    fn leer(&self, p: [i32; 3]) -> Option<BlockState> {
        self.0.block_state(p)
    }
    fn poner(&mut self, p: [i32; 3], s: BlockState) -> bool {
        self.0.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
    }
    fn datos<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R {
        f(&self.0.block_states())
    }
}

fn mas(p: [i32; 3], x: i32, y: i32, z: i32) -> [i32; 3] {
    [p[0] + x, p[1] + y, p[2] + z]
}
fn abierta(m: &dyn BlockMetadata, s: BlockState) -> bool {
    m.property(s, "open").ok().flatten() == Some("true")
}

impl PuertaEnrollable {
    fn mia(&self, m: &impl Mundo, p: [i32; 3]) -> Option<BlockState> {
        m.leer(p).filter(|s| s.block() == self.bloque)
    }

    /// `toggleDoor`, con una lista en vez de llamarse a sí misma.
    fn mover(&self, m: &mut impl Mundo, inicio: [i32; 3], abrir: bool) {
        let valor = if abrir { "true" } else { "false" };
        let (mut cola, mut movidos) = (vec![inicio], 0);
        while let Some(mut p) = cola.pop() {
            while self.mia(m, mas(p, 0, 1, 0)).is_some() {
                p[1] += 1;
            }
            let Some(s) = self.mia(m, p).filter(|s| m.datos(|d| abierta(d, *s)) != abrir) else { continue };
            // La hoja que se despliega: como la de arriba, pero de en medio, cerrada y sin corriente.
            let Some((alta, hoja, aire)) = m.datos(|d| {
                let alta = s.with(d, "open", valor).ok()?;
                let hoja = alta.with(d, self.parte, "middle").ok()?.with(d, "powered", "false").ok()?;
                Some((alta, hoja, d.default_state(self.aire).ok()?))
            }) else {
                return;
            };
            m.poner(p, alta);
            let mut q = mas(p, 0, -1, 0);
            loop {
                movidos += 1;
                if movidos >= TOPE {
                    return;
                }
                let toca = if abrir { self.mia(m, q).is_some() } else { m.leer(q).is_some_and(|s| s.block() == self.aire) };
                if !toca || !m.poner(q, if abrir { aire } else { hoja }) {
                    break;
                }
                q[1] -= 1;
            }
            cola.extend([(0, -1), (0, 1), (-1, 0), (1, 0)].map(|(x, z)| mas(p, x, 0, z)));
        }
    }
}

/// El lado a la derecha de hacia donde mira quien coloca (`getHorizontalDirection().getClockWise()`).
fn derecha(origen: &PlacementSource) -> &'static str {
    match origen {
        PlacementSource::Player { yaw, .. } => {
            ["west", "north", "east", "south"][((f64::from(*yaw) / 90.0 + 0.5).floor() as i64).rem_euclid(4) as usize]
        }
        PlacementSource::Directional { direction: Direction::South } => "west",
        PlacementSource::Directional { direction: Direction::West } => "north",
        PlacementSource::Directional { direction: Direction::East } => "south",
        _ => "east",
    }
}

#[mod_api::sunrise_part]
impl BlockPart for PuertaEnrollable {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let nivel: &dyn LevelHost = match &level {
            LevelSide::Server(l) => *l,
            LevelSide::Client(l) => *l,
        };
        event.state.with(&nivel.block_states(), "facing", derecha(&event.context.source)).ok().map(Some)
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
        // Con otra igual en la mano se coloca, no se abre.
        if misma {
            return Some(InteractionResult::Pass);
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let nivel = host.player(c.player)?.level(host)?;
        let abrir = !abierta(&host.block_states(), event.state);
        self.mover(&mut PorToque(host, nivel), c.pos, abrir);
        nivel.play_sound(host, self.sonido, c.pos.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 0.5, 0.85, None);
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let corriente = level.has_neighbor_signal(p) == Some(true) || level.has_neighbor_signal(mas(p, 0, -1, 0)) == Some(true);
        let tenia = level.block_states().property(event.state, "powered").ok().flatten() == Some("true");
        if corriente == tenia {
            return;
        }
        let mut m = PorRedstone(level);
        self.mover(&mut m, p, corriente);
        // El original la volvía a poner aunque se acabara de recoger; aquí solo si sigue ahí.
        let nuevo = self.mia(&m, p).and_then(|s| m.datos(|d| s.with(d, "powered", if corriente { "true" } else { "false" }).ok()));
        if let Some(n) = nuevo {
            m.poner(p, n);
        }
    }
}
