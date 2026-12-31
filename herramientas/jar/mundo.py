#!/usr/bin/env python3
"""mundo.py SALIDA MOD.jar: los minerales, plantas y criaturas que un mod pone en los biomas por código. En Fabric el
archivo dice cómo es la veta y el código en qué biomas sale (`BiomeModifications.addFeature`, `addSpawn`); Starling lee
eso mismo de archivos `neoforge/biome_modifier`, y aquí se escriben. Se lee con `javap`."""
import collections, json, os, pathlib, re, subprocess, sys, tempfile, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from reconocer import entero

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"; z = zipfile.ZipFile(jar)
env = {k: v for k, v in os.environ.items() if "JAVA" not in k}
FUERA = re.compile(r"(^|/)(compat|integration|datagen|jei|emi|rei)/")
def leer_clases(ns):
    ns = [n for n in ns if n in z.namelist()]
    if not ns: return ""
    with tempfile.TemporaryDirectory() as tmp:
        for i, n in enumerate(ns): (pathlib.Path(tmp)/f"{i}.class").write_bytes(z.read(n))
        return subprocess.run(["javap", "-p", "-c", *(f"{i}.class" for i in range(len(ns)))], capture_output=True, text=True, env=env, cwd=tmp).stdout
usan = [n for n in z.namelist() if n.endswith(".class") and not FUERA.search(n) and b"BiomeModifications" in z.read(n)]
if not usan: print("mundo: nada por código"); sys.exit()
textos = [leer_clases([n]) for n in usan]

# Un mod puede tener su propia función para darlos de alta (`overworld(clave)`): cada llamada se cuenta como si el cuerpo
# de esa función estuviera escrito allí, con lo que se le pasa en su sitio.
CARGA = re.compile(r"^\s*\d+: [ail]load(?:_|\s+)(\d+)\s*$")
def metodos(t): return re.split(r"\n\s*\n", t)
def nombre(m): x = re.search(r"^  [^\n(]*?([\w$]+)\(([^\n]*)\)[^\n]*;$", m, re.M); return x and x[1]
def cabecera(m): return next((l for l in m.split("\n") if re.search(r"\(.*;$", l)), "")
def con_huecos(m):   # da de alta algo que le pasan
    return "BiomeModifications." in m and re.search(r"\(\S", cabecera(m)) and any(CARGA.match(l) for l in m.split("\n"))
propias = {(n[:-6], nombre(m)): m for t, n in zip(textos, usan) for m in metodos(t) if nombre(m) and con_huecos(m)}
def ranuras(d, fija):   # en qué hueco va cada parámetro
    r, i = [], 0 if fija else 1
    for x in re.findall(r"\[*(?:L[^;]+;|[A-Z])", d): r.append(i); i += 2 if x in "JD" else 1
    return r
def sin_llamadas(t, dueno):
    salen = []
    for m in metodos(t):
        if (dueno, nombre(m)) in propias: continue
        lin, sale, desde = m.split("\n"), [], 0
        for l in lin:
            x = re.search(r": invoke(static|virtual|special).*// (?:Interface)?Method (?:(\S+)\.)?([\w$]+):\(([^)]*)\)(\S+)", l)
            cuerpo = propias.get((x[2] or dueno, x[3])) if x else None
            if cuerpo:
                hue = ranuras(x[4], x[1] == "static"); args = sale[len(sale) - len(hue):] if hue else []
                da = {h: a for h, a in zip(hue, args) if len(sale) - desde >= len(hue) and re.search(r": (getstatic|ldc|[bs]ipush|iconst|invokestatic .*:\(\))", a)}
                sale = sale[:len(sale) - len(da)] + [da.get(int(c[1]), c[0]) if (c := CARGA.match(b)) else b for b in cuerpo.split("\n")[1:]]
            else: sale.append(l)
            if cuerpo or x and x[5] == "V": desde = len(sale)
        salen.append("\n".join(sale))
    return "\n\n".join(salen)
if propias:
    llaman = [n for n in z.namelist() if n.endswith(".class") and n not in usan and not FUERA.search(n) and any(c.encode() in (d := z.read(n)) and f.encode() in d for c, f in propias)]
    textos += [leer_clases([n]) for n in llaman]; usan += llaman
    textos = [sin_llamadas(t, n[:-6]) for t, n in zip(textos, usan)]

