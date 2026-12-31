//! Sartén: puesta sobre algo caliente guarda una pila y la va cocinando de una en una con las recetas de hoguera; en la
//! mano, junto al fuego, cocina lo que se tiene en la otra.
//!
//! Portado de `SkilletBlock`, `SkilletBlockEntity`, `SkilletItem` y `SkilletRenderer` de Farmer's Delight (vectorwing,
//! licencia MIT); etiquetas, tiempos, sonidos y números del objeto de cada mod los saca fogones.py.
use mod_api::{
    BlockEntityPart, BlockEntityRef, BlockMetadata, BlockEntitySubmitEvent, BlockEntityTickEvent, BlockEntityUpdateTagEvent, BlockKey, BlockPart,
    BlockState, Flow, ClientHost, Compound, Hand, Host, HostBlockStates, HostSide, HostTransaction,
    Identifier, InteractionResult, ItemDisplayContext, ItemIdLookup, ItemPart, ItemStack, LevelHost,
    LevelRandomHost, LevelRef, LevelSide, LevelTicksHost, LivingEntityUseItemFinishEvent, ModContainer,
    ModifyDefaultComponentsEvent, OnLeftClickEntityEvent, ParticleKey, ParticleOptions, PlayerRef, Registrar,
    ReleaseUsingEvent, ServerHost, SetPlacedByEvent, SoundSource, StateForPlacementEvent, Tag, Text, UpdateShapeEvent,
    UseDurationEvent, UseItemEvent, UseItemOnEvent, UseOnEvent,
};

#[derive(Clone, Copy)]
pub struct Mano {
    /// Bloques alrededor donde vale el calor, y si vale estar ardiendo.
    pub radio: i32,
    pub fuego: bool,
    /// Solo se coloca agachado.
    pub agachado: bool,
    /// Golpe fuerte y flojo.
    pub golpe: [&'static str; 2],
    pub cocina: &'static str,
}
pub struct Sarten {
    pub bloque: &'static str,
    pub calor: &'static str,
    pub pasa: &'static str,
    pub bandeja: &'static str,
    /// Del tiempo de la receta al de la sartén: (si no hay, entre, parte que queda, menos por nivel de aspecto ígneo,
    /// por, mínimo).
    pub tiempo: (i32, i32, f32, f64, i32, i32),
    pub enfria: i32,
    pub anade: &'static str,
    pub chisporrotea: &'static str,
    pub particulas: &'static [&'static str],
    pub mojada: &'static str,
    pub aviso: &'static str,
    pub bajo_agua: &'static str,
    pub mano: Option<Mano>,
}

