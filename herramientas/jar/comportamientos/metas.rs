//! Criaturas sobre una plantilla que no es la suya: al entrar al mundo pierden todos los objetivos de la plantilla y reciben
//! los de su clase original, y nada de lo que la plantilla hace al hacerle clic. La lista la escribe `metas.py`.
use mod_api::{
    BlockPos, EntityInteractEvent, EntityJoinLevelEvent, GoalSpec, Heightmap, Host, HostSide, InteractionResult, LivingChangeTargetEvent,
    Flow, LivingDamagePostEvent, MobFilter, MobSpawnPositionCheckEvent, SpawnCheck, Registrar, ServerHost, SpawnPlacementContext,
    SpawnPlacementOperation, SpawnPlacementType, SpawnReason,
};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

#[allow(dead_code)]
pub enum Meta {
    Golpe(f64, bool),
    Panico(f64),
    /// Especies (ninguna: el jugador), distancia, paso y carrera.
    Evita(&'static [&'static str], f64, f64, f64),
    Atrae(f64, &'static [&'static str], bool),
    Paseo(f64, i32, Option<f32>, bool),
    Mira(f64, f64),
    Alrededor,
    Flota,
    Cria(f64),
    SigueMadre(f64),
    HuyeSol(f64),
    /// Velocidad, a qué distancia para, dónde busca.
    Sigue(f64, f64, f64),
    EvitaSol,
    Pasta,
    Respira,
    BuscaAgua,
    Salta(f64),
    Contesta(bool),
    /// Especies (ninguna: el jugador), tiene que verla, tiene que llegar, cada cuánto.
    Presa(&'static [&'static str], bool, bool, i32),
}

pub struct Bicho {
    pub id: &'static str,
    pub vida: f64,
    pub vida_trofeo: f64,
    pub metas: &'static [(i32, Meta)],
    pub caza: &'static [(i32, Meta)],
    /// Prioridad, fracción de vida bajo la que huye de quien le pega y velocidad.
    pub huida: Option<(i32, f64, f64)>,
    /// Especies de las que solo caza las crías.
    pub crias: &'static [&'static str],
}

static TODOS: OnceLock<&'static [Bicho]> = OnceLock::new();

fn de(id: &str) -> Option<&'static Bicho> {
    TODOS.get()?.iter().find(|b| b.id == id)
}

pub fn registrar(r: &mut dyn Registrar, todos: &'static [Bicho]) {
    let _ = TODOS.set(todos);
    for b in todos {
        // La plantilla nace en la hierba; el original, en el agua.
        let clave = r.entity_type_key(b.id);
        let _ = r.register_spawn_placement(
            clave,
            Some(SpawnPlacementType::InWater),
            Some(Heightmap::OceanFloor),
            Arc::new(|_, cx: &mut dyn SpawnPlacementContext, motivo, p: BlockPos| {
                motivo != SpawnReason::Natural && motivo != SpawnReason::ChunkGeneration
                    || cx.level().block_name(p) == "minecraft:water" && cx.level().block_name(BlockPos { y: p.y + 1, ..p }) == "minecraft:water"
            }),
            SpawnPlacementOperation::Replace,
        );
    }
}

fn quien(especies: &[&str]) -> MobFilter {
    if especies.is_empty() { MobFilter::Player } else { MobFilter::Species(especies.iter().map(|s| (*s).to_owned()).collect()) }
}

fn objetivo(m: &Meta) -> GoalSpec {
    let textos = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect();
    match *m {
        Meta::Golpe(speed, follow_unseen) => GoalSpec::MeleeAttack { speed, follow_unseen },
        Meta::Panico(speed) => GoalSpec::Panic { speed, water_range: None },
        Meta::Evita(q, d, walk, sprint) => GoalSpec::AvoidEntity { what: quien(q), max_dist: d as f32, walk, sprint },
        Meta::Atrae(speed, items, can_scare) => GoalSpec::Tempt { speed, items: textos(items), can_scare },
        Meta::Paseo(speed, interval, water_avoiding, swim) => GoalSpec::Stroll { speed, interval, water_avoiding, swim, flying: false },
        Meta::Mira(r, p) => {
            GoalSpec::LookAtPlayer { range: r as f32, probability: p as f32, only_horizontal: false, mobs: false, only: None }
        }
        Meta::Alrededor => GoalSpec::RandomLookAround,
        Meta::Flota => GoalSpec::Float,
        Meta::Cria(speed) => GoalSpec::Breed { speed },
        Meta::SigueMadre(speed) => GoalSpec::FollowParent { speed },
        Meta::HuyeSol(speed) => GoalSpec::FleeSun { speed },
        Meta::Sigue(speed, stop, area) => GoalSpec::FollowMob { speed, stop: stop as f32, area: area as f32 },
        Meta::EvitaSol => GoalSpec::RestrictSun,
        Meta::Pasta => GoalSpec::EatBlock,
        Meta::Respira => GoalSpec::BreathAir,
        Meta::BuscaAgua => GoalSpec::TryFindWater,
        Meta::Salta(yd) => GoalSpec::LeapAtTarget { yd: yd as f32 },
        Meta::Contesta(alert) => GoalSpec::HurtByTarget { alert },
        Meta::Presa(q, must_see, must_reach, interval) => GoalSpec::NearestTarget { prey: quien(q), must_see, must_reach, interval },
    }
}

