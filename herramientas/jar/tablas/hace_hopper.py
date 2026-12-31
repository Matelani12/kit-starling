#!/usr/bin/env python3
"""hace_hopper.py HOPPER/library SURFACE.json: escribe `hopper.json` (junto a este archivo), la tabla «pieza de Java ->
con qué se hace en Starling» que lee pistas.py. Solo quedan los destinos cuyo nombre existe de verdad en `surface.json`
(el SDK de Starling), más los nombres NeoForge que el propio SDK da a cada hook (`counterparts`).
La tabla sale de Hopper (github.com/hopper-rust/hopper), licencia MIT: Copyright (c) 2026 selfmonoraque5 and the
Hopper contributors; el aviso entero va en `HOPPER_LICENCIA.txt`."""
import collections, json, pathlib, re, sys, tomllib

lib, surface = pathlib.Path(sys.argv[1]), json.loads(pathlib.Path(sys.argv[2]).read_text())
hooks = {h["id"][5:] for h in surface["hooks"]}
metodos = {m["id"].split("::")[-1] for t in surface["traits"] for m in t["methods"]}
nombres = {x["id"].split(":", 1)[1] for k in ("handles", "functions") for x in surface[k]} | {m["id"][7:] for t in surface["traits"] for m in t["methods"]}
nombres |= {p for k in ("types", "traits", "functions") for x in surface[k] for p in x.get("paths", [])} | {x["id"].split(":", 1)[1] for k in ("types", "traits") for x in surface[k]}
def existe(tipo, v):
    v = v.removeprefix("mod_api::")
    if tipo == "hook": return v in hooks
    if tipo == "host": return v.removeprefix("host.") in metodos
    return v in nombres or any(n.endswith("::" + v) for n in nombres)
CERCA = re.compile(r"(?i)with nothing to call|can't be (read or )?(changed|read)\b|\bno hook\b|there is no hook|\ba mod can't\b|be let in")
CORTO = (("net.minecraft.", "@"), ("net.fabricmc.fabric.api.", "%"), ("net.neoforged.neoforge.", "~"))
def corto(c):
    for a, b in CORTO:
        if c.startswith(a): return b + c[len(a):]
    return c

destinos, clases, cuenta = [], collections.defaultdict(dict), collections.Counter()
ORDEN = {"hook": 0, "host": 1, "api": 2, "no": 3}
for f in sorted(lib.rglob("*.toml")):
    d = tomllib.loads(f.read_text(encoding="utf-8")); de, a, s = d["from"], d.get("to", {}), d.get("sunrise", {})
    a = s if any(k in s for k in ("hook", "host", "api", "rust", "missing")) else a   # lo propio de Sunrise manda
    tipo = next((k for k in ("hook", "host", "api") if k in a), None)
    if tipo and existe(tipo, a[tipo]):
        estado = s.get("status") or d.get("info", {}).get("status")
        notas = s.get("notes") or d.get("info", {}).get("notes", "")
        # «no» con nombre: lo que dicen las notas que no se puede tocar; el nombre es solo lo más parecido
        x = ["no", a[tipo].removeprefix("mod_api::")] if CERCA.search(notas) else [tipo, a[tipo].removeprefix("mod_api::")] + ([1] if estado == "direct" else [])
    elif "missing" in a or d.get("info", {}).get("status") == "missing": x = ["no", ""]
    else: cuenta["fuera: " + (tipo or "sin nombre de Starling")] += 1; continue
    cuenta[x[0]] += 1
    if x not in destinos: destinos.append(x)
    n = destinos.index(x)
    for i, (c, m) in enumerate([(de["class"], de.get("member", ""))] + [(q.partition("#")[0], q.partition("#")[2]) for q in de.get("aliases", [])]):
        # de los alias solo los que llevan a un hook o a «no»: los demás son lecturas heredadas (se buscan por la clase madre)
        if i and (not m or x[0] not in ("hook", "no")): continue
        # la entrada propia manda sobre un alias; entre dos iguales, la que lleva a un hook
        v = clases[corto(c)].get(m); peso = (i > 0, ORDEN[x[0]])
        if v is None or peso < v[0]: clases[corto(c)][m] = (peso, n)
neo = collections.defaultdict(list)
for h in surface["hooks"]:
    for e in h.get("counterparts", {}).get("neoforge", []): neo[e].append(h["id"][5:])
tabla = {"origen": "Hopper (MIT), Copyright (c) 2026 selfmonoraque5 and the Hopper contributors", "cortos": {b: a for a, b in CORTO}, "destinos": destinos,
         "clases": {c: {str(n): " ".join(sorted(m or "-" for m, v in ms.items() if v[1] == n)) for n in sorted({v[1] for v in ms.values()})} for c, ms in clases.items()}, "neoforge": neo,
         "partes": {p["id"][5:]: sorted(h[5:] for h in p["hooks"]) for p in surface["parts"]}}   # hooks de la parte de un bloque, un objeto…
p = pathlib.Path(__file__).with_name("hopper.json"); p.write_text(json.dumps(tabla, separators=(",", ":"), sort_keys=True), encoding="utf-8")
print(dict(cuenta), len(destinos), "destinos,", sum(map(len, clases.values())), "piezas,", p.stat().st_size // 1024, "KB")
