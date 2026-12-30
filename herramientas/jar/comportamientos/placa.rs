//! Placa de presión que elige a quién hace caso (todo, vivos, animales y monstruos, o jugadores) y, si pesa, cuenta cuántos hay.
//!
//! Portado de `MultifunctionPressurePlateBlock` de SimpleOres (PauleM, CC0-1.0) y de `BasePressurePlateBlock` de Minecraft.
//! El bloque no puede contar entidades: apunta su sitio y `tic` lo mira en ese mismo tic, con el mundo entero a mano.
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};

use mod_api::{
    AffectNeighborsAfterRemovalEvent, BlockFace, BlockKey, BlockMetadata, BlockPart, BlockSignalEvent, BlockState, BlockUpdateFlags, CanSurviveEvent, Direction,
    EntityInsideEvent, EntityRef, Flow, GameEventContext, Host, HostBlockStates, IsSignalSourceEvent, LevelHost, LevelRandomHost, LevelRef, LevelSide,
    LevelTicksHost, LevelWriteHost, NeighbourUpdate, ServerHost, SoundSource, SupportType, TickBlockEvent, TickPriority, UpdateShapeEvent,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Quien {
    Todo,
    Vivos,
    Criaturas,
    Jugadores,
}
pub struct Placa {
    pub bloque: BlockKey,
    pub quien: Quien,
    /// Con cuántos llega a 15; ninguno: basta con uno.
    pub tope: Option<i32>,
    pub tics: i32,
    pub pisada: &'static str,
    pub suelta: &'static str,
}
/// Lo que se engancha al bloque: la placa, para poder apuntarla.
pub struct Pieza(pub Arc<Placa>);

static COLA: Mutex<Vec<([i32; 3], Arc<Placa>)>> = Mutex::new(Vec::new());

fn fuerza(m: &mod_api::BlockStates<'_>, s: BlockState) -> i32 {
    m.property(s, "power").ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(0)
}
fn apoyo(level: &dyn LevelHost, pos: [i32; 3]) -> Option<bool> {
    let bajo = [pos[0], pos[1] - 1, pos[2]];
    Some(level.block_face_sturdy(bajo, BlockFace::Up, SupportType::Rigid)? || level.block_face_sturdy(bajo, BlockFace::Up, SupportType::Center)?)
}
impl Pieza {
    fn apunta(&self, pos: [i32; 3]) {
        if let Ok(mut c) = COLA.lock()
            && !c.iter().any(|x| x.0 == pos)
        {
            c.push((pos, self.0.clone()));
        }
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        // Ya pisada, la revisa su propio tic.
        if fuerza(&level.block_states(), event.state) == 0 {
            self.apunta([event.pos.x, event.pos.y, event.pos.z]);
        }
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        if fuerza(&level.block_states(), event.state) > 0 {
            self.apunta([event.pos.x, event.pos.y, event.pos.z]);
        }
        Flow::Continue
    }
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let n = fuerza(&level.block_states(), event.state);
        let n = if self.0.tope.is_none() && n > 0 { 15 } else { n };
        // La señal fuerte solo sale hacia el bloque de debajo.
        event.signal = if event.direct && event.face != Direction::Down { 0 } else { n };
    }
    fn affect_neighbors_after_removal(&self, level: &dyn LevelHost, event: &mut AffectNeighborsAfterRemovalEvent<'_>) {
        if !event.moved && fuerza(&level.block_states(), event.state) > 0 {
            event.updates.push(NeighbourUpdate::Neighbours);
        }
    }
    fn can_survive(&self, level: LevelSide<'_>, event: &mut CanSurviveEvent) -> Option<bool> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        apoyo(l, [event.pos.x, event.pos.y, event.pos.z])
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        if event.direction != Direction::Down || apoyo(&*level, [event.pos.x, event.pos.y, event.pos.z]) != Some(false) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

impl Placa {
    fn cuenta(&self, host: &mut dyn ServerHost, nivel: LevelRef, p: [f64; 3]) -> i32 {
        let mut hay: Vec<EntityRef> = Vec::new();
        let _ = nivel.visit_entities_in(&*host, [p[0] + 0.0625, p[1], p[2] + 0.0625], [p[0] + 0.9375, p[1] + 0.25, p[2] + 0.9375], &mut |e| {
            hay.push(e);
            ControlFlow::Continue(())
        });
        let mut n = 0;
        for e in hay {
            let que = e.kind(&*host).and_then(|k| k.id(&*host).map(|x| x.to_string())).unwrap_or_default();
            let jugador = que == "minecraft:player";
            if jugador && e.uuid(host).and_then(|u| host.player(u)).is_some_and(|j| j.is_spectator(&*host) == Some(true)) {
                continue;
            }
            // Los murciélagos y las marcas no pisan (`isIgnoringBlockTriggers`), salvo en las que pesan, que lo cuentan todo.
            let ligero = self.tope.is_none() && matches!(que.as_str(), "minecraft:bat" | "minecraft:marker" | "minecraft:interaction");
            let vale = !ligero
                && match self.quien {
                    Quien::Todo => true,
                    Quien::Vivos => host.living(e).is_some() && que != "minecraft:armor_stand",
                    Quien::Criaturas => host.mob(e).is_some(),
                    Quien::Jugadores => jugador,
                };
            n += i32::from(vale);
        }
        match self.tope {
            Some(t) => (n.min(t) as f32 / t as f32 * 15.0).ceil() as i32,
            None => i32::from(n > 0) * 15,
        }
    }
    fn revisa(&self, host: &mut dyn ServerHost, nivel: LevelRef, pos: [i32; 3]) -> Option<()> {
        let s = nivel.block_state(&*host, pos)?;
        if s.block() != self.bloque {
            return None;
        }
        let antes = fuerza(&host.block_states(), s);
        let p = pos.map(f64::from);
        let n = self.cuenta(host, nivel, p);
        if antes != n {
            let nuevo = s.with(&host.block_states(), "power", &n.to_string()).ok()?;
            let _ = nivel.set_block(host, pos, nuevo, BlockUpdateFlags::CLIENTS);
            for q in [pos, [pos[0], pos[1] - 1, pos[2]]] {
                let _ = nivel.update_neighbors(host, q, nuevo, NeighbourUpdate::Neighbours);
            }
        }
        if (antes > 0) != (n > 0) {
            let (que, pasa) = if n > 0 { (self.pisada, "minecraft:block_activate") } else { (self.suelta, "minecraft:block_deactivate") };
            let medio = p.map(|v| v + 0.5);
            let _ = nivel.play_sound(host, que, medio, SoundSource::Blocks, 1.0, 1.0, None);
            let _ = nivel.game_event(host, pasa, medio, GameEventContext::default());
        }
        if n > 0 {
            let _ = nivel.schedule_block_tick(host, pos, self.bloque, self.tics, TickPriority::Normal);
        }
        Some(())
    }
}

pub fn tic(host: &mut dyn ServerHost) {
    let todas = COLA.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default();
    if todas.is_empty() {
        return;
    }
    // El aviso no siempre dice en qué mundo ha sido: se mira ese sitio en todos.
    let mut niveles: Vec<LevelRef> = Vec::new();
    let _ = host.levels().visit_levels(&mut |n| {
        niveles.push(n);
        ControlFlow::Continue(())
    });
    for (pos, placa) in todas {
        for nivel in &niveles {
            placa.revisa(host, *nivel, pos);
        }
    }
}