pub fn al_entrar(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) {
    let Some(b) = de(event.kind) else { return };
    let e = event.subject;
    // La plantilla vuelve a su vida (la del lobo, 8) al cargar el mundo.
    if let Some(vivo) = host.living(host.entity(e.id()).unwrap_or(e)) {
        let trofeo: Vec<u16> = "trofeo".encode_utf16().collect();
        let es = b.vida_trofeo > 0.0 && e.tags(host).is_some_and(|t| t.iter_utf16().any(|x| x == trofeo.as_slice()));
        vivo.set_attribute_base(host, "minecraft:max_health", if es { b.vida_trofeo } else { b.vida });
    }
    let Some(mob) = host.mob(e) else { return };
    for g in mob.goals(host).unwrap_or_default() {
        mob.remove_goal(host, g.id);
    }
    for g in mob.target_goals(host).unwrap_or_default() {
        mob.remove_target_goal(host, g.id);
    }
    for (p, m) in b.metas {
        mob.add_goal(host, *p, &objetivo(m));
    }
    for (p, m) in b.caza {
        mob.add_target_goal(host, *p, &objetivo(m));
    }
}

/// Criatura, ficha y los ticks de huida que le quedan.
static HERIDOS: Mutex<Vec<(i32, &str, i32)>> = Mutex::new(Vec::new());
/// Lo que el original recuerda a quien le pegó (`lastHurtByMob`): mientras, su huida sigue.
const MEMORIA: i32 = 100;

/// El golpe no deja tocar sus objetivos: se apunta y se hace en el tick.
pub fn herido(event: &mut LivingDamagePostEvent<'_>) {
    if let Some(b) = de(event.kind).filter(|b| b.huida.is_some()) {
        let mut h = HERIDOS.lock().unwrap_or_else(PoisonError::into_inner);
        h.retain(|x| x.0 != event.entity || x.2 > MEMORIA);
        h.push((event.entity, b.id, MEMORIA + 1));
    }
}

/// Con poca vida deja de pegar y corre; pasada la memoria vuelve a lo suyo.
pub fn heridos(host: &mut dyn ServerHost) {
    let mut hay = HERIDOS.lock().unwrap_or_else(PoisonError::into_inner);
    hay.retain_mut(|(i, id, quedan)| {
        let Some(e) = u32::try_from(*i).ok().and_then(|i| host.entity(i)) else { return false };
        let (Some(mob), Some(b)) = (host.mob(e), de(id)) else { return false };
        let Some((prio, parte, speed)) = b.huida else { return false };
        let Some(vida) = host.living(e).and_then(|v| v.health(host)) else { return false };
        let huyendo = mob.goals(host).is_some_and(|g| g.iter().any(|x| x.id == "panic"));
        if *quedan > MEMORIA {
            if f64::from(vida) >= b.vida * parte && !huyendo {
                return false;
            }
            if !huyendo {
                mob.remove_goal(host, "melee_attack");
                mob.add_goal(host, prio, &GoalSpec::Panic { speed, water_range: None });
            }
        }
        *quedan -= 1;
        if *quedan > 0 {
            if *quedan < MEMORIA - 20 && mob.is_done(host) == Some(true) {
                if let (Some(p), Some(nivel)) = (e.position(host), e.level(host)) {
                    let (x, z) = nivel.with_random(host, |r| (r.next_int_bound(11) - 5, r.next_int_bound(11) - 5)).unwrap_or((3, 3));
                    mob.move_to(host, [p[0] + f64::from(x), p[1], p[2] + f64::from(z)], speed);
                }
            }
            return true;
        }
        mob.remove_goal(host, "panic");
        for (p, m) in b.metas.iter().filter(|x| matches!(x.1, Meta::Golpe(..))) {
            mob.add_goal(host, *p, &objetivo(m));
        }
        false
    });
}

/// La comprobación de `Mob` rechaza nacer dentro de un líquido; los animales de agua la cambian.
pub fn sitio(event: &mut MobSpawnPositionCheckEvent<'_>) {
    if de(event.kind).is_some() {
        *event.result = SpawnCheck::Succeed;
    }
}

/// De ciertas especies el original solo caza las crías.
pub fn solo_crias(host: &dyn Host, event: &mut LivingChangeTargetEvent<'_>) -> Flow {
    let cazadora = event.mob.entity().kind(host).and_then(|k| k.id(host)).and_then(|k| de(&k));
    let (Some(b), Some(presa)) = (cazadora, *event.new_target) else { return Flow::Continue };
    let especie = presa.entity().kind(host).and_then(|k| k.id(host));
    if especie.is_some_and(|k| b.crias.contains(&k.as_str())) && presa.baby(host) != Some(true) {
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Clic sobre ella: ni hueso, ni sentarse, ni dar de comer (`Pass` seguiría hasta la plantilla). La etiqueta y la correa sí.
pub fn tocar(host: &HostSide<'_>, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    de(event.kind)?;
    let es = |id: &str| {
        event.stack.is_some_and(|s| {
            mod_api::Identifier::parse(id).ok().and_then(|i| match host {
                HostSide::Server(h) => h.item_key(&i),
                HostSide::Client(h) => h.item_key(&i),
            }) == Some(s.item())
        })
    };
    (!es("minecraft:name_tag") && !es("minecraft:lead")).then_some(InteractionResult::Consume)
}
