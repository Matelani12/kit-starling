//! Cubo: un cubo que sirve para todo. El lleno es el mismo objeto con componentes: qué lleva (`custom_data`), su nombre,
//! cuánto se apila, su dibujo y, según el caso, con qué arde o cómo se bebe. Así beber, el horno y apilar los hace el juego.
//!
//! Portado de `UniversalBucketItem` de BucketLib (cech12, licencia MIT).
use mod_api::{
    BlockFace, BlockMetadata, BlockState, BlockUpdateFlags, ClipBlock, ClipFluid, ClipOutcome, CollisionContext, Compound,
    ContainedFluidEvent, CraftingRemainderEvent, Direction, DispenseItemEvent, Dispensed, EntityRef, EntitySpawn, EquipmentSlot,
    FluidKey, GameEventContext, Hand, Host, HostBlockStates, HostSide, HostTransaction, InteractionResult, InventoryTickEvent,
    ItemInteractMobEvent, ItemPart, ItemPlace, ItemStack, LevelRef, PlayerRef, ServerHost, SoundSource, StatType, Tag,
    TransactionError, UseItemEvent,
};

/// Qué puede hacer el cubo con un líquido: cogerlo, romperse al vaciarlo y prender a quien lo lleva.
#[derive(Clone, Copy)]
pub struct Liquido {
    pub cabe: bool,
    pub rompe: bool,
    pub quema: bool,
}

#[derive(Clone, Copy)]
pub struct Cubo {
    pub id: &'static str,
    pub agua: Liquido,
    pub lava: Liquido,
    pub agua_clave: FluidKey,
    pub lava_clave: FluidKey,
    pub ordena: bool,
    pub bichos: bool,
    pub bloques: bool,
    /// El archivo de idioma tiene `<objeto>.entity`; si no, los bichos usan `.filled`.
    pub titulo_bicho: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Dentro {
    Nada,
    Agua,
    Lava,
    Leche,
    Nieve,
}

impl Dentro {
    fn nombre(self) -> &'static str {
        match self {
            Self::Nada => "",
            Self::Agua => "agua",
            Self::Lava => "lava",
            Self::Leche => "leche",
            Self::Nieve => "nieve",
        }
    }
}

/// Los bichos que caben, y el sonido al cogerlos. Los del agua piden agua; el cubo de azufre, el cubo vacío.
const BICHOS: [(&str, &str); 7] = [
    ("minecraft:cod", "minecraft:item.bucket.fill_fish"),
    ("minecraft:salmon", "minecraft:item.bucket.fill_fish"),
    ("minecraft:pufferfish", "minecraft:item.bucket.fill_fish"),
    ("minecraft:tropical_fish", "minecraft:item.bucket.fill_fish"),
    ("minecraft:axolotl", "minecraft:item.bucket.fill_axolotl"),
    ("minecraft:tadpole", "minecraft:item.bucket.fill_tadpole"),
    ("minecraft:sulfur_cube", "minecraft:item.bucket.fill_sulfur_cube"),
];
/// Lo que `saveToBucketTag` guarda del bicho.
const GUARDA: [&str; 15] = [
    "NoAI", "Silent", "NoGravity", "Glowing", "Invulnerable", "Health", "Age", "AgeLocked", "ForcedAge", "HuntingCooldown", "Variant",
    "type", "CustomName", "equipment", "Size",
];
/// Lo que se quita al vaciarlo (además de lo suyo en `custom_data`).
const PUESTOS: [&str; 12] = [
    "minecraft:max_stack_size", "minecraft:item_name", "minecraft:custom_model_data", "minecraft:cooking_fuel",
    "minecraft:consumable", "minecraft:use_remainder", "minecraft:bucket_entity_data", "minecraft:tropical_fish/pattern",
    "minecraft:tropical_fish/base_color", "minecraft:tropical_fish/pattern_color", "minecraft:axolotl/variant", "minecraft:salmon/size",
];
const COLORES: [&str; 16] = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown",
    "green", "red", "black",
];

fn texto(s: &str) -> Tag {
    Tag::String(s.into())
}

fn clave(k: &str, v: Tag) -> Tag {
    Tag::compound([(k, v)])
}

fn parche(s: &ItemStack) -> Compound {
    s.components().map(|c| c.as_nbt().clone()).unwrap_or_default()
}

