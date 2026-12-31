//! Un bloque que guarda cosas, con la ventana de un cofre: abre y cierra su dibujo y suena mientras alguien mira dentro.
//!
//! Portado de `CabinetBlock` y `CabinetBlockEntity` de Storage Delight (Axperty, licencia MIT). Los huecos, las tolvas y
//! soltar lo guardado al romperlo los hace Starling con el `ModContainer` declarado aquí.
use mod_api::{
    AnalogOutputEvent, BlockKey, BlockMetadata, BlockPart, BlockUpdateFlags, HasAnalogOutputEvent, HostBlockStates, HostSide, InteractionResult, LevelHost, LevelRandomHost,
    ModContainer, ModContainerViewersEvent, Registrar, ServerHost, SoundSource, UseWithoutItemEvent,
};
use std::sync::OnceLock;

pub struct Guarda {
    /// Tipo de bloque con datos, como lo llama el mod.
    pub tipo: &'static str,
    pub bloques: &'static [&'static str],
    pub huecos: usize,
    /// Propiedad que se pone en sí con la tapa abierta (vacío: el dibujo no cambia).
    pub abierto: &'static str,
    pub abre: &'static str,
    pub cierra: &'static str,
    /// Suena en la cara a la que mira (`facing`), no en el centro.
    pub boca: bool,
}

static TABLA: OnceLock<Vec<(BlockKey, &'static Guarda)>> = OnceLock::new();

pub fn registrar(r: &mut dyn Registrar, todos: &'static [Guarda]) {
    let mut tabla = Vec::new();
    for g in todos {
        r.block_entity_type(g.tipo).blocks(g.bloques).build();
        let huecos: Vec<usize> = (0..g.huecos).collect();
        for b in g.bloques {
            let bloque = r.block_key(b);
            r.block_container(
                &bloque,
                ModContainer {
                    slots: g.huecos,
                    faces: std::array::from_fn(|_| huecos.clone()),
                    inputs: huecos.clone(),
                    outputs: huecos.clone(),
                    insert_rules: vec![],
                    menu: Some(format!("minecraft:generic_9x{}", g.huecos / 9)),
                },
            );
            r.block_part(bloque, Tocar);
            tabla.push((bloque, g));
        }
    }
    let _ = TABLA.set(tabla);
}

struct Tocar;

#[mod_api::sunrise_part]
impl BlockPart for Tocar {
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

    /// El comparador: lo lleno que está, como en un cofre.
    fn analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent) {
        if let Some(n) = level.container_signal([event.pos.x, event.pos.y, event.pos.z]) {
            event.output = n;
        }
    }
}

/// Alguien abre el primero o cierra el último.
pub fn miran(host: &mut dyn ServerHost, event: &mut ModContainerViewersEvent<'_>) -> Option<()> {
    let abre = event.previous == 0 && event.viewers > 0;
    if !abre && !(event.previous > 0 && event.viewers == 0) {
        return None;
    }
    let nivel = host.level(event.dimension)?;
    let bloque = nivel.block(host, event.pos)?;
    let g = TABLA.get()?.iter().find(|(b, _)| *b == bloque)?.1;
    let sonido = if abre { g.abre } else { g.cierra };
    if !sonido.is_empty() {
        let tono = 0.9 + 0.1 * nivel.with_random(host, |r| r.next_float()).unwrap_or(0.5);
        let mut en = event.pos.map(|v| f64::from(v) + 0.5);
        if g.boca && let Some(estado) = nivel.block_state(host, event.pos) {
            match host.block_states().property(estado, "facing").ok().flatten().as_deref() {
                Some("north") => en[2] -= 0.5,
                Some("south") => en[2] += 0.5,
                Some("west") => en[0] -= 0.5,
                Some("east") => en[0] += 0.5,
                _ => {}
            }
        }
        nivel.play_sound(host, sonido, en, SoundSource::Blocks, 0.5, tono, None);
    }
    if !g.abierto.is_empty() {
        let _ = nivel.set_block_property(host, event.pos, g.abierto, if abre { "true" } else { "false" }, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    }
    Some(())
}
