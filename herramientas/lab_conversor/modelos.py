#!/usr/bin/env python3
"""modelos.py SALIDA MOD.jar [rustc] : comprueba lo que sacó herramientas/jar/modelos.py contra el código del mod.

1. Cubos y posturas de `modelo_datos.rs` contra los números de `create…Layer`, leídos en orden con `javap`.
2. Las cuentas en Rust (compiladas aparte, con piezas de mentira) contra el código original ejecutado en papel, en 5 instantes."""
import json, math, pathlib, re, subprocess, sys, tempfile, os
aqui = pathlib.Path(__file__).resolve()
JAR_DIR = next(p for p in (aqui.parent.parent/"jar", pathlib.Path("/home/user/kit-starling/herramientas/jar")) if (p/"modelos.py").is_file())
sys.path.insert(0, str(JAR_DIR))
import modelos as M
from papel import Cosa, Obj
from registro import Registro

salida, jar = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]); rustc = sys.argv[3] if len(sys.argv) > 3 else "rustc"
datos = (salida/"piezas/modelos.json").read_text(); datos = json.loads(datos)["archivos"]["modelo_datos.rs"]
mod, criaturas, modelos, _ = M.todo(jar, salida)
fallos = []

# ── 1. cubos ──
def de_javap(clase, metodo):
    env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
    t = subprocess.run(["javap", "-p", "-c", "-constants", "-cp", str(jar), clase.replace("/", ".")], capture_output=True, text=True, env=env).stdout
    t = t[t.index(f" {metodo}();"):]; t = t[:t.index("areturn")]
    pila, cubos, posturas, uv, espejo = [], [], [], (0, 0), False
    for l in t.split("\n")[2:]:
        op, _, r = re.sub(r"^\s*\d+: ", "", l).partition(" "); c = r.split("//")[-1].strip()
        if op.startswith("fconst"): pila.append(float(op[-1]))
        elif op.startswith("iconst"): pila.append(int(op.split("_")[1].replace("m", "-")))
        elif op in ("bipush", "sipush"): pila.append(int(r.split()[0]))
        elif op.startswith("ldc") and c.startswith("float"): pila.append(float(c[6:].rstrip("f")))
        elif op.startswith("ldc") and c.startswith("int"): pila.append(int(c[4:]))
        elif "CubeDeformation.\"<init>\"" in c: n = c[c.index("(") + 1:c.index(")")].count("F"); g = pila[-n:]; del pila[-n:]; pila.append(("g", g * 3 if n == 1 else g))
        elif "texOffs:" in c: uv = (pila[-2], pila[-1]); pila = []
        elif ".mirror:()" in c: espejo = True
        elif ".mirror:(Z)" in c: espejo = bool(pila.pop())
        elif "CubeListBuilder.create" in c: uv, espejo = (0, 0), False
        elif "addBox:" in c:
            g = [0.0] * 3
            if pila and isinstance(pila[-1], tuple): g = pila.pop()[1]
            cubos.append((uv[0], uv[1], espejo, *pila[-6:], *g)); pila = []
        elif "PartPose.offsetAndRotation" in c: posturas.append(pila[-6:]); pila = []
        elif "PartPose.offset:" in c: posturas.append(pila[-3:] + [0.0] * 3); pila = []
        elif "PartPose.rotation" in c: posturas.append([0.0] * 3 + pila[-3:]); pila = []
        elif "PartPose.ZERO" in c: posturas.append([0.0] * 6)
    return cubos, posturas

def de_rust(nombre):
    t = re.search(rf"static {nombre}: Modelo = .*?\n(.*?)\n\]}};", datos, re.S)[1]
    cubos, posturas, nombres = [], [], []
    for l in t.split("\n")[1:]:
        m = re.match(r'\s*\(\d+, "([^"]*)", \[([^\]]*)\], &\[(.*)\]\),', l); nombres.append(m[1]); posturas.append([float(x) for x in m[2].split(",")][:6])
        for u, v, e, f in re.findall(r"\((-?\d+), (-?\d+), (true|false), \[([^\]]*)\]\)", m[3]): cubos.append((int(u), int(v), e == "true", *(float(x) for x in f.split(","))))
    return cubos, posturas, nombres

igual = lambda a, b: len(a) == len(b) and all(abs(x - y) < 2e-4 for x, y in zip(a, b))
total_c = total_p = 0
for clase, m in modelos.items():
    jc, jp = de_javap(*m["capa"][:2]); rc, rp, _ = de_rust(m["nombre"].upper())
    # El orden de las piezas puede cambiar (árbol contra orden de alta): se comparan como conjuntos ordenados.
    if not igual(sum(map(list, sorted(jc)), []), sum(map(list, sorted(rc)), [])): fallos.append(f"cubos {clase}: {len(jc)} contra {len(rc)}")
    if not igual(sum(sorted(jp), []), sum(sorted(rp), [])): fallos.append(f"posturas {clase}: {len(jp)} contra {len(rp)}")
    total_c += len(jc); total_p += len(jp)
