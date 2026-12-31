//! Tierras reconocidas por su código (tierras.py): el compost que madura, la tierra fértil que abona lo que
//! sostiene, su tierra de labor y la azada que la saca.
use mod_api::{
    BlockKey, BlockPart, BlockState, BlockStates, BlockUpdateFlags, Flow, Identifier, LevelHost, LevelRef,
    LevelSide, LevelTicksHost, LevelWriteHost, LightLayer, RandomTickEvent, ServerHost, StateForPlacementEvent,
    TickBlockEvent, ToolAbility, ToolModifiedStateEvent, UpdateShapeEvent, Direction, Host, BlockMetadata, HostBlockStates, LevelRandomHost,
};
use std::ops::ControlFlow;
use std::sync::Mutex;

/// Abonos pendientes: en el random tick no se puede abonar; se prueban por orden en el tic del servidor.
static COLA: Mutex<Vec<Vec<([i32; 3], BlockState)>>> = Mutex::new(Vec::new());

fn niveles(host: &dyn ServerHost) -> Vec<LevelRef> {
    let mut todos = Vec::new();
    let _ = host.levels().visit_levels(&mut |n| {
        todos.push(n);
        ControlFlow::Continue(())
    });
    todos
}
pub fn tic(host: &mut dyn ServerHost) {
    let todas = COLA.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default();
    if todas.is_empty() {
        return;
    }
    let niveles = niveles(&*host);
    for sitios in todas {
        'uno: for (p, s) in sitios {
            for n in &niveles {
                if n.block_state(&*host, p) == Some(s) && n.bone_meal(host, p) {
                    break 'uno;
                }
            }
        }
    }
}
fn pide(sitios: Vec<([i32; 3], BlockState)>) {
    if !sitios.is_empty() && let Ok(mut c) = COLA.lock() {
        c.push(sitios);
    }
}
fn en(nivel: &(impl LevelHost + ?Sized), s: BlockState, etiqueta: &str) -> bool {
    let t = nivel.tags();
    let clave = Identifier::parse(etiqueta).ok().and_then(|i| t.key(&i));
    clave.is_some_and(|k| t.block_in_tag(s.block(), k.typed()) == Some(true))
}
fn agua(nivel: &(impl LevelHost + ?Sized), p: [i32; 3]) -> bool {
    let t = nivel.tags();
    let clave = Identifier::parse("minecraft:water").ok().and_then(|i| t.key(&i));
    nivel.fluid_state(p).zip(clave).is_some_and(|(f, k)| t.fluid_in_tag(f.fluid, k.typed()) == Some(true))
}
fn numero(b: BlockStates<'_>, s: BlockState, p: &str) -> i32 {
    b.property(s, p).ok().flatten().and_then(|x| x.parse().ok()).unwrap_or(0)
}
/// Lo que el abono puede tocar: ni aire ni agua (`growWaterPlant` sembraría algas), ni lo que se deja quieto.
fn abonable(nivel: &(impl LevelHost + ?Sized), s: BlockState, quietas: &str) -> bool {
    nivel.block_states().is_air(s) != Some(true) && !en(nivel, s, quietas) && !en(nivel, s, "minecraft:air")
}
fn arriba(p: [i32; 3]) -> [i32; 3] {
    [p[0], p[1] + 1, p[2]]
}

pub struct Composta {
    pub activadores: &'static str,
    pub cada: f32,
    pub umbral: i32,
    pub mucha: f32,
    pub poca: f32,
    pub agua: f32,
    pub propiedad: &'static str,
    pub tope: i32,
    pub sale: BlockKey,
}

#[mod_api::sunrise_part]
impl BlockPart for Composta {
    fn random_tick(&self, nivel: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let (mut suerte, mut moja, mut luz) = (0.0_f32, false, 0);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let q = [p[0] + x, p[1] + y, p[2] + z];
                    if nivel.block_state(q).is_some_and(|v| en(nivel, v, self.activadores)) {
                        suerte += self.cada;
                    }
                    moja |= agua(nivel, q);
                    luz = luz.max(nivel.brightness(LightLayer::Sky, arriba(q)));
                }
            }
        }
        suerte += if luz > self.umbral { self.mucha } else { self.poca };
        if moja {
            suerte += self.agua;
        }
        if nivel.with_random(|r| r.next_float()).unwrap_or(1.0) <= suerte {
            let va = numero(nivel.block_states(), event.state, self.propiedad);
            let nuevo = if va == self.tope {
                nivel.block_state_default(self.sale)
            } else {
                nivel.block_states().with(event.state, self.propiedad, &(va + 1).to_string()).ok()
            };
            if let Some(s) = nuevo {
                nivel.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            }
        }
        Flow::Cancel
    }
}