fn dato(s: &ItemStack, k: &str) -> Option<String> {
    match s.components()?.as_nbt().get(&"minecraft:custom_data".into())?.get(k)? {
        Tag::String(x) => Some(x.to_string_lossy()),
        _ => None,
    }
}

/// Lo que lleva: el contenido y, si hay, el bicho.
fn leer(s: &ItemStack) -> (Dentro, Option<String>) {
    let dentro = match dato(s, "cubo").as_deref() {
        Some("agua") => Dentro::Agua,
        Some("lava") => Dentro::Lava,
        Some("leche") => Dentro::Leche,
        Some("nieve") => Dentro::Nieve,
        _ => Dentro::Nada,
    };
    (dentro, dato(s, "bicho"))
}

fn vacio_del_todo(s: &ItemStack) -> bool {
    leer(s) == (Dentro::Nada, None)
}

/// El mismo cubo sin contenido.
fn limpio(s: &ItemStack) -> ItemStack {
    let mut p = parche(s);
    let con_bicho = leer(s).1.is_some();
    for k in PUESTOS {
        p.remove(&k.into());
    }
    if con_bicho {
        p.remove(&"minecraft:custom_name".into());
    }
    if let Some(Tag::Compound(mut d)) = p.remove(&"minecraft:custom_data".into()) {
        d.remove(&"cubo".into());
        d.remove(&"bicho".into());
        if d.iter().next().is_some() {
            p.insert("minecraft:custom_data".into(), Tag::Compound(d));
        }
    }
    let mut n = s.clone();
    let _ = n.set_components(p);
    n
}

fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
}

fn lado(p: [i32; 3], cara: BlockFace) -> [i32; 3] {
    let [x, y, z] = p;
    match cara {
        BlockFace::Down => [x, y - 1, z],
        BlockFace::Up => [x, y + 1, z],
        BlockFace::North => [x, y, z - 1],
        BlockFace::South => [x, y, z + 1],
        BlockFace::West => [x - 1, y, z],
        _ => [x + 1, y, z],
    }
}

fn delante(p: [i32; 3], cara: Direction) -> [i32; 3] {
    let [x, y, z] = p;
    match cara {
        Direction::Down => [x, y - 1, z],
        Direction::Up => [x, y + 1, z],
        Direction::North => [x, y, z - 1],
        Direction::South => [x, y, z + 1],
        Direction::West => [x - 1, y, z],
        _ => [x + 1, y, z],
    }
}

fn nombre_bloque(host: &dyn Host, nivel: LevelRef, p: [i32; 3]) -> Option<String> {
    let b = nivel.block(host, p)?;
    b.id(host).map(str::to_owned)
}

fn propiedad(host: &dyn Host, e: BlockState, k: &str) -> Option<String> {
    host.block_states().property(e, k).ok()?.map(str::to_owned)
}

/// El líquido quieto que hay en esa casilla (también el de un bloque anegado).
fn liquido_en(host: &dyn Host, nivel: LevelRef, p: [i32; 3]) -> Option<Dentro> {
    let f = nivel.fluid_state(host, p)?;
    match f.fluid.id(host)? {
        "minecraft:water" => Some(Dentro::Agua),
        "minecraft:lava" => Some(Dentro::Lava),
        _ => None,
    }
}

fn se_puede_poner_encima(host: &dyn Host, nivel: LevelRef, p: [i32; 3]) -> bool {
    nivel.block_state(host, p).and_then(|e| host.block_states().replaceable(e)) == Some(true)
}

fn pon_bloque(host: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], id: &str, nivel_caldero: Option<&str>) -> bool {
    let estado = {
        let m = host.block_states();
        let e = m.key(id).and_then(|b| m.default_state(b).ok());
        match (e, nivel_caldero) {
            (Some(e), Some(n)) => e.with(&m, "level", n).ok(),
            (e, _) => e,
        }
    };
    estado.is_some_and(|e| nivel.set_block(host, p, e, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).is_ok())
}

fn suena(host: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], sonido: &str, suceso: &str, quien: Option<EntityRef>) {
    nivel.play_sound(host, sonido, centro(p), SoundSource::Blocks, 1.0, 1.0, None);
    nivel.game_event(host, suceso, centro(p), GameEventContext { source_entity: quien, affected_state: None });
}

