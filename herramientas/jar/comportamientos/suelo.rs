//! Bloques de suelo y decoración reconocidos por la forma de su código (suelo.py): el que se empareja con
//! el vecino, el de dos partes como una cama, la cuerda trepable, y los que frenan o devuelven una caída.
use mod_api::{
    BlockMetadata, BlockStates, HostBlockStates, SupportType, BlockKey, BlockPart, BlockState, BlockUpdateFlags, BounceRestitutionEvent, Direction, FallOnEvent, FireOddsEvent, HostSide,
    InteractionResult, ItemKey, ItemPart, ItemStack, LevelHost, LevelRandomHost, LevelSide, LevelTicksHost,
    OnDestroyedByPlayerEvent, PlacementContext, PlacementContextEvent, PlacementSource, ServerHost, SetPlacedByEvent,
    StateForPlacementEvent, UpdateShapeEvent, UseWithoutItemEvent,
};

fn todo() -> BlockUpdateFlags {
    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS
}
const ORDEN: [Direction; 6] = [Direction::Down, Direction::Up, Direction::North, Direction::South, Direction::West, Direction::East];
const NOMBRES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

fn nombre(d: Direction) -> &'static str {
    NOMBRES[ORDEN.iter().position(|x| *x == d).unwrap_or(0)]
}
fn contraria(d: Direction) -> Direction {
    ORDEN[ORDEN.iter().position(|x| *x == d).unwrap_or(0) ^ 1]
}
fn direccion(n: &str) -> Direction {
    ORDEN[NOMBRES.iter().position(|x| *x == n).unwrap_or(0)]
}
fn junto(p: [i32; 3], d: Direction) -> [i32; 3] {
    let v = match d {
        Direction::Down => [0, -1, 0],
        Direction::Up => [0, 1, 0],
        Direction::North => [0, 0, -1],
        Direction::South => [0, 0, 1],
        Direction::West => [-1, 0, 0],
        Direction::East => [1, 0, 0],
    };
    [p[0] + v[0], p[1] + v[1], p[2] + v[2]]
}
fn horizontal(d: Direction) -> bool {
    !matches!(d, Direction::Down | Direction::Up)
}
fn propiedad(b: BlockStates<'_>, s: BlockState, p: &str) -> String {
    b.property(s, p).ok().flatten().map(str::to_owned).unwrap_or_default()
}
fn con(b: BlockStates<'_>, s: BlockState, p: &str, v: &str) -> BlockState {
    b.with(s, p, v).unwrap_or(s)
}
fn si(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}
fn agachado(c: &PlacementContext) -> bool {
    matches!(c.source, PlacementSource::Player { sneaking: true, .. })
}
/// Hacia dónde mira quien coloca (`getHorizontalDirection`).
fn rumbo(c: &PlacementContext) -> Direction {
    match c.source {
        PlacementSource::Player { yaw, .. } => [Direction::South, Direction::West, Direction::North, Direction::East]
            [((yaw / 90.0 + 0.5).floor() as i32 & 3) as usize],
        PlacementSource::Directional { direction } if horizontal(direction) => direction,
        _ => Direction::North,
    }
}

/// Mira a la cara contraria a la pulsada y se junta con el de delante si está libre.
pub struct Pareja {
    pub bloque: BlockKey,
}

#[mod_api::sunrise_part]
impl BlockPart for Pareja {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context;
        let d = contraria(c.face);
        let vecino = l.block_state(junto([c.pos.x, c.pos.y, c.pos.z], d));
        let junta = !agachado(c) && vecino.is_some_and(|v| v.block() == self.bloque && propiedad(l.block_states(), v, "paired") != "true");
        let s = con(l.block_states(), event.state, "facing", nombre(d));
        Some(Some(con(l.block_states(), s, "paired", si(junta))))
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if event.placer.as_ref().is_some_and(|e| e.is_crouching(host).unwrap_or(false)) {
            return;
        }
        let d = direccion(&propiedad(host.block_states(), event.state, "facing"));
        let q = junto(event.pos, d);
        let Some(v) = event.level.block_state(host, q) else { return };
        if v.block() != self.bloque || propiedad(host.block_states(), v, "paired") == "true" {
            return;
        }
        let s = con(host.block_states(), v, "facing", nombre(contraria(d)));
        let s = con(host.block_states(), s, "paired", "true");
        let _ = event.level.set_block(host, q, s, todo());
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if nombre(event.direction) != propiedad(level.block_states(), event.state, "facing") || propiedad(level.block_states(), event.state, "paired") != "true" {
            return None;
        }
        (event.neighbour.block() != self.bloque).then(|| con(level.block_states(), event.state, "paired", "false"))
    }
}

/// Dos partes en horizontal, como una cama: pone las dos, cae entera y suelta una vez.
pub struct DosPartes {
    pub bloque: BlockKey,
    pub aire: BlockKey,
}

fn a_la_otra(parte: &str, mira: Direction) -> Direction {
    if parte == "foot" { mira } else { contraria(mira) }
}

