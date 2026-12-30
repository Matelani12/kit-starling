//! Macetero: un bloque con varias macetas. Cada una guarda una planta, que se ve en su sitio y a su tamaño. Con otra maceta
//! en la mano se añade una; con la mano vacía se recupera la planta; agachado y con la mano vacía cambia la disposición.
//!
//! Portado de `MultiFlowerPotBlock` de Beautify (suel_ki, licencia MIT); los números de cada mod los saca macetas.py.
use std::sync::Arc;

use mod_api::{
    BlockEntityPart, BlockEntityRef, BlockEntitySubmitEvent, BlockEntityUpdateTagEvent, BlockKey, BlockPart, BlockState, BlockUpdateFlags,
    BlockMetadata, ClientHost, Compound, Hand, Host, HostBlockStates, HostSide, Identifier, InteractionResult, ItemKey, ItemStack, OnDestroyedByPlayerEvent,
    Registrar, ServerHost, Tag, UseItemOnEvent, UseWithoutItemEvent,
};

pub struct Macetero {
    pub bloque: &'static str,
    /// La propiedad que dice cuántas macetas hay.
    pub cuantas: &'static str,
    /// La que dice cómo están puestas, o vacío.
    pub disposicion: &'static str,
    pub agachado: bool,
    /// Lo que añade una maceta.
    pub otra: &'static str,
    pub etiquetas: &'static [&'static str],
    pub plantas: &'static [&'static str],
    /// Las plantas que se dibujan a otro tamaño.
    pub tallas: &'static [(&'static str, f32)],
    /// Por disposición, cada sitio: x, z, altura de la tierra y tamaño.
    pub sitios: &'static [&'static [[f64; 4]]],
    pub escala: f32,
    /// Hasta qué distancia (al cuadrado) del centro se cuenta como tocar esa maceta.
    pub cerca: f64,
    /// Grados del dibujo mirando a norte, este, sur y oeste.
    pub giros: [f64; 4],
}

struct Dentro {
    m: &'static Macetero,
    otra: ItemKey,
    plantas: Vec<BlockKey>,
    tallas: Vec<(BlockKey, f32)>,
}
struct Toca(Arc<Dentro>);
struct Guarda(Arc<Dentro>);

pub fn registrar(r: &mut dyn Registrar, todos: &'static [Macetero]) {
    for m in todos {
        let d = Arc::new(Dentro {
            m,
            otra: r.item_key(m.otra),
            plantas: m.plantas.iter().map(|x| r.block_key(x)).collect(),
            tallas: m.tallas.iter().map(|(x, t)| (r.block_key(x), *t)).collect(),
        });
        let tipo = r.block_entity_type(m.bloque).blocks(&[m.bloque]).build();
        let bloque = r.block_key(m.bloque);
        r.block_part(bloque, Toca(d.clone()));
        r.block_entity_part(&tipo, Guarda(d));
    }
}

const LADOS: [&str; 4] = ["north", "east", "south", "west"];
fn mira<'a>(h: &'a HostSide<'_>) -> &'a dyn Host {
    match h {
        HostSide::Server(h) => &**h,
        HostSide::Client(h) => &**h,
    }
}
fn clave(i: usize) -> String {
    format!("Plant{i}")
}
fn planta(datos: &Compound, i: usize) -> Option<&Compound> {
    match datos.get(&clave(i).as_str().into()) {
        Some(Tag::Compound(x)) if !x.is_empty() => Some(x),
        _ => None,
    }
}

impl Dentro {
    /// Cuántas macetas hay, su disposición y lo que está girado.
    fn como(&self, h: &(impl HostBlockStates + ?Sized), s: BlockState) -> Option<(usize, usize, f64)> {
        let b = h.block_states();
        let n = b.property(s, self.m.cuantas).ok()??.parse().ok()?;
        let v = if self.m.disposicion.is_empty() { 0 } else { b.property(s, self.m.disposicion).ok()??.parse().ok()? };
        let lado = b.property(s, "facing").ok()??;
        Some((n, v, self.m.giros[LADOS.iter().position(|x| *x == lado)?]))
    }
    fn es_planta(&self, h: &dyn Host, item: ItemKey) -> bool {
        let Some(b) = h.item_block(item) else { return false };
        self.plantas.contains(&b)
            || self.m.etiquetas.iter().any(|e| {
                let k = Identifier::parse(e).ok().and_then(|i| h.tags().key(&i));
                k.is_some_and(|k| h.tags().block_in_tag(b, k.typed()) == Some(true))
            })
    }
    /// La maceta tocada o, si no se tocó ninguna, la primera vacía.
    fn cual(&self, (n, v, giro): (usize, usize, f64), datos: &Compound, pos: [i32; 3], punto: [f64; 3]) -> Option<usize> {
        let (dx, dz) = (punto[0] - f64::from(pos[0]) - 0.5, punto[2] - f64::from(pos[2]) - 0.5);
        let (s, c) = giro.to_radians().sin_cos();
        let (x, z) = (0.5 + dx * c + dz * s, 0.5 - dx * s + dz * c);
        let mut mejor = (self.m.cerca, None);
        for (i, [a, b, ..]) in self.m.sitios.get(v)?.iter().enumerate() {
            let lejos = (x - a).powi(2) + (z - b).powi(2);
            if lejos < mejor.0 {
                mejor = (lejos, Some(i));
            }
        }
        mejor.1.filter(|i| *i < n).or_else(|| (0..n).find(|i| planta(datos, *i).is_none()))
    }
}