/// La nieve polvo que se mira. `clip` no la ve (Starling 0.9.3 la da por hueca), así que se recorre la mirada a pasos
/// cortos hasta el primer bloque que sí ve.
fn nieve_mirada(host: &dyn Host, nivel: LevelRef, ojos: [f64; 3], mira: [f64; 3], tope: f64) -> Option<([i32; 3], BlockFace)> {
    let en = |d: f64| [0, 1, 2].map(|i| (ojos[i] + mira[i] * d).floor() as i32);
    let mut antes = en(0.0);
    for i in 0..=(tope / 0.02) as i32 {
        let p = en(f64::from(i) * 0.02);
        if p == antes && i > 0 {
            continue;
        }
        if nombre_bloque(host, nivel, p).as_deref() == Some("minecraft:powder_snow") {
            let cara = match [antes[0] - p[0], antes[1] - p[1], antes[2] - p[2]] {
                [_, y, _] if y < 0 => BlockFace::Down,
                [x, 0, _] if x < 0 => BlockFace::West,
                [x, 0, _] if x > 0 => BlockFace::East,
                [0, 0, z] if z < 0 => BlockFace::North,
                [0, 0, z] if z > 0 => BlockFace::South,
                _ => BlockFace::Up,
            };
            return Some((p, cara));
        }
        antes = p;
    }
    None
}

/// Coge la nieve polvo de una casilla, como `PowderSnowBlock.pickupBlock`.
fn coge_nieve(host: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], quien: Option<EntityRef>) -> bool {
    if !pon_bloque(host, nivel, p, "minecraft:air", None) {
        return false;
    }
    suena(host, nivel, p, "minecraft:item.bucket.fill_powder_snow", "minecraft:fluid_pickup", quien);
    true
}

/// Quién ha usado el cubo en un bicho: el evento no lo dice. Es el jugador en turno y, si el juego no lo da, el más
/// cercano al bicho que tiene ese cubo en esa mano.
fn quien(host: &mut dyn ServerHost, bicho: EntityRef, mano: Hand, cubo: &ItemStack) -> Option<PlayerRef> {
    if let Some(j) = host.players().acting_player() {
        return Some(j);
    }
    let aqui = bicho.position(host)?;
    let nivel = bicho.level(host)?;
    let mut mejor: Option<(f64, PlayerRef)> = None;
    for j in host.players().server_players() {
        let Some(uuid) = j.entity().uuid(host) else { continue };
        let lleva = ItemPlace::PlayerHand { player: uuid, hand: mano }.with_stack(host, |v| v.project()).flatten();
        let Some(p) = j.entity().position(host).filter(|_| j.level(host) == Some(nivel) && lleva.as_ref() == Some(cubo)) else { continue };
        let lejos: f64 = (0..3).map(|i| (p[i] - aqui[i]).powi(2)).sum();
        if mejor.is_none_or(|(d, _)| lejos < d) {
            mejor = Some((lejos, j));
        }
    }
    mejor.map(|(_, j)| j)
}

enum Plan {
    /// Vaciar un caldero: la casilla y lo que se lleva.
    SacaCaldero([i32; 3], Dentro),
    LlenaCaldero([i32; 3]),
    CogeLiquido([i32; 3], Dentro),
    CogeNieve([i32; 3]),
    /// Líquido (y el bicho que lleve): en la casilla mirada y, si no, en la de al lado.
    Echa([i32; 3], [i32; 3]),
    Suelta([i32; 3]),
    PonNieve([i32; 3]),
}

impl Cubo {
    fn liquido(&self, d: Dentro) -> Option<Liquido> {
        match d {
            Dentro::Agua => Some(self.agua),
            Dentro::Lava => Some(self.lava),
            _ => None,
        }
    }

    fn roto(&self, s: &ItemStack) -> bool {
        self.liquido(leer(s).0).is_some_and(|l| l.rompe)
    }

    /// Lo que queda al vaciarlo: el cubo limpio, o nada si el contenido lo ha rajado.
    fn vaciado(&self, s: &ItemStack) -> Option<ItemStack> {
        (!self.roto(s)).then(|| limpio(s))
    }

