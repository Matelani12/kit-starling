#!/usr/bin/env python3
"""materiales.py CARPETA MOD.jar RECURSOS: da a cada bloque convertido el material del original.

`sunrise-port-pack` elige la plantilla por la forma, así que un muro de piedra queda como valla de roble.
Aquí se usa lo que altas.py lee en las clases del mod: de qué bloque de Minecraft copia sus propiedades
(`Properties.ofFullCopy(Blocks.ANDESITE)`) y cuáles pone a mano (dureza, sonido). Los números salen de RECURSOS, lo
que deja `sunrise-prepare` (.local/sunrise-client/26.3). Un bloque sin copia, pero marcado para pico,
recibe los de la piedra. Pasarlo después de limpiar.py."""
import json, pathlib, re, sys, zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from altas import familias, registros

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

hechos = leer(rec/"gameplay-facts.json")["states"]
por_id = {e["id"]: e for e in hechos}
defecto = leer(rec/"facts.json")["defaults"]
sabido, dudas = registros(jar, bloques, defecto)
# Mods que arman los nombres al arrancar (material + forma): no están escritos en sus clases, y solo para esos se busca
# la madre por la familia que lleva el nombre dentro: `polished_andesite_brick_slab` -> `andesite`.
with zipfile.ZipFile(jar) as z: letras = b"\0".join(z.read(n) for n in z.namelist() if n.endswith(".class"))
familia = familias(jar, defecto, sabido) if any(n.encode() not in letras for n in bloques) else {}
for n in sabido: familia.setdefault(re.sub("s$", "", n), n)   # y los sueltos del propio mod
def por_familia(n):
    k = max((x for x in familia if f"_{x}_" in f"_{n}_" and familia[x] != n), key=len, default=None)
    return familia.get(k)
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
hechas, piedra, igual, porque = 0, [], [], {}
for nombre, (clave, p) in sorted(bloques.items()):
    r = sabido.get(nombre, {}); madre = r.get("madre")
    suyo = {k: r[k] for k in ("hardness", "explosion_resistance", "requires_tool", "sounds") if k in r}
    if not madre and suyo:   # `Properties.of()`: parte de cero, no de la plantilla
        suyo = {"hardness": 0.0, "explosion_resistance": 0.0, "requires_tool": False, "sounds": "minecraft:stone"} | suyo
    elif not madre:
        if clave not in pico: igual.append(nombre); continue
        madre = por_familia(nombre) if nombre.encode() not in letras else None
        if madre in sabido: suyo = {k: v for k, v in sabido[madre].items() if k in ("hardness", "explosion_resistance", "requires_tool", "sounds")}; madre = sabido[madre].get("madre")
        if madre: porque.setdefault(madre, []).append(nombre)
        else: madre = "stone"; piedra.append(nombre)
    d = leer(p); d["properties"] = (propiedades(madre) if madre else {}) | d.get("properties", {}) | suyo
    p.write_text(json.dumps(d, indent=2) + "\n", encoding="utf-8"); hechas += 1
# Los que arden: el juego lee la lista de NeoForge. "?" es que depende del bloque: no arden los de metal o piedra.
arden = {}; hace = raiz.parent/"altas.json"; hace = leer(hace) if hace.is_file() else {}   # de propios.py
for p in raiz.glob("data/*/sunrise/block/**/*.json"):
    a = hace.get(p.stem, {}).get("arde")
    if a and (a[0] is True or not re.search("iron|metal|stone|copper|chain|anvil|deepslate", leer(p).get("properties", {}).get("sounds", "") + p.stem)):
        arden[f"{p.relative_to(raiz/'data').parts[0]}:{p.stem}"] = {"ignite_odds": a[1], "burn_odds": a[2]}
if arden:
    p = raiz/"data/neoforge/data_maps/block/flammable.json"; p.parent.mkdir(parents=True, exist_ok=True)
    d = leer(p) if p.is_file() else {"values": {}}; d["values"] = arden | d["values"]; p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
if porque: print("por familia:", {k: len(v) for k, v in porque.items()})
print(f"{hechas} de {len(bloques)} con material; como piedra por el pico: {piedra}; sin cambio: {igual}; por revisar: {sorted(dudas)}")

# Un encantamiento cuyo efecto está escrito en el código del mod también cierra el juego: se queda sin ese efecto.
efectos = {x for k, v in leer(rec/"registries.json").items() if re.search("enchantment_(entity_effect|level_based|location_based|value_effect)", k) for x in v["entries"]}
pieza = raiz.parent/"piezas/encanto.json"   # los que sabe hacer encantos.py
if pieza.is_file(): efectos |= set(leer(pieza)["efectos"])
def ajeno(x):
    if isinstance(x, list): return any(map(ajeno, x))
    if not isinstance(x, dict): return False
    return isinstance(x.get("type"), str) and not x["type"].startswith("minecraft:") and ":" in x["type"] and x["type"] not in efectos or any(map(ajeno, x.values()))
recortados = {}
for p in raiz.glob("data/*/enchantment/**/*.json"):
    d = leer(p); viejo = d.get("effects", {}); nuevo = {}
    for k, v in viejo.items():
        v = [e for e in v if not ajeno(e)] if isinstance(v, list) else None if ajeno(v) else v
        if v: nuevo[k] = v
    if nuevo != viejo: d["effects"] = nuevo; p.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"); recortados[p.stem] = len(nuevo)
if recortados: print("encantamientos con efecto por código, que se queda fuera:", sorted(recortados))
(raiz.parent/"encantamientos.json").write_text(json.dumps(recortados))

# Recetas de máquinas del mod, de un tipo que solo existe en su código: también cierran el juego.
recetas = set(leer(rec/"registries.json")["minecraft:recipe_serializer"]["entries"]); ajenas = {}
for p in raiz.glob("data/*/recipe/**/*.json"):
    k = leer(p).get("type", "")
    if ":" in k and k not in recetas and not k.startswith("sunrise:"): ajenas.setdefault(k, []).append(p.stem); p.unlink()
if ajenas: print("recetas de un tipo propio del mod, que se quedan fuera:", {k: len(v) for k, v in ajenas.items()})
(raiz.parent/"recetas_fuera.json").write_text(json.dumps(ajenas))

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
