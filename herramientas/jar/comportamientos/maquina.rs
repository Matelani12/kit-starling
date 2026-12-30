//! Una máquina con ventana propia: recetas suyas, depósitos que se llenan con objetos, y botones de empezar, pausar,
//! seguir y parar. Todos los números y sitios vienen de maquinas.py; aquí solo está cómo trabaja.
//!
//! Portado de `AbstractGemMachineBlockEntity`, `GemPurifierBlockEntity` y `GemCrystallizerBlockEntity` de MoreOres+
//! (CobraGamingSJ, licencia MIT).
use mod_api::{
    BlockMetadata, BlockState, HostBlockStates, Identifier, BlockEntityPart, BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityUpdateTagEvent, BlockEntityView, BlockPart, BlockUpdateFlags,
    CanPlaceItemEvent, ClientHost, Compound, DrawContext, Flow, Host, HostSide, InteractionResult, ItemDisplayContext, ItemKey, ItemStack,
    MenuButtonEvent, MenuButtonValidEvent, MenuContainer, MenuPart, MenuScreen, MenuScreenFrame, MenuScreenLayout, MenuScreenOpen,
    MenuSlotRulesEvent, ModContainer, Registrar, ScreenSlot, Tag, Text, UseWithoutItemEvent,
};
use std::sync::Arc;

pub struct Receta {
    pub entra: &'static [&'static [&'static str]],
    pub sale: &'static str,
    pub cuantos: u32,
}

pub struct Deposito {
    pub hueco: u32,
    /// Qué objetos lo llenan y cuánto por tic.
    pub da: &'static [(&'static str, i64)],
    /// Se llena tantas veces más deprisa con corriente de redstone.
    pub con_corriente: i64,
    pub tope: i64,
    /// Lo que hace falta para trabajar.
    pub minimo: i64,
    pub gasta: i64,
    pub gasta_corriente: i64,
    /// Gasta cada tantos tics.
    pub cada: i64,
    /// Al pasar por cada escalón se consume un objeto (`exacto`: solo si cae justo en él) y queda `deja`.
    pub paso: i64,
    pub exacto: bool,
    pub deja: &'static str,
    /// Se llena también mientras trabaja.
    pub trabajando: bool,
    /// Es de redstone: lo llena también la corriente, y con él la máquina va cinco veces más deprisa.
    pub redstone: bool,
    pub unidad: &'static str,
    /// Cuánto de lo que cuenta la máquina es una unidad de las que se enseñan.
    pub parte: i64,
}

pub enum Lado {
    Arriba,
    Abajo,
    Derecha,
}