    /// Un cubo (uno solo) con ese contenido y, si hay, ese bicho.
    fn lleno(&self, base: &ItemStack, dentro: Dentro, bicho: Option<(&str, &Compound)>) -> ItemStack {
        let mut s = limpio(base);
        let _ = s.set_count(1);
        let mut p = parche(&s);
        let mut d = match p.remove(&"minecraft:custom_data".into()) {
            Some(Tag::Compound(d)) => d,
            _ => Compound::new(),
        };
        d.insert("cubo".into(), texto(dentro.nombre()));
        let (sufijo, con, dibujo) = match bicho {
            Some((tipo, _)) => {
                let corto = tipo.rsplit(':').next().unwrap_or(tipo);
                d.insert("bicho".into(), texto(tipo));
                (if self.titulo_bicho { "entity" } else { "filled" }, format!("entity.minecraft.{corto}"), corto.to_owned())
            }
            None => {
                let c = match dentro {
                    Dentro::Agua => "block.minecraft.water",
                    Dentro::Lava => "block.minecraft.lava",
                    Dentro::Nieve => "block.minecraft.powder_snow",
                    _ => "tag.fluid.c.milk",
                };
                ("filled", c.to_owned(), dentro.nombre().to_owned())
            }
        };
        let titulo = format!("item.{}.{sufijo}", self.id.replace(':', "."));
        p.insert("minecraft:custom_data".into(), Tag::Compound(d));
        p.insert("minecraft:max_stack_size".into(), Tag::Int(1));
        p.insert("minecraft:item_name".into(), Tag::compound([("translate", texto(&titulo)), ("with", Tag::List(vec![clave("translate", texto(&con))]))]));
        p.insert("minecraft:custom_model_data".into(), clave("strings", Tag::List(vec![texto(&dibujo)])));
        if dentro == Dentro::Lava {
            p.insert("minecraft:cooking_fuel".into(), Tag::compound([("burn_time", texto("minecraft:cooking/time_lava_bucket")), ("speed_multiplier", texto("minecraft:cooking/speed_default"))]));
        }
        if dentro == Dentro::Leche {
            p.insert("minecraft:consumable".into(), Tag::compound([
                ("animation", texto("drink")),
                ("sound", texto("minecraft:entity.generic.drink")),
                ("has_consume_particles", Tag::Byte(0)),
                ("on_consume_effects", Tag::List(vec![clave("type", texto("minecraft:clear_all_effects"))])),
            ]));
            p.insert("minecraft:use_remainder".into(), Tag::compound([("id", texto(self.id)), ("count", Tag::Int(1))]));
        }
        if let Some((_, datos)) = bicho {
            p.insert("minecraft:bucket_entity_data".into(), Tag::Compound(datos.clone()));
            if let Some(n) = datos.get(&"CustomName".into()) {
                p.insert("minecraft:custom_name".into(), n.clone());
            }
        }
        let _ = s.set_components(p.clone());
        // Las variantes, como componentes, para que la ayuda del objeto las cuente.
        if let Some((tipo, datos)) = bicho {
            let numero = match datos.get(&"Variant".into()) {
                Some(Tag::Int(n)) => Some(*n),
                _ => None,
            };
            let color = |n: i32| texto(COLORES[(n & 15) as usize]);
            match (tipo, numero) {
                ("minecraft:tropical_fish", Some(n)) => {
                    let formas: [[&str; 6]; 2] = [["kob", "sunstreak", "snooper", "dasher", "brinely", "spotty"], ["flopper", "stripey", "glitter", "blockfish", "betty", "clayfish"]];
                    if let Some(f) = formas.get((n & 0xff) as usize).and_then(|f| f.get(((n >> 8) & 0xff) as usize)) {
                        p.insert("minecraft:tropical_fish/pattern".into(), texto(f));
                        p.insert("minecraft:tropical_fish/base_color".into(), color(n >> 16));
                        p.insert("minecraft:tropical_fish/pattern_color".into(), color(n >> 24));
                    }
                }
                ("minecraft:axolotl", Some(n)) => {
                    if let Some(v) = ["lucy", "wild", "gold", "cyan", "blue"].get(n as usize) {
                        p.insert("minecraft:axolotl/variant".into(), texto(v));
                    }
                }
                ("minecraft:salmon", _) => {
                    if let Some(t) = datos.get(&"type".into()) {
                        p.insert("minecraft:salmon/size".into(), t.clone());
                    }
                }
                _ => {}
            }
            let _ = s.set_components(p);
        }
        s
    }

    fn tiene(host: &dyn Host, jugador: PlayerRef, s: &ItemStack) -> bool {
        jugador.with_inventory(host, |inv| inv.iter().any(|(_, v)| v.item() == s.item() && v.project().is_some_and(|x| x.same_components(s)))) == Some(true)
    }