pub struct Rica {
    pub yo: BlockKey,
    /// Lo que encima se convierte en otra cosa.
    pub hongos: Vec<(BlockKey, BlockKey)>,
    pub prob: f32,
    pub desde_abajo: &'static str,
    pub quietas: &'static str,
}

#[mod_api::sunrise_part]
impl BlockPart for Rica {
    fn random_tick(&self, nivel: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let sobre = nivel.block_state(arriba(p));
        if let Some((_, colonia)) = self.hongos.iter().find(|h| sobre.is_some_and(|v| v.block() == h.0)) {
            if let Some(s) = nivel.block_state_default(*colonia) {
                nivel.set_block(arriba(p), s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            }
            return Flow::Cancel;
        }
        if self.prob == 0.0 || nivel.with_random(|r| r.next_float()).unwrap_or(1.0) > self.prob {
            return Flow::Cancel;
        }
        let debajo = [p[0], p[1] - 1, p[2]];
        let mut sitios = Vec::new();
        if let Some(v) = sobre.filter(|v| !en(nivel, *v, self.desde_abajo) && abonable(nivel, *v, self.quietas)) {
            sitios.push((arriba(p), v));
        }
        if let Some(v) = nivel.block_state(debajo).filter(|v| en(nivel, *v, self.desde_abajo) && abonable(nivel, *v, self.quietas)) {
            sitios.push((debajo, v));
        }
        pide(sitios);
        Flow::Cancel
    }
}

/// La tierra de labor: se moja y se seca, abona cuando está empapada, no se pisa y vuelve a su base si la tapan.
pub struct Labor {
    pub yo: BlockKey,
    pub base: BlockKey,
    pub radio: i32,
    pub alto: i32,
    pub prob: f32,
    pub quietas: &'static str,
    pub altas: Vec<BlockKey>,
    /// Lo sólido que sí puede tener encima.
    pub libres: Vec<BlockKey>,
}

impl Labor {
    fn aguanta(&self, l: &(impl LevelHost + ?Sized), p: [i32; 3]) -> bool {
        l.block_state(arriba(p)).is_none_or(|v| {
            l.block_states().is_solid(v) != Some(true) || self.libres.contains(&v.block()) || en(l, v, "minecraft:fence_gates")
        })
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Labor {
    fn random_tick(&self, nivel: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let va = numero(nivel.block_states(), event.state, "moisture");
        let r = self.radio;
        let cerca = (-r..=r).any(|x| (0..=self.alto).any(|y| (-r..=r).any(|z| agua(nivel, [p[0] + x, p[1] + y, p[2] + z]))));
        let nueva = if !cerca && !nivel.is_raining_at(arriba(p)) {
            (va > 0).then(|| va - 1)
        } else if va < 7 {
            Some(7)
        } else {
            let sobre = nivel.block_state(arriba(p)).filter(|v| !self.altas.contains(&v.block()) && abonable(nivel, *v, self.quietas));
            if let Some(v) = sobre && self.prob > 0.0 && nivel.with_random(|r| r.next_float()).unwrap_or(1.0) <= self.prob {
                pide(vec![(arriba(p), v)]);
            }
            None
        };
        if let Some(n) = nueva && let Ok(s) = nivel.block_states().with(event.state, "moisture", &n.to_string()) {
            nivel.set_block(p, s, BlockUpdateFlags::CLIENTS);
        }
        Flow::Cancel
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if event.direction == Direction::Up && !self.aguanta(level, p) {
            level.schedule_block_tick(p, self.yo, 1);
        }
        None
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if !self.aguanta(level, p) && let Some(s) = level.block_state_default(self.base) {
            level.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
        Flow::Cancel
    }

    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let c = event.context.pos;
        if self.aguanta(l, [c.x, c.y, c.z]) { None } else { Some(l.block_state_default(self.base)) }
    }
}

/// `registerTilling`: la azada convierte este bloque en otro, con aire encima y no por debajo.
pub struct Azada {
    pub da: BlockKey,
}

#[mod_api::sunrise_part]
impl BlockPart for Azada {
    fn tool_modified_state(&self, host: &dyn Host, event: &mut ToolModifiedStateEvent<'_>) -> Flow {
        let u = event.tool;
        if u.ability != ToolAbility::HoeTill || u.face == [0, -1, 0] {
            return Flow::Continue;
        }
        let tapado = u.player.and_then(|id| host.entity(id)).and_then(|e| e.level(host))
            .and_then(|n| n.block_state(host, arriba(u.pos)))
            .is_some_and(|v| host.block_states().is_air(v) != Some(true));
        if !tapado {
            *event.final_state = host.block_state_default(self.da);
        }
        Flow::Continue
    }
}