# Qué id tiene cada campo de claves del mod: `ORE_RUBY = clave("ore_ruby")`.
mio = json.loads((out/"check.json").read_text()).get("id") if (out/"check.json").is_file() else None
hay = {f"{p.relative_to(carry/'data').parts[0]}:{'/'.join(p.relative_to(carry/'data').parts[3:])[:-5]}" for p in (carry/"data").glob("*/worldgen/placed_feature/**/*.json")}
claves, vistas = {}, set()
def clave(clase, campo):
    if clase not in vistas:
        vistas.add(clase); ultimo = None
        for l in leer_clases([clase + ".class"]).split("\n"):
            if m := re.search(r"// String (\S+)$", l): ultimo = m[1]
            elif (m := re.search(r"putstatic\s+#\d+\s+// Field (?:\S+\.)?(\w+):", l)) and ultimo: claves[(clase, m[1])] = ultimo; ultimo = None
    s = claves.get((clase, campo), campo.lower())
    return s if s in hay else next((h for h in sorted(hay) if h.split(":")[1] == s.split(":")[-1]), None)

SITIO = {"foundInOverworld": "#minecraft:is_overworld", "foundInTheNether": "#minecraft:is_nether", "foundInTheEnd": "#minecraft:is_end", "all": {"type": "neoforge:any"}}
junta, criaturas, sin = collections.OrderedDict(), [], 0
for t, dueno in zip(textos, usan):
    for m in re.split(r"\n\s*\n", t):
        pila, campos, etapa, num = [], [], None, []
        for l in m.split("\n"):
            if x := re.search(r"// Field (?:(\S+)\.)?(\w+):L(\S+);$", l):
                if "GenerationStep$Decoration" in x[3]: etapa = x[2].lower()
                else: campos.append((x[1] or dueno[:-6], x[2], x[3]))
            elif (n := entero(l)) is not None: num.append(n)
            elif x := re.search(r"BiomeSelectors\.(\w+):", l):
                bio = [("#" if "TagKey" in d else "") + "minecraft:" + c.lower() for o, c, d in campos if o.startswith("net/minecraft/") and "EntityType" not in o]
                if x[1] in SITIO: pila.append(SITIO[x[1]])
                elif x[1] in ("includeByKey", "tag") and bio: pila.append(bio[0] if len(bio) == 1 else bio)
                elif x[1] == "excludeByKey" and bio: pila.append({"type": "neoforge:not", "value": bio})
                else: pila.append(None)
                campos = []
            elif x := re.search(r"Predicate\.(and|or|negate):", l):
                if x[1] == "negate": pila[-1:] = [{"type": "neoforge:not", "value": pila[-1]} if pila and pila[-1] else None]
                else: b, a = pila.pop() if pila else None, pila.pop() if pila else None; pila.append({"type": f"neoforge:{x[1]}", "values": [a, b]} if a and b else None)
            elif "BiomeModifications.addFeature:" in l:
                k = clave(*campos[-1][:2]) if campos else None; donde = pila[-1] if pila else None
                if k and donde and etapa: junta.setdefault((json.dumps(donde), etapa), []).append(k)
                else: sin += 1
                pila, campos, num = [], [], []
            elif "BiomeModifications.addSpawn:" in l:
                e = next((c for o, c, d in campos if d.endswith("/EntityType") and o.startswith("net/minecraft/")), None); donde = pila[-1] if pila else None
                if e and donde and len(num) >= 3: criaturas.append((donde, {"type": "minecraft:" + e.lower(), "weight": num[-3], "minCount": num[-2], "maxCount": num[-1]}))
                else: sin += 1
                pila, campos, num = [], [], []
            elif re.search(r"BiomeModifications\.(create|addCarver)", l): sin += 1; pila, campos, num = [], [], []
ns = next(iter(hay), f"{mio}:").split(":")[0]; d = carry/f"data/{ns}/neoforge/biome_modifier"
def escribir(n, x): d.mkdir(parents=True, exist_ok=True); (d/f"{n}.json").write_text(json.dumps(x, indent=1) + "\n")
for i, ((donde, etapa), f) in enumerate(junta.items()): escribir(f"del_codigo_{i}_{etapa}", {"type": "neoforge:add_features", "biomes": json.loads(donde), "features": list(dict.fromkeys(f)), "step": etapa})
for i, (donde, s) in enumerate(criaturas): escribir(f"del_codigo_criatura_{i}", {"type": "neoforge:add_spawns", "biomes": donde, "spawners": s})
# Lo que trae archivo y no sale en ningún bioma (ni lo usa otra pieza del mundo): lo dirá informe.py.
usos = "\n".join(p.read_text(encoding="utf-8-sig") for p in (carry/"data").rglob("*.json") if "biome_modifier" in p.parts or "worldgen" in p.parts)
sueltas = [h for h in sorted(hay) if f'"{h}"' not in usos]
(out/"mundo.json").write_text(json.dumps({"sueltas": sueltas, "puestas": sum(map(len, junta.values())), "criaturas": len(criaturas), "sin": sin}))
print("mundo:", {f"{k[0][:60]} {k[1]}": len(v) for k, v in junta.items()}, f"criaturas {len(criaturas)}, sin traducir {sin}" + (f", no salen en ningún bioma: {sueltas}" if sueltas else ""))
