#!/usr/bin/env python3
"""limpiar.py CARPETA: repasa lo que deja `sunrise-port-pack check` (OUT/carry) para que pase
`cargo sunrise-mod check`. Quita lo que apunta a bloques que no se pudieron convertir y
corrige texturas que en realidad son de Minecraft. Sirve para cualquier mod."""
import json, pathlib, re, sys

raiz = pathlib.Path(sys.argv[1])
propio = re.search(r'^id\s*=\s*"([^"]+)"', (raiz / "sunrise-mod.toml").read_text(), re.M)[1]
leer = lambda p: json.loads(p.read_text(encoding="utf-8"))
def escribir(p, d): p.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
cuenta = dict.fromkeys(("archivos", "etiquetas", "texturas", "nombres"), 0)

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
