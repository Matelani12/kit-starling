#!/usr/bin/env python3
"""gecko.py CONVERTIDO ASSETS_ORIGINALES [PORT]: compara en números las criaturas de GeckoLib convertidas.

1. Cada esquina de cada cubo en reposo, contra la cuenta del lector de GeckoLib de Starling (extras/libraries/geckolib:
   loading/geometry.rs y renderer.rs) y, si se da, contra las mallas de una versión hecha a mano (PORT/more.../src/models.rs).
2. Los canales en 5 momentos de cada animación: se compila la interpolación que lleva el mod (modelo.rs + modelo_datos.rs) y
   se compara con la de GeckoLib sobre el JSON original y con los JSON de animación de la versión hecha a mano.
No necesita el juego (sí rustc)."""
import json, math, pathlib, re, subprocess, sys, tempfile
conv, assets = map(pathlib.Path, sys.argv[1:3]); port = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
rs = (conv/"carry/src/modelo_datos.rs").read_text(); lib = (conv/"carry/src/modelo.rs").read_text()
D = math.pi / 180

def mul(a, b): return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]
def T(x, y, z): return [[1, 0, 0, x], [0, 1, 0, y], [0, 0, 1, z], [0, 0, 0, 1]]
def Rz(a, b, c):
    ca, sa, cb, sb, cc, sc = math.cos(a), math.sin(a), math.cos(b), math.sin(b), math.cos(c), math.sin(c)
    X = [[1, 0, 0, 0], [0, ca, -sa, 0], [0, sa, ca, 0], [0, 0, 0, 1]]
    Y = [[cb, 0, sb, 0], [0, 1, 0, 0], [-sb, 0, cb, 0], [0, 0, 0, 1]]
    Z = [[cc, -sc, 0, 0], [sc, cc, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]
    return mul(Z, mul(Y, X))
I = T(0, 0, 0)
def pt(m, p): return tuple(sum(m[i][j] * v for j, v in enumerate((*p, 1))) for i in range(3))
def caja(m, o, s, g): return [pt(m, (o[0] + (s[0] + g if i else -g), o[1] + (s[1] + g if j else -g), o[2] + (s[2] + g if k else -g))) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
nums = lambda t: [float(x) for x in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", t)]

def de_rust(nombre):
    """{hueso: esquinas} de un `static Modelo` generado."""
    cuerpo = re.search(rf"static {nombre}: Modelo = .*?piezas: &\[\n(.*?)\n\]}};", rs, re.S)[1]
    marcos, huesos = [], {}
    for linea in cuerpo.split("\n"):
        madre, nom, pose, cubos = re.match(r'\s*\((\d+), "(.*?)", \[(.*?)\], &\[(.*)\]\),', linea).groups()
        p = nums(pose); m = mul(T(*p[:3]), Rz(*p[3:6])); m = mul(marcos[int(madre)][0], m) if marcos else m
        hueso = marcos[int(madre)][1] if re.search(r"_r\d+$", nom) else nom
        marcos.append((m, hueso))
        for _u, _v, _e, c in re.findall(r"\((-?\d+), (-?\d+), (true|false), \[(.*?)\]\)", cubos):
            x = nums(c); huesos.setdefault(hueso, []).extend(caja(m, x[:3], x[3:6], x[6]))
    return huesos

def de_geckolib(j):
    g = j["minecraft:geometry"][0]; b = {x["name"]: x for x in g["bones"]}; fuera = {}
    def vuelta(pivote, rot):
        p = (-pivote[0], pivote[1], pivote[2])
        return mul(T(*p), mul(Rz(-rot[0] * D, -rot[1] * D, rot[2] * D), T(*(-v for v in p))))
    def marco(n):
        x = b[n]; m = vuelta(x.get("pivot", [0, 0, 0]), x.get("rotation", [0, 0, 0]))
        return mul(marco(x["parent"]), m) if x.get("parent") in b else m
    for n, x in b.items():
        for c in x.get("cubes", []):
            m = marco(n)
            if "rotation" in c: m = mul(m, vuelta(c.get("pivot", [0, 0, 0]), c["rotation"]))
            o, s = c["origin"], c["size"]
            for q in caja(m, (-(o[0] + s[0]), o[1], o[2]), s, c.get("inflate", x.get("inflate", 0))):
                fuera.setdefault(n, []).append((-q[0], 24 - q[1], q[2]))   # al marco de un modelo de Minecraft
    return fuera

def de_port(nombre):
    t = (port/"more_crustacean/src/models.rs").read_text()
    cuerpo = re.search(rf"pub fn {nombre}\(\) -> LayerDefinition \{{(.*?)\n\}}", t, re.S)
    if not cuerpo: return None
    marcos, huesos = {"root": (I, "")}, {}
    for s in re.sub(r"\s+", "", cuerpo[1]).split(";"):
        q = re.search(r'(?:let(\w+)=)?mesh\.add_or_replace_child\((\w+),"(.*?)",(.*?),?PartPose::offset_and_rotation\((.*)\),?\)$', s)
        if not q: continue
        var, madre, nom, cubos, pose = q.groups(); p = nums(pose)
        m = mul(marcos[madre][0], mul(T(*p[:3]), Rz(*(x * D for x in p[3:6])))); hueso = marcos[madre][1] if re.search(r"_r\d+$", nom) else nom
        if var: marcos[var] = (m, hueso)
        for c in cubos.split(".tex_offs(")[1:]:
            a = re.search(r"add_box\w*\(\[(.*?)\],\[(.*?)\](.*)", c)
            g = re.search(r"CubeDeformation::new\((.*?)\)", a[3])
            huesos.setdefault(hueso, []).extend(caja(m, nums(a[1]), nums(a[2]), float(g[1]) if g else 0))
    return huesos

def aparte(a, b):
    """La mayor distancia de una esquina a la más cercana del otro lado, y cuántas esquinas."""
    if set(a) != set(b): return float("inf"), 0
    peor = max(min(math.dist(p, q) for q in y[h]) for x, y in ((a, b), (b, a)) for h in x for p in x[h])
    return peor, sum(map(len, a.values()))

criaturas = re.findall(r'Gecko \{ tipo: "(.*?)", modelo: &(\w+), textura: "(.*?)",.*?anims: (\w+)_ANIM', rs)
info = {c["tipo"]: c for c in json.loads((conv/"gecko.json").read_text())["criaturas"]}
mal = 0; consultas = []
for tipo, modelo, textura, g in criaturas:
    corto = tipo.split(":")[1]; j = json.loads((assets/f"geo/{corto}.geo.json").read_text())
    mio = de_rust(modelo); a, n = aparte(mio, de_geckolib(j)); fila = f"{corto}: {n} esquinas, GeckoLib {a:.5f} px"
    mal += a > 0.01
    if port and (p := de_port(corto)) is not None:
        b, _ = aparte(mio, p); fila += f", a mano {b:.5f} px"; mal += b > 0.01
    print(fila)
    anims = json.loads((assets/f"animations/{corto}.animation.json").read_text())["animations"]
    huesos = [m[1] for m in re.findall(r'\s*\((\d+), "(.*?)", \[', re.search(rf"static {modelo}: Modelo = (.*?)\n\]}};", rs, re.S)[1])]
    for i, nom in enumerate(info[tipo]["animaciones"]):
        largo = float(anims[nom].get("animation_length", 1))
        for f in (0.07, 0.23, 0.5, 0.71, 0.93): consultas.append((g, i, nom, corto, huesos, round(f * largo, 4)))

# ── Animaciones: la interpolación del mod, compilada ──
ini = lib.index("#[allow(dead_code)]\nenum V"); tipos = lib[ini:lib.index("/// Bucle: 0")] + lib[lib.index("/// Bucle: 0"):lib.index("/// Condiciones que han")]
fns = lib[lib.index("fn curva("):lib.index("fn ruta(")]
tablas = "".join(re.findall(r"^static G\d+_ANIM: .*?^\];\n", rs, re.S | re.M))
llamadas = "".join(f"    for (n, (p, q, c)) in {g}_ANIM[{i}].canales.iter().enumerate() {{ let v = en(c, {t!r}); println!(\"{k} {{}} {{}} {{}} {{}} {{}} {{}}\", n, p, q, v[0], v[1], v[2]); }}\n"
    for k, (g, i, _n, _c, _h, t) in enumerate(consultas))
with tempfile.TemporaryDirectory() as d:
    d = pathlib.Path(d); (d/"m.rs").write_text("#![allow(unused)]\n" + tipos + tablas + fns + "fn main() {\n" + llamadas + "}\n")
    subprocess.run(["rustc", "--edition", "2021", "-o", d/"m", d/"m.rs"], check=True)
    salida = subprocess.run([d/"m"], capture_output=True, text=True, check=True).stdout.split("\n")
mio = {}
for l in salida:
    if l: k, n, p, q, *v = l.split(); mio.setdefault((int(k), int(p), int(q)), [float(x) for x in v])

def cr(p0, p1, p2, p3, d): return 0.5 * (2 * p1 + (p2 - p0) * d + (2 * p0 - 5 * p1 + 4 * p2 - p3) * d * d + (3 * p1 - p0 - 3 * p2 + p3) * d ** 3)
def vec(v):
    if isinstance(v, dict): v = v.get("post", v.get("vector", v.get("pre")))
    if isinstance(v, dict): v = v["vector"]
    return v if isinstance(v, list) else [v] * 3
EASE = {"easeinsine": lambda x: 1 - math.cos(x * math.pi / 2), "easeoutsine": lambda x: math.sin(x * math.pi / 2), "easeinquart": lambda x: x ** 4,
        "easeinelastic": lambda x: 1 - math.cos(x * math.pi / 2) ** 3 * math.cos(x * math.pi), "easeoutback": lambda x: 1 - (1 - x) ** 2 * (2.70158 * (1 - x) - 1.70158)}
def original(canal, t):
    if not isinstance(canal, dict) or set(canal) & {"vector", "pre", "post"}: return vec(canal)
    k = []
    for a, v in sorted(canal.items(), key=lambda x: float(x[0])):
        c = str(v.get("lerp_mode", v.get("easing", "linear"))).lower() if isinstance(v, dict) else "linear"
        if isinstance(v, dict) and "pre" in v and "post" in v:   # GeckoLib las separa en dos claves
            k += [(float(a) - 1e-4, vec(v["pre"]), c), (float(a) + 1e-4, vec(v["post"]), c)]
        else: k.append((float(a), vec(v), c))
    i = next((i for i, x in enumerate(k) if t < x[0]), len(k) - 1); a = max(i - 1, 0); ini = k[a][0] if i else 0
    d = min(max((t - ini) / (k[i][0] - ini), 0), 1) if k[i][0] > ini else 1
    out = []
    for e in range(3):
        p1, p2 = k[a][1][e], k[i][1][e]
        if d >= 1: out.append(p2); continue
        if k[i][2] == "catmullrom": out.append(cr(k[i - 2][1][e] if i >= 2 else p1, p1, p2, k[i + 1][1][e] if i + 1 < len(k) else p2, d))
        else: out.append(p1 + (p2 - p1) * EASE.get(k[i][2], lambda x: x)(d))
    return out
def a_mano(canal, t):
    k = canal["keyframes"]; i = next((i for i, x in enumerate(k) if t <= x["timestamp"]), len(k))
    a = max(i - 1, 0); b = min(a + 1, len(k) - 1)
    d = min(max((t - k[a]["timestamp"]) / (k[b]["timestamp"] - k[a]["timestamp"]), 0), 1) if b != a else 0
    v = lambda j, e: k[max(0, min(j, len(k) - 1))]["target"][e]
    if k[b]["interpolation"].endswith("catmullrom"): return [cr(v(a - 1, e), v(a, e), v(b, e), v(b + 1, e), d) for e in range(3)]
    return [v(a, e) + (v(b, e) - v(a, e)) * d for e in range(3)]

peor = {"GeckoLib": 0.0, "a mano": 0.0}; n = {"GeckoLib": 0, "a mano": 0}; donde = {}
QUE = ("rotation", "position", "scale")
for k, (g, i, nom, corto, huesos, t) in enumerate(consultas):
    j = json.loads((assets/f"animations/{corto}.animation.json").read_text())["animations"][nom]
    h = port and port/f"more_crustacean/src/assets/more_crustacean/neoforge/animations/entity/{corto}/{nom.split('.')[-1]}.json"
    if port and not h.is_file(): h = next(iter(port.rglob(f"neoforge/animations/entity/{corto}/{nom.split('.')[-1]}.json")), None)
    h = h and json.loads(h.read_text())
    for p, pieza in enumerate(huesos):
        for q, que in enumerate(QUE):
            if que not in j["bones"].get(pieza, {}): continue
            v = mio.get((k, p, q))
            if v is None: donde[f"{corto} {nom} {pieza}.{que}: falta"] = 1; continue
            otros = {"GeckoLib": original(j["bones"][pieza][que], t)}
            # La hecha a mano no lleva curvas «ease» ni saltos: ahí no se compara con ella.
            simple = not re.search(r'"easing"|"pre"', json.dumps(j["bones"][pieza][que]))
            if h and simple:
                c = next((c for c in h["animations"] if c["bone"] == pieza and c["target"] == f"minecraft:{que}"), None)
                if c: otros["a mano"] = a_mano(c, t)
            for quien, o in otros.items():
                e = max(abs(float(a) - b) for a, b in zip(v, o)); n[quien] += 1
                if e > peor[quien]: peor[quien] = e
                if e > 0.05: donde.setdefault(f"{quien}: {corto} {nom} {pieza}.{que} t={t} {v} != {[round(x, 3) for x in o]}", 1)
print(f"canales×momentos: {n}; mayor diferencia: {', '.join(f'{a} {b:.4f}' for a, b in peor.items())}; fuera de 0.05: {len(donde)}")
print("\n".join(list(donde)[:8]))
print("MAL" if mal else "esquinas iguales", f"({len(criaturas)} criaturas)")
