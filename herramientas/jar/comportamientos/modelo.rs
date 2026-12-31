//! Las criaturas del mod con su modelo, textura y movimiento (datos y cuentas en `modelo_datos.rs`).
#![allow(dead_code)]
use mod_api::{AttachmentCodec, AttachmentDescriptor, AttachmentKey, AttachmentSyncCodec, BlockEntityDrawContext, CodecContext, Compound,
    CubeDeformation, CubeListBuilder, EntityRenderState, EntityRenderer, EntityRenderers, Holder, LayerDefinition, LivingRenderState,
    MeshDefinition, ModelPart, PartPose, Registrar, Tag};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

// ── Las de GeckoLib (tablas de gecko.py) ──
#[allow(dead_code)]
enum V {
    K(f32),
    F(fn(f32) -> f32),
}
/// Tiempo (s), valor, curva con la que se llega a él y su argumento.
struct Clave {
    t: f32,
    v: [V; 3],
    curva: u8,
    arg: Option<f32>,
}
/// Bucle: 0 una vez, 1 repite, 2 se queda al final. Canal: pieza, qué (0 giro, 1 sitio, 2 escala), claves.
struct Anim {
    largo: f32,
    bucle: u8,
    canales: &'static [(usize, u8, &'static [Clave])],
}
/// Condiciones que han de cumplirse y que no; qué: 0 seguir, 1 parar, 2 poner `anim`.
struct Regla {
    si: u8,
    no: u8,
    que: u8,
    anim: usize,
    bucle: Option<u8>,
    vel: Option<f32>,
    reinicia: bool,
}
type Cara = (usize, [[f32; 3]; 4], [f32; 4]);
struct Gecko {
    tipo: &'static str,
    modelo: &'static Modelo,
    textura: &'static str,
    brillo: Option<&'static str>,
    talla: f32,
    talla_cria: f32,
    caras: &'static [Cara],
    anims: &'static [Anim],
    control: &'static [&'static [Regla]],
}

include!("modelo_datos.rs");

/// madre, nombre, postura (sitio, giro, escala) y cubos (u, v, espejo, sitio, tamaño, engorde).
type Pieza = (usize, &'static str, [f32; 9], &'static [(i32, i32, bool, [f32; 9])]);
struct Modelo {
    clave: &'static str,
    ancho: u32,
    alto: u32,
    piezas: &'static [Pieza],
}
struct Variante {
    nombre: &'static str,
    textura: &'static str,
    brillo: Option<&'static str>,
    banderas: Banderas,
}
type Cuenta = fn(&mut dyn BlockEntityDrawContext, &LivingRenderState, f32, f32, &Banderas);
struct Dibujo {
    tipo: &'static str,
    modelo: &'static Modelo,
    anima: fn(&mut ModelPart, &LivingRenderState, f32, f32, &Banderas),
    gira: Cuenta,
    talla: Cuenta,
    variantes: &'static [Variante],
}

