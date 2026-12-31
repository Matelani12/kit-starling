#!/usr/bin/env python3
"""pestanas.py SALIDA MOD.jar RECURSOS: las pestañas del inventario creativo (`data/<id>/sunrise/creative_tab/`).

Se ejecuta en papel el código del mod: cada constructor de `CreativeModeTab` (título, icono y lo que mete su
`displayItems`, en orden) y lo que añade por los sucesos de Fabric. Lo que no sale en ninguna pestaña propia va a una
con el nombre del mod, para no perder nada. Pasarlo cuando ya están escritos todos los objetos."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from registro import ES, FALLOS, Registro, con_librerias
from papel import Cosa, Obj

salida, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = salida/"carry"
leer = lambda p: json.loads(p.read_text(encoding="utf-8"))
# Lo que tiene forma de inventario: cada objeto, y cada bloque que no diga `item: false`.
hay = set()
for ns in sorted(carry.glob("data/*")):
    for k in ("item", "block"):
        for p in sorted((ns/"sunrise"/k).rglob("*.json")):
            if k == "item" or leer(p).get("item") is not False: hay.add(f"{ns.name}:{p.relative_to(ns/'sunrise'/k).with_suffix('').as_posix()}")
corto = {}
for i in sorted(hay): corto.setdefault(i.split(":")[1], i)
de_nombre = lambda x: x if x in hay else corto.get(x)

P, B, propias = con_librerias(jar)
# Qué objeto guarda cada campo fijo del mod: el nombre escrito al lado al darlo de alta, el del campo del que sale, o el suyo.
AJENO = r"(TagKey|ResourceKey|ResourceLocation|Identifier|String|List|Set|Map|CreativeModeTab\w*|Properties|DeferredRegister[\$\w]*|Logger|ItemId|BlockId|BlockItemId);$|^[\[IJFDZSBC]"
campos, orden = {}, []
def apunta_campos(clase):
    cand = ref = None
    for l in P[clase]["metodos"].get(("<clinit>", "()V"), "").split("\n"):
        if m := re.search(r"ldc\S*\s.*// String (\S+)$", l): cand = de_nombre(m[1]) or cand
        elif m := re.search(r"(getstatic|putstatic)\s.*// Field (?:([\w/$]+)\.)?\"?([\w$]+)\"?:(\S+)", l):
            k = (m[2] or clase, m[3])
            if m[1] == "getstatic": ref = campos.get(k) or ref; continue
            if not re.search(AJENO, m[4]) and (i := de_nombre(m[3].lower()) or cand or ref):
                campos[k] = i
                if i not in orden: orden.append(i)
            cand = ref = None
for _ in range(2):
    for c in sorted(propias, key=lambda c: (not re.search(r"(?i)item|block", c), c)): apunta_campos(c)

TAB = "Lnet/minecraft/world/item/CreativeModeTab$Builder;"
obj = lambda i: Cosa("objeto", (i,))
def lista(x=()): o = Obj("List"); o.campos["lista"] = list(x); return o
class Lector(Registro):
    def __init__(s, P, B): super().__init__(P, B); s.tabs, s.vanilla, s.nombres, s.ciego = [], [], [], 0
    def fijo(s, c, campo, tipo=""):
        d = c
        while d in s.clases and campo not in s.clases[d]["campos"]: d = s.clases[d]["madre"]
        return obj(campos[(d, campo)]) if (d, campo) in campos else super().fijo(c, campo, tipo)
    def raro(s, op, com, num, p, v, c):
        if op == "putstatic":
            k, _, campo = com.removeprefix("Field ").rpartition(":")[0].replace('"', "").rpartition(".")
            if (k or c, campo) in campos: s.fijos[(k or c, campo)] = obj(campos[(k or c, campo)]); p.pop(); return None
        return super().raro(op, com, num, p, v, c)
    def ids(s, x, hondo=0):
        """Los objetos que nombra un valor; [] si no se sabe."""
        if hondo > 6: return []
        if isinstance(x, str): return [de_nombre(x)] if de_nombre(x) else []
        if isinstance(x, Cosa):
            if x.que == "objeto": return [x.args[0]]
            if m := re.fullmatch(r"net/minecraft/world/(?:item/Items|level/block/Blocks)\.([A-Z0-9_]+)", x.que): return ["minecraft:" + m[1].lower()]
            if ES(x):
                try: return s.ids(s.lam(x), hondo + 1)
                except FALLOS: return []
        if isinstance(x, Obj):
            for n, o in s.altas.items():
                if o is x and de_nombre(n): return [de_nombre(n)]
        if isinstance(x, (Cosa, Obj)):
            for y in x.args:
                if r := s.ids(y, hondo + 1): return r
        return []
    def llama(s, c, nombre, desc, yo, args, hondo=0):
        if desc.endswith(")" + TAB) and not (isinstance(yo, Obj) and yo.clase == "Pestana"):
            o = Obj("Pestana"); o.campos.update(objetos=[], nombre=s.nombres[-1] if s.nombres else None); s.tabs.append(o); return o
        o = next((x for x in args if isinstance(x, Obj) and x.clase == "Salida"), None)
        if o is None or c not in s.clases: return super().llama(c, nombre, desc, yo, args, hondo)
        # Un método del mod que mete variantes de un objeto (con componentes): si no sale ninguna en papel, va el objeto a secas.
        uno = next((r[0] for x in (yo, *args) if x is not o and isinstance(x, Cosa) and x.que == "objeto" for r in [s.ids(x)]), None)
        antes = len(o.campos["donde"]); y = super().llama(c, nombre, desc, yo, args, hondo)
        if uno and len(o.campos["donde"]) == antes: s.mete(o.campos["donde"], "accept", (obj(uno),))
        return y
    def mete(s, donde, n, a):
        """Una llamada a la salida de una pestaña: `accept`, `acceptAll`, `add`, `addAfter`, `prepend`…"""
        if not re.match(r"(accept|add|prepend|insert)", n): return
        ancla = None
        if n.endswith(("After", "Before")) and len(a) > 1: ancla, a = (s.ids(a[0]) or [None])[0], a[1:]
        cosas = []
        for x in a:
            if isinstance(x, Cosa) and re.search(r"TabVisibility", x.que): continue
            if isinstance(x, Obj) and "lista" in x.campos: cosas += x.campos["lista"]
            elif isinstance(x, list): cosas += x
            else: cosas.append(x)
        nuevos = []
        for x in cosas:
            r = s.ids(x)
            if r: nuevos.append(r[0])
            else: s.ciego += 1
        k = donde.index(ancla) + n.endswith("After") if ancla in donde else 0 if n.startswith("prepend") else len(donde)
        donde[k:k] = [i for i in dict.fromkeys(nuevos) if i not in donde]
    def contesta(s, _, k, n, d, yo, a):
        u = k.rsplit("/", 1)[-1]
        if isinstance(yo, Cosa) and yo.que == "objeto":
            if n in ("get", "value", "asItem", "asBlock", "asStack", "toStack", "getDefaultInstance"): return yo
        if isinstance(yo, Obj) and yo.clase == "Pestana":
            if n in ("title", "icon", "displayItems"): yo.campos[n] = a[0]
            return yo
        if isinstance(yo, Obj) and yo.clase == "Salida": s.mete(yo.campos["donde"], n, a); return None
        if u == "Component" and n in ("translatable", "literal"): return Cosa("texto", a[:1])
        if n in ("modifyEntriesEvent", "modifyOutputEvent") and a: return Cosa("suceso", a[:1])
        if isinstance(yo, Cosa) and yo.que == "suceso" and n == "register" and a and ES(a[-1]):
            o = Obj("Salida"); o.campos["donde"] = []; s.vanilla.append((yo.args[0], o.campos["donde"]))
            try: s.lam(a[-1], o)
            except FALLOS: s.ciego += 1
            return None
        if n in ("register", "registerForHolder"):
            if a and isinstance(a[-1], Obj) and a[-1].clase == "Pestana": a[-1].campos["nombre"] = s.nombre(a[-2]) if len(a) > 1 else None; return a[-1]
            f = next((x for x in a if ES(x) and x.args[0][1] in s.clases and any(m[0] == x.args[0][2] and "CreativeModeTab" in t for m, t in s.clases[x.args[0][1]]["metodos"].items())), None)
            if f:   # el registro de NeoForge: se crea la pestaña ya, con su nombre
                s.nombres.append(next((x for x in a if isinstance(x, str)), None))
                try: s.lam(f)
                except FALLOS: s.ciego += 1
                s.nombres.pop(); return Cosa("alta", a)
        # Un mapa con objetos por clave: `Registro` los distingue por cómo se escriben, y dos objetos iguales se escriben igual.
        if isinstance(yo, Obj) and "mapa" in yo.campos and a and isinstance(a[0], Obj) and n in ("put", "get", "containsKey"):
            m = yo.campos["mapa"]; q = f"obj{id(a[0])}"; va = m[q][1] if q in m else None
            if n == "put": m[q] = a
            return int(q in m) if n == "containsKey" else va
        if u in ("Sets", "Lists", "ObjectLinkedOpenHashSet") and n.startswith("new"): return lista()
        if u == "Maps" and n.startswith("new"): o = Obj("Map"); o.campos["mapa"] = {}; return o
        if isinstance(yo, Obj) and "lista" in yo.campos and n in ("stream", "toList", "map", "filter", "sorted", "collect"):
            l = yo.campos["lista"]
            if n == "map" and ES(a[0]): return lista(s.lam(a[0], x) for x in l)
            if n == "filter" and ES(a[0]): return lista(x for x in l if s.lam(a[0], x))
            return yo
        if isinstance(yo, list) and n == "stream" or u == "Arrays" and n == "stream": return lista(yo if yo is not None else a[0])
        if u in ("List", "Set", "ImmutableList", "ImmutableSet") and n == "of": return lista(a[0] if len(a) == 1 and isinstance(a[0], list) else a)
        return super().contesta(_, k, n, d, yo, a)

s = Lector(P, B); fallos = []
def intenta(f, *x):
    s.pasos = 0
    try: f(*x); return True
    except FALLOS as y: fallos.append(repr(y)[:120]); return False
# Se corre todo lo que hable de pestañas: los fijos de la clase, sus métodos sin nada y el arranque de Fabric.
for c in sorted(propias):
    if not any("CreativeModeTab" in t or "ItemGroupEvents" in t for t in P[c]["metodos"].values()): continue
    if ("<clinit>", "()V") in P[c]["metodos"] and c not in s.listas: s.listas.add(c); intenta(s.llama, c, "<clinit>", "()V", None, ())
    for (n, d), t in list(P[c]["metodos"].items()):
        if n in ("<clinit>", "<init>", "{}") or d != "()V" or not t: continue   # «{}» es el clinit repetido
        if (n, d) in P[c]["fijos"]: intenta(s.llama, c, n, d, None, ())
        elif n == "onInitialize": intenta(s.llama, c, n, d, Obj(c), ())
propios = []
for t in s.tabs:
    donde = t.campos["objetos"]
    if ES(t.campos.get("displayItems")):
        o = Obj("Salida"); o.campos["donde"] = donde; antes = s.ciego
        if not intenta(s.lam, t.campos["displayItems"], Cosa("parametros"), o): s.ciego += 1
    propios.append(t)
# Lo añadido por sucesos: a la pestaña propia que sea; las de Minecraft quedan aparte.
def pestana_de(clave, hondo=0):
    if isinstance(clave, Obj) and clave.clase == "Pestana": return clave
    if isinstance(clave, Cosa) and re.search(r"CreativeModeTabs\.|ItemGroups\.", clave.que): return None
    for t in propios:
        if isinstance(clave, str) and t.campos["nombre"] and clave.split(":")[-1] == t.campos["nombre"].split(":")[-1]: return t
    if isinstance(clave, (Cosa, Obj)) and hondo < 6:
        for y in clave.args:
            if t := pestana_de(y, hondo + 1): return t
    return None
fuera = []
for clave, cosas in s.vanilla:
    t = pestana_de(clave)
    if t is None and len(propios) == 1 and not (isinstance(clave, Cosa) and re.search(r"CreativeModeTabs\.", clave.que)): t = propios[0]
    if t: t.campos["objetos"] += [i for i in cosas if i not in t.campos["objetos"]]
    else: fuera += cosas
# Un suceso de NeoForge sobre pestañas de Minecraft no se ejecuta: con él no se sabe qué se ha dejado fuera a propósito.
sucesos = any("BuildCreativeModeTabContentsEvent" in t for c in propias for t in P[c]["metodos"].values())

toml = (carry/"sunrise-mod.toml").read_text(encoding="utf-8")
yo, titulo_mod = (re.search(rf'^{k}\s*=\s*"((?:[^"\\]|\\.)*)"', toml, re.M)[1] for k in ("id", "name"))
tabs = []
for t in propios:
    items = [i for i in t.campos["objetos"] if i in hay or i.startswith("minecraft:")]
    if not any(i in hay for i in items): continue
    x = t.campos.get("title"); titulo = x.args[0] if isinstance(x, Cosa) and x.que == "texto" and isinstance(x.args[0], str) else titulo_mod
    nombre = (t.campos["nombre"] or titulo.rsplit(".", 1)[-1]).split(":")[-1]
    nombre = re.sub(r"[^a-z0-9_]+", "_", nombre.lower()).strip("_") or "tab"
    icono = s.ids(t.campos.get("icon")) if t.campos.get("icon") is not None else []
    tabs.append((nombre, {"title": titulo, "icon": icono[0] if icono else items[0], "items": items}))
puestos = {i for _, d in tabs for i in d["items"]}
resto = sorted(hay - puestos, key=lambda i: (orden.index(i) if i in orden else len(orden), i))
entera = bool(tabs) and len(tabs) == len(s.tabs) and not s.ciego and not sucesos
omitidos = [i for i in resto if i not in fuera] if entera else []
if len(omitidos) > len(hay) // 2: omitidos = []   # fuera más de la mitad: es que algo no se ha leído
resto = [i for i in resto if i not in omitidos]
if resto:
    nombre = re.sub(r"[^a-z0-9_]+", "_", yo.lower())
    if nombre in dict(tabs): nombre += "_resto"
    tabs.append((nombre, {"title": titulo_mod, "icon": resto[0], "items": resto}))
# El juego las pone por orden de nombre: si no coincide con el del mod, se numeran.
if [n for n, _ in tabs] != sorted({n for n, _ in tabs}): tabs = [(f"{k:02}_{n}", d) for k, (n, d) in enumerate(tabs)]
destino = carry/f"data/{yo}/sunrise/creative_tab"
for n, d in tabs:
    destino.mkdir(parents=True, exist_ok=True); (destino/f"{n}.json").write_text(json.dumps(d, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
propias_n = len(tabs) - bool(resto)
r = {"pestanas": {n: len(d["items"]) for n, d in tabs}, "propias": propias_n, "objetos": len(hay), "en_pestanas": len({i for _, d in tabs for i in d["items"]} & hay),
     "de_reserva": resto, "omitidos": omitidos, "sin_leer": s.ciego, "fallos": fallos}
(salida/"pestanas.json").write_text(json.dumps(r, indent=1) + "\n")
print(f"pestañas: {r['pestanas']}; {r['en_pestanas']}/{r['objetos']} objetos; de reserva {len(resto)}; fuera como en el mod {len(omitidos)}; sin leer {s.ciego}")