pub enum Pintura {
    Degradado(u32, u32),
    Dibujo(&'static str, f32, f32),
}

pub struct Barra {
    /// 0 es el avance; los demás, el depósito de ese número empezando en 1.
    pub de: usize,
    pub caja: [f32; 4],
    pub tope: i64,
    pub lado: Lado,
    /// Se redondea hacia arriba: con un poco ya se ve.
    pub sube: bool,
    pub pintura: Pintura,
}

pub struct Boton {
    pub caja: [f32; 4],
    pub dibujo: &'static str,
    pub accion: i32,
    pub ayuda: &'static str,
}

pub struct Maquina {
    pub bloque: &'static str,
    pub dura: i64,
    pub entra: &'static [u32],
    pub sale: u32,
    pub recetas: &'static [Receta],
    pub depositos: &'static [Deposito],
    /// Propiedad del bloque que dice qué hay hecho, su valor para cada objeto y el de no haber nada.
    pub propiedad: &'static str,
    pub valores: &'static [(&'static str, &'static str)],
    pub vacio: &'static str,
    pub medida: [f32; 2],
    pub fondo: &'static str,
    pub titulo: [f32; 2],
    /// Dónde va cada hueco y qué deja poner (vacío: cualquier cosa).
    pub huecos: &'static [([f32; 2], &'static [&'static str])],
    /// Los 36 del jugador: mochila y barra.
    pub jugador: &'static [[f32; 2]],
    /// El resultado se dibuja en un cuadro de 24.
    pub grande: bool,
    pub barras: &'static [Barra],
    pub botones: &'static [Boton],
    /// Lo que se ve encima: hueco, sitio y tamaño.
    pub encima: &'static [(u32, [f32; 3], f32)],
    /// Cuartos de vuelta entre el `facing` del mod y el de aquí.
    pub giro: usize,
}

const PARADA: i64 = 0;
const EN_MARCHA: i64 = 1;
const PAUSADA: i64 = 2;
const DATOS: usize = 3;

struct Lista {
    m: &'static Maquina,
    recetas: Vec<(Vec<Vec<ItemKey>>, ItemKey, u32)>,
    da: Vec<Vec<(ItemKey, i64)>>,
    deja: Vec<Option<ItemKey>>,
    valores: Vec<(ItemKey, &'static str)>,
    dejan: Vec<Vec<ItemKey>>,
    /// Todo lo que puede verse encima, para mandarlo por su nombre.
    nombres: Vec<(ItemKey, &'static str)>,
}

#[derive(Clone)]
struct Pieza(Arc<Lista>);
// Bloque, entidad y menú se llaman igual: la misma pieza puesta dos veces en un nombre no deja arrancar el juego.
struct Abrir;
struct Ventana(Arc<Lista>);

pub fn registrar(r: &mut dyn Registrar, todas: &'static [Maquina]) {
    for m in todas {
        let mut k = |x: &&str| r.item_key(x);
        let da: Vec<Vec<(ItemKey, i64)>> = m.depositos.iter().map(|d| d.da.iter().map(|(x, n)| (k(x), *n)).collect()).collect();
        let deja: Vec<Option<ItemKey>> = m.depositos.iter().map(|d| (!d.deja.is_empty()).then(|| k(&d.deja))).collect();
        let mut dejan: Vec<Vec<ItemKey>> = m.huecos.iter().map(|(_, x)| x.iter().map(&mut k).collect()).collect();
        // En el hueco de un depósito solo cabe lo que lo llena, para que al meter algo deprisa no caiga donde no sirve.
        for (d, (x, y)) in m.depositos.iter().zip(da.iter().zip(&deja)) {
            dejan[d.hueco as usize] = x.iter().map(|(o, _)| *o).chain(*y).collect();
        }
        let puestos = m.huecos.iter().flat_map(|(_, x)| x.iter()).chain(m.recetas.iter().map(|x| &x.sale)).chain(m.depositos.iter().flat_map(|d| d.da.iter().map(|(x, _)| x)));
        let nombres = puestos.map(|x| (k(x), *x)).collect();
        let p = Pieza(Arc::new(Lista {
            m,
            nombres,
            recetas: m.recetas.iter().map(|x| (x.entra.iter().map(|y| y.iter().map(&mut k).collect()).collect(), k(&x.sale), x.cuantos)).collect(),
            valores: m.valores.iter().map(|(x, v)| (k(x), *v)).collect(),
            da,
            deja,
            dejan,
        }));
        let tipo = r.block_entity_type(m.bloque).blocks(&[m.bloque]).build();
        let bloque = r.block_key(m.bloque);
        let sale = m.sale as usize;
        let mete: Vec<usize> = (0..m.huecos.len()).filter(|h| *h != sale).collect();
        let depositos: Vec<usize> = m.depositos.iter().map(|d| d.hueco as usize).collect();
        let lados: Vec<usize> = mete.iter().copied().filter(|h| !depositos.contains(h)).collect();
        r.block_container(
            &bloque,
            ModContainer {
                slots: m.huecos.len(),
                // Por abajo solo sale lo hecho; lo de los depósitos entra solo por arriba.
                faces: std::array::from_fn(|c| match c {
                    0 => vec![sale],
                    1 => mete.clone(),
                    _ => lados.clone(),
                }),
                inputs: mete.clone(),
                outputs: vec![sale],
                insert_rules: vec![],
                menu: Some(m.bloque.to_owned()),
            },
        );
        r.block_part(bloque, Abrir);
        r.block_entity_part(&tipo, p.clone());
        r.menu_part(m.bloque, Ventana(p.0.clone()));
        let _ = r.register_menu_screen(m.bloque, Arc::new(move |_: &dyn ClientHost, abre: MenuScreenOpen<'_>| Some(p.pantalla(&abre))));
    }
}

fn lee(v: &Compound, k: &str) -> i64 {
    match v.get(&k.into()) {
        Some(Tag::Long(n)) => *n,
        _ => 0,
    }
}

/// Los números que cambian mientras trabaja.
struct Cuenta {
    avance: i64,
    estado: i64,
    /// Energía gastada desde que empezó: al parar vuelve.
    gastado: i64,
    hay: Vec<i64>,
    escalon: Vec<i64>,
    tic: Vec<i64>,
}

impl Cuenta {
    fn abre(v: &Compound, n: usize) -> Self {
        let de = |l: &str| (0..n).map(|i| lee(v, &format!("{l}{i}"))).collect();
        Self { avance: lee(v, "avance"), estado: lee(v, "estado"), gastado: lee(v, "gastado"), hay: de("hay"), escalon: de("escalon"), tic: de("tic") }
    }
    fn guarda(&self, v: &mut BlockEntityView<'_>) -> bool {
        let mut todo = vec![("avance".to_owned(), self.avance), ("estado".to_owned(), self.estado), ("gastado".to_owned(), self.gastado)];
        for (l, x) in [("hay", &self.hay), ("escalon", &self.escalon), ("tic", &self.tic)] {
            todo.extend(x.iter().enumerate().map(|(i, n)| (format!("{l}{i}"), *n)));
        }
        let mut cambia = false;
        for (k, n) in todo {
            if lee(v.nbt(), &k) != n {
                cambia |= !k.starts_with("tic");
                v.set_nbt(k.as_str().into(), Some(Tag::Long(n)));
            }
        }
        cambia
    }
}

fn que(v: &BlockEntityView<'_>, h: u32) -> Option<(ItemKey, u32)> {
    let s = v.item_slot(h)?;
    Some((s.item()?, s.count()))
}
fn quita(v: &mut BlockEntityView<'_>, h: u32) {
    if let Some(s) = v.item_slot(h).and_then(|s| s.to_owned()) {
        let _ = v.set_item_slot(h, s.shrink(1));
    }
}

impl Lista {
    /// La receta que sirve con lo que hay puesto, en el orden que sea.
    fn receta(&self, v: &BlockEntityView<'_>) -> Option<usize> {
        let hay: Option<Vec<ItemKey>> = self.m.entra.iter().map(|h| Some(que(v, *h)?.0)).collect();
        let hay = hay?;
        self.recetas.iter().position(|(pide, _, _)| {
            pide.len() == hay.len() && {
                let recto = pide.iter().zip(&hay).all(|(p, x)| p.contains(x));
                recto || pide.iter().rev().zip(&hay).all(|(p, x)| p.contains(x))
            }
        })
    }
    /// La receta, si además cabe lo que sale.
    fn cabe(&self, v: &BlockEntityView<'_>) -> Option<usize> {
        let i = self.receta(v)?;
        let (_, sale, n) = self.recetas[i];
        que(v, self.m.sale).is_none_or(|(x, hay)| x == sale && hay + n <= 64).then_some(i)
    }
    /// Un tic. Dice si ha cambiado algo que haya que guardar.
    fn trabaja(&self, v: &mut BlockEntityView<'_>, corriente: bool) -> bool {
        let ds = self.m.depositos;
        let mut c = Cuenta::abre(v.nbt(), ds.len());
        let mut cambia = false;
        for i in 0..ds.len() {
            c.tic[i] = (c.tic[i] + 1).min(ds[i].cada);
            if !ds[i].trabajando && c.estado == EN_MARCHA {
                continue;
            }
            let puesto = que(v, ds[i].hueco).and_then(|(x, _)| self.da[i].iter().find(|(o, _)| *o == x)).map(|(_, n)| *n);
            let da = puesto.or_else(|| if ds[i].redstone && corriente { self.da[i].first().map(|(_, n)| *n) } else { None });
            if let Some(n) = da.filter(|_| c.hay[i] < ds[i].tope) {
                c.hay[i] += n * if corriente { ds[i].con_corriente } else { 1 };
            }
        }
        if c.estado == EN_MARCHA {
            let lista = self.cabe(v).filter(|_| ds.iter().zip(&c.hay).all(|(d, n)| *n >= d.minimo));
            if let Some(r) = lista {
                let deprisa = corriente || ds.iter().zip(&c.hay).any(|(d, n)| d.redstone && *n > 0);
                c.avance += if deprisa { 5 } else { 1 };
                for (i, d) in ds.iter().enumerate() {
                    if c.tic[i] < d.cada {
                        continue;
                    }
                    let n = if corriente { d.gasta_corriente } else { d.gasta }.min(c.hay[i]);
                    c.hay[i] -= n;
                    c.tic[i] = 0;
                    if i == 0 {
                        c.gastado += n;
                    }
                }
                if c.avance >= self.m.dura {
                    let (_, sale, n) = &self.recetas[r];
                    for h in self.m.entra {
                        quita(v, *h);
                    }
                    let hay = que(v, self.m.sale).map_or(0, |(_, x)| x);
                    let _ = v.set_item_slot(self.m.sale, ItemStack::new(*sale, hay + n));
                    c.avance = 0;
                    cambia = true;
                }
            } else {
                c.avance = 0;
                c.estado = PARADA;
            }
        }
        for (i, d) in ds.iter().enumerate() {
            c.hay[i] = c.hay[i].clamp(0, d.tope);
            let toca = (1..=d.tope / d.paso.max(1)).map(|x| x * d.paso).find(|x| c.escalon[i] < *x && if d.exacto { c.hay[i] == *x } else { c.hay[i] >= *x });
            if let Some(x) = toca {
                c.escalon[i] = x;
                // Solo lo que de verdad lo llena: con corriente puede haber otra cosa, o nada.
                if que(v, d.hueco).is_some_and(|(o, _)| self.da[i].iter().any(|(y, _)| *y == o)) {
                    quita(v, d.hueco);
                    if let Some(o) = self.deja[i] {
                        let _ = v.set_item_slot(d.hueco, Some(ItemStack::of(o)));
                    }
                }
                cambia = true;
            }
        }
        cambia |= c.guarda(v);
        // Lo que enseña la ventana. Cada depósito va en dos números: por la red solo caben 16 bits.
        let hecho = if que(v, self.m.sale).is_some() { 0 } else { self.receta(v).map_or(0, |x| x as i32 + 1) };
        let mut datos = vec![c.avance as i32, hecho, c.estado as i32];
        for n in &c.hay {
            datos.extend([(n & 0x7fff) as i32, (n >> 15) as i32]);
        }
        v.set_data_slots(&datos);
        cambia
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {}

#[mod_api::sunrise_part]
impl BlockPart for Abrir {
    fn use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let jugador = host.player(event.click.player)?;
            let nivel = jugador.level(host)?;
            let dentro = host.block_entity(nivel, event.click.pos)?;
            let _ = jugador.open_menu(host, dentro);
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::sunrise_part]
impl BlockEntityPart for Pieza {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let tick = &mut event.subject;
        let Some((nivel, pos, estado)) = tick.with_view(|v| (v.level(), v.position(), v.state())) else { return };
        let corriente = nivel.has_neighbor_signal(tick.host(), pos);
        let l = &*self.0;
        let Some((cambia, valor, se_ve, dentro)) = tick.with_view(|mut v| {
            let cambia = l.trabaja(&mut v, corriente);
            let valor = que(&v, l.m.sale).and_then(|(x, _)| l.valores.iter().find(|(o, _)| *o == x)).map_or(l.m.vacio, |(_, y)| *y);
            let mut se_ve = false;
            for (h, _, _) in l.m.encima {
                let nuevo = que(&v, *h).and_then(|(x, _)| l.nombres.iter().find(|(o, _)| *o == x)).map(|(_, n)| Tag::String((*n).into()));
                let k = format!("ve{h}");
                if v.nbt().get(&k.as_str().into()) != nuevo.as_ref() {
                    v.set_nbt(k.as_str().into(), nuevo);
                    se_ve = true;
                }
            }
            (cambia, valor, se_ve, v.handle())
        }) else {
            return;
        };
        if !l.m.propiedad.is_empty() && estado_de(tick.host(), estado, l.m.propiedad).as_deref() != Some(valor) {
            let _ = nivel.set_block_property(tick.host(), pos, l.m.propiedad, valor, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
        if cambia || se_ve {
            let _ = dentro.set_changed(tick.host());
        }
        if se_ve {
            let _ = dentro.sync(tick.host());
        }
    }

    /// Las tolvas meten lo mismo que deja poner la ventana.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let x = self.0.dejan.get(event.slot)?;
        Some(x.is_empty() || x.contains(&event.stack.item()))
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut t = Compound::new();
        for (h, _, _) in self.0.m.encima {
            let k = format!("ve{h}");
            let x = event.entity.nbt().get(&k.as_str().into()).cloned().unwrap_or(Tag::String("".into()));
            t.insert(k.as_str().into(), x);
        }
        Some(t)
    }

    /// Los objetos que se ven encima.
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let mira = estado_de(host, event.state, "facing").and_then(|f| LADOS.iter().position(|x| *x == f)).unwrap_or(2);
        let vuelta = [180.0, 90.0, 0.0, -90.0][(mira + 4 - self.0.m.giro) % 4];
        for (h, [x, y, z], escala) in self.0.m.encima {
            let Some(Tag::String(n)) = event.entity.nbt().get(&format!("ve{h}").as_str().into()) else { continue };
            let n = n.to_string_lossy();
            let Some(pila) = self.0.nombres.iter().find(|(_, x)| *x == n).map(|(o, _)| ItemStack::of(*o)) else { continue };
            event.draw.push();
            event.draw.rotate_about([0.0, 1.0, 0.0], vuelta, [0.5; 3]);
            event.draw.translate([*x, *y, *z]);
            event.draw.scale([*escala; 3]);
            event.draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
            event.draw.rotate_about([0.0, 0.0, 1.0], 270.0, [0.0; 3]);
            event.draw.item(&pila, ItemDisplayContext::Fixed, None, 0);
            event.draw.pop();
        }
    }
}

const LADOS: [&str; 4] = ["north", "east", "south", "west"];
fn estado_de(host: &(impl HostBlockStates + ?Sized), s: BlockState, p: &str) -> Option<String> {
    Some(host.block_states().property(s, p).ok()??.to_owned())
}

#[mod_api::sunrise_part]
impl MenuPart for Ventana {
    fn menu_button_valid(&self, _: &dyn Host, event: &mut MenuButtonValidEvent<'_>) -> Flow {
        if (0..4).contains(&event.id) { Flow::Cancel } else { Flow::Continue }
    }

    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) {
        let l = &*self.0;
        let id = event.context.id;
        event.subject.with_view(|mut v| {
            let mut c = Cuenta::abre(v.nbt(), l.m.depositos.len());
            let puede = l.cabe(&v).is_some() && l.m.depositos.first().is_none_or(|d| c.hay[0] >= d.minimo);
            match (id, c.estado) {
                (0, PARADA) | (2, PAUSADA) if puede => c.estado = EN_MARCHA,
                (1, EN_MARCHA) => c.estado = PAUSADA,
                (3, EN_MARCHA | PAUSADA) => {
                    c.estado = PARADA;
                    c.avance = 0;
                    if let Some(d) = l.m.depositos.first() {
                        c.hay[0] = (c.hay[0] + c.gastado).min(d.tope);
                    }
                    c.gastado = 0;
                }
                _ => return,
            }
            c.guarda(&mut v);
        });
    }

    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main && self.0.dejan.get(event.slot).is_some_and(|x| !x.is_empty() && !x.contains(&event.stack.item())) {
            event.may_place = false;
        }
    }
}

fn dentro(p: [f32; 2], c: [f32; 4]) -> bool {
    p[0] >= c[0] && p[0] < c[0] + c[2] && p[1] >= c[1] && p[1] < c[1] + c[3]
}
/// Avance (0) o lo que hay en un depósito, tal como llega a la ventana.
fn dato(d: &[i32], de: usize) -> i64 {
    let n = |i: usize| i64::from(d.get(i).copied().unwrap_or(0)) & 0xffff;
    if de == 0 { n(0) } else { n(DATOS + 2 * (de - 1)) | (n(DATOS + 2 * (de - 1) + 1) << 15) }
}
fn largo(b: &Barra, n: i64) -> f32 {
    let todo = if matches!(b.lado, Lado::Derecha) { b.caja[2] } else { b.caja[3] };
    let x = todo * n as f32 / b.tope.max(1) as f32;
    if b.sube { x.ceil() } else { x.floor() }.clamp(0.0, todo)
}
fn trozo(b: &Barra, n: i64) -> [f32; 4] {
    let [x, y, w, h] = b.caja;
    let l = largo(b, n);
    match b.lado {
        Lado::Derecha => [x, y, l, h],
        Lado::Abajo => [x, y, w, l],
        Lado::Arriba => [x, y + h - l, w, l],
    }
}

impl Pieza {
    fn pantalla(&self, abre: &MenuScreenOpen<'_>) -> MenuScreen {
        let m = self.0.m;
        let huecos = m.huecos.iter().enumerate().map(|(i, (p, _))| {
            let mas = if m.grande && i == m.sale as usize { 4.0 } else { 0.0 };
            Some(ScreenSlot { position: [p[0] + mas, p[1] + mas], no_item_icon: None })
        });
        let primero = m.jugador.first().copied().unwrap_or([8.0, 84.0]);
        let plan = MenuScreenLayout {
            width: m.medida[0],
            height: m.medida[1],
            slots: huecos.collect(),
            inventory_x: primero[0],
            inventory_y: primero[1],
            own_background: true,
            own_labels: true,
            ..MenuScreenLayout::default()
        };
        let titulo = abre.title.cloned();
        let (yo, el) = (self.clone(), self.clone());
        MenuScreen::new(plan)
            .with_draw(move |host, f, d| yo.dibuja(host, &f, d, titulo.as_ref()))
            .with_click(move |_, f, derecho| if derecho { None } else { m.botones.iter().find(|b| dentro(f.at, b.caja)).map(|b| b.accion) })
            .with_tooltip(move |_, f, hueco, lineas| {
                if hueco.is_none() {
                    lineas.extend(el.ayuda(&f));
                }
            })
    }

    fn dibuja(&self, host: &dyn ClientHost, f: &MenuScreenFrame<'_>, d: &mut dyn DrawContext, titulo: Option<&Text>) {
        let l = &*self.0;
        let m = l.m;
        // Los huecos del jugador, si el mod no los pone como Minecraft. Repetirlo no cuesta nada.
        for (i, p) in m.jugador.iter().enumerate() {
            let _ = host.set_screen_slot(m.bloque, m.huecos.len() + i, Some(*p));
        }
        let [x, y] = f.origin;
        let en = |c: [f32; 4]| [x + c[0], y + c[1], c[2], c[3]];
        let [w, h] = m.medida;
        d.sprite(m.fondo, [0.0, 0.0, w, h], [x, y, w, h], None);
        for b in m.barras {
            let t = trozo(b, dato(f.data, b.de));
            if t[2] <= 0.0 || t[3] <= 0.0 {
                continue;
            }
            match b.pintura {
                Pintura::Degradado(a, z) => d.fill_gradient(en(t), a, z),
                Pintura::Dibujo(n, u, v) => {
                    d.sprite(n, [u + t[0] - b.caja[0], v + t[1] - b.caja[1], t[2], t[3]], en(t), None);
                }
            }
        }
        for b in m.botones {
            d.sprite(b.dibujo, [0.0, 0.0, b.caja[2], b.caja[3]], en(b.caja), None);
            let color = if dentro(f.at, b.caja) { 0xFF00_0000 } else { 0xFF40_4040 };
            let [bx, by, bw, bh] = en(b.caja);
            for r in [[bx, by, bw, 1.0], [bx, by + bh - 1.0, bw, 1.0], [bx, by, 1.0, bh], [bx + bw - 1.0, by, 1.0, bh]] {
                d.fill(r, color);
            }
        }
        // Lo que va a salir, mientras el hueco está vacío.
        let hecho = f.data.get(1).copied().unwrap_or(0);
        if let Some((_, sale, _)) = usize::try_from(hecho - 1).ok().and_then(|i| l.recetas.get(i)) {
            let p = m.huecos[m.sale as usize].0;
            d.item(*sale, [x + p[0], y + p[1]], if m.grande { 24.0 } else { 16.0 });
        }
        if let Some(t) = titulo {
            if let Ok(letra) = Identifier::parse("minecraft:default") {
                let _ = d.text_with_font(&letra, t, [x + m.titulo[0], y + m.titulo[1]], 0xFF40_4040, false);
            }
        }
    }

    fn ayuda(&self, f: &MenuScreenFrame<'_>) -> Vec<(Text, u32)> {
        let m = self.0.m;
        if let Some(b) = m.botones.iter().find(|b| dentro(f.at, b.caja)) {
            return vec![(Text::literal(b.ayuda), 0xFFFF_FFFF)];
        }
        let Some(b) = m.barras.iter().find(|b| b.de > 0 && dentro(f.at, trozo(b, dato(f.data, b.de)))) else { return vec![] };
        let (n, dep) = (dato(f.data, b.de), &m.depositos[b.de - 1]);
        let t = if dep.unidad == "Particles" { format!("{n} Particles") } else { format!("{} / {} {}", n / dep.parte, dep.tope / dep.parte, dep.unidad) };
        // Los colores de Minecraft: aguamarina, azul y rojo. Aquí van con el azul primero (0xAABBGGRR).
        let color = match dep.unidad {
            "J" => 0xFFAA_AA00,
            "mB" => 0xFFFF_5555,
            _ => 0xFF55_55FF,
        };
        vec![(Text::literal(t), color)]
    }
}