/// Lo que el dibujo no puede preguntar (no tiene el mundo): la variante y si es trofeo, apuntados cada tick.
static VISTOS: Mutex<Option<HashMap<u32, (String, bool)>>> = Mutex::new(None);
static HECHOS: Mutex<Vec<(&'static str, ModelPart)>> = Mutex::new(Vec::new());

/// Lo llama cada tick quien sí tiene el mundo (la variante la lleva la pieza de criaturas).
pub fn apuntar(id: u32, variante: Option<String>, trofeo: bool) {
    let mut vistos = VISTOS.lock().unwrap_or_else(PoisonError::into_inner);
    vistos.get_or_insert_with(HashMap::new).insert(id, (variante.unwrap_or_default(), trofeo));
}

fn hornear(m: &Modelo) -> ModelPart {
    let mut malla = MeshDefinition::new();
    let mut ids = vec![malla.root()];
    for &(madre, nombre, p, cubos) in &m.piezas[1..] {
        let mut lista = CubeListBuilder::create();
        for &(u, v, espejo, [x, y, z, dx, dy, dz, gx, gy, gz]) in cubos {
            lista = lista.set_mirror(espejo).tex_offs(u, v).add_box_with([x, y, z], [dx, dy, dz], CubeDeformation::xyz(gx, gy, gz));
        }
        let mut postura = PartPose::offset_and_rotation(p[0], p[1], p[2], p[3], p[4], p[5]);
        (postura.x_scale, postura.y_scale, postura.z_scale) = (p[6], p[7], p[8]);
        ids.push(malla.add_or_replace_child(ids[madre], nombre, lista, postura));
    }
    LayerDefinition::create(malla, m.ancho, m.alto).bake_root()
}

/// El modelo horneado (una vez por modelo), con las poses de partida.
fn dibujar_horneado(modelo: &Modelo, f: impl FnOnce(&mut ModelPart)) {
    let mut hechos = HECHOS.lock().unwrap_or_else(PoisonError::into_inner);
    let i = hechos.iter().position(|(c, _)| *c == modelo.clave).unwrap_or_else(|| {
        hechos.push((modelo.clave, hornear(modelo)));
        hechos.len() - 1
    });
    let m = &mut hechos[i].1;
    m.reset_all_poses();
    f(m);
}

fn lee(raiz: &ModelPart, ruta: &[&str]) -> PartPose {
    ruta.iter().try_fold(raiz, |p, n| p.get_child(n)).map(ModelPart::store_pose).unwrap_or_default()
}
fn pieza(raiz: &mut ModelPart, ruta: &[&str], f: impl FnOnce(&mut ModelPart)) {
    if let Some(p) = ruta.iter().try_fold(raiz, |p, n| p.get_child_mut(n)) {
        f(p);
    }
}

impl EntityRenderer for &'static Dibujo {
    fn submit(&self, e: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(l) = e.living else { return Ok(()) };
        let visto = VISTOS.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|v| v.get(&e.id).cloned());
        let (nombre, trofeo) = visto.unwrap_or_default();
        let nombre = nombre.rsplit(':').next().unwrap_or_default();
        let Some(v) = self.variantes.iter().find(|v| v.nombre == nombre).or_else(|| self.variantes.first()) else { return Ok(()) };
        let mut banderas = v.banderas;
        marcar(&mut banderas, trofeo);
        let tinte = if l.has_red_overlay { 0xFF_8080 } else { 0xFF_FFFF };
        draw.push();
        draw.scale([l.scale; 3]);
        // `setupRotations` de Minecraft: el giro del cuerpo y la caída al morir.
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - l.body_rot, [0.0; 3]);
        if l.death_time > 0.0 {
            let t = ((l.death_time - 1.0) / 20.0 * 1.6).max(0.0).sqrt().min(1.0);
            draw.rotate_about([0.0, 0.0, 1.0], t * 90.0, [0.0; 3]);
        } else if l.is_upside_down {
            draw.translate([0.0, e.size[1] + 0.1, 0.0]);
            draw.rotate_about([0.0, 0.0, 1.0], 180.0, [0.0; 3]);
        }
        (self.gira)(draw, &l, e.age, e.partial, &banderas);
        draw.scale([-1.0, -1.0, 1.0]);
        (self.talla)(draw, &l, e.age, e.partial, &banderas);
        draw.translate([0.0, -1.501, 0.0]);
        dibujar_horneado(self.modelo, |m| {
            (self.anima)(m, &l, e.age, e.partial, &banderas);
            draw.model_part(m, v.textura, tinte);
            if let Some(brillo) = v.brillo {
                let luz = draw.light();
                draw.set_light(0xF0_00F0);
                draw.model_part(m, brillo, 0xFF_FFFF);
                draw.set_light(luz);
            }
        });
        draw.pop();
        Ok(())
    }
}

