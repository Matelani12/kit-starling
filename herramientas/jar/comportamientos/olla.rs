//! Olla: seis ingredientes en cualquier orden, sobre algo caliente. Lo hecho queda dentro hasta que se sirve con su
//! envase (con él en la mano o en su hueco); sin envase sale solo. Al romperla se lleva la comida consigo.
//!
//! Portado de `CookingPotBlock`, `CookingPotBlockEntity`, `CookingPotMenu` y `CookingPotScreen` de Farmer's Delight
//! (vectorwing, licencia MIT); huecos, etiquetas, recetas, sonidos y textos de cada mod los saca ollas.py.
use mod_api::{
    AnalogOutputEvent, AnimateTickEvent, BlockEntityPart, BlockEntityTickEvent, BlockMetadata, BlockPart, BlockState, BlockUpdateFlags,
    CanPlaceItemEvent, CanTakeItemThroughFaceEvent, ClientHost, Compound, Direction, Flow, HasAnalogOutputEvent, Host,
    HostBlockStates, HostSide, Identifier, InteractionResult, ItemKey, ItemStack, LevelHost, LevelRandomHost, LevelRef, LevelTicksHost,
    MenuContainer, MenuPart, MenuQuickMoveEvent, MenuScreen, MenuScreenLayout, MenuScreenOpen, MenuSlotRulesEvent,
    MenuSlotTakeEvent, ModContainer, ParticleKey, ParticleOptions, PreRemoveSideEffectsEvent, Registrar, ScreenSlot, ServerHost,
    SetPlacedByEvent, SoundPlay, SoundSource, StateForPlacementEvent, LevelSide, HostTransaction, ItemIdLookup, Tag, Text, UpdateShapeEvent, UseItemOnEvent, 
};
use std::sync::Arc;