    fn en_mano(host: &mut dyn ServerHost, jugador: PlayerRef, mano: Hand, s: Option<ItemStack>) {
        if let Some(vivo) = host.living(jugador.entity()) {
            let hueco = if mano == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
            let _ = vivo.set_equipment(host, hueco, s);
        }
    }

    /// `createFilledResult`: en creativo te quedas el vacío y recibes el lleno si no lo tienes.
    fn llenar(&self, host: &mut dyn ServerHost, jugador: PlayerRef, mano: Hand, cubo: &ItemStack, lleno: ItemStack) {
        if jugador.has_infinite_materials(host) == Some(true) {
            if !Self::tiene(host, jugador, &lleno) {
                let _ = jugador.give_stack(host, lleno);
            }
        } else if let Some(resto) = cubo.clone().shrink(1) {
            Self::en_mano(host, jugador, mano, Some(resto));
            let _ = jugador.give_stack(host, lleno);
        } else {
            Self::en_mano(host, jugador, mano, Some(lleno));
        }
    }

    /// `createEmptyResult`: en creativo no cambia; si se raja, se rompe con su ruido.
    fn vaciar(&self, host: &mut dyn ServerHost, jugador: PlayerRef, mano: Hand, cubo: &ItemStack, caldero: bool) {
        let queda = self.vaciado(cubo);
        if jugador.has_infinite_materials(host) == Some(true) {
            if let Some(q) = queda.filter(|q| caldero && !Self::tiene(host, jugador, q)) {
                let _ = jugador.give_stack(host, q);
            }
            return;
        }
        if queda.is_none() {
            jugador.entity().broadcast_event(host, if mano == Hand::Main { 47 } else { 48 });
            jugador.award_stat(host, StatType::Broken, self.id, 1);
        }
        Self::en_mano(host, jugador, mano, queda);
    }

    /// Lo que haría al usarlo mirando donde mira; sirve a los dos lados.
    fn plan(&self, host: &dyn Host, jugador: PlayerRef, cubo: &ItemStack) -> Option<Plan> {
        let entidad = jugador.entity();
        let nivel = jugador.level(host)?;
        let alcance = host.living(entidad)?.attribute_value(host, "minecraft:block_interaction_range")?;
        let ojos = entidad.eye_position(host)?;
        let mira = entidad.view_vector(host)?;
        let hasta = [ojos[0] + mira[0] * alcance, ojos[1] + mira[1] * alcance, ojos[2] + mira[2] * alcance];
        let vacio = vacio_del_todo(cubo);
        let liquidos = if vacio { ClipFluid::SourceOnly } else { ClipFluid::None };
        let ve = match nivel.clip(host, ojos, hasta, ClipBlock::Outline, liquidos, CollisionContext::Entity(entidad)).ok()? {
            ClipOutcome::Hit(g) if !g.miss => Some((g.block, g.face, (0..3).map(|i| (g.location[i] - ojos[i]).powi(2)).sum::<f64>().sqrt())),
            _ => None,
        };
        let nieve = nieve_mirada(host, nivel, ojos, mira, ve.map_or(alcance, |v| v.2));
        let (p, cara) = nieve.or(ve.map(|v| (v.0, v.1)))?;
        let otro = lado(p, cara);
        if jugador.may_use_item_at(host, otro, cara, cubo) != Some(true) {
            return None;
        }
        let bloque = nombre_bloque(host, nivel, p)?;
        let lleno = || nivel.block_state(host, p).and_then(|e| propiedad(host, e, "level")).as_deref() == Some("3");
        let caldero = matches!(bloque.as_str(), "minecraft:cauldron" | "minecraft:water_cauldron" | "minecraft:lava_cauldron" | "minecraft:powder_snow_cauldron");
        let (dentro, bicho) = leer(cubo);
        if vacio {
            let saca = match bloque.as_str() {
                "minecraft:lava_cauldron" if self.lava.cabe => Some(Dentro::Lava),
                "minecraft:water_cauldron" if self.agua.cabe && lleno() => Some(Dentro::Agua),
                "minecraft:powder_snow_cauldron" if self.bloques && lleno() => Some(Dentro::Nieve),
                _ => None,
            };
            if let Some(d) = saca {
                return Some(Plan::SacaCaldero(p, d));
            }
            if let Some(d) = liquido_en(host, nivel, p).filter(|d| self.liquido(*d).is_some_and(|l| l.cabe)) {
                return Some(Plan::CogeLiquido(p, d));
            }
            return (self.bloques && bloque == "minecraft:powder_snow").then_some(Plan::CogeNieve(p));
        }
        if caldero && bicho.is_none() && matches!(dentro, Dentro::Agua | Dentro::Lava | Dentro::Nieve) {
            return Some(Plan::LlenaCaldero(p));
        }
        if matches!(dentro, Dentro::Agua | Dentro::Lava) {
            return Some(Plan::Echa(p, otro));
        }
        if bicho.is_some() {
            return Some(Plan::Suelta(otro));
        }
        if dentro == Dentro::Nieve {
            let donde = if se_puede_poner_encima(host, nivel, p) { p } else { otro };
            return se_puede_poner_encima(host, nivel, donde).then_some(Plan::PonNieve(donde));
        }
        None
    }

