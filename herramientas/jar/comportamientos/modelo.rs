//! Las criaturas del mod con su modelo, textura y movimiento (datos y cuentas en `modelo_datos.rs`).
use mod_api::{BlockEntityDrawContext, CubeDeformation, CubeListBuilder, EntityRenderState, EntityRenderer, EntityRenderers,
    LayerDefinition, LivingRenderState, MeshDefinition, ModelPart, PartPose};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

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
        let mut hechos = HECHOS.lock().unwrap_or_else(PoisonError::into_inner);
        let i = hechos.iter().position(|(c, _)| *c == self.modelo.clave).unwrap_or_else(|| {
            hechos.push((self.modelo.clave, hornear(self.modelo)));
            hechos.len() - 1
        });
        let m = &mut hechos[i].1;
        m.reset_all_poses();
        (self.anima)(m, &l, e.age, e.partial, &banderas);
        draw.model_part(m, v.textura, tinte);
        if let Some(brillo) = v.brillo {
            let luz = draw.light();
            draw.set_light(0xF0_00F0);
            draw.model_part(m, brillo, 0xFF_FFFF);
            draw.set_light(luz);
        }
        draw.pop();
        Ok(())
    }
}

pub fn registrar(dibujos: &mut dyn EntityRenderers) {
    for d in DIBUJOS {
        dibujos.register(d.tipo.into(), Arc::new(d));
    }
}