/// Lo que hace cada controlador de una criatura: animación, desde cuándo (ticks de edad), velocidad y bucle.
#[derive(Clone, Copy)]
struct Mando {
    anim: Option<usize>,
    desde: f32,
    vel: f32,
    bucle: u8,
}
const PARADO: Mando = Mando { anim: None, desde: 0.0, vel: 1.0, bucle: 0 };
#[derive(Default)]
struct Animando {
    mandos: Vec<Mando>,
    golpes: u32,
    golpe_hasta: f32,
}
static ANIMANDO: Mutex<Option<HashMap<u32, Animando>>> = Mutex::new(None);
/// Golpes que da cada criatura: en el cliente el dibujo no sabe cuándo pega, así que se cuenta en el servidor y se le manda.
static GOLPES: OnceLock<AttachmentKey<u32>> = OnceLock::new();
static PEGARON: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static VISTO_GOLPE: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn escribe_golpes(v: &u32) -> Compound {
    let mut c = Compound::new();
    c.insert("Golpes".into(), Tag::Int(*v as i32));
    c
}
fn guarda_golpes(v: &u32, _: &CodecContext) -> Result<Option<Compound>, mod_api::AttachmentError> {
    Ok(Some(escribe_golpes(v)))
}
fn manda_golpes(v: &u32, _: &CodecContext, _: bool) -> Result<Option<Compound>, mod_api::AttachmentError> {
    Ok(Some(escribe_golpes(v)))
}
fn abre_golpes(c: &Compound, _: &CodecContext) -> Result<u32, mod_api::AttachmentError> {
    Ok(match c.get(&"Golpes".into()) {
        Some(Tag::Int(n)) => *n as u32,
        _ => 0,
    })
}
#[allow(dead_code)]
pub fn preparar(r: &mut dyn Registrar) {
    let tipo = AttachmentDescriptor::new("modelo:golpes", u32::default)
        .serialize(AttachmentCodec::new(guarda_golpes, abre_golpes))
        .sync(AttachmentSyncCodec::new(manda_golpes, abre_golpes));
    if let Ok(k) = r.register_attachment_type(tipo) {
        let _ = GOLPES.set(k);
    }
}
#[allow(dead_code)]
pub fn golpe(quien: i32) {
    let mut p = PEGARON.lock().unwrap_or_else(PoisonError::into_inner);
    if quien >= 0 && p.len() < 256 {
        p.push(quien);
    }
}
#[allow(dead_code)]
pub fn latido(host: mod_api::HostSide<'_>, id: u32) {
    let Some(k) = GOLPES.get() else { return };
    match host {
        mod_api::HostSide::Server(s) => {
            let mut p = PEGARON.lock().unwrap_or_else(PoisonError::into_inner);
            let antes = p.len();
            p.retain(|&q| q as u32 != id);
            if p.len() != antes {
                let n = k.get(s, Holder::Entity(id), |v| *v).unwrap_or(0);
                let _ = k.set(s, Holder::Entity(id), n.wrapping_add(1));
            }
        }
        mod_api::HostSide::Client(c) => {
            if let Ok(n) = k.get(c, Holder::Entity(id), |v| *v) {
                VISTO_GOLPE.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(HashMap::new).insert(id, n);
            }
        }
    }
}

fn curva(c: u8, t: f32) -> f32 {
    use std::f32::consts::PI;
    if c < 3 {
        return if c == 1 { 0.0 } else { t };
    }
    let base = |x: f32| match (c - 3) / 3 {
        0 => 1.0 - (x * PI / 2.0).cos(),
        1 => x * x,
        2 => x * x * x,
        3 => x.powi(4),
        4 => x.powi(5),
        5 => 2f32.powf(10.0 * (x - 1.0)),
        6 => 1.0 - (1.0 - x * x).max(0.0).sqrt(),
        7 => x * x * (2.70158 * x - 1.70158),
        8 => 1.0 - (x * PI / 2.0).cos().powi(3) * (x * PI).cos(),
        _ => {
            let n = 0.5f32;
            let a = (121.0 / 16.0) * x * x;
            let b = (121.0 / 4.0) * n * (x - 6.0 / 11.0).powi(2) + 1.0 - n;
            let d = 121.0 * n * n * (x - 9.0 / 11.0).powi(2) + 1.0 - n * n;
            let e = 484.0 * n * n * n * (x - 10.5 / 11.0).powi(2) + 1.0 - n * n * n;
            a.min(b).min(d.min(e))
        }
    };
    match (c - 3) % 3 {
        0 => base(t),
        1 => 1.0 - base(1.0 - t),
        _ if t < 0.5 => base(t * 2.0) / 2.0,
        _ => 1.0 - base((1.0 - t) * 2.0) / 2.0,
    }
}