    fn haz(&self, host: &mut dyn ServerHost, jugador: PlayerRef, mano: Hand, cubo: &ItemStack, plan: Plan) -> Option<bool> {
        let nivel = jugador.level(host)?;
        let quien = Some(jugador.entity());
        let (dentro, _) = leer(cubo);
        let gratis = jugador.has_infinite_materials(host) == Some(true);
        match plan {
            Plan::SacaCaldero(p, d) => {
                if !pon_bloque(host, nivel, p, "minecraft:cauldron", None) {
                    return Some(false);
                }
                let sonido = match d {
                    Dentro::Lava => "minecraft:item.bucket.fill_lava",
                    Dentro::Nieve => "minecraft:item.bucket.fill_powder_snow",
                    _ => "minecraft:item.bucket.fill",
                };
                suena(host, nivel, p, sonido, "minecraft:fluid_pickup", quien);
                jugador.award_stat(host, StatType::Custom, "minecraft:use_cauldron", 1);
                let lleno = self.lleno(cubo, d, None);
                self.llenar(host, jugador, mano, cubo, lleno);
            }
            Plan::LlenaCaldero(p) => {
                // Como en el juego: ni lava ni nieve en un caldero cubierto de agua.
                if dentro != Dentro::Agua && liquido_en(host, nivel, [p[0], p[1] + 1, p[2]]) == Some(Dentro::Agua) {
                    return Some(true);
                }
                let (id, n, sonido) = match dentro {
                    Dentro::Agua => ("minecraft:water_cauldron", Some("3"), "minecraft:item.bucket.empty"),
                    Dentro::Lava => ("minecraft:lava_cauldron", None, "minecraft:item.bucket.empty_lava"),
                    _ => ("minecraft:powder_snow_cauldron", Some("3"), "minecraft:item.bucket.empty_powder_snow"),
                };
                if !pon_bloque(host, nivel, p, id, n) {
                    return Some(false);
                }
                suena(host, nivel, p, sonido, "minecraft:fluid_place", quien);
                jugador.award_stat(host, StatType::Custom, "minecraft:fill_cauldron", 1);
                self.vaciar(host, jugador, mano, cubo, true);
            }
            Plan::CogeLiquido(p, d) => {
                let hecho = host.transaction(|host, tx| nivel.pickup_fluid(host, p, Some(jugador), tx)).ok().flatten().is_some();
                if !hecho {
                    return Some(false);
                }
                jugador.award_stat(host, StatType::Used, self.id, 1);
                let lleno = self.lleno(cubo, d, None);
                self.llenar(host, jugador, mano, cubo, lleno);
            }
            Plan::CogeNieve(p) => {
                if !coge_nieve(host, nivel, p, quien) {
                    return Some(false);
                }
                let lleno = self.lleno(cubo, Dentro::Nieve, None);
                self.llenar(host, jugador, mano, cubo, lleno);
            }
            Plan::Echa(p, otro) => {
                let clave = if dentro == Dentro::Lava { self.lava_clave } else { self.agua_clave };
                let donde = [p, otro].into_iter().find(|&x| {
                    host.transaction(|host, tx| nivel.place_fluid(host, x, clave, Some(jugador), false, tx)).ok() == Some(true)
                });
                let Some(x) = donde else { return None };
                self.saca_bicho(host, nivel, x, cubo);
                jugador.award_stat(host, StatType::Used, self.id, 1);
                self.vaciar(host, jugador, mano, cubo, false);
            }
            Plan::Suelta(p) => {
                self.saca_bicho(host, nivel, p, cubo);
                jugador.award_stat(host, StatType::Used, self.id, 1);
                self.vaciar(host, jugador, mano, cubo, false);
            }
            Plan::PonNieve(p) => {
                if !pon_bloque(host, nivel, p, "minecraft:powder_snow", None) {
                    return Some(false);
                }
                suena(host, nivel, p, "minecraft:item.bucket.empty_powder_snow", "minecraft:block_place", quien);
                if !gratis {
                    self.vaciar(host, jugador, mano, cubo, false);
                }
            }
        }
        Some(true)
    }

