#!/usr/bin/env python3
"""aldeas.py SALIDA MOD.jar RECURSOS: pasa lo que un mod añade por código a las aldeas. Se lee con `javap`.

- Casas: el código mete una estructura del mod en una lista de edificios del juego (`village/plains/houses`). El juego
  lo admite como archivo, con `sunrise:add_to`.
- Oficios: un oficio se reconoce por su dibujo (textures/entity/villager/profession/<oficio>.png) y sus tratos
  (trade_set/<oficio>/…1 a 5), y su lugar de trabajo por la lista acquirable_job_site. codigo.py lo da de alta."""
import json, os, pathlib, re, subprocess, sys, tempfile, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from reconocer import entero

out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); carry = out/"carry"
z = zipfile.ZipFile(jar); nombres = z.namelist(); env = {k: v for k, v in os.environ.items() if "JAVA" not in k}
def codigo(patron):
    """Los métodos de las clases del mod que hablan de `patron`."""
    n = [x for x in nombres if x.endswith(".class") and re.search(patron, z.read(x)) and not re.search(r"(^|/)(compat|integration|datagen|jei|emi|rei)/", x)]
    if not n: return []
    with tempfile.TemporaryDirectory() as tmp:
        for i, x in enumerate(n): (pathlib.Path(tmp)/f"{i}.class").write_bytes(z.read(x))
        t = subprocess.run(["javap", "-p", "-c", "-constants", *(f"{i}.class" for i in range(len(n)))], capture_output=True, text=True, env=env, cwd=tmp).stdout
    return [m for m in re.split(r"\n\n|\n(?=Compiled from)", t) if "Code:" in m]
def numero(campo):
    """Valor de fábrica de una opción del mod: `campo = 5` en el constructor de sus opciones."""
    for m in codigo(campo.encode()):
        for a in re.findall(rf"(.*)\n.*put(?:field|static)\s+#\d+\s+// Field \S*\b{campo}:I", m):
            if entero(a) is not None: return entero(a)

# --- Casas
listas = {str(p.relative_to(rec/"data/minecraft/worldgen/template_pool"))[:-5] for p in (rec/"data/minecraft/worldgen/template_pool").rglob("*.json")}
casas = {}
for p in (carry/"data").glob("*/structure/**/*.nbt"):
    q = p.relative_to(carry/"data"); casas[f"{q.parts[0]}:{'/'.join(q.parts[2:])[:-4]}"] = q.parts[0]
hechas = []
for m in codigo(rb"StructureTemplatePool"):
    lista = None; peso = None
    for l in m.split("\n"):
        if (t := re.search(r"// String (\S+)$", l)):
            s = t[1].removeprefix("minecraft:"); c = next((k for k in casas if s in (k, k.split(":")[1])), None)
            if s in listas: lista = s
            elif c and lista: hechas.append([lista, c, None]); lista = None
        n = entero(l) if entero(l) is not None else numero(x[1] or x[2]) if (x := re.search(r"\.(\w+):\(\)I$|(?:getfield|getstatic).*Field (?:\S*\.)?(\w+):I$", l)) else None
        if not n: continue
        # El peso va detrás de la casa, o calculado una vez al principio para todas.
        if hechas and hechas[-1][2] is None and peso is None: hechas[-1][2] = n
        elif not lista and peso is None: peso = n
    for h in hechas: h[2] = h[2] or peso
for lista, casa, n in hechas:
    p = carry/"data"/casas[casa]/"worldgen/template_pool/anadidos"/f"{lista.replace('/', '_')}_{casa.split(':')[1].replace('/', '_')}.json"
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps({"sunrise:add_to": f"minecraft:{lista}", "elements": [{"weight": n or 1, "element": {"element_type": "minecraft:legacy_single_pool_element",
        "location": casa, "processors": "minecraft:empty", "projection": "rigid"}}]}, indent=1) + "\n")

