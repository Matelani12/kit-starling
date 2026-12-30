#!/usr/bin/env python3
"""materiales.py CARPETA MOD.jar RECURSOS: da a cada bloque convertido el material del original.

`sunrise-port-pack` elige la plantilla por la forma, así que un muro de piedra queda como valla de roble.
Aquí se lee en las clases del mod (con `javap`, sin ejecutarlas) de qué bloque de Minecraft copia sus
propiedades: `Properties.ofFullCopy(Blocks.ANDESITE)` u `ofLegacyCopy`. Los números salen de RECURSOS, lo
que deja `sunrise-prepare` (.local/sunrise-client/26.3). Un bloque sin copia, pero marcado para pico,
recibe los de la piedra. Pasarlo después de limpiar.py."""
import json, os, pathlib, re, subprocess, sys, tempfile, zipfile

raiz, jar, rec = map(pathlib.Path, sys.argv[1:4])
COLORES = [  # MapColor de Minecraft, por número
    0, 8368696, 16247203, 13092807, 16711680, 10526975, 10987431, 31744, 16777215, 10791096, 9923917,
    7368816, 4210943, 9402184, 16776437, 14188339, 11685080, 6724056, 15066419, 8375321, 15892389, 5000268,
    10066329, 5013401, 8339378, 3361970, 6704179, 6717235, 10040115, 1644825, 16445005, 6085589, 4882687,
    55610, 8476209, 7340544, 13742497, 10441252, 9787244, 7367818, 12223780, 6780213, 10505550, 3746083,
    8874850, 5725276, 8014168, 4996700, 4993571, 5001770, 9321518, 2430480, 12398641, 9715553, 6035741,
    1474182, 3837580, 5647422, 1356933, 6579300, 14200723, 8365974]

def leer(p): return json.loads(pathlib.Path(p).read_text(encoding="utf-8"))
propio = re.search(r'^id\s*=\s*"([^"]+)"', (raiz/"sunrise-mod.toml").read_text(), re.M)[1]
bloques = {}
for ns in (raiz/"data").iterdir():
    base = ns/"sunrise"/"block"
    for p in base.rglob("*.json"):
        bloques[p.relative_to(base).with_suffix("").as_posix()] = (f"{ns.name}:{p.stem}", p)

# Qué bloque copia cada uno. En cada método se sigue el orden: Blocks.X, copia, y el primer nombre que venga después.
copia, dudas = {}, set()
with tempfile.TemporaryDirectory() as tmp:
    with zipfile.ZipFile(jar) as z:
        clases = []
        for i, n in enumerate(x for x in z.namelist() if x.endswith(".class")):
            d = z.read(n)
            if b"ofFullCopy" in d or b"ofLegacyCopy" in d:
                f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); clases.append(str(f))
    entorno = {k: v for k, v in os.environ.items() if k != "JAVA_TOOL_OPTIONS"}
    texto = subprocess.run(["javap", "-p", "-c", *clases], capture_output=True, text=True, env=entorno, cwd=tmp).stdout if clases else ""
marca = re.compile(r"Field net/minecraft/world/level/block/Blocks\.([A-Z0-9_]+):|(Properties\.of(?:Full|Legacy)Copy):"
                   r"|Properties\.(strength|sound|of|destroyTime|explosionResistance|requiresCorrectToolForDrops):|// String (\S+)")
for metodo in re.split(r"\n\s*\n", texto):
    ultimo = madre = None; cambia = False
    for m in marca.finditer(metodo):
        if m[1]: ultimo = m[1].lower()
        elif m[2]: madre, cambia = ultimo, False
        elif m[3]: cambia = madre is not None
        elif m[4] in bloques and madre:
            if copia.setdefault(m[4], madre) != madre or cambia: dudas.add(m[4])
            # Dado de alta dos veces (un nombre repetido por error en el mod): vale el que se parece al nombre.
            if m[4].startswith(madre.rsplit("_", 1)[0]): copia[m[4]] = madre
            madre = None

hechos = leer(rec/"gameplay-facts.json")["states"]
por_id = {e["id"]: e for e in hechos}
defecto = leer(rec/"facts.json")["defaults"]
instrumento = leer(rec/"block-behaviours.json")["states"]
def propiedades(madre):
    n = defecto["minecraft:" + madre]; e = por_id[n]
    p = {"hardness": e["hardness"], "explosion_resistance": e["explosion_resistance"], "requires_tool": e["requires_tool"],
         "ignited_by_lava": e["ignited_by_lava"], "push_reaction": e["push"], "instrument": instrumento[n][8],
         "sounds": "minecraft:" + madre}
    if e["map_color"] in COLORES: p["map_color"] = COLORES.index(e["map_color"])
    return p

pico = set()
for p in raiz.glob("data/minecraft/tags/block/mineable/pickaxe.json"):
    pico = {v if isinstance(v, str) else v["id"] for v in leer(p)["values"]}
hechas, piedra, igual = 0, [], []
for nombre, (clave, p) in sorted(bloques.items()):
    madre = copia.get(nombre)
    if madre is None or "minecraft:" + madre not in defecto:
        if clave not in pico: igual.append(nombre); continue
        madre = "stone"; piedra.append(nombre)
    d = leer(p); d["properties"] = propiedades(madre) | d.get("properties", {})
    p.write_text(json.dumps(d, indent=2) + "\n", encoding="utf-8"); hechas += 1
print(f"{hechas} de {len(bloques)} con material; como piedra por el pico: {piedra}; sin cambio: {igual}; por revisar: {sorted(dudas)}")

# Un tipo de botín que 26.3 no conoce cierra el juego al arrancar, y el examen del paquete no lo mira.
reg = leer(rec/"registries.json")
sabe = {x for k in ("loot_condition_type", "loot_function_type", "loot_pool_entry_type") for x in reg["minecraft:" + k]["entries"]}
raros = set()
def ver(x):
    if isinstance(x, list): [ver(v) for v in x]
    elif isinstance(x, dict):
        for k in ("condition", "modifier", "entries"):
            for y in (x[k] if isinstance(x.get(k), list) else [x.get(k)]):
                if isinstance(y, dict) and (n := y.get("type")) and (n if ":" in n else "minecraft:" + n) not in sabe: raros.add(n)
        [ver(v) for v in x.values()]
for p in raiz.glob("data/*/loot_table/**/*.json"): ver(leer(p))
if raros: print(f"AVISO: el juego se cerrará al arrancar, botín con tipos desconocidos: {sorted(raros)}")