    fn saca_bicho(&self, host: &mut dyn ServerHost, nivel: LevelRef, p: [i32; 3], cubo: &ItemStack) {
        let Some(tipo) = leer(cubo).1 else { return };
        let todo = parche(cubo);
        let mut datos = match todo.get(&"minecraft:bucket_entity_data".into()) {
            Some(Tag::Compound(d)) => d.clone(),
            _ => Compound::new(),
        };
        if let Some(n) = todo.get(&"minecraft:custom_name".into()) {
            datos.insert("CustomName".into(), n.clone());
        }
        datos.insert("FromBucket".into(), Tag::Byte(1));
        let donde = [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5];
        if nivel.summon(host, &tipo, donde, datos).ok().flatten().is_some() {
            nivel.game_event(host, "minecraft:entity_place", donde, GameEventContext::default());
        }
    }

    /// El bicho que este cubo puede coger ahora, con su sonido.
    fn cogible(&self, host: &dyn Host, entidad: EntityRef, tipo: &str, cubo: &ItemStack) -> Option<&'static str> {
        let (_, sonido) = BICHOS.iter().find(|(t, _)| *t == tipo)?;
        let azufre = tipo == "minecraft:sulfur_cube";
        let (dentro, bicho) = leer(cubo);
        let pide = if azufre { Dentro::Nada } else { Dentro::Agua };
        if !self.bichos || bicho.is_some() || dentro != pide || entidad.is_alive(host) != Some(true) {
            return None;
        }
        (!azufre || host.living(entidad)?.baby(host) != Some(true)).then_some(*sonido)
    }

    fn ordenable(&self, host: &dyn Host, entidad: EntityRef, tipo: &str, cubo: &ItemStack) -> bool {
        self.ordena
            && vacio_del_todo(cubo)
            && matches!(tipo, "minecraft:cow" | "minecraft:goat" | "minecraft:mooshroom")
            && host.living(entidad).and_then(|v| v.baby(host)) == Some(false)
    }

    /// El dispensador: coge lo de delante o echa lo que lleva; si no puede, suelta el cubo.
    fn dispensa(&self, host: &mut dyn ServerHost, nivel: LevelRef, donde: [i32; 3], cara: Direction, cubo: &ItemStack) -> Option<Dispensed> {
        let p = delante(donde, cara);
        let (dentro, bicho) = leer(cubo);
        let mut lleva = None;
        let hecho = if vacio_del_todo(cubo) {
            if self.bloques && nombre_bloque(host, nivel, p).as_deref() == Some("minecraft:powder_snow") {
                lleva = coge_nieve(host, nivel, p, None).then(|| self.lleno(cubo, Dentro::Nieve, None));
            } else if let Some(d) = liquido_en(host, nivel, p).filter(|d| self.liquido(*d).is_some_and(|l| l.cabe)) {
                let ok = host.transaction(|host, tx| nivel.pickup_fluid(host, p, None, tx)).ok().flatten().is_some();
                lleva = ok.then(|| self.lleno(cubo, d, None));
            }
            false
        } else if matches!(dentro, Dentro::Agua | Dentro::Lava) {
            let clave = if dentro == Dentro::Lava { self.lava_clave } else { self.agua_clave };
            let ok = host.transaction(|host, tx| nivel.place_fluid(host, p, clave, None, false, tx)).ok() == Some(true);
            if ok {
                self.saca_bicho(host, nivel, p, cubo);
            }
            ok
        } else if bicho.is_some() {
            self.saca_bicho(host, nivel, p, cubo);
            true
        } else if dentro == Dentro::Nieve {
            let ok = se_puede_poner_encima(host, nivel, p) && pon_bloque(host, nivel, p, "minecraft:powder_snow", None);
            if ok {
                suena(host, nivel, p, "minecraft:item.bucket.empty_powder_snow", "minecraft:block_place", None);
            }
            ok
        } else {
            false
        };
        if hecho {
            return Some((self.vaciado(cubo), 1000));
        }
        match lleva {
            Some(l) if cubo.count() == 1 => Some((Some(l), 1000)),
            Some(l) => Some((nivel.dispense_with_remainder(host, donde, cara, cubo.clone(), l).ok()?, 1000)),
            None => Some((nivel.dispense_default(host, donde, cara, cubo.clone()).ok()?, 1000)),
        }
    }
}