# --- Oficios
oficios = []; bloques = {f"{p.parent.parent.parent.name}:{p.stem}" for p in (carry/"data").glob("*/sunrise/block/*.json")}
pois = []
for p in (carry/"data/minecraft/tags/point_of_interest_type").glob("acquirable_job_site.json"):
    pois = [x if isinstance(x, str) else x["id"] for x in json.loads(p.read_text())["values"]]
sonidos = {re.sub(r"\W", "_", s.split(":")[1]).upper(): s for s in json.loads((rec/"registries.json").read_text())["minecraft:sound_event"]["entries"]}
def sonido(campo): return sonidos.get(campo) or next((s for k, s in sonidos.items() if re.sub("^(BLOCK|ENTITY|ITEM)_", "", k) == campo), None)
for p in (carry/"assets").glob("*/textures/entity/villager/profession/*.png"):
    ns, n = p.relative_to(carry/"assets").parts[0], p.stem; tratos = []
    for q in (carry/f"data/{ns}/trade_set").rglob("*.json"):
        r = q.relative_to(carry/f"data/{ns}/trade_set").as_posix()[:-5]
        if n in re.split(r"[/_]", r) or r.startswith(n):
            if (k := re.search(r"([1-5])$", r)): tratos.append((int(k[1]), f"{ns}:{r}"))
    for m in codigo(rb"VillagerProfession"):
        t = [(i, x) for i, x in enumerate(m.split("\n")) if "// String " in x or "// Field " in x]
        aqui = next((k for k, (_, x) in enumerate(t) if x.endswith(f"// String {n}")), None)
        if aqui is None: continue
        antes, tras = [x for _, x in t[:aqui]], [x for _, x in t[aqui + 1:]]
        poi = next((f"{ns}:{s}" for x in reversed(antes) if (y := re.search(r"// String (\S+)$", x)) and f"{ns}:{(s := y[1].split(':')[-1])}" in pois), None) or (pois[0] if len(pois) == 1 else None)
        campos = [y[1].lower() for x in antes + tras if (y := re.search(r"// Field \S*?\.?(\w+):", x))]
        # El bloque va escrito junto al nombre del lugar de trabajo; si no, el que se llama igual.
        k = next((i for i, x in enumerate(antes) if poi and x.endswith("String " + poi.split(":")[1])), None)
        cerca = [y[1].lower() for x in (antes[k + 1:k + 3] if k is not None else []) if (y := re.search(r"// Field \S*?\.?(\w+):", x))]
        banco = next((f"{ns}:{c}" for c in cerca + campos if f"{ns}:{c}" in bloques), None)
        s = next((sonido(y[1]) for x in tras if (y := re.search(r"SoundEvents\.(\w+):", x))), None)
        if poi and banco: oficios.append({"oficio": f"{ns}:{n}", "poi": poi, "bloque": banco, "sonido": s, "tratos": sorted(tratos)}); break
# El juego busca el nombre del oficio, en la ventana de tratos, con el nombre del mod detrás del de Minecraft.
for o in oficios:
    ns, n = o["oficio"].split(":")
    for p in (carry/f"assets/{ns}/lang").glob("*.json"):
        d = json.loads(p.read_text(encoding="utf-8-sig")); x = d.get(f"entity.{ns}.villager.{n}") or d.get(f"entity.minecraft.villager.{ns}.{n}") or d.get(f"entity.minecraft.villager.{n}")
        if x: d.setdefault(f"entity.minecraft.villager.{ns}:{n}", x); p.write_text(json.dumps(d, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
if hechas or oficios: (out/"aldeas.json").write_text(json.dumps({"casas": hechas, "oficios": oficios}, indent=1))
print("aldeas: casas", {c: (l, n) for l, c, n in hechas}, "; oficios", [(o["oficio"], o["bloque"], o["sonido"], len(o["tratos"])) for o in oficios]) if hechas or oficios else print("aldeas: nada")