print(f"cubos: {total_c} y posturas: {total_p} en {len(modelos)} modelos")

# ── 2. cuentas ──
PART = ("x", "y", "z", "xRot", "yRot", "zRot")
class Original(Registro):
    def __init__(s): super().__init__(mod.P, mod.B); s.ops = []; s.fuera = s.responde
    def responde(s, pp, k, n, d, yo, a):
        u = k.rsplit("/", 1)[-1]
        if yo is not None and isinstance(yo, Cosa) and yo.que == "lambda": return s.lam(yo, *a)
        if u == "Mth" and n in ("sin", "cos"): return getattr(math, n)(a[0])
        if u == "ModelPart" and n == "getChild": return yo.campos["hijos"][a[0]]
        if u == "Axis" and n in ("rotationDegrees", "rotation"): return (yo.que.rsplit(".", 1)[-1], a[0] if n == "rotationDegrees" else math.degrees(a[0]))
        if u == "PoseStack" and n in ("translate", "scale"): s.ops.append((n, [float(x) for x in a])); return None
        if u == "PoseStack" and n in ("mulPose", "rotate"): s.ops.append(("rot", [*map(float, M.EJES[a[0][0]]), float(a[0][1])])); return None
        return NotImplemented

def arbol(piezas):
    objs = []
    for i, (madre, nom, pose, _) in enumerate(piezas):
        o = Obj("net/minecraft/client/model/geom/ModelPart"); o.campos = dict(zip(PART, pose[:6])) | {"hijos": {}}; objs.append(o)
        if i: objs[madre].campos["hijos"][nom] = o
    return objs

def original(c, m, caso, con):
    pp = Original(); objs = arbol(m["piezas"]); clase = c["modelo"]
    modelo = Obj(clase); pp.llama(clase, "<init>", "(Lnet/minecraft/client/model/geom/ModelPart;)V", modelo, (objs[0],))
    estado = Obj(con); estado.campos = dict(caso)
    q = next((k, n, d) for k in mod.linea(clase) for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items() if n == "setupAnim" and t and "Object;)" not in d)
    pp.corre(q, modelo, (estado,), 0)
    r = Obj(c["dibujo"]); pila = Obj("com/mojang/blaze3d/vertex/PoseStack")
    for nombre, n in (("setupRotations", 4), ("scale", 2)):
        for k in mod.linea(c["dibujo"]):
            q = next(((k, x, d) for (x, d), t in mod.P.get(k, {}).get("metodos", {}).items() if x == nombre and t and len(M.tipos(d)) == n and "checkcast" not in t), None)
            if q: break
        if nombre == "setupRotations": pp.ops.append(("-", []))
        else: pp.ops.append(("=", []))
        if q: pp.corre(q, r, (estado, pila) if n == 2 else (estado, pila, caso["bodyRot"], 1.0), 0)
    partes = [[float(o.campos[k]) for k in PART] for o in objs]
    return partes, pp.ops

def rutas(piezas):
    r = []
    for i, (madre, nom, _, _) in enumerate(piezas): r.append([] if not i else r[madre] + [nom])
    return r

usadas = re.findall(r"pub (\w+): bool", datos)
funciones = datos[datos.index("\nfn anim_"):datos.index("static DIBUJOS")]
banderas = datos[datos.index("#[derive"):datos.index("static ")]
rs = """#![allow(unused, clippy::all)]
use std::collections::BTreeMap;
""" + banderas + """
#[derive(Clone, Default)] pub struct ModelPart { x: f32, y: f32, z: f32, x_rot: f32, y_rot: f32, z_rot: f32, x_scale: f32, y_scale: f32, z_scale: f32, visible: bool, hijos: BTreeMap<String, ModelPart> }
pub struct LivingRenderState { walk_animation_pos: f32, walk_animation_speed: f32, y_rot: f32, x_rot: f32, body_rot: f32, death_time: f32, scale: f32, age_scale: f32, is_baby: bool, is_in_water: bool, is_upside_down: bool }
pub trait BlockEntityDrawContext { fn translate(&mut self, by: [f32; 3]); fn scale(&mut self, by: [f32; 3]); fn rotate_about(&mut self, a: [f32; 3], g: f32, p: [f32; 3]); }
struct Apunta;
impl BlockEntityDrawContext for Apunta {
    fn translate(&mut self, b: [f32; 3]) { println!("O translate {} {} {}", b[0], b[1], b[2]) }
    fn scale(&mut self, b: [f32; 3]) { println!("O scale {} {} {}", b[0], b[1], b[2]) }
    fn rotate_about(&mut self, a: [f32; 3], g: f32, _: [f32; 3]) { println!("O rot {} {} {} {}", a[0], a[1], a[2], g) }
}
fn lee<'a>(m: &'a ModelPart, r: &[&str]) -> ModelPart { r.iter().fold(m, |p, n| &p.hijos[*n]).clone() }
fn pieza(m: &mut ModelPart, r: &[&str], f: impl FnOnce(&mut ModelPart)) { f(r.iter().fold(m, |p, n| p.hijos.get_mut(*n).unwrap())) }
""" + funciones + "fn main() {\n"
casos = []
for t in (0.0, 3.7, 11.25, 40.5, 123.0):
    for agua in (True, False):
        for tesoro in (False, True):
            casos.append({"ageInTicks": t, "isInWater": int(agua), "isTreasured": int(tesoro), "isTrophy": 0, "isNoFlip": 0, "hasImpulse": 0, "xRot": 10.0, "yRot": 5.0, "bodyRot": 30.0, "walkAnimationPos": 2.0, "walkAnimationSpeed": 0.5})
