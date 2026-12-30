#!/usr/bin/env python3
"""limpiar.py CARPETA: repasa lo que deja `sunrise-port-pack check` (OUT/carry) para que pase
`cargo sunrise-mod check`. Quita lo que apunta a bloques que no se pudieron convertir y
corrige texturas que en realidad son de Minecraft. Sirve para cualquier mod."""
import json, pathlib, re, sys

raiz = pathlib.Path(sys.argv[1])
propio = re.search(r'^id\s*=\s*"([^"]+)"', (raiz / "sunrise-mod.toml").read_text(), re.M)[1]
leer = lambda p: json.loads(p.read_text(encoding="utf-8"))
def escribir(p, d): p.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
cuenta = dict.fromkeys(("archivos", "etiquetas", "texturas", "nombres", "modelos", "botines"), 0)

def nombres(tipo):
    return {f"{ns.name}:{p.relative_to(ns/'sunrise'/tipo).with_suffix('').as_posix()}"
            for ns in (raiz/"data").iterdir() for p in (ns/"sunrise"/tipo).rglob("*.json")}
bloques = nombres("block")
declarados = {"block": bloques, "item": bloques | nombres("item")}

# 1. Archivos de bloques que no están: estado, objeto y botín.
estados = {f"{ns.name}:{p.stem}" for ns in (raiz/"assets").iterdir() for p in (ns/"blockstates").glob("*.json")}
fuera = estados - bloques
for b in sorted(fuera):
    ns, n = b.split(":")
    sitios = [f"assets/{ns}/blockstates/{n}.json", f"data/{ns}/loot_table/blocks/{n}.json"]
    if b not in declarados["item"]:
        sitios.append(f"assets/{ns}/items/{n}.json")
    for s in sitios:
        if (raiz/s).is_file():
            (raiz/s).unlink(); cuenta["archivos"] += 1

# 2. Valores de etiquetas de bloque u objeto que apuntan a cosas propias que no están.
def vale(v, tipo):
    v = v["id"] if isinstance(v, dict) else v
    return v.startswith("#") or not v.startswith(propio + ":") or v in declarados[tipo]
for tipo in ("block", "item"):
    for p in raiz.glob(f"data/*/tags/{tipo}/**/*.json"):
        d = leer(p); antes = d.get("values", []); d["values"] = [v for v in antes if vale(v, tipo)]
        if len(antes) != len(d["values"]):
            cuenta["etiquetas"] += len(antes) - len(d["values"]); escribir(p, d)

# 3. Texturas del mod sin archivo: se apunta a la de Minecraft con el mismo nombre. El examen
#    no conoce las de Minecraft, así que se listan para mirarlas.
for p in raiz.glob("assets/*/models/**/*.json"):
    d = leer(p); cambio = False
    for k, v in (d.get("textures") or {}).items():
        if isinstance(v, str) and ":" in v and not v.startswith("minecraft:"):
            ns, n = v.split(":", 1)
            if (raiz/"assets"/ns).is_dir() and not (raiz/f"assets/{ns}/textures/{n}.png").is_file():
                d["textures"][k] = "minecraft:" + n; cambio = True; cuenta["texturas"] += 1
                print(f"textura: {p.relative_to(raiz)}: {v} -> minecraft:{n}")
    if cambio: escribir(p, d)

# 3b. Modelos que ya faltaban en el mod: si nadie usa el que los pide, fuera; si se usan, el más parecido.
def existe(m):
    ns, r = m.split(":", 1) if ":" in m else ("minecraft", m)
    return not (raiz/"assets"/ns).is_dir() or ns == "minecraft" or (raiz/f"assets/{ns}/models/{r}.json").is_file()
quien = lambda: [p for c in ("blockstates", "items", "models") for p in raiz.glob(f"assets/*/{c}/**/*.json")]
while True:
    usados = {x for p in quien() for x in re.findall(r'"([\w.-]+:(?:block|item)/[^"]+)"', p.read_text(encoding="utf-8"))}
    sobra = [p for p in raiz.glob("assets/*/models/block/**/*.json") if (m := leer(p).get("parent")) and not existe(m)
             and f"{p.relative_to(raiz/'assets').parts[0]}:{p.relative_to(raiz/'assets').as_posix().split('/models/')[1][:-5]}" not in usados]
    for p in sobra: p.unlink(); cuenta["modelos"] += 1
    if not sobra: break
def comun(a, b): return next((i for i, (x, y) in enumerate(zip(a[::-1], b[::-1])) if x != y), min(len(a), len(b)))
for p in quien():
    s = nuevo = p.read_text(encoding="utf-8")
    for m in sorted(set(re.findall(r'"(?:model|parent)"\s*:\s*"([^"]+)"', s))):
        if existe(m): continue
        ns, r = m.split(":", 1); carpeta = raiz/f"assets/{ns}/models/{r}.json"
        otros = sorted(x.stem for x in carpeta.parent.glob("*.json")) if carpeta.parent.is_dir() else []
        juntas = lambda o: len(set(o.split("_")) & set(carpeta.stem.split("_")))   # palabras en común
        mejor = max(otros, key=lambda o: (juntas(o), comun(o, carpeta.stem)), default=None)
        if mejor and (comun(mejor, carpeta.stem) >= 6 or juntas(mejor) * 2 > len(carpeta.stem.split("_"))):
            nuevo = nuevo.replace(f'"{m}"', f'"{m.rsplit("/", 1)[0]}/{mejor}"'); cuenta["modelos"] += 1
            print(f"modelo que falta en el mod: {m} -> {mejor}")
    if nuevo != s: p.write_text(nuevo, encoding="utf-8")

# 3c. Botín en formato viejo: el juego se cierra al arrancar con una condición que ya no existe.
def al_dia(x):
    if isinstance(x, list): return [al_dia(v) for v in x]
    if not isinstance(x, dict): return x
    x = {k: al_dia(v) for k, v in x.items()}
    if x.get("type") == "minecraft:block_state_property":
        cuenta["botines"] += 1
        return {"type": "minecraft:match_block", "blocks": x["block"]} | ({"state": x["properties"]} if x.get("properties") else {})
    return x
for p in raiz.glob("data/*/loot_table/**/*.json"):
    viejo = leer(p); nuevo = al_dia(viejo)
    if nuevo != viejo: p.write_text(json.dumps(nuevo, indent=2) + "\n", encoding="utf-8")

# 4. Nombres: algunos mods llaman a sus bloques `item.mod.x`; Starling busca `block.mod.x`.
for p in raiz.glob("assets/*/lang/*.json"):
    d = leer(p); nuevas = {}
    for b in bloques:
        clave = b.replace(":", ".").replace("/", ".")
        if f"block.{clave}" not in d and f"item.{clave}" in d:
            nuevas[f"block.{clave}"] = d[f"item.{clave}"]
    if nuevas:
        cuenta["nombres"] += len(nuevas); escribir(p, d | dict(sorted(nuevas.items())))

print(f"{len(bloques)} bloques; fuera {len(fuera)}; quitados o corregidos: {cuenta}")