struct Pieza(&'static Sarten);
struct Vista {
    s: &'static Sarten,
    vapor: Option<ParticleKey>,
    brillo: ParticleKey,
}
struct Objeto(&'static Sarten);

pub fn registrar(r: &mut dyn Registrar, s: &'static Sarten) {
    let tipo = r.block_entity_type(s.bloque).blocks(&[s.bloque]).build();
    let bloque = r.block_key(s.bloque);
    // Sin caras: no se llena con tolvas. El hueco guarda y suelta al romper.
    r.block_container(&bloque, ModContainer { slots: 1, faces: std::array::from_fn(|_| Vec::new()), inputs: vec![], outputs: vec![], insert_rules: vec![], menu: None });
    r.block_part(bloque, Pieza(s));
    let vapor = s.particulas.first().map(|p| r.particle_key(p));
    let brillo = r.particle_key("minecraft:enchanted_hit");
    r.block_entity_part(&tipo, Vista { s, vapor, brillo });
    if s.mano.is_some() {
        let cual = r.item_key(s.bloque);
        r.item_part(cual, Objeto(s));
    }
}

/// Los números del objeto (`createAttributes`, durabilidad y demás), antes de que el juego fije sus componentes.
pub fn numeros(event: &mut ModifyDefaultComponentsEvent<'_>, objeto: &str, json: &str) {
    if event.item != objeto {
        return;
    }
    if let Ok(mod_api::serde_json::Value::Object(m)) = mod_api::serde_json::from_str(json) {
        for (k, v) in m {
            event.components.insert(k, v);
        }
    }
}

fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
}
fn mira<'a>(h: &'a HostSide<'_>) -> &'a dyn Host {
    match h {
        HostSide::Server(h) => &**h,
        HostSide::Client(h) => &**h,
    }
}
fn azar(h: &mut dyn ServerHost, nivel: LevelRef) -> f32 {
    nivel.with_random(h, |a| a.next_float()).unwrap_or(0.5)
}
fn suena(h: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], s: &str, volumen: f32) {
    if !s.is_empty() {
        let tono = 0.9 + azar(h, nivel) * 0.2;
        nivel.play_sound(h, s, centro(p), SoundSource::Blocks, volumen, tono, None);
    }
}
fn bloque_en(h: &dyn Host, b: BlockKey, etiqueta: &str) -> bool {
    let k = Identifier::parse(etiqueta).ok().and_then(|i| h.tags().key(&i));
    k.is_some_and(|k| h.tags().block_in_tag(b, k.typed()) == Some(true))
}
fn propiedad(h: &(impl HostBlockStates + ?Sized), s: BlockState, k: &str) -> Option<String> {
    h.block_states().property(s, k).ok().flatten().map(|v| v.to_string())
}
/// `isHeated`: lo de debajo, o lo de dos más abajo a través de lo que pasa el calor; si tiene `lit`, encendido.
fn caliente(h: &dyn Host, s: &Sarten, nivel: LevelRef, p: [i32; 3]) -> bool {
    let bajo = [p[0], p[1] - 1, p[2]];
    let da = |q: [i32; 3]| {
        let lit = || nivel.block_state(h, q).and_then(|b| propiedad(h, b, "lit"));
        nivel.block(h, q).is_some_and(|b| bloque_en(h, b, s.calor)).then(|| lit().is_none_or(|v| v == "true"))
    };
    if let Some(v) = da(bajo) {
        return v;
    }
    !s.pasa.is_empty() && nivel.block(h, bajo).is_some_and(|b| bloque_en(h, b, s.pasa)) && da([p[0], p[1] - 2, p[2]]) == Some(true)
}
/// La receta de hoguera de `pila`, preguntada al juego: (lo que sale, tics).
fn receta(h: &dyn Host, nivel: LevelRef, pila: &ItemStack) -> Option<(ItemStack, u32)> {
    let kind = Identifier::parse("minecraft:campfire_cooking").ok()?;
    let m = nivel.recipe_for(h, &kind, &mod_api::RecipeInput::Single(con(pila, 1)?)).ok().flatten()?;
    Some((m.output, m.processing_time))
}
/// Si alguna receta de hoguera la admite (también vale en el cliente, que no siempre puede pedir la receta entera).
fn cocinable(h: &dyn Host, pila: &ItemStack) -> bool {
    h.recipes_of_type("minecraft:campfire_cooking").iter().any(|r| r.ingredients.iter().any(|i| i.test(h, pila)))
}
fn con(p: &ItemStack, cuantos: u32) -> Option<ItemStack> {
    let mut p = p.clone();
    p.set_count(cuantos).ok()?;
    Some(p)
}
fn dura(s: &Sarten, tics: i32, fuego: i32) -> i32 {
    let (si_no, entre, parte, menos, por, minimo) = s.tiempo;
    let t = if tics > 0 { tics } else { si_no };
    let queda = if fuego > 0 { (f64::from(parte) - f64::from(fuego) * menos) as f32 } else { parte };
    (((t / entre) as f32 * queda) as i32 * por).clamp(minimo.min(tics.max(minimo)), tics.max(minimo))
}
fn componentes(h: &(impl ItemIdLookup + ?Sized), p: &ItemStack) -> Option<Compound> {
    match p.to_nbt(h)?.get(&"components".into()) {
        Some(Tag::Compound(c)) => Some(c.clone()),
        _ => None,
    }
}
fn aspecto_igneo(h: &(impl ItemIdLookup + ?Sized), p: &ItemStack) -> i32 {
    let Some(c) = componentes(h, p) else { return 0 };
    let Some(Tag::Compound(e)) = c.get(&"minecraft:enchantments".into()) else { return 0 };
    match e.get(&"minecraft:fire_aspect".into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    }
}
fn entero(h: &dyn Host, e: BlockEntityRef, k: &str) -> i32 {
    match e.data(h).unwrap_or_default().get(&k.into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    }
}
fn pon_enteros(h: &mut dyn ServerHost, e: BlockEntityRef, v: &[(&str, i32)]) {
    let mut c = Compound::new();
    for (k, n) in v {
        c.insert((*k).into(), Tag::Int(*n));
    }
    let _ = e.merge_data(h, c);
    let _ = e.set_changed(h);
}
fn guardado(h: &dyn Host, e: BlockEntityRef) -> Option<ItemStack> {
    e.item_slot(h, 0).ok().flatten().filter(|s| s.count() > 0)
}
fn pon_hueco(h: &mut dyn ServerHost, e: BlockEntityRef, pila: Option<ItemStack>) -> bool {
    let bien = h.transaction(|h, tx| e.set_item_slot(h, tx, 0, pila)).is_ok();
    let _ = e.set_changed(h);
    let mut t = Compound::new();
    t.insert("Ver".into(), Tag::List(guardado(h, e).and_then(|p| p.to_nbt(h)).map(Tag::Compound).into_iter().collect()));
    let _ = e.merge_data(h, t);
    let _ = e.sync(h);
    bien
}
fn deja_mano(h: &mut dyn ServerHost, j: PlayerRef, mano: Hand, pila: Option<ItemStack>) {
    if let Some(vivo) = h.living(j.entity()) {
        let _ = vivo.set_hand_item(h, mano, pila);
    }
}
fn avisa(h: &mut dyn ServerHost, j: PlayerRef, clave: &'static str) {
    if !clave.is_empty() {
        let _ = j.action_bar(h, Text::translate(clave, vec![]));
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Pieza {
    fn use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let s = self.0;
        let c = event.click;
        let h = mira(&host);
        let j = h.player(c.player)?;
        let nivel = j.level(h)?;
        let e = h.block_entity(nivel, c.pos)?;
        let gratis = j.has_infinite_materials(h) == Some(true);
        let Some(mano) = c.stack.filter(|p| p.count() > 0).cloned() else {
            // Con la mano vacía se recoge todo.
            if c.hand != Hand::Main {
                return None;
            }
            guardado(h, e)?;
            if let HostSide::Server(host) = host {
                let dentro = guardado(host, e)?;
                pon_hueco(host, e, None);
                if !gratis {
                    deja_mano(host, j, c.hand, Some(dentro));
                }
            }
            return Some(InteractionResult::Success);
        };
        if !cocinable(h, &mano) {
            return None;
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        if propiedad(&*host, event.state, "waterlogged").as_deref() == Some("true") {
            avisa(host, j, s.mojada);
            return Some(InteractionResult::Consume);
        }
        let (_, tics) = receta(host, nivel, &mano)?;
        let ya = guardado(host, e);
        let tope = host.max_stack_size(mano.item()).unwrap_or(64).min(64);
        let sin = |h: &dyn Host, p: &ItemStack| {
            let mut t = p.to_nbt(h)?;
            t.remove(&"count".into());
            Some(t)
        };
        if ya.as_ref().is_some_and(|y| y.item() != mano.item() || sin(&*host, y) != sin(&*host, &mano)) {
            return Some(InteractionResult::Consume);
        }
        let habia = ya.map_or(0, |y| y.count());
        let n = tope.saturating_sub(habia).min(mano.count());
        if n == 0 || !pon_hueco(host, e, con(&mano, habia + n)) {
            return Some(InteractionResult::Consume);
        }
        let fuego = entero(host, e, "Fire");
        pon_enteros(host, e, &[("T", 0), ("TT", dura(s, tics as i32, fuego))]);
        if caliente(&*host, s, nivel, c.pos) {
            suena(host, nivel, c.pos, s.anade, 0.8);
        }
        if !gratis {
            deja_mano(host, j, c.hand, mano.clone().shrink(n));
        }
        suena(host, nivel, c.pos, "minecraft:block.lantern.place", 0.7);
        Some(InteractionResult::Success)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(pila) = event.stack else { return };
        let fuego = aspecto_igneo(host, pila);
        if let Some(e) = host.block_entity(event.level, event.pos) {
            pon_enteros(host, e, &[("Fire", fuego)]);
        }
    }

    /// Como el original: mira hacia donde mira quien la pone, con bandeja sobre lo que la pide.
    fn state_for_placement(&self, level: LevelSide<'_>, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let (LevelSide::Server(l) | LevelSide::Client(l)) = level;
        let agua = Identifier::parse("minecraft:water").ok().and_then(|i| l.tags().key(&i));
        let en_agua = event.fluid.is_source() && agua.is_some_and(|k| event.fluid.is_in_tag(l.tags(), k.typed()) == Some(true));
        let estados = l.block_states();
        let cara = estados.property(event.state, "facing").ok().flatten()?;
        let al_reves = match cara.to_string().as_str() {
            "north" => "south",
            "south" => "north",
            "east" => "west",
            _ => "east",
        };
        let s = estados.with(event.state, "facing", al_reves).ok()?;
        let s = estados.with(s, "waterlogged", if en_agua { "true" } else { "false" }).ok()?;
        Some(Some(s))
    }

    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let p = [event.pos.x, event.pos.y, event.pos.z];
        if level.block_states().property(event.state, "waterlogged").ok().flatten().as_deref() == Some("true") {
            level.schedule_fluid_tick(p, "minecraft:water", 5);
        }
        None
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Vista {}

#[mod_api::sunrise_part]
impl BlockEntityPart for Vista {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let s = self.s;
        let tic = &mut event.subject;
        let Some((nivel, p, estado, e)) = tic.with_view(|v| (v.level(), v.position(), v.state(), v.handle())) else { return };
        let h = tic.host();
        let bandeja = !s.bandeja.is_empty() && nivel.block(h, [p[0], p[1] - 1, p[2]]).is_some_and(|b| bloque_en(&*h, b, s.bandeja));
        if (propiedad(&*h, estado, "support").as_deref() == Some("true")) != bandeja
            && let Ok(nuevo) = h.block_states().with(estado, "support", if bandeja { "true" } else { "false" })
        {
            let _ = nivel.set_block(h, p, nuevo, mod_api::BlockUpdateFlags::CLIENTS);
        }
        let hay = guardado(h, e);
        let t = entero(h, e, "T");
        if !caliente(&*h, s, nivel, p) {
            if t > 0 {
                let nuevo = (t - s.enfria).clamp(0, entero(h, e, "TT").max(0));
                pon_enteros(h, e, &[("T", nuevo)]);
            }
            return;
        }
        let Some(pila) = hay else {
            if t > 0 {
                pon_enteros(h, e, &[("T", 0)]);
            }
            return;
        };
        let c = centro(p);
        if propiedad(&*h, estado, "waterlogged").as_deref() == Some("true") {
            pon_hueco(h, e, None);
            let _ = nivel.spawn_item_with_motion(h, c[0], c[1], c[2], pila, [0.0, 0.1, 0.0], 10);
            return;
        }
        if let Some(vapor) = self.vapor
            && azar(h, nivel) < 0.2
        {
            let en = [c[0] + f64::from(azar(h, nivel)) * 0.4 - 0.2, f64::from(p[1]) + 0.1, c[2] + f64::from(azar(h, nivel)) * 0.4 - 0.2];
            nivel.send_particles(h, &ParticleOptions::simple(vapor), None, en, [0.0; 3], 0.0, 1);
        }
        let fuego = entero(h, e, "Fire");
        if fuego > 0 && azar(h, nivel) < fuego as f32 * 0.05 {
            nivel.send_particles(h, &ParticleOptions::simple(self.brillo), None, [c[0], f64::from(p[1]) + 0.1, c[2]], [0.2, 0.0, 0.2], 0.0, 1);
        }
        if azar(h, nivel) < 0.008 {
            suena(h, nivel, p, s.chisporrotea, 0.4);
        }
        let t = t + 1;
        let tt = entero(h, e, "TT");
        if t < tt {
            pon_enteros(h, e, &[("T", t)]);
            return;
        }
        let Some((hecho, _)) = receta(h, nivel, &pila) else {
            pon_enteros(h, e, &[("T", t)]);
            return;
        };
        let lado = match propiedad(&*h, estado, "facing").as_deref() {
            Some("north") => [1.0, 0.0],
            Some("south") => [-1.0, 0.0],
            Some("east") => [0.0, 1.0],
            _ => [0.0, -1.0],
        };
        let _ = nivel.spawn_item_with_motion(h, c[0], f64::from(p[1]) + 0.3, c[2], hecho, [lado[0] * 0.08, 0.25, lado[1] * 0.08], 10);
        pon_enteros(h, e, &[("T", 0)]);
        let resto = pila.count() - 1;
        pon_hueco(h, e, con(&pila, resto).filter(|_| resto > 0));
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut t = Compound::new();
        t.insert("Ver".into(), event.entity.nbt().get(&"Ver".into()).cloned().unwrap_or(Tag::List(Vec::new())));
        Some(t)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::List(x)) = event.entity.nbt().get(&"Ver".into()) else { return };
        let Some(Tag::Compound(x)) = x.first() else { return };
        let Some(pila) = ItemStack::from_nbt(host, x) else { return };
        let giro: f32 = match host.block_states().property(event.state, "facing").ok().flatten().as_deref() {
            Some("south") => 0.0,
            Some("west") => 90.0,
            Some("north") => 180.0,
            _ => 270.0,
        };
        let tope = host.max_stack_size(pila.item()).unwrap_or(64).max(1);
        let copias = if pila.count() > 1 { 1 + (pila.count() * 4).div_ceil(tope) } else { 1 };
        let mut semilla = pila.to_nbt(host).map_or(1, |t| t.get(&"id".into()).map_or(1, |i| format!("{i:?}").bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()))));
        let mut azar = move || {
            semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((semilla >> 16) as f32 / 32768.0 - 1.0) * 0.15 * 0.5
        };
        for i in 0..copias {
            let (dx, dz) = (azar(), azar());
            let d = &mut event.draw;
            d.push();
            d.translate([0.5 + dx, 0.1 + 0.03 * (i + 1) as f32, 0.5 + dz]);
            d.rotate_about([0.0, 1.0, 0.0], -giro, [0.0; 3]);
            d.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
            d.scale([0.5; 3]);
            d.item(&pila, ItemDisplayContext::Fixed, None, i as i32);
            d.pop();
        }
    }
}