/// El valor de un canal en el segundo `t`, como GeckoLib: cada clave acaba el tramo que empieza en la anterior.
fn en(claves: &[Clave], t: f32) -> [f32; 3] {
    let v = |i: usize, e: usize| match claves[i].v[e] {
        V::K(x) => x,
        V::F(f) => f(t),
    };
    let ult = claves.len() - 1;
    let i = claves.iter().position(|k| t < k.t).unwrap_or(ult);
    let fin = &claves[i];
    let antes = i.saturating_sub(1);
    let inicio = if i == 0 { 0.0 } else { claves[antes].t };
    let largo = fin.t - inicio;
    let d = if largo > 0.0 { ((t - inicio) / largo).clamp(0.0, 1.0) } else { 1.0 };
    std::array::from_fn(|e| {
        let (a, b) = (v(antes, e), v(i, e));
        if d >= 1.0 {
            return b;
        }
        if fin.curva == 2 {
            let p0 = if i < 2 { a } else { v(i - 2, e) };
            let p3 = if i >= ult { b } else { v(i + 1, e) };
            return 0.5 * (2.0 * a + (b - p0) * d + (2.0 * p0 - 5.0 * a + 4.0 * b - p3) * d * d + (3.0 * a - p0 - 3.0 * b + p3) * d * d * d);
        }
        // `step` con argumento: en tantos escalones.
        let f = match fin.arg {
            Some(n) if fin.curva == 1 && n >= 2.0 => (d * n).floor() / n,
            _ => curva(fin.curva, d),
        };
        a + (b - a) * f
    })
}

fn ruta(m: &Modelo, mut i: usize) -> Vec<&'static str> {
    let mut r = Vec::new();
    while i > 0 {
        r.push(m.piezas[i].1);
        i = m.piezas[i].0;
    }
    r.reverse();
    r
}

/// Decide qué toca en cada controlador y deja las piezas como manda su animación.
fn mover(g: &Gecko, raiz: &mut ModelPart, id: u32, edad: f32, l: &LivingRenderState) {
    let golpes = VISTO_GOLPE.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|v| v.get(&id).copied()).unwrap_or(0);
    let mut todos = ANIMANDO.lock().unwrap_or_else(PoisonError::into_inner);
    let todos = todos.get_or_insert_with(HashMap::new);
    if todos.len() > 2048 {
        todos.clear();
    }
    let a = todos.entry(id).or_insert_with(|| Animando { golpes, ..Animando::default() });
    a.mandos.resize(g.control.len(), PARADO);
    if golpes != a.golpes {
        a.golpes = golpes;
        a.golpe_hasta = edad + 6.0; // lo que dura el brazo de Minecraft
    }
    let fijas = u8::from(l.walk_animation_speed.abs() > 0.015)
        | u8::from(l.is_in_water) << 1
        | u8::from(edad < a.golpe_hasta) << 2
        | u8::from(l.is_baby) << 3;
    for (mando, reglas) in a.mandos.iter_mut().zip(g.control) {
        let seg = (edad - mando.desde) / 20.0 * mando.vel;
        let acabado = mando.anim.is_none_or(|i| mando.bucle == 0 && seg >= g.anims[i].largo);
        let ahora = fijas | u8::from(acabado) << 4;
        let caben = |r: &&Regla| ahora & r.si == r.si && ahora & r.no == 0;
        // Varias que caben a la vez son las que el mod sortea: una por golpe y criatura.
        let n = reglas.iter().filter(caben).count() as u32;
        let Some(r) = reglas.iter().filter(caben).nth(golpes.wrapping_add(id).checked_rem(n).unwrap_or(0) as usize) else { continue };
        if let Some(v) = r.vel {
            mando.vel = v;
        }
        match r.que {
            1 => mando.anim = None,
            2 => {
                let misma = mando.anim == Some(r.anim);
                if (!misma && (n < 2 || acabado || mando.bucle != 0)) || (r.reinicia && acabado) {
                    (mando.anim, mando.desde, mando.bucle) = (Some(r.anim), edad, r.bucle.unwrap_or(g.anims[r.anim].bucle));
                }
            }
            _ => {}
        }
    }
    for mando in &a.mandos {
        let Some(i) = mando.anim else { continue };
        let anim = &g.anims[i];
        let mut t = ((edad - mando.desde) / 20.0 * mando.vel).max(0.0);
        if anim.largo > 0.0 && t >= anim.largo {
            match mando.bucle {
                0 => continue,
                1 => t %= anim.largo,
                _ => t = anim.largo,
            }
        }
        for &(p, que, claves) in anim.canales {
            if claves.is_empty() {
                continue;
            }
            let [x, y, z] = en(claves, t);
            let b = g.modelo.piezas[p].2;
            pieza(raiz, &ruta(g.modelo, p), |m| match que {
                0 => (m.x_rot, m.y_rot, m.z_rot) = (b[3] + x.to_radians(), b[4] + y.to_radians(), b[5] + z.to_radians()),
                1 => (m.x, m.y, m.z) = (b[0] + x, b[1] - y, b[2] + z),
                _ => (m.x_scale, m.y_scale, m.z_scale) = (x, y, z),
            });
        }
    }
}