pub struct Receta {
    pub id: &'static str,
    /// Por cada ingrediente, los objetos o `#etiquetas` que sirven.
    pub entra: &'static [&'static [&'static str]],
    pub sale: &'static str,
    pub cuantos: u32,
    /// Con qué se sirve; vacío si sale sin envase.
    pub envase: &'static str,
    pub tiempo: i32,
    pub exp: f32,
}

pub struct Olla {
    pub bloque: &'static str,
    /// El hueco que enseña lo cocinado; antes van los ingredientes y después el envase y la salida.
    pub ver: usize,
    pub baja: i32,
    pub calor: &'static str,
    pub conduce: &'static str,
    pub bandeja: &'static str,
    pub fondo: &'static str,
    pub icono: &'static str,
    pub titulo: f32,
    pub huecos: &'static [[f32; 2]],
    pub jugador: &'static [[f32; 2]],
    pub calor_en: [f32; 4],
    pub calor_uv: [f32; 2],
    pub flecha_en: [f32; 4],
    pub flecha_uv: [f32; 2],
    pub envases: &'static [&'static str],
    /// Etiqueta de lo que al mayús-clic va al hueco del envase.
    pub sirve: &'static str,
    /// Lo que deja cada ingrediente al gastarse.
    pub sobras: &'static [(&'static str, &'static str)],
    pub sonido_sopa: &'static str,
    pub sonido_agua: &'static str,
    /// Con calor, sin calor y «se sirve en».
    pub textos: [&'static str; 3],
    pub recetas: &'static [Receta],
}

const ENVASE: &str = "envase";
const COMIDA: &str = "comida";

#[derive(Clone, Copy)]
struct Claves {
    burbuja: ParticleKey,
}

struct Pieza(&'static Olla, Claves);
struct Dentro(&'static Olla);
struct Ventana(&'static Olla);

pub fn registrar(r: &mut dyn Registrar, o: &'static Olla) {
    let p = Pieza(o, Claves { burbuja: r.particle_key("minecraft:bubble_pop") });
    let tipo = r.block_entity_type(o.bloque).blocks(&[o.bloque]).build();
    let bloque = r.block_key(o.bloque);
    let (envase, sale) = (o.ver + 1, o.ver + 2);
    let ingredientes: Vec<usize> = (0..o.ver).collect();
    r.block_container(
        &bloque,
        ModContainer {
            slots: o.huecos.len(),
            // Por arriba entran y salen los ingredientes; por los lados y abajo entra el envase y sale lo servido.
            faces: std::array::from_fn(|c| if c == 1 { ingredientes.clone() } else { vec![envase, sale] }),
            inputs: ingredientes.iter().copied().chain([envase]).collect(),
            outputs: ingredientes.iter().copied().chain([sale]).collect(),
            insert_rules: vec![],
            menu: Some(o.bloque.to_owned()),
        },
    );
    r.block_part(bloque, p);
    r.block_entity_part(&tipo, Dentro(o));
    r.menu_part(o.bloque, Ventana(o));
    let _ = r.register_menu_screen(o.bloque, Arc::new(move |_: &dyn ClientHost, abre: MenuScreenOpen<'_>| Some(pantalla(o, &abre))));
}

fn mira<'a>(h: &'a HostSide<'_>) -> &'a dyn Host {
    match h {
        HostSide::Server(h) => &**h,
        HostSide::Client(h) => &**h,
    }
}
fn clave(h: &(impl Host + ?Sized), x: &str) -> Option<ItemKey> {
    Identifier::parse(x).ok().and_then(|i| h.item_key_of(&i))
}
fn es(h: &dyn Host, item: ItemKey, x: &str) -> bool {
    match x.strip_prefix('#') {
        Some(e) => {
            let k = Identifier::parse(e).ok().and_then(|i| h.tags().key(&i));
            k.is_some_and(|k| h.tags().is_in_tag(item, k.typed()) == Some(true))
        }
        None => clave(h, x) == Some(item),
    }
}
fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
}
fn estado_de(h: &(impl HostBlockStates + ?Sized), s: BlockState, p: &str) -> Option<String> {
    Some(h.block_states().property(s, p).ok()??.to_owned())
}
fn propiedad(l: &(impl LevelHost + ?Sized), s: BlockState, p: &str) -> Option<String> {
    Some(l.block_states().property(s, p).ok()??.to_owned())
}
fn bloque_en(h: &dyn Host, s: BlockState, etiqueta: &str) -> bool {
    let k = Identifier::parse(etiqueta).ok().and_then(|i| h.tags().key(&i));
    k.is_some_and(|k| h.tags().block_in_tag(s.block(), k.typed()) == Some(true))
}
/// Encima de una fuente de calor (encendida, si tiene `lit`), o de algo que lo conduce con la fuente debajo.
fn hay_calor(h: &dyn Host, nivel: LevelRef, o: &Olla, p: [i32; 3]) -> bool {
    let mira = |d: i32| nivel.block_state(h, [p[0], p[1] - d, p[2]]);
    let arde = |s: BlockState| estado_de(h, s, "lit").is_none_or(|x| x == "true");
    let Some(bajo) = mira(1) else { return false };
    if bloque_en(h, bajo, o.calor) {
        return arde(bajo);
    }
    bloque_en(h, bajo, o.conduce) && mira(2).is_some_and(|s| bloque_en(h, s, o.calor) && arde(s))
}

/// Cuántos caben en una pila: lo que dice el objeto.
fn maximo(h: &dyn Host, x: ItemKey) -> u32 {
    match h.item_default_component(x, "minecraft:max_stack_size") {
        Some(Tag::Int(n)) => u32::try_from(n).unwrap_or(64),
        _ => 64,
    }
}
fn que(pilas: &[Option<ItemStack>], h: usize) -> Option<(ItemKey, u32)> {
    pilas.get(h)?.as_ref().filter(|s| s.count() > 0).map(|s| (s.item(), s.count()))
}

impl Olla {
    /// Cada ingrediente en un hueco distinto y ningún hueco de más.
    fn casa(&self, h: &dyn Host, r: &Receta, hay: &[ItemKey]) -> bool {
        fn pon(h: &dyn Host, pide: &[&[&str]], hay: &[ItemKey], usado: &mut [bool]) -> bool {
            let Some((x, resto)) = pide.split_first() else { return true };
            for i in 0..hay.len() {
                if !usado[i] && x.iter().any(|y| es(h, hay[i], y)) {
                    usado[i] = true;
                    if pon(h, resto, hay, usado) {
                        return true;
                    }
                    usado[i] = false;
                }
            }
            false
        }
        r.entra.len() == hay.len() && pon(h, r.entra, hay, &mut vec![false; hay.len()])
    }
}

/// Lo que se tira fuera al gastar un ingrediente: sale por la izquierda de la olla.
fn expulsa(h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], mira: &str, pila: ItemStack) {
    let [dx, dz] = match mira {
        "north" => [-1.0, 0.0],
        "south" => [1.0, 0.0],
        "west" => [0.0, 1.0],
        _ => [0.0, -1.0],
    };
    let [x, y, z] = p.map(f64::from);
    let _ = nivel.spawn_item_with_motion(h, x + 0.5 + dx * 0.25, y + 0.7, z + 0.5 + dz * 0.25, pila, [dx * 0.08f32 as f64, 0.25, dz * 0.08f32 as f64], 0);
}

fn experiencia(h: &mut dyn ServerHost, nivel: LevelRef, donde: [f64; 3], puntos: u32) {
    if puntos > 0 {
        let mut t = Compound::new();
        t.insert("Value".into(), Tag::Short(puntos.min(32767) as i16));
        let _ = nivel.summon(h, "minecraft:experience_orb", donde, t);
    }
}

/// La experiencia de lo cocinado y no recogido: `floor(veces * exp)` y la fracción al azar.
fn debida(o: &Olla, nbt: &Compound, azar: f32) -> u32 {
    let Some(Tag::Compound(u)) = nbt.get(&"usadas".into()) else { return 0 };
    let mut total = 0;
    for r in o.recetas {
        let Some(Tag::Int(n)) = u.get(&r.id.into()) else { continue };
        let x = *n as f32 * r.exp;
        total += x.floor() as u32 + u32::from(x.fract() != 0.0 && azar < x.fract());
    }
    total
}

#[mod_api::sunrise_part]
impl BlockPart for Dentro {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Dentro {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let o = self.0;
        let tick = &mut event.subject;
        let Some((nivel, pos, estado, pilas, nbt)) = tick.with_view(|v| {
            let pilas: Vec<Option<ItemStack>> = (0..o.huecos.len()).map(|i| v.item_slot(i as u32).and_then(|s| s.to_owned())).collect();
            (v.level(), v.position(), v.state(), pilas, v.nbt().clone())
        }) else {
            return;
        };
        let mut pilas = pilas;
        let antes = pilas.clone();
        let lee = |k: &str| match nbt.get(&k.into()) {
            Some(Tag::Int(n)) => *n,
            _ => 0,
        };
        let (mut avance, mut total) = (lee("coccion"), lee("total"));
        let mut envase = match nbt.get(&ENVASE.into()) {
            Some(Tag::String(x)) => x.to_string_lossy(),
            _ => String::new(),
        };
        let mut usada = None;
        let mut fuera: Vec<ItemStack> = Vec::new();
        let host = tick.host();
        let calor = hay_calor(&*host, nivel, o, pos);
        let (ver, hueco_envase, sale) = (o.ver, o.ver + 1, o.ver + 2);
        let hay: Vec<ItemKey> = (0..o.ver).filter_map(|i| que(&pilas, i).map(|x| x.0)).collect();
        let receta = (calor && !hay.is_empty()).then(|| o.recetas.iter().find(|r| o.casa(&*host, r, &hay))).flatten();
        let cabe = receta.and_then(|r| {
            let k = clave(&*host, r.sale)?;
            que(&pilas, ver).is_none_or(|(x, n)| x == k && n + r.cuantos <= maximo(&*host, k)).then_some((r, k))
        });
        if let Some((r, k)) = cabe {
            avance += 1;
            total = r.tiempo;
            if avance >= total {
                avance = 0;
                envase = r.envase.to_owned();
                let n = que(&pilas, ver).map_or(0, |x| x.1);
                pilas[ver] = ItemStack::new(k, n + r.cuantos);
                usada = Some(r.id);
                for p in pilas.iter_mut().take(o.ver) {
                    let Some(s) = p.clone().filter(|s| s.count() > 0) else { continue };
                    let deja = o.sobras.iter().find(|(a, _)| clave(&*host, a) == Some(s.item()));
                    fuera.extend(deja.and_then(|(_, b)| clave(&*host, b)).map(ItemStack::of));
                    *p = s.shrink(1);
                }
            }
        } else if avance > 0 {
            avance = (avance - o.baja).clamp(0, total.max(0));
        }
        // Sin envase, lo hecho sale solo; con él, se sirve con lo que haya en su hueco.
        if let Some((comida, n)) = que(&pilas, ver) {
            let cabe_en = |x: ItemKey| -> u32 {
                let max = maximo(&*host, x);
                match que(&pilas, sale) {
                    None => max,
                    Some((y, m)) if y == x => max.saturating_sub(m),
                    _ => 0,
                }
            };
            let mut mueve = 0;
            if envase.is_empty() {
                mueve = n.min(cabe_en(comida));
            } else if let Some((e, m)) = que(&pilas, hueco_envase).filter(|(e, _)| clave(&*host, &envase) == Some(*e)) {
                mueve = n.min(m).min(cabe_en(comida));
                if mueve > 0 {
                    pilas[hueco_envase] = ItemStack::new(e, m - mueve);
                }
            }
            if mueve > 0 {
                let ya = que(&pilas, sale).map_or(0, |x| x.1);
                pilas[sale] = ItemStack::new(comida, ya + mueve);
                pilas[ver] = ItemStack::new(comida, n - mueve);
            }
        }
        if que(&pilas, ver).is_none() {
            envase.clear();
        }
        let cual_envase = o.envases.iter().position(|x| *x == envase).map_or(0, |i| i as i32 + 1);
        let Some((cambia, dentro)) = tick.with_view(|mut v| {
            let mut cambia = false;
            for i in 0..pilas.len() {
                let igual = |p: &Option<ItemStack>| p.as_ref().filter(|s| s.count() > 0).map(|s| (s.item(), s.count()));
                if igual(&antes[i]) != igual(&pilas[i]) {
                    let _ = v.set_item_slot(i as u32, pilas[i].clone().filter(|s| s.count() > 0));
                    cambia = true;
                }
            }
            for (k, n) in [("coccion", avance), ("total", total)] {
                if v.nbt().get(&k.into()) != Some(&Tag::Int(n)) {
                    v.set_nbt(k.into(), Some(Tag::Int(n)));
                    cambia = true;
                }
            }
            let texto = (!envase.is_empty()).then(|| Tag::String(envase.as_str().into()));
            if v.nbt().get(&ENVASE.into()) != texto.as_ref() {
                v.set_nbt(ENVASE.into(), texto);
                cambia = true;
            }
            if let Some(id) = usada {
                let mut u = match v.nbt().get(&"usadas".into()) {
                    Some(Tag::Compound(u)) => u.clone(),
                    _ => Compound::new(),
                };
                let n = match u.get(&id.into()) {
                    Some(Tag::Int(n)) => *n,
                    _ => 0,
                };
                u.insert(id.into(), Tag::Int(n + 1));
                v.set_nbt("usadas".into(), Some(Tag::Compound(u)));
            }
            v.set_data_slots(&[avance, total, i32::from(calor), cual_envase]);
            (cambia, v.handle())
        }) else {
            return;
        };
        let cara = estado_de(tick.host(), estado, "facing").unwrap_or_default();
        for pila in fuera {
            expulsa(tick.host(), nivel, pos, &cara, pila);
        }
        if cambia {
            let _ = dentro.set_changed(tick.host());
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(event.slot < self.0.ver || event.slot == self.0.ver + 1)
    }

    fn can_take_item_through_face(&self, _: &dyn Host, event: &mut CanTakeItemThroughFaceEvent<'_>) -> Option<bool> {
        Some(if event.face == Direction::Up { event.slot < self.0.ver } else { event.slot == self.0.ver + 2 })
    }

    /// Mayús-clic desde el inventario: los envases a su hueco y lo demás a los ingredientes.
    fn menu_quick_move(&self, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
        let o = self.0;
        if event.slot < event.container_slots {
            return Flow::Continue;
        }
        let Some(pila) = event.stack.clone() else { return Flow::Continue };
        let host = event.subject.host();
        let de_envase = o.envases.iter().any(|x| clave(&*host, x) == Some(pila.item())) || (!o.sirve.is_empty() && es(&*host, pila.item(), &format!("#{}", o.sirve)));
        let max = maximo(&*host, pila.item());
        let huecos: Vec<u32> = if de_envase { vec![o.ver as u32 + 1] } else { (0..o.ver as u32).collect() };
        let mut queda = pila.count();
        event.subject.with_view(|mut v| {
            // Primero sobre lo que ya hay igual y después en los vacíos.
            for vacios in [false, true] {
                for h in &huecos {
                    if queda == 0 {
                        break;
                    }
                    let hay = v.item_slot(*h).and_then(|s| s.to_owned()).filter(|s| s.count() > 0);
                    let ya = match (&hay, vacios) {
                        (Some(s), false) if s.item() == pila.item() => s.count(),
                        (None, true) => 0,
                        _ => continue,
                    };
                    let n = max.saturating_sub(ya).min(queda);
                    if n > 0 && v.set_item_slot(*h, ItemStack::new(pila.item(), ya + n)).is_ok() {
                        queda -= n;
                    }
                }
            }
        });
        let gastado = pila.count() - queda;
        *event.stack = pila.shrink(gastado).filter(|p| p.count() > 0);
        Flow::Cancel
    }

    /// Se cae todo menos lo cocinado, que va con la olla; y la experiencia pendiente.
    fn pre_remove_side_effects(&self, _: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        let o = self.0;
        event.effects.set_keep_contents(true);
        for i in (0..o.huecos.len() as u32).filter(|i| *i != o.ver as u32) {
            if let Some(p) = event.entity.item_slot(i).and_then(|s| s.to_owned()).filter(|s| s.count() > 0) {
                let _ = event.effects.drop_slot(Some(p));
            }
        }
        let puntos = debida(o, event.entity.nbt(), 0.5);
        if puntos > 0 {
            let p = [event.pos.x, event.pos.y, event.pos.z];
            let _ = event.effects.award_experience(puntos, centro(p));
        }
    }
}

/// Agachado y sin nada: pone o quita el asa.
fn asa(o: &Olla, host: HostSide<'_>, nivel: LevelRef, p: [i32; 3], estado: BlockState) {
    let HostSide::Server(host) = host else { return };
    let puesta = estado_de(host, estado, "support").as_deref() == Some("handle");
    let k = Identifier::parse(o.bandeja).ok().and_then(|i| host.tags().key(&i));
    let bajo = nivel.block_state(host, [p[0], p[1] - 1, p[2]]);
    let apoyada = k.zip(bajo).is_some_and(|(k, s)| host.tags().block_in_tag(s.block(), k.typed()) == Some(true));
    let valor = if !puesta { "handle" } else if apoyada { "tray" } else { "none" };
    let _ = nivel.set_block_property(host, p, "support", valor, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    nivel.play_sound(host, "minecraft:block.lantern.place", centro(p), SoundSource::Blocks, 0.7, 1.0, None);
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let o = self.0;
        let c = event.click;
        let h = mira(&host);
        let j = h.player(c.player)?;
        let nivel = j.level(h)?;
        let mano = c.stack.filter(|p| p.count() > 0).cloned();
        if mano.is_none() && j.entity().is_shift_key_down(h) == Some(true) {
            asa(o, host, nivel, c.pos, event.state);
            return Some(InteractionResult::Success);
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let dentro = host.block_entity(nivel, c.pos)?;
        let envase = match dentro.data(host)?.get(&ENVASE.into()) {
            Some(Tag::String(x)) => clave(host, &x.to_string_lossy()),
            _ => None,
        };
        let comida = dentro.item_slot(host, o.ver as u32).ok().flatten().filter(|s| s.count() > 0);
        if let (Some(mano), Some(comida), Some(envase)) = (mano, comida, envase)
            && mano.item() == envase
        {
            let resto = comida.clone().shrink(1);
            let ver = o.ver as u32;
            if host.transaction(|h, tx| dentro.set_item_slot(h, tx, ver, resto)).is_ok() {
                let _ = dentro.set_changed(host);
                if j.has_infinite_materials(host) != Some(true)
                    && let Some(vivo) = host.living(j.entity())
                {
                    let _ = vivo.set_hand_item(host, c.hand, mano.shrink(1));
                }
                if let Some(una) = ItemStack::new(comida.item(), 1) {
                    let _ = j.give_stack(host, una);
                }
                nivel.play_sound(host, "minecraft:item.armor.equip_generic", centro(c.pos), SoundSource::Blocks, 1.0, 1.0, None);
            }
            return Some(InteractionResult::Success);
        }
        let _ = j.open_menu(host, dentro);
        Some(InteractionResult::Success)
    }

    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let p = event.context.pos;
        let valor = if event.context.face == Direction::Down { "handle" } else { bajo_bandeja(l, self.0, [p.x, p.y, p.z]) };
        let s = l.block_states().with(event.state, "support", valor).ok()?;
        let agua = l.fluid_state([p.x, p.y, p.z]).is_some_and(|f| f.source);
        Some(Some(l.block_states().with(s, "waterlogged", if agua { "true" } else { "false" }).ok()?))
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if propiedad(level, event.state, "waterlogged").as_deref() == Some("true") {
            level.schedule_fluid_tick(p, "minecraft:water", 5);
        }
        if !matches!(event.direction, Direction::Down | Direction::Up) || propiedad(level, event.state, "support").as_deref() == Some("handle") {
            return None;
        }
        let valor = bajo_bandeja(&*level, self.0, p);
        level.block_states().with(event.state, "support", valor).ok()
    }

    /// Vuelve lo que la olla llevaba consigo.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(Tag::Compound(mut d)) = event.stack.and_then(|s| s.components()).and_then(|c| c.as_nbt().get(&"minecraft:custom_data".into()).cloned()) else { return };
        let envase = d.remove(&ENVASE.into());
        let Some(Tag::Compound(c)) = d.remove(&COMIDA.into()) else { return };
        let Some(pila) = ItemStack::from_nbt(host, &c) else { return };
        let Some(dentro) = host.block_entity(event.level, event.pos) else { return };
        let ver = self.0.ver as u32;
        if host.transaction(|h, tx| dentro.set_item_slot(h, tx, ver, Some(pila))).is_ok() {
            if let Some(e) = envase {
                let mut t = Compound::new();
                t.insert(ENVASE.into(), e);
                let _ = dentro.merge_data(host, t);
            }
            let _ = dentro.set_changed(host);
        }
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent) {
        if let Some(n) = level.container_signal([event.pos.x, event.pos.y, event.pos.z]) {
            event.output = n;
        }
    }

    /// El hervor: burbujas y su ruido (el vapor es una partícula propia del mod, que no está).
    fn animate_tick(&self, host: &mut dyn ClientHost, event: &mut AnimateTickEvent<'_>) {
        let o = self.0;
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if !hay_calor(&*host, event.level, o, p) {
            return;
        }
        let [x, y, z] = centro(p);
        let y = y + 0.2;
        let (a, b) = (f64::from(event.random.next_float()), f64::from(event.random.next_float()));
        host.add_particle(&ParticleOptions::simple(self.1.burbuja), [x + a * 0.6 - 0.3, y, z + b * 0.6 - 0.3], [0.0; 3]);
        if event.random.next_int_bound(10) == 0 {
            let comida = host.block_entity(event.level, p).is_some_and(|e| e.item_slot(host, o.ver as u32).ok().flatten().is_some_and(|s| s.count() > 0));
            let sonido = if comida { o.sonido_sopa } else { o.sonido_agua };
            if !sonido.is_empty() {
                let tono = event.random.next_float() * 0.2 + 0.9;
                let _ = host.play_local_sound(&SoundPlay::at(sonido, SoundSource::Blocks, centro(p)).with_volume(0.5).with_pitch(tono), 0);
            }
        }
    }
}

fn bajo_bandeja(l: &(impl LevelHost + ?Sized), o: &Olla, p: [i32; 3]) -> &'static str {
    let k = Identifier::parse(o.bandeja).ok().and_then(|i| l.tags().key(&i));
    let en = k.zip(l.block_state([p[0], p[1] - 1, p[2]])).is_some_and(|(k, s)| l.tags().block_in_tag(s.block(), k.typed()) == Some(true));
    if en { "tray" } else { "none" }
}

#[mod_api::sunrise_part]
impl MenuPart for Ventana {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        if event.slot == self.0.ver {
            event.may_place = false;
            event.may_pickup = false;
        } else if event.slot == self.0.ver + 2 {
            event.may_place = false;
        }
    }

    /// Al sacar lo servido se cobra la experiencia.
    fn menu_slot_take(&self, event: &mut MenuSlotTakeEvent<'_>) {
        let o = self.0;
        if event.slot != o.ver + 2 {
            return;
        }
        let quien = event.player;
        let host = event.subject.host();
        let Some(j) = host.player(quien) else { return };
        let Some(donde) = j.entity().position(host) else { return };
        let Some(nivel) = j.level(host) else { return };
        let azar = nivel.with_random(host, |a| a.next_float()).unwrap_or(0.5);
        let Some(puntos) = event.subject.with_view(|mut v| {
            let n = debida(o, v.nbt(), azar);
            v.set_nbt("usadas".into(), None);
            n
        }) else {
            return;
        };
        experiencia(event.subject.host(), nivel, donde, puntos);
    }
}

fn dentro(p: [f32; 2], c: [f32; 4]) -> bool {
    p[0] >= c[0] && p[0] < c[0] + c[2] && p[1] >= c[1] && p[1] < c[1] + c[3]
}

fn pantalla(o: &'static Olla, abre: &MenuScreenOpen<'_>) -> MenuScreen {
    let huecos = o.huecos.iter().enumerate().map(|(i, p)| {
        let icono = (i == o.ver + 1 && !o.icono.is_empty()).then(|| o.icono.to_owned());
        Some(ScreenSlot { position: *p, no_item_icon: icono })
    });
    let primero = o.jugador.first().copied().unwrap_or([8.0, 84.0]);
    let plan = MenuScreenLayout {
        width: 176.0,
        height: 166.0,
        slots: huecos.collect(),
        inventory_x: primero[0],
        inventory_y: primero[1],
        own_background: true,
        own_labels: true,
        ..MenuScreenLayout::default()
    };
    let titulo = abre.title.cloned();
    MenuScreen::new(plan)
        .with_draw(move |_, f, d| {
            let [x, y] = f.origin;
            let dato = |i: usize| f.data.get(i).copied().unwrap_or(0);
            d.sprite(o.fondo, [0.0, 0.0, 176.0, 166.0], [x, y, 176.0, 166.0], None);
            if dato(2) != 0 {
                let [cx, cy, w, h] = o.calor_en;
                d.sprite(o.fondo, [o.calor_uv[0], o.calor_uv[1], w, h], [x + cx, y + cy, w, h], None);
            }
            let [fx, fy, _, h] = o.flecha_en;
            let largo = if dato(0) != 0 && dato(1) != 0 { dato(0) * 24 / dato(1) } else { 0 } as f32 + 1.0;
            d.sprite(o.fondo, [o.flecha_uv[0], o.flecha_uv[1], largo, h], [x + fx, y + fy, largo, h], None);
            if let Ok(letra) = Identifier::parse("minecraft:default") {
                if let Some(t) = &titulo {
                    let _ = d.text_with_font(&letra, t, [x + o.titulo, y + 6.0], 0xFF40_4040, false);
                }
                let _ = d.text_with_font(&letra, &Text::translate("container.inventory", vec![]), [x + 8.0, y + 72.0], 0xFF40_4040, false);
            }
        })
        .with_tooltip(move |_, f, hueco, lineas| {
            if hueco == Some(o.ver as u32) {
                let cual = f.data.get(3).copied().unwrap_or(0);
                if let Some(e) = usize::try_from(cual - 1).ok().and_then(|i| o.envases.get(i))
                    && !o.textos[2].is_empty()
                {
                    let (ns, n) = e.split_once(':').unwrap_or(("minecraft", e));
                    let tipo = if ns == "minecraft" && matches!(n, "bowl" | "glass_bottle" | "bucket") { "item" } else { "block" };
                    lineas.push((Text::translate(o.textos[2], vec![Text::translate(format!("{tipo}.{ns}.{n}"), vec![])]), 0xFFAA_AAAA));
                }
            } else if dentro(f.at, o.calor_en) {
                let k = o.textos[usize::from(f.data.get(2).copied().unwrap_or(0) == 0)];
                lineas.push((Text::translate(k, vec![]), 0xFFFF_FFFF));
            }
        })
}