// --- En la mano ---

fn junto_al_calor(h: &dyn Host, s: &Sarten, m: Mano, j: PlayerRef) -> bool {
    if m.fuego && j.entity().is_on_fire(h) == Some(true) {
        return true;
    }
    let (Some(nivel), Some(p)) = (j.level(h), j.entity().block_position(h)) else { return false };
    let r = m.radio;
    (-r..=r).any(|x| (-r..=r).any(|y| (-r..=r).any(|z| nivel.block(h, [p[0] + x, p[1] + y, p[2] + z]).is_some_and(|b| bloque_en(h, b, s.calor)))))
}
/// Lo que se está cocinando dentro de la sartén (en sus datos propios) y los tics que lleva la receta.
fn dentro(h: &(impl ItemIdLookup + ?Sized), p: &ItemStack) -> Option<(Compound, i32)> {
    let c = componentes(h, p)?;
    let Some(Tag::Compound(d)) = c.get(&"minecraft:custom_data".into()) else { return None };
    let Some(Tag::Compound(x)) = d.get(&"Cooking".into()) else { return None };
    let tics = match d.get(&"CookTime".into()) {
        Some(Tag::Int(n)) => *n,
        _ => 0,
    };
    Some((x.clone(), tics))
}
fn con_dentro(h: &(impl ItemIdLookup + ?Sized), p: &ItemStack, x: Option<(Compound, i32)>) -> Option<ItemStack> {
    let mut t = p.to_nbt(h)?;
    let mut c = componentes(h, p).unwrap_or_else(Compound::new);
    let mut d = match c.get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(d)) => d.clone(),
        _ => Compound::new(),
    };
    d.remove(&"Cooking".into());
    d.remove(&"CookTime".into());
    if let Some((x, tics)) = x {
        d.insert("Cooking".into(), Tag::Compound(x));
        d.insert("CookTime".into(), Tag::Int(tics));
    }
    if d.iter().next().is_some() {
        c.insert("minecraft:custom_data".into(), Tag::Compound(d));
    } else {
        c.remove(&"minecraft:custom_data".into());
    }
    t.insert("components".into(), Tag::Compound(c));
    ItemStack::from_nbt(h, &t)
}

