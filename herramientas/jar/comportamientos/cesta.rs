//! Cesta: un bloque con inventario de cofre que recoge lo tirado delante de su boca, como una tolva que no empuja.
//!
//! Portado de `Basket`, `BasketBlock` y `BasketBlockEntity` de Farmer's Delight (vectorwing, licencia MIT): una pila cada
//! tantos tics, parada con redstone o llena. Espera, huecos y zona de cada mod los saca cesta.py.
use mod_api::{
    AnalogOutputEvent, BlockEntityPart, BlockEntityTickEvent, BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, Direction,
    HasAnalogOutputEvent, Host, HostBlockStates, HostSide, InteractionResult, ItemStack, LevelHost, LevelRandomHost, LevelSide, LevelTicksHost,
    LevelWriteHost, ModContainer, NeighborChangedEvent, PlacementSource, Registrar, StateForPlacementEvent, Tag,
    UpdateShapeEvent, UseWithoutItemEvent,
};

pub struct Cesta {
    /// Tipo de bloque con datos, como lo llama el mod.
    pub tipo: &'static str,
    pub bloques: &'static [&'static str],
    pub huecos: usize,
    /// Tics entre una recogida y la siguiente.
    pub espera: i32,
    /// Zona de recogida de cada cara (abajo, arriba, norte, sur, oeste, este), en bloques desde la esquina.
    pub zonas: [[f64; 6]; 6],
}

const CARAS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const RELOJ: &str = "TransferCooldown";

struct Pieza;
struct Recoge(&'static Cesta);

pub fn registrar(r: &mut dyn Registrar, c: &'static Cesta) {
    let tipo = r.block_entity_type(c.tipo).blocks(c.bloques).build();
    let huecos: Vec<usize> = (0..c.huecos).collect();
    for b in c.bloques {
        let bloque = r.block_key(b);
        r.block_container(
            &bloque,
            ModContainer {
                slots: c.huecos,
                faces: std::array::from_fn(|_| huecos.clone()),
                inputs: huecos.clone(),
                outputs: huecos.clone(),
                insert_rules: vec![],
                menu: Some(format!("minecraft:generic_9x{}", c.huecos / 9)),
            },
        );
        r.block_part(bloque, Pieza);
    }
    r.block_entity_part(&tipo, Recoge(c));
}

/// La dirección a la que más mira quien coloca (`getNearestLookingDirection`).
fn mira(giro: f32, alza: f32) -> Direction {
    let (g, a) = (-giro.to_radians(), alza.to_radians());
    let v = [g.sin() * a.cos(), -a.sin(), g.cos() * a.cos()];
    let eje = (0..3).max_by(|&i, &j| v[i].abs().total_cmp(&v[j].abs())).unwrap_or(2);
    match (eje, v[eje] > 0.0) {
        (0, true) => Direction::East,
        (0, false) => Direction::West,
        (1, true) => Direction::Up,
        (1, false) => Direction::Down,
        (_, true) => Direction::South,
        (_, false) => Direction::North,
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    /// La boca queda hacia quien la coloca.
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let va = match event.context.source {
            PlacementSource::Player { yaw, pitch, .. } => mira(yaw, pitch),
            _ => event.context.face.opposite(),
        };
        let cara = match va.opposite() {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
        };
        let p = event.context.pos;
        let agua = l.fluid_state([p.x, p.y, p.z]).is_some_and(|f| f.source);
        let s = l.block_states().with(event.state, "facing", cara).ok()?;
        Some(l.block_states().with(s, "waterlogged", if agua { "true" } else { "false" }).ok())
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if level.block_states().property(event.state, "waterlogged").ok().flatten().as_deref() == Some("true") {
            level.schedule_fluid_tick([event.pos.x, event.pos.y, event.pos.z], "minecraft:water", 5);
        }
        None
    }

    /// Con redstone deja de recoger.
    fn neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let puede = level.has_neighbor_signal(pos) != Some(true);
        let nuevo = {
            let m = level.block_states();
            let antes = m.property(event.state, "enabled").ok().flatten().is_some_and(|v| v == "true");
            (antes != puede).then(|| event.state.with(&m, "enabled", if puede { "true" } else { "false" }).ok()).flatten()
        };
        if let Some(s) = nuevo {
            level.set_block(pos, s, BlockUpdateFlags::CLIENTS);
        }
    }

    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let jugador = host.player(event.click.player)?;
            let nivel = jugador.level(host)?;
            let dentro = host.block_entity(nivel, event.click.pos)?;
            let _ = jugador.open_menu(host, dentro);
        }
        Some(InteractionResult::Success)
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent) {
        if let Some(n) = level.container_signal([event.pos.x, event.pos.y, event.pos.z]) {
            event.output = n;
        }
    }
}

