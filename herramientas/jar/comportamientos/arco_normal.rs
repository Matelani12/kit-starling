//! Arco de un mod que dispara las flechas de Minecraft (`BowItem`). El juego solo lleva esa lógica con `minecraft:bow`, así que
//! va aquí. La flecha que sale es la de verdad: se invoca con sus datos guardados y vuela, hiere y se recoge como siempre.
//!
//! `extras`: los encantamientos que el mod pone solo en cada disparo (los saca tijeras.py de sus clases).
use mod_api::{
    Compound, EquipmentSlot, Hand, Host, HostSide, Identifier, InteractionResult, ItemKey, ItemPart, ItemPlace, ItemStack, PlayerRef,
    ReleaseUsingEvent, ServerHost, SoundSource, StatType, Tag, UseAnimation, UseAnimationEvent, UseDurationEvent, UseItemEvent,
};

/// (probabilidad, [(encantamiento, nivel, `true` si solo sube hasta ese nivel)])
pub type Extras = &'static [(f32, &'static [(&'static str, i32, bool)])];

pub struct ArcoNormal {
    /// La flecha que se gasta en creativo cuando no se lleva ninguna.
    pub flecha: ItemKey,
    pub extras: Extras,
}

const TOPE: i32 = 72_000;

fn encantos(c: &Compound) -> Compound {
    let Some(Tag::Compound(c)) = c.get(&"components".into()) else { return Compound::new() };
    match c.get(&"minecraft:enchantments".into()) {
        Some(Tag::Compound(x)) => x.clone(),
        _ => Compound::new(),
    }
}
fn nivel_de(c: &Compound, cual: &str) -> i32 {
    match encantos(c).get(&cual.into()) {
        Some(Tag::Int(x)) => *x,
        _ => 0,
    }
}
fn dobles(v: [f64; 3]) -> Tag {
    Tag::List(v.iter().map(|x| Tag::Double(x.to_bits())).collect())
}

impl ArcoNormal {
    /// La primera flecha que sirva: manos y luego la mochila, como `Player.getProjectile`.
    fn bala(&self, host: &mut dyn ServerHost, j: PlayerRef) -> Option<(ItemPlace, ItemStack)> {
        let flechas = Identifier::parse("minecraft:arrows").ok().and_then(|i| host.tags().key(&i))?;
        let player = j.uuid();
        let manos = [Hand::Off, Hand::Main].map(|hand| ItemPlace::PlayerHand { player, hand });
        manos.into_iter().chain((0..36).map(|slot| ItemPlace::PlayerSlot { player, slot })).find_map(|p| {
            let s = p.with_stack(host, |s| s.project()).flatten()?;
            (host.tags().is_in_tag(s.item(), flechas.typed()) == Some(true)).then_some((p, s))
        })
    }

    /// El arco tal como dispara: con lo que el mod le pone solo para este tiro.
    fn arma(&self, host: &mut dyn ServerHost, nivel: mod_api::LevelRef, arco: &ItemStack) -> Option<Compound> {
        let mut c = arco.to_nbt(host)?;
        let mut tiene = encantos(&c);
        for (prob, cuales) in self.extras {
            if *prob < 1.0 && nivel.with_random(host, |r| r.next_float()).unwrap_or(1.0) >= *prob {
                continue;
            }
            for (cual, n, sube) in *cuales {
                let hay = match tiene.get(&(*cual).into()) {
                    Some(Tag::Int(x)) => *x,
                    _ => 0,
                };
                tiene.insert((*cual).into(), Tag::Int(if *sube { hay.max(*n) } else { *n }));
            }
        }
        if !tiene.is_empty() {
            let mut partes = match c.get(&"components".into()) {
                Some(Tag::Compound(x)) => x.clone(),
                _ => Compound::new(),
            };
            partes.insert("minecraft:enchantments".into(), Tag::Compound(tiene));
            c.insert("components".into(), Tag::Compound(partes));
        }
        Some(c)
    }

    fn dispara(&self, host: &mut dyn ServerHost, arco: &ItemStack, llevaba: i32) -> Option<()> {
        let j = host.players().acting_player()?;
        let (yo, nivel) = (j.entity(), j.level(host)?);
        let vivo = host.living(yo)?;
        let gratis = j.has_infinite_materials(host) == Some(true);
        let hay = self.bala(host, j);
        if hay.is_none() && !gratis {
            return None;
        }
        let f = llevaba as f32 / 20.0;
        let f = ((f * f + f * 2.0) / 3.0).min(1.0);
        if f < 0.1 {
            return None;
        }
        let una = hay.as_ref().and_then(|(_, s)| s.clone().split(1).taken).unwrap_or_else(|| ItemStack::of(self.flecha));
        let cual = una.item().id(host)?.to_string();
        let arma = self.arma(host, nivel, arco)?;
        // Infinidad solo ahorra la flecha corriente; la que no se gasta no se puede recoger.
        let infinita = gratis || cual == "minecraft:arrow" && nivel_de(&arma, "minecraft:infinity") > 0;
        match hay {
            Some((ItemPlace::PlayerSlot { slot, .. }, pila)) if !infinita => {
                let _ = j.set_inventory_slot(host, slot as u32, pila.shrink(1));
            }
            Some((ItemPlace::PlayerHand { hand, .. }, pila)) if !infinita => {
                let _ = vivo.set_hand_item(host, hand, pila.shrink(1));
            }
            _ => {}
        }
        let ojos = yo.eye_position(host)?;
        let [giro, sube] = yo.rotation(host)?.map(|x| f64::from(x).to_radians());
        let mut va = [-giro.sin() * sube.cos(), -sube.sin(), giro.cos() * sube.cos()];
        for x in &mut va {
            let t = nivel.with_random(host, |r| r.next_double() - r.next_double()).unwrap_or(0.0);
            *x = (*x + 0.0172275 * t) * f64::from(f) * 3.0;
        }
        let m = yo.delta_movement(host).unwrap_or_default();
        va = [va[0] + m[0], va[1] + if yo.on_ground(host) == Some(true) { 0.0 } else { m[1] }, va[2] + m[2]];
        let mira = [va[0].atan2(va[2]).to_degrees() as f32, va[1].atan2(va[0].hypot(va[2])).to_degrees() as f32];
        let u = j.uuid();
        let mut c = Compound::new();
        c.insert("Motion".into(), dobles(va));
        c.insert("Rotation".into(), Tag::List(mira.iter().map(|x| Tag::Float(x.to_bits())).collect()));
        c.insert("Owner".into(), Tag::IntArray([96, 64, 32, 0].map(|b| (u >> b) as i32).to_vec()));
        c.insert("damage".into(), Tag::Double(2.0_f64.to_bits()));
        c.insert("crit".into(), Tag::Byte(i8::from(f >= 1.0)));
        c.insert("pickup".into(), Tag::Byte(if infinita { 2 } else { 1 }));
        c.insert("item".into(), Tag::Compound(una.to_nbt(host)?));
        // Lo que el juego haría al lanzarla y no al cargarla: prender (Llama) y atravesar (Perforación).
        if nivel_de(&arma, "minecraft:flame") > 0 {
            c.insert("Fire".into(), Tag::Short(2000));
        }
        c.insert("PierceLevel".into(), Tag::Byte(nivel_de(&arma, "minecraft:piercing").clamp(0, 127) as i8));
        // Poder y Empuje los lee del arma al dar.
        c.insert("weapon".into(), Tag::Compound(arma));
        let mano = if vivo.with_equipment(host, EquipmentSlot::MainHand, |s| s.item() == arco.item()) == Some(true) { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand };
        let tipo = if cual == "minecraft:spectral_arrow" { "minecraft:spectral_arrow" } else { "minecraft:arrow" };
        let _ = nivel.summon(host, tipo, [ojos[0], ojos[1] - 0.1, ojos[2]], c);
        let _ = vivo.hurt_and_break(host, mano, 1);
        let tono = 1.0 / (nivel.with_random(host, |r| r.next_float()).unwrap_or(0.5) * 0.4 + 1.2) + f * 0.5;
        let en = yo.position(host)?;
        let _ = nivel.play_sound(host, "minecraft:entity.arrow.shoot", en, SoundSource::Players, 1.0, tono, None);
        if let Some(n) = arco.item().id(host).map(|x| x.to_string()) {
            let _ = j.award_stat(host, StatType::Used, &n, 1);
        }
        Some(())
    }
}

#[mod_api::sunrise_part]
impl ItemPart for ArcoNormal {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        // Tensar lo hace el propio juego (el objeto se «usa» como si se comiera, sin acabar nunca): aquí solo se niega.
        let HostSide::Server(host) = host else { return None };
        let j = host.player(event.player)?;
        (j.has_infinite_materials(host) != Some(true) && self.bala(host, j).is_none()).then_some(InteractionResult::Fail)
    }
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = TOPE;
    }
    fn use_animation(&self, _: &dyn Host, event: &mut UseAnimationEvent<'_>) {
        *event.animation = UseAnimation::Bow;
    }
    fn release_using(&self, host: HostSide<'_>, event: &mut ReleaseUsingEvent<'_>) {
        if let HostSide::Server(host) = host {
            event.used = self.dispara(host, event.stack, TOPE - event.time_left).is_some();
        }
    }
}