fn cambia(h: &mut dyn ServerHost, e: BlockEntityRef, mut datos: Compound, i: usize, que: Option<Compound>) {
    let k = clave(i);
    match que {
        Some(x) => {
            datos.insert(k.as_str().into(), Tag::Compound(x));
        }
        None => {
            datos.remove(&k.as_str().into());
        }
    }
    let _ = e.replace_data(h, datos);
}

#[mod_api::sunrise_part]
impl BlockPart for Toca {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let (c, d) = (event.click, &*self.0);
        let Some(pila) = c.stack else { return Some(InteractionResult::TryWithEmptyHand) };
        let h = mira(&host);
        let jugador = h.player(c.player)?;
        let nivel = jugador.level(h)?;
        let como = d.como(h, event.state)?;
        let e = h.block_entity(nivel, c.pos)?;
        let gratis = jugador.has_infinite_materials(h) == Some(true);
        let (nuevo, mete) = if pila.item() == d.otra {
            if como.0 >= d.m.sitios[0].len() {
                return Some(InteractionResult::Pass);
            }
            (Some((como.0 + 1).to_string()), None)
        } else {
            let datos = e.data(h).unwrap_or_default();
            let i = d.cual(como, &datos, c.pos, c.hit.point).filter(|i| planta(&datos, *i).is_none() && d.es_planta(h, pila.item()));
            let (Some(i), Some(una)) = (i, pila.clone().split(1).taken) else { return Some(InteractionResult::Pass) };
            (None, Some((i, una.to_nbt(h)?, datos)))
        };
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        if let Some(n) = nuevo {
            let _ = nivel.set_block_property(host, c.pos, d.m.cuantas, &n, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
        if let Some((i, una, datos)) = mete {
            cambia(host, e, datos, i, Some(una));
        }
        if !gratis {
            if let Some(vivo) = host.living(jugador.entity()) {
                let _ = vivo.set_hand_item(host, c.hand, pila.clone().shrink(1));
            }
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let (c, d) = (event.click, &*self.0);
        if c.hand != Hand::Main {
            return Some(InteractionResult::Pass);
        }
        let h = mira(&host);
        let jugador = h.player(c.player)?;
        let nivel = jugador.level(h)?;
        let como = d.como(h, event.state)?;
        if d.m.agachado && jugador.entity().is_shift_key_down(h) == Some(true) {
            if let HostSide::Server(host) = host {
                let v = ((como.1 + 1) % d.m.sitios.len()).to_string();
                let _ = nivel.set_block_property(host, c.pos, d.m.disposicion, &v, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            }
            return Some(InteractionResult::Success);
        }
        let e = h.block_entity(nivel, c.pos)?;
        let datos = e.data(h).unwrap_or_default();
        let Some((i, una)) = d.cual(como, &datos, c.pos, c.hit.point).and_then(|i| Some((i, ItemStack::from_nbt(h, planta(&datos, i)?)?))) else {
            return Some(InteractionResult::Pass);
        };
        if let HostSide::Server(host) = host {
            cambia(host, e, datos, i, None);
            let _ = jugador.give_stack(host, una);
        }
        Some(InteractionResult::Success)
    }

    /// Al romperlo caen las plantas, como en el original: también en creativo.
    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let nivel = host.player(event.player)?.level(host)?;
        let datos = host.block_entity(nivel, event.pos)?.data(host)?;
        for i in 0..self.0.m.sitios[0].len() {
            if let Some(una) = planta(&datos, i).and_then(|x| ItemStack::from_nbt(host, x)) {
                let _ = nivel.pop_resource(host, event.pos, una);
            }
        }
        None
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Guarda {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Guarda {
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut t = Compound::new();
        for i in 0..self.0.m.sitios[0].len() {
            // Las vacías también se mandan: si no, quien juega seguiría viendo la planta que se quitó.
            t.insert(clave(i).as_str().into(), Tag::Compound(planta(event.entity.nbt(), i).cloned().unwrap_or_default()));
        }
        Some(t)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let d = &*self.0;
        let Some((n, v, giro)) = d.como(host, event.state) else { return };
        for (i, [x, z, tierra, talla]) in d.m.sitios.get(v).into_iter().flat_map(|s| s.iter()).enumerate().take(n) {
            let Some(b) = planta(event.entity.nbt(), i).and_then(|p| ItemStack::from_nbt(host, p)).and_then(|s| host.item_block(s.item())) else { continue };
            let Some(estado) = host.block_state_default(b) else { continue };
            let t = d.m.escala * *talla as f32 * d.tallas.iter().find(|(k, _)| *k == b).map_or(1.0, |(_, t)| *t);
            event.draw.push();
            event.draw.rotate_about([0.0, 1.0, 0.0], -giro as f32, [0.5; 3]);
            event.draw.translate([*x as f32 - 0.5 * t, *tierra as f32, *z as f32 - 0.5 * t]);
            event.draw.scale([t; 3]);
            event.draw.block(estado);
            event.draw.pop();
        }
    }
}