impl Objeto {
    /// `SkilletItem.use`: junto al fuego, empieza a cocinar lo de la otra mano.
    fn cocinar(&self, host: HostSide<'_>, jugador: u128, mano: Hand, sarten: &ItemStack) -> Option<InteractionResult> {
        let s = self.0;
        let m = s.mano?;
        let h = mira(&host);
        let j = h.player(jugador)?;
        if !junto_al_calor(h, s, m, j) {
            return Some(InteractionResult::Pass);
        }
        let otra = if mano == Hand::Main { Hand::Off } else { Hand::Main };
        let vivo = h.living(j.entity())?;
        let comida = vivo.with_hand_item(h, otra, |v| v.project()).flatten().filter(|p| p.count() > 0);
        let nivel = j.level(h)?;
        let ya = dentro(h, sarten).is_some();
        let tics = match &comida {
            _ if ya => Some(0),
            Some(p) if cocinable(h, p) => Some(receta(h, nivel, p).map_or(0, |r| r.1 as i32)),
            Some(_) => None,
            None => None,
        };
        // En el cliente, sin respuesta: el uso propio del objeto (`consumable`) lo empieza allí y así avisa al soltar.
        let HostSide::Server(host) = host else { return if tics.is_some() { None } else { Some(InteractionResult::Fail) } };
        if ya {
            vivo.start_using_item(host, mano);
            return Some(InteractionResult::Consume);
        }
        let Some(comida) = comida else {
            avisa(host, j, s.aviso);
            return Some(InteractionResult::Pass);
        };
        let Some(tics) = tics else { return Some(InteractionResult::Pass) };
        if j.entity().is_under_water(host) == Some(true) {
            avisa(host, j, s.bajo_agua);
            return Some(InteractionResult::Pass);
        }
        let una = con(&comida, 1)?.to_nbt(host)?;
        let nueva = con_dentro(host, sarten, Some((una, tics)))?;
        deja_mano(host, j, otra, comida.clone().shrink(1));
        deja_mano(host, j, mano, Some(nueva));
        vivo.start_using_item(host, mano);
        let p = j.entity().block_position(host)?;
        suena(host, nivel, p, m.cocina, 0.4);
        Some(InteractionResult::Consume)
    }
}