#[mod_api::sunrise_part]
impl BlockPart for DosPartes {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context;
        let d = rumbo(c);
        let p = [c.pos.x, c.pos.y, c.pos.z];
        let libre = l.block_state(junto(p, d)).is_some_and(|v| l.block_states().replaceable(v) == Some(true));
        let debajo = l.block_state(junto(p, Direction::Down)).is_some_and(|v| l.block_states().is_air(v) != Some(true));
        Some((libre && debajo).then(|| con(l.block_states(), event.state, "facing", nombre(d))))
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let d = direccion(&propiedad(host.block_states(), event.state, "facing"));
        let s = con(host.block_states(), event.state, "part", "head");
        let _ = event.level.set_block(host, junto(event.pos, d), s, todo());
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let parte = propiedad(level.block_states(), event.state, "part");
        let apoyado = level.block_state(junto(p, Direction::Down)).is_some_and(|v| level.block_states().is_air(v) != Some(true));
        let otra = a_la_otra(&parte, direccion(&propiedad(level.block_states(), event.state, "facing")));
        let entera = event.direction != otra || event.neighbour.block() == self.bloque && propiedad(level.block_states(), event.neighbour, "part") != parte;
        if apoyado && entera { None } else { level.block_state_default(self.aire) }
    }

    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let yo = host.player(event.player)?;
        if !yo.has_infinite_materials(host).unwrap_or(false) || propiedad(host.block_states(), event.state, "part") != "foot" {
            return None;
        }
        let nivel = yo.level(host)?;
        let q = junto(event.pos, direccion(&propiedad(host.block_states(), event.state, "facing")));
        let v = nivel.block_state(host, q)?;
        if v.block() == self.bloque && propiedad(host.block_states(), v, "part") == "head" {
            let aire = host.block_state_default(self.aire)?;
            let _ = nivel.set_block(host, q, aire, todo() | BlockUpdateFlags::SUPPRESS_DROPS);
        }
        None
    }
}

/// La cuerda: se une a muros, paneles y otras cuerdas (y a caras firmes si se pone de lado), se ata a la
/// campana de arriba y agachado con la mano vacía se recoge por abajo.
pub struct Cuerda {
    pub bloque: BlockKey,
    pub objeto: ItemKey,
    pub campana: BlockKey,
    /// Paneles y barrotes (`IronBarsBlock`) y muros.
    pub rejas: Vec<BlockKey>,
    /// Aquellos a los que nunca se une aunque la cara sea firme (`isExceptionForConnection`).
    pub nunca: Vec<BlockKey>,
}

impl Cuerda {
    fn une(&self, l: &(impl LevelHost + ?Sized), p: [i32; 3], d: Direction, v: BlockState, con_caras: bool) -> bool {
        self.rejas.contains(&v.block())
            || con_caras && !self.nunca.contains(&v.block()) && l.block_face_sturdy(junto(p, d), nombrada(contraria(d)), SupportType::Full) == Some(true)
    }
}

fn nombrada(d: Direction) -> mod_api::BlockFace {
    use mod_api::BlockFace as F;
    [F::Down, F::Up, F::North, F::South, F::West, F::East][ORDEN.iter().position(|x| *x == d).unwrap_or(0)]
}

#[mod_api::sunrise_part]
impl BlockPart for Cuerda {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context;
        let p = [c.pos.x, c.pos.y, c.pos.z];
        let arriba = l.block_state(junto(p, Direction::Up));
        let mut s = con(l.block_states(), event.state, "tied_to_bell", si(arriba.is_some_and(|v| v.block() == self.campana)));
        for d in &ORDEN[2..] {
            let une = l.block_state(junto(p, *d)).is_some_and(|v| self.une(l, p, *d, v, horizontal(c.face)));
            s = con(l.block_states(), s, nombre(*d), si(une));
        }
        let agua = l.fluid_state(p).is_some_and(|f| f.source && f.amount == 8);
        Some(Some(con(l.block_states(), s, "waterlogged", si(agua))))
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if propiedad(level.block_states(), event.state, "waterlogged") == "true" {
            level.schedule_fluid_tick(p, "minecraft:water", 5);
        }
        let mut s = event.state;
        if event.direction == Direction::Up {
            s = con(level.block_states(), s, "tied_to_bell", si(event.neighbour.block() == self.campana));
        }
        if horizontal(event.direction) {
            let une = self.une(level, p, event.direction, event.neighbour, true);
            s = con(level.block_states(), s, nombre(event.direction), si(une));
        }
        Some(s)
    }

    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let yo = host.player(event.click.player)?;
        let vivo = host.living(yo.entity())?;
        if !yo.entity().is_crouching(host).unwrap_or(false) {
            return None;
        }
        let _ = vivo;
        let nivel = yo.level(host)?;
        let mut p = [event.click.pos[0], event.click.pos[1] - 1, event.click.pos[2]];
        while nivel.block_state(host, p).is_some_and(|v| v.block() == self.bloque) {
            p[1] -= 1;
        }
        p[1] += 1;
        if !yo.has_infinite_materials(host).unwrap_or(false) {
            let pila = ItemStack::of(self.objeto);
            if yo.give_stack(host, pila).is_err() {
                return None;
            }
        }
        let _ = nivel.destroy_block(host, p, false, None, None, false);
        Some(InteractionResult::Success)
    }
}