esperado = []
dibujos = re.findall(r'Dibujo \{ tipo: "[^":]+:([^"]+)", modelo: &(\w+), anima: (\w+), gira: (\w+), talla: (\w+)', datos)
for nombre, md, anima, gira, talla in dibujos:
    c = next(c for c in criaturas if c["corto"] == nombre); m = modelos[c["modelo"]]; rr = rutas(m["piezas"])
    con = re.search(r"getfield|", "") and (mod.P[c["modelo"]] and "net/minecraft/client/renderer/entity/state/LivingEntityRenderState")
    estado = next(d[d.index("(") + 2:d.index(";)")] for k in mod.linea(c["modelo"]) for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items() if n == "setupAnim" and "Object;)" not in d)
    for i, caso in enumerate(casos):
        rs += "{ let mut m = ModelPart::default();\n"
        for r, (_, _, p, _) in zip(rr[1:], m["piezas"][1:]):
            cam = "".join(f".hijos.entry({json.dumps(x)}.into()).or_default()" for x in r)
            rs += f"  {{ let p = m{cam}; " + " ".join(f"p.{k} = {float(v)!r};" for k, v in zip(("x", "y", "z", "x_rot", "y_rot", "z_rot"), p)) + " }\n"
        B = lambda x: "true" if x else "false"
        rs += f"  let l = LivingRenderState {{ walk_animation_pos: 2.0, walk_animation_speed: 0.5, y_rot: 5.0, x_rot: 10.0, body_rot: 30.0, death_time: 0.0, scale: 1.0, age_scale: 1.0, is_baby: false, is_in_water: {B(caso['isInWater'])}, is_upside_down: false }};\n"
        rs += "  let b = Banderas { " + ", ".join(f"{u}: {B(u == 'is_treasured' and caso['isTreasured'])}" for u in usadas) + " };\n"
        rs += f"  println!(\"C {nombre} {i}\"); {anima}(&mut m, &l, {caso['ageInTicks']!r}, 1.0, &b);\n"
        for r in rr[1:]: rs += f"  {{ let p = lee(&m, &{M.ruta(r)}); println!(\"P {{}} {{}} {{}} {{}} {{}} {{}}\", p.x, p.y, p.z, p.x_rot, p.y_rot, p.z_rot); }}\n"
        rs += f"  println!(\"O -\"); {gira}(&mut Apunta, &l, {caso['ageInTicks']!r}, 1.0, &b); println!(\"O =\"); {talla}(&mut Apunta, &l, {caso['ageInTicks']!r}, 1.0, &b); }}\n"
        partes, ops = original(c, m, caso, estado)
        esperado.append((nombre, i, partes[1:], ops))
rs += "}\n"
with tempfile.TemporaryDirectory() as tmp:
    pathlib.Path(tmp, "p.rs").write_text(rs)
    q = subprocess.run([rustc, "--edition", "2024", "-o", "p", "p.rs"], cwd=tmp, capture_output=True, text=True)
    if q.returncode: sys.exit(q.stderr[:2000])
    sale = subprocess.run([str(pathlib.Path(tmp, "p"))], capture_output=True, text=True).stdout
hay = []
for l in sale.splitlines():
    w = l.split()
    if w[0] == "C": hay.append([w[1], int(w[2]), [], []])
    elif w[0] == "P": hay[-1][2].append([float(x) for x in w[1:]])
    else: hay[-1][3].append((w[1], [float(x) for x in w[2:]]))
movidas, malos = set(), set()
for (n, i, partes, ops), (n2, i2, p2, o2) in zip(esperado, hay):
    if len(partes) != len(p2) or not all(igual(a, b) for a, b in zip(partes, p2)): malos.add(f"{n}: piezas en el caso {i}")
    if [x for x, _ in ops] != [x for x, _ in o2] or not all(igual(a, b) for (_, a), (_, b) in zip(ops, o2)): malos.add(f"{n}: giros/talla en el caso {i}: {ops} != {o2}")
    if any(abs(v) > 1e-3 for p, base in zip(partes, modelos[next(c for c in criaturas if c['corto'] == n)['modelo']]['piezas'][1:]) for v in (a - b for a, b in zip(p, base[2][:6]))): movidas.add(n)
fallos += sorted(malos)[:12]
print(f"cuentas: {len(dibujos)} criaturas × {len(casos)} casos; con piezas que se mueven: {len(movidas)}")
print("\n".join(fallos) if fallos else "TODO IGUAL")
sys.exit(bool(fallos))