#[mod_api::sunrise_part]
impl ItemPart for Objeto {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        // Nunca `Pass`: seguiría con el uso propio del objeto.
        match self.cocinar(host, event.player, event.hand, event.stack) {
            Some(InteractionResult::Pass) => Some(InteractionResult::Fail),
            r => r,
        }
    }

    /// Sin agacharse no se coloca: al pulsar un bloque también se cocina.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let m = self.0.mano?;
        let h = mira(&host);
        if !m.agachado || h.player(event.player)?.entity().is_shift_key_down(h) == Some(true) {
            return None;
        }
        // Un `Pass` seguiría con `useOn` y la colocaría.
        match self.cocinar(host, event.player, event.hand, event.stack) {
            Some(InteractionResult::Pass) => Some(InteractionResult::Fail),
            None => Some(InteractionResult::Consume),
            r => r,
        }
    }

    fn use_duration(&self, host: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if let Some((_, tics)) = dentro(host, event.stack) {
            // ponytail: el nivel de aspecto ígneo se lee de la propia sartén, como al colocarla.
            event.duration = dura(self.0, tics, aspecto_igneo(host, event.stack));
        }
    }

    /// Al soltar antes de tiempo, lo de dentro vuelve.
    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else { return };
        let Some((x, _)) = dentro(host, event.stack) else { return };
        let Some((j, vivo)) = quien(host, event.entity) else { return };
        let Some(comida) = ItemStack::from_nbt(host, &x) else { return };
        for mano in [Hand::Main, Hand::Off] {
            let Some(p) = vivo.with_hand_item(host, mano, |v| v.project()).flatten() else { continue };
            if p.item() == event.stack.item() && dentro(host, &p).is_some() {
                let limpia = con_dentro(host, &p, None);
                let _ = vivo.set_hand_item(host, mano, limpia);
                let _ = j.give_stack(host, comida);
                event.used = true;
                return;
            }
        }
    }

    fn on_left_click_entity(&self, host: &mut dyn ServerHost, event: &mut OnLeftClickEntityEvent<'_>) -> Flow {
        if let Some(m) = self.0.mano
            && let Some(j) = host.player(event.player)
        {
            let fuerte = j.attack_strength_scale(&*host, 0.5).is_none_or(|v| v > 0.8);
            if let Some(nivel) = j.level(&*host)
                && let Some(p) = j.entity().block_position(&*host)
            {
                suena(host, nivel, p, m.golpe[usize::from(!fuerte)], 1.0);
            }
        }
        Flow::Continue
    }
}

fn quien(host: &mut dyn ServerHost, entidad: Option<i32>) -> Option<(PlayerRef, mod_api::LivingRef)> {
    let e = host.entity(u32::try_from(entidad?).ok()?)?;
    let uuid = e.uuid(host)?;
    let j = host.player(uuid)?;
    Some((j, host.living(e)?))
}

/// Acabado el tiempo en la mano, sale lo cocinado y la sartén queda vacía.
pub fn acaba(host: HostSide<'_>, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else { return };
    let Some((x, _)) = dentro(host, event.stack) else { return };
    let Some((j, _)) = quien(host, event.entity) else { return };
    let (Some(comida), Some(nivel)) = (ItemStack::from_nbt(host, &x), j.level(host)) else { return };
    let hecho = receta(host, nivel, &comida).map_or(comida, |r| r.0);
    if let Some(limpia) = con_dentro(host, event.stack, None) {
        *event.result = Some(limpia);
        // Lo cocinado cae a sus pies y se recoge solo: meterlo en la mochila desde aquí se pierde al acabar el uso.
        if let Some(p) = j.entity().position(host) {
            let _ = nivel.spawn_item_with_motion(host, p[0], p[1] + 0.5, p[2], hecho, [0.0; 3], 0);
        }
    }
}