#[mod_api::sunrise_part]
impl ItemPart for Cubo {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                let jugador = host.player(event.player)?;
                let plan = self.plan(&*host, jugador, event.stack)?;
                let hecho = self.haz(host, jugador, event.hand, event.stack, plan)?;
                Some(if hecho { InteractionResult::Success } else { InteractionResult::Fail })
            }
            HostSide::Client(host) => {
                let jugador = host.player(event.player)?;
                self.plan(&*host, jugador, event.stack).map(|_| InteractionResult::Success)
            }
        }
    }

    fn item_interact_mob(&self, host: HostSide<'_>, event: &mut ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        let id = u32::try_from(event.entity).ok()?;
        let HostSide::Server(host) = host else {
            let HostSide::Client(host) = host else { return None };
            let e = host.entity(id)?;
            let puede = self.cogible(&*host, e, event.kind, event.stack).is_some() || self.ordenable(&*host, e, event.kind, event.stack);
            return puede.then_some(InteractionResult::Success);
        };
        let e = host.entity(id)?;
        let jugador = quien(host, e, event.hand, event.stack)?;
        if let Some(sonido) = self.cogible(&*host, e, event.kind, event.stack) {
            let guardado = e.nbt(host)?;
            let datos: Compound = GUARDA.iter().filter_map(|k| Some(((*k).into(), guardado.get(&(*k).into())?.clone()))).collect();
            let dentro = leer(event.stack).0;
            let lleno = self.lleno(event.stack, dentro, Some((event.kind, &datos)));
            e.play_sound(host, sonido, 1.0, 1.0);
            e.discard(host);
            self.llenar(host, jugador, event.hand, event.stack, lleno);
            return Some(InteractionResult::Success);
        }
        if !self.ordenable(&*host, e, event.kind, event.stack) {
            return None;
        }
        let grita = event.kind == "minecraft:goat" && matches!(e.nbt(host).and_then(|n| n.get(&"IsScreamingGoat".into()).cloned()), Some(Tag::Byte(1)));
        let sonido = match event.kind {
            "minecraft:goat" if grita => "minecraft:entity.goat.screaming.milk",
            "minecraft:goat" => "minecraft:entity.goat.milk",
            _ => "minecraft:entity.cow.milk",
        };
        jugador.play_sound(host, sonido, SoundSource::Players, 1.0, 1.0);
        let lleno = self.lleno(event.stack, Dentro::Leche, None);
        self.llenar(host, jugador, event.hand, event.stack, lleno);
        Some(InteractionResult::Success)
    }

    fn dispense_item(&self, host: &mut dyn ServerHost, event: &mut DispenseItemEvent<'_>) -> Option<Dispensed> {
        let nivel = host.level(event.dimension)?;
        self.dispensa(host, nivel, event.pos, event.facing, event.stack)
    }

    fn crafting_remainder(&self, _: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        if let Some(s) = event.stack.project() {
            if !vacio_del_todo(&s) {
                *event.remainder = self.vaciado(&s);
            }
        }
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let ItemPlace::PlayerSlot { player, .. } = event.place else { return };
        let Some(s) = event.place.with_stack(host, |v| v.project()).flatten() else { return };
        if !self.liquido(leer(&s).0).is_some_and(|l| l.quema) {
            return;
        }
        let Some(e) = host.player(*player).map(|j| j.entity()) else { return };
        if e.fire_immune(host) != Some(true) {
            e.set_ticks_frozen(host, 0);
            e.set_remaining_fire_ticks(host, 100);
        }
    }

    fn contained_fluid(&self, _: &dyn mod_api::ClientHost, event: &mut ContainedFluidEvent<'_>) {
        *event.fluid = match leer(event.stack).0 {
            Dentro::Agua => Some(self.agua_clave),
            Dentro::Lava => Some(self.lava_clave),
            _ => None,
        };
    }
}