/// Las caras con UV propio de cada una (la caja de Minecraft no sabe hacerlas), colgadas de su pieza.
fn caras(g: &Gecko, raiz: &ModelPart, draw: &mut dyn BlockEntityDrawContext, sprite: &str, tinte: u32) {
    for &(p, esquinas, uv) in g.caras {
        let camino = ruta(g.modelo, p);
        draw.push();
        for n in 1..=camino.len() {
            let q = lee(raiz, &camino[..n]);
            draw.translate([q.x / 16.0, q.y / 16.0, q.z / 16.0]);
            for (eje, giro) in [([0.0, 0.0, 1.0], q.z_rot), ([0.0, 1.0, 0.0], q.y_rot), ([1.0, 0.0, 0.0], q.x_rot)] {
                draw.rotate_about(eje, giro.to_degrees(), [0.0; 3]);
            }
            draw.scale([q.x_scale, q.y_scale, q.z_scale]);
        }
        draw.quad(sprite, esquinas.map(|c| c.map(|x| x / 16.0)), uv, tinte);
        draw.pop();
    }
}

impl EntityRenderer for &'static Gecko {
    fn submit(&self, e: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(l) = e.living else { return Ok(()) };
        let tinte = if l.has_red_overlay { 0xFF_8080 } else { 0xFF_FFFF };
        draw.push();
        draw.scale([l.scale * if l.is_baby { self.talla_cria } else { self.talla }; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - l.body_rot, [0.0; 3]);
        if l.death_time > 0.0 {
            let t = ((l.death_time - 1.0) / 20.0 * 1.6).max(0.0).sqrt().min(1.0);
            draw.rotate_about([0.0, 0.0, 1.0], t * 90.0, [0.0; 3]);
        }
        draw.scale([-1.0, -1.0, 1.0]);
        draw.translate([0.0, -1.501, 0.0]);
        dibujar_horneado(self.modelo, |m| {
            mover(self, m, e.id, e.age, &l);
            draw.model_part(m, self.textura, tinte);
            caras(self, m, draw, self.textura, tinte);
            if let Some(brillo) = self.brillo {
                let luz = draw.light();
                draw.set_light(0xF0_00F0);
                draw.model_part(m, brillo, 0xFF_FFFF);
                caras(self, m, draw, brillo, 0xFF_FFFF);
                draw.set_light(luz);
            }
        });
        draw.pop();
        Ok(())
    }
}

pub fn registrar(dibujos: &mut dyn EntityRenderers) {
    for d in DIBUJOS {
        dibujos.register(d.tipo.into(), Arc::new(d));
    }
    for g in GECKOS {
        dibujos.register(g.tipo.into(), Arc::new(g));
    }
}