/// El objeto de la cuerda: pulsando una cuerda, la nueva va al primer hueco por debajo (agachado, por la
/// cara pulsada).
pub struct AlargaCuerda {
    pub bloque: BlockKey,
}

#[mod_api::sunrise_part]
impl ItemPart for AlargaCuerda {
    fn placement_context(&self, level: LevelSide<'_>, event: &mut PlacementContextEvent<'_>) -> Option<Option<PlacementContext>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context;
        let es = |p: [i32; 3]| l.block_state(p).is_some_and(|v| v.block() == self.bloque);
        let pulsado = [c.hit_pos.x, c.hit_pos.y, c.hit_pos.z];
        let mut p = if es(pulsado) { pulsado } else { [c.pos.x, c.pos.y, c.pos.z] };
        if !es(p) {
            return None;
        }
        let d = if agachado(c) { c.face } else { Direction::Down };
        p = junto(p, d);
        while p[1] >= l.min_y() {
            let Some(v) = l.block_state(p) else { break };
            if v.block() != self.bloque {
                let fluido = l.fluid_state(p);
                let agua_o_nada = fluido.is_none_or(|f| f.amount == 0) || en_agua(l, p);
                if !agua_o_nada || l.block_states().replaceable(v) != Some(true) {
                    break;
                }
                let mut nuevo = c.clone();
                nuevo.pos.x = p[0];
                nuevo.pos.y = p[1];
                nuevo.pos.z = p[2];
                nuevo.hit_pos = nuevo.pos;
                nuevo.face = d;
                nuevo.inside = false;
                return Some(Some(nuevo));
            }
            if d != Direction::Down {
                break;
            }
            p = junto(p, d);
        }
        Some(None)
    }
}

fn en_agua(l: &(impl LevelHost + ?Sized), p: [i32; 3]) -> bool {
    let t = l.tags();
    let clave = mod_api::Identifier::parse("minecraft:water").ok().and_then(|i| t.key(&i));
    l.fluid_state(p).zip(clave).is_some_and(|(f, k)| t.fluid_in_tag(f.fluid, k.typed()) == Some(true))
}

/// Cuánto daño deja pasar al caer encima (`causeFallDamage`) y con cuánta fuerza devuelve (`bounceRestitution`).
pub struct Caida {
    pub dano: Option<f32>,
    pub rebote: Option<f32>,
}

#[mod_api::sunrise_part]
impl BlockPart for Caida {
    fn fall_on(&self, _: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>) {
        if let Some(d) = self.dano {
            event.damage_multiplier = d;
        }
    }
    fn bounce_restitution(&self, _: LevelSide<'_>, event: &mut BounceRestitutionEvent<'_>) {
        if let Some(r) = self.rebote {
            event.factor = r;
        }
    }
}

/// Lo que arde: (`getFireSpreadSpeed`, `getFlammability`).
pub struct Arde {
    pub prende: i32,
    pub consume: i32,
}

#[mod_api::sunrise_part]
impl BlockPart for Arde {
    fn fire_odds(&self, _: LevelSide<'_>, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some((self.prende, self.consume))
    }
}

/// Valla que solo se une a sí misma, a su puerta (de lado) y a caras firmes; no a las demás vallas.
pub struct Reja {
    pub bloque: BlockKey,
    pub puerta: BlockKey,
    pub nunca: Vec<BlockKey>,
}

impl Reja {
    fn une(&self, l: &(impl LevelHost + ?Sized), p: [i32; 3], d: Direction, v: BlockState) -> bool {
        if v.block() == self.bloque {
            return true;
        }
        if v.block() == self.puerta {
            let mira = direccion(&propiedad(l.block_states(), v, "facing"));
            return matches!(mira, Direction::East | Direction::West) == matches!(d, Direction::North | Direction::South);
        }
        !self.nunca.contains(&v.block()) && l.block_face_sturdy(junto(p, d), nombrada(contraria(d)), SupportType::Full) == Some(true)
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Reja {
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context;
        let p = [c.pos.x, c.pos.y, c.pos.z];
        let mut s = event.state;
        for d in &ORDEN[2..] {
            let une = l.block_state(junto(p, *d)).is_some_and(|v| self.une(l, p, *d, v));
            s = con(l.block_states(), s, nombre(*d), si(une));
        }
        Some(Some(s))
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if !horizontal(event.direction) {
            return None;
        }
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if propiedad(level.block_states(), event.state, "waterlogged") == "true" {
            level.schedule_fluid_tick(p, "minecraft:water", 5);
        }
        let une = self.une(level, p, event.direction, event.neighbour);
        Some(con(level.block_states(), event.state, nombre(event.direction), si(une)))
    }
}
