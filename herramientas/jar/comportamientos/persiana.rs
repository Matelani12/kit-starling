//! Persiana: abre o cierra a la vez su columna y las de los lados. Cerrada, solo se ve la de arriba; las demás se esconden.
//!
//! Portado de `Blinds` de Beautify (suel_ki, licencia MIT). Sirve para cualquier bloque con `facing`, `open`, `powered` y
//! una propiedad de escondido.
use mod_api::{
    BlockKey, BlockMetadata, BlockPart, BlockState, BlockUpdateFlags, Host, HostBlockStates, HostSide, InteractionResult, LevelRef,
    LevelWriteHost, NeighborChangedEvent, OnPlaceEvent, ServerHost, SoundSource, UseWithoutItemEvent,
};

pub struct Persiana {
    pub bloque: BlockKey,
    pub oculta: &'static str,
    /// Cuántas alcanza hacia abajo, y la mitad hacia cada lado.
    pub radio: i32,
    pub abre: &'static str,
    pub cierra: &'static str,
}

/// Lo que hace falta del mundo, lo pida un toque o la redstone.
trait Mundo {
    fn leer(&self, p: [i32; 3]) -> Option<BlockState>;
    fn poner(&mut self, p: [i32; 3], s: BlockState);
    fn corriente(&self, p: [i32; 3]) -> bool;
    fn suena(&mut self, sonido: &'static str, p: [f64; 3]);
    fn datos<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R;
}
struct PorToque<'a>(&'a mut dyn ServerHost, LevelRef);
impl Mundo for PorToque<'_> {
    fn leer(&self, p: [i32; 3]) -> Option<BlockState> {
        self.1.block_state(self.0, p)
    }
    fn poner(&mut self, p: [i32; 3], s: BlockState) {
        let _ = self.1.set_block(self.0, p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    }
    fn corriente(&self, p: [i32; 3]) -> bool {
        self.1.has_neighbor_signal(self.0, p)
    }
    fn suena(&mut self, sonido: &'static str, p: [f64; 3]) {
        self.1.play_sound(self.0, sonido, p, SoundSource::Blocks, 1.0, 1.0, None);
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
    fn poner(&mut self, p: [i32; 3], s: BlockState) {
        let _ = self.0.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    }
    fn corriente(&self, p: [i32; 3]) -> bool {
        self.0.has_neighbor_signal(p) == Some(true)
    }
    fn suena(&mut self, sonido: &'static str, p: [f64; 3]) {
        let _ = self.0.play_sound(sonido, p, SoundSource::Blocks, 1.0, 1.0);
    }
    fn datos<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R {
        f(&self.0.block_states())
    }
}

fn si_no(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}

impl Persiana {
    fn es(&self, m: &impl Mundo, s: BlockState, p: &str) -> bool {
        m.datos(|d| d.property(s, p).ok().flatten() == Some("true"))
    }
    /// La persiana de `p`, si es del mismo tipo y mira al mismo lado que `s`.
    fn igual(&self, m: &impl Mundo, p: [i32; 3], s: BlockState) -> Option<BlockState> {
        let mira = |x: BlockState| m.datos(|d| d.property(x, "facing").ok().flatten().map(str::to_owned));
        m.leer(p).filter(|x| x.block() == self.bloque && mira(*x) == mira(s))
    }
    fn pon(&self, m: &mut impl Mundo, p: [i32; 3], abrir: bool, arriba: bool) {
        let Some(s) = m.leer(p).filter(|s| s.block() == self.bloque) else { return };
        let corriente = m.corriente(p);
        let nuevo = m.datos(|d| {
            let s = s.with(d, "open", si_no(abrir)).ok()?.with(d, self.oculta, si_no(!abrir && !arriba)).ok()?;
            s.with(d, "powered", si_no(corriente)).ok()
        });
        if let Some(n) = nuevo.filter(|n| *n != s) {
            m.poner(p, n);
        }
    }
    fn columna(&self, m: &mut impl Mundo, [x, y, z]: [i32; 3], s: BlockState, abrir: bool) {
        self.pon(m, [x, y, z], abrir, true);
        for i in 1..=self.radio {
            if self.igual(m, [x, y - i, z], s).is_none() {
                break;
            }
            self.pon(m, [x, y - i, z], abrir, false);
        }
    }
    fn grupo(&self, m: &mut impl Mundo, p: [i32; 3], s: BlockState, abrir: bool) {
        let estaba = self.es(m, s, "open");
        let [x, mut y, z] = p;
        while self.igual(m, [x, y + 1, z], s).is_some() {
            y += 1;
        }
        let a_lo_ancho = m.datos(|d| matches!(d.property(s, "facing").ok().flatten(), Some("north" | "south")));
        self.columna(m, [x, y, z], s, abrir);
        for lado in [1, -1] {
            for i in 1..=self.radio / 2 {
                let q = if a_lo_ancho { [x + lado * i, y, z] } else { [x, y, z + lado * i] };
                if self.igual(m, q, s).is_none() {
                    break;
                }
                self.columna(m, q, s, abrir);
            }
        }
        let sonido = if abrir { self.abre } else { self.cierra };
        if estaba != abrir && !sonido.is_empty() {
            m.suena(sonido, p.map(|v| f64::from(v) + 0.5));
        }
    }
    fn redstone(&self, m: &mut impl Mundo, p: [i32; 3]) {
        let Some(s) = m.leer(p).filter(|s| s.block() == self.bloque) else { return };
        let hay = m.corriente(p);
        if hay != self.es(m, s, "powered") {
            self.grupo(m, p, s, hay);
        }
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Persiana {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let nivel = host.player(event.click.player)?.level(host)?;
            let mut m = PorToque(host, nivel);
            let abrir = !self.es(&m, event.state, "open");
            self.grupo(&mut m, event.click.pos, event.state, abrir);
        }
        Some(InteractionResult::Success)
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) {
        if event.old_state.block() != self.bloque {
            self.redstone(&mut PorRedstone(level), [event.pos.x, event.pos.y, event.pos.z]);
        }
    }

    fn neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent) {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let mut m = PorRedstone(level);
        self.redstone(&mut m, p);
        // Si quitan la de arriba, la que estaba escondida debajo se vuelve a ver.
        if let Some(s) = m.leer(p).filter(|s| s.block() == self.bloque)
            && self.es(&m, s, self.oculta)
            && self.igual(&m, [p[0], p[1] + 1, p[2]], s).is_none()
            && let Some(n) = m.datos(|d| s.with(d, self.oculta, "false").ok())
        {
            m.poner(p, n);
        }
    }
}