/// Mete lo que quepa de `pila` en los huecos, en orden (`Basket.insert`): lo que sobra.
fn meter(host: &dyn Host, huecos: &mut [Option<ItemStack>], mut pila: ItemStack) -> Option<ItemStack> {
    for h in huecos {
        match h {
            None => {
                *h = Some(pila);
                return None;
            }
            Some(y) if y.same_item(&pila) && y.same_components(&pila) => {
                let max = match host.item_default_component(y.item(), "minecraft:max_stack_size") {
                    Some(Tag::Int(n)) => u32::try_from(n).unwrap_or(64),
                    _ => 64,
                };
                let n = max.saturating_sub(y.count()).min(pila.count());
                if n > 0 && y.grow(n).is_ok() {
                    pila = pila.shrink(n)?;
                }
            }
            _ => {}
        }
    }
    Some(pila)
}

#[mod_api::sunrise_part]
impl BlockPart for Recoge {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Recoge {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let c = self.0;
        let tick = &mut event.subject;
        let Some(Some((nivel, pos, estado))) = tick.with_view(|mut v| {
            let queda = match v.nbt().get(&RELOJ.into()) {
                Some(Tag::Int(n)) => *n,
                _ => 0,
            };
            if queda > 0 {
                v.set_nbt(RELOJ.into(), Some(Tag::Int(queda - 1)));
            }
            (queda <= 1).then(|| (v.level(), v.position(), v.state()))
        }) else {
            return;
        };
        let host = tick.host();
        let (cara, activa) = {
            let m = host.block_states();
            let lee = |k: &str| m.property(estado, k).ok().flatten().map(|v| v.to_string()).unwrap_or_default();
            (lee("facing"), lee("enabled") == "true")
        };
        if !activa {
            return;
        }
        let Some(z) = CARAS.iter().position(|x| *x == cara).map(|i| c.zonas[i]) else { return };
        let en = |i: usize| f64::from(pos[i % 3]) + z[i];
        let mut cerca = Vec::new();
        let _ = nivel.visit_entities_in(&*host, [en(0), en(1), en(2)], [en(3), en(4), en(5)], &mut |e| {
            cerca.push(e);
            std::ops::ControlFlow::Continue(())
        });
        let tirados: Vec<_> = cerca.into_iter().filter(|e| e.is_alive(&*host) != Some(false)).filter_map(|e| host.item_entity(e).map(|t| (e, t))).collect();
        if tirados.is_empty() {
            return;
        }
        let Some((mut pilas, dentro)) = tick.with_view(|v| {
            let pilas: Vec<Option<ItemStack>> = (0..c.huecos).map(|i| v.item_slot(i as u32).and_then(|s| s.to_owned())).collect();
            (pilas, v.handle())
        }) else {
            return;
        };
        let antes = pilas.clone();
        let mut recogida = false;
        for (e, t) in tirados {
            let host = tick.host();
            let Some(pila) = t.with_stack(&*host, |s| s.project()).flatten() else { continue };
            let habia = pila.count();
            match meter(&*host, &mut pilas, pila) {
                None => {
                    let _ = e.discard(host);
                    recogida = true;
                    break;
                }
                Some(resto) if resto.count() < habia => {
                    let _ = t.set_stack(host, Some(resto));
                }
                Some(_) => {}
            }
        }
        let cambia = tick.with_view(|mut v| {
            let mut cambia = false;
            for (i, (a, b)) in antes.iter().zip(&pilas).enumerate() {
                if a.as_ref().map(ItemStack::count) != b.as_ref().map(ItemStack::count) {
                    let _ = v.set_item_slot(i as u32, b.clone());
                    cambia = true;
                }
            }
            if recogida {
                v.set_nbt(RELOJ.into(), Some(Tag::Int(c.espera)));
            }
            cambia
        });
        if cambia == Some(true) {
            let _ = dentro.set_changed(tick.host());
        }
    }
}
