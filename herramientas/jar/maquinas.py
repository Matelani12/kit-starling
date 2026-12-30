#!/usr/bin/env python3
"""maquinas.py SALIDA MOD.jar: máquinas con ventana propia, depósitos y recetas de su propio tipo. Después de aldeas.py y
antes de codigo.py. Escribe `maquinas.json` (lo usa codigo.py), los menús y las texturas de la ventana.

La ventana se saca ejecutándola en papel (papel.py): sirve para la de cualquier mod. El trabajo de la máquina lo hace
`comportamientos/maquina.rs`, que sabe de botones de empezar, pausar, seguir y parar, y de depósitos que se llenan con
objetos; una máquina que trabaje de otra manera se queda fuera y lo dice informe.py."""
import json, pathlib, re, shutil, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Alto, Cosa, Obj, Papel, desmontar, tipos

salida, jar = map(pathlib.Path, sys.argv[1:3]); raiz = salida/"carry"; z = zipfile.ZipFile(jar); nombres = set(z.namelist())
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
def acaba(ms): (salida/"maquinas.json").write_text(json.dumps(ms, indent=1, ensure_ascii=False) + "\n", encoding="utf-8"); sys.exit()
if not any(b"AbstractContainerMenu" in z.read(n) for n in nombres if n.endswith(".class")): acaba([])
P = desmontar(jar); JUEGO = re.compile("net/minecraft/|com/mojang/")
bajo = lambda c: re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", c).lower()
def hija(c, base):
    while c in P: c = P[c]["madre"]
    return c.endswith("/" + base)
MIRA = Papel(P)
def texto(c, *ms):   # código de esos métodos, buscando también en las clases de las que sale
    qs = [MIRA.busca(c, m) for m in ms]; return "\n".join(t for q in qs if q for (n, _), t in P[q[0]]["metodos"].items() if n == q[1])
def numeros(t): return [int(a or b) for a, b in re.findall(r"// long (-?\d+)l|\b[sb]ipush\s+(-?\d+)", t)]
def objeto(x, ns):   # un campo de objeto, bloque o etiqueta -> su nombre
    if isinstance(x, str): return x
    m = re.search(r"([\w$/]+)\.([A-Z][A-Z0-9_]+)$", x.que) if isinstance(x, Cosa) else None
    if m: return ("minecraft" if JUEGO.match(m[1]) else ns) + ":" + m[2].lower()
    return next((r for a in (x.args if isinstance(x, Cosa) else ()) if (r := objeto(a, ns))), None)
def etiqueta(i, tipo="item", vistos=()):   # los objetos de una etiqueta del mod, uno a uno
    ns, _, n = i.partition(":"); f = f"data/{ns}/tags/{tipo}/{n}.json"
    if f not in nombres or i in vistos: return []
    vs = [v if isinstance(v, str) else v["id"] for v in json.loads(z.read(f))["values"]]
    return [y for v in vs for y in (etiqueta(v[1:], tipo, (*vistos, i)) if v[0] == "#" else [v])]

def neutro(p, c, nombre, desc, yo, args):
    """Lo de Minecraft y las librerías que hace falta saber para leer una ventana."""
    k = c.rsplit("/", 1)[-1]
    if k == "Identifier" and nombre == "fromNamespaceAndPath": return f"{args[0]}:{args[1]}"
    if k == "TagKey" and nombre == "create": return Cosa("etiqueta", (args[1],))
    if k in ("Mth", "Math"):
        a = [p.n(x) for x in args]
        if nombre == "clamp": return max(a[1], min(a[2], a[0]))
        if nombre in ("min", "max"): return (min if nombre == "min" else max)(a)
        if nombre in ("ceil", "floor"): return -int(-a[0] // 1) if nombre == "ceil" else int(a[0] // 1)
    if k == "SimpleEnergyStorage":
        if nombre == "<init>": yo.campos |= dict(zip(("capacity", "maxInsert", "maxExtract"), args)) | {"amount": 0}; return None
        if nombre in ("getAmount", "getCapacity"): return yo.campos.get(nombre[3:].lower(), 0)
    if nombre in ("getX", "getY", "getWidth", "getHeight") and isinstance(yo, Obj) and len(yo.args) > 3: return yo.args[("getX", "getY", "getWidth", "getHeight").index(nombre)]
    if nombre in ("addRenderableWidget", "addRenderableOnly", "addWidget", "addSlot") and args: return args[0]
    return NotImplemented

def ventana(b, e, ns):
    """La ventana de una máquina: huecos, tamaño, dibujos, botones y barras."""
    nueva = re.search(r"\bnew\b.*// class (\S+)", texto(e, "createMenu")); menu = nueva and nueva[1]
    if not menu or not hija(menu, "AbstractContainerMenu"): return None
    p = Papel(P, neutro); be = p.crear(e, None, Cosa("pos"), Cosa("estado"))
    ini = next((d for (n, d) in P[menu]["metodos"] if n == "<init>" and "ContainerData;" in d), None) or max((d for (n, d) in P[menu]["metodos"] if n == "<init>"), key=len)
    datos = next((x for x in be.campos.values() if isinstance(x, Obj) and p.busca(x.clase, "getCount")), None)
    jug = Cosa("jugador"); args = [jug if "Inventory;" in t else datos if "ContainerData;" in t else 1 if t == "I" else be for t in tipos(ini)]
    p.llamadas.clear(); m = p.crear(menu, ini, *args); huecos, suyo = [], []
    for s in [a[0] for c, n, _, a in p.llamadas if n == "addSlot"]:
        if not isinstance(s, Obj): return None
        nums = [x for x in s.args if isinstance(x, int)]; cont = next((x for x in s.args if not isinstance(x, int)), None)   # Slot(contenedor, índice, x, y)
        (suyo if cont is jug else huecos).append({"i": nums[0], "en": nums[1:3], "s": s})
    if sorted(h["i"] for h in huecos) != list(range(len(huecos))) or len(suyo) != 36: return None
    huecos.sort(key=lambda h: h["i"]); suyo.sort(key=lambda h: (h["i"] < 9, h["i"]))   # como los numera Starling: mochila y luego barra
    for h in huecos:
        h["deja"] = None; s = h.pop("s")
        if s.clase in P and p.busca(s.clase, "mayPlace"):
            p.llamadas.clear(); r = p.llama(s.clase, "mayPlace", None, s, (Obj("pila"),))
            h["deja"] = [objeto(a[0], ns) if not (isinstance(a[0], Cosa) and a[0].que == "etiqueta") else "#" + a[0].args[0] for c, n, y, a in p.llamadas if n == "is"] if r == 0 else None
    for h in suyo: h.pop("s")
    # La pantalla es la clase que recibe ese menú al crearse.
    pan = next(((c, d) for c in P if hija(c, "AbstractContainerScreen") for (n, d) in P[c]["metodos"] if n == "<init>" and f"L{menu};" in d), None)
    if not pan: return None
    p.llamadas.clear(); t = Obj(pan[0]); t.campos |= {"menu": m, "leftPos": 0, "topPos": 0}
    p.llama(pan[0], "<init>", pan[1], t, tuple(m if menu in x else Cosa("arg") for x in tipos(pan[1])))
    alto = next((a for c, n, _, a in p.llamadas if n == "<init>" and c.endswith("AbstractContainerScreen")), ()); wh = [x for x in alto if isinstance(x, int)]
    ancho, alto = wh[:2] if len(wh) >= 2 else (176, 166); t.campos |= {"imageWidth": ancho, "imageHeight": alto, "width": ancho, "height": alto}
    p.llamadas.clear(); botones, tanques = [], []
    try: p.llama(pan[0], "init", "()V", t, ())
    except Alto: pass
    for c, n, y, a in p.llamadas:
        if n.startswith("add") and a and isinstance(a[0], Obj) and p.es(a[0].clase, "Button"):
            clave = next((x.args[0] for x in a[0].args if isinstance(x, Cosa) and "translatable" in x.que and x.args), "")
            ayuda = next((x for _, n2, y2, a2 in p.llamadas if n2 == "setTooltip" and y2 is a[0] for x in [literal(a2[0])] if x), "")
            dib = next((x for x in a[0].campos.values() if isinstance(x, str) and x.endswith(".png")), None)
            botones.append({"en": list(a[0].args[:4]), "accion": clave.rsplit(".", 1)[-1], "dibujo": dib, "ayuda": ayuda})
        # Un tanque: algo que se pinta en un rectángulo y lleva dentro un depósito de líquido.
        q = a[0].campos if n == "addRenderableOnly" and a and isinstance(a[0], Obj) else {}
        if {"x", "y", "width", "height"} <= set(q) and (dep := next((x for x in q.values() if isinstance(x, Obj) and p.busca(x.clase, "getCapacity")), None)):
            tanques.append({"caja": [q[k] for k in ("x", "y", "width", "height")], "tope": p.llama(dep.clase, "getCapacity", None, dep, (None,))})
    def pinta():
        p.llamadas.clear(); p.pasos = 0
        try: p.llama(pan[0], "extractBackground", None, t, (Obj("lienzo"), -999, -999, 0.0))
        except Alto: pass
        return [(n, a) for c, n, _, a in p.llamadas if n in ("blit", "blitSprite", "fillGradient", "fill", "fakeItem")]
    vacio = pinta(); fondo = next((a for n, a in vacio if n == "blit"), None)
    if not fondo: return None
    def cajas(q):   # solo lo que se ve
        s = {}
        for n, a in q:
            tx = next((x for x in a if isinstance(x, str)), None); v = [p.n(x) for x in a if isinstance(x, (int, float))]
            if n == "blit" and len(v) >= 6 and v[4] > 0 and v[5] > 0: s[(tx, v[2], v[3])] = [*v[:2], *v[4:6]]
            elif n in ("fillGradient", "fill") and len(v) >= 5 and v[2] > v[0] and v[3] > v[1]: s[(None, v[4], v[-1])] = [v[0], v[1], v[2] - v[0], v[3] - v[1]]
        return s
    base = cajas(vacio); barras = []
    # Cada número de la máquina, solo: lo que aparece al subirlo es su barra, y su tope es donde deja de crecer.
    guarda = [(be, k) for k, v in be.campos.items() if type(v) is int] + [(o, "amount") for o in be.campos.values() if isinstance(o, Obj) and "amount" in o.campos]
    for o, k in guarda:
        antes = o.campos[k]
        def con(v):
            o.campos[k] = v; r = {a: b for a, b in cajas(pinta()).items() if a not in base}; o.campos[k] = antes; return r
        tope = max([x for x in o.campos.values() if type(x) is int] + [10000])   # el tope está entre los números de la propia máquina
        lleno = con(tope)
        if len(lleno) != 1: continue
        (que, caja), = lleno.items(); a, b = 1, tope
        igual = lambda v: (r := con(v)) and next(iter(r.values())) == caja
        # Las que no se limitan solas siguen creciendo: su tope es el número con nombre de máximo.
        maxi = [v for n, v in o.campos.items() if type(v) is int and v > 1 and n != k and re.search("(?i)max|cap", n)]
        exacto = next((v for v in sorted(maxi) if (r := con(v)) and (con(v - v // 50 - 1) or {que: 0}) != r and re.search("(?i)progress", k)), None)
        if exacto: b, caja = exacto, next(iter(con(exacto).values()))
        else:
            while a < b:
                c = (a + b) // 2
                if igual(c): b = c
                else: a = c + 1
        medio = next(iter(con(b // 2).values()), [caja[0], caja[1], 0, 0]); uno = con(1)
        lado = "derecha" if medio[2] != caja[2] else "arriba" if medio[1] != caja[1] else "abajo"
        # Con redondeo hacia arriba se llena antes del tope: se queda el número redondo más cercano de la máquina.
        cerca = [x for x in [v for v in o.campos.values() if type(v) is int] + [10000] if x >= b and x <= b * 1.1]
        barras.append({"campo": "energia" if k == "amount" else k, "caja": caja, "tope": min(cerca, default=b), "lado": lado, "sube": bool(uno), "dibujo": que[0], "de_uv" if que[0] else "de_color": list(que[1:])})
    grande = "// float 1.5f" in texto(pan[0], "extractSlot")
    sale = next((h["i"] for h in huecos if h["i"] and grande and grande_en(pan[0], p, m, h["i"])), None)
    return {"menu": menu, "ancho": ancho, "alto": alto, "fondo": next(x for x in fondo if isinstance(x, str)), "huecos": huecos, "jugador": suyo, "botones": botones, "tanques": tanques, "barras": barras,
            "grande": grande, "sale": sale, "titulo": [8, 8] if "getDisplayName:" in texto(pan[0], "extractLabels") else None}, be
def grande_en(c, p, m, i):   # ¿es el hueco que la pantalla dibuja más grande?
    q = p.busca(c, "isOutputSlot"); o = Obj(c); o.campos["menu"] = m; h = Obj("hueco"); h.campos["index"] = i
    return bool(q and p.llama(c, "isOutputSlot", None, o, (h,)))
def literal(x):
    if isinstance(x, Cosa):
        if "Component.literal" in x.que: return x.args[0]
        return next((r for a in x.args if (r := literal(a))), None)

def trabajo(e, be, v, ns):
    """Los depósitos y los tiempos de una máquina que empieza, pausa, sigue y para. None si no trabaja así."""
    if not all(texto(e, f"{x}Process") for x in ("start", "pause", "resume", "stop")) or not texto(e, "addEnergy"): return None
    hueco = {}   # nombre del hueco -> número: `energyStack()` es `getItem(2)`
    for k in ("energyStack", "resultStack", "ingredientStack", "ingredientAfterStack", "fluidStack", "redstoneStack", "radiantDustStack"):
        if (t := texto(e, k)) and (q := re.search(r"iconst_(\d)", t)): hueco[k] = int(q[1])
    if not {"energyStack", "resultStack"} <= set(hueco): return None
    escala = lambda m: (lambda s: (s[0], s[-1]) if len(s) > 1 else (0, 0))(sorted(int(x) for x in re.findall(r"// long (\d+)l|(?:sipush\s+)(\d+)", texto(e, m)) for x in x if x and int(x) >= 1000))
    en = [n for n in numeros(texto(e, "addEnergy")) if 5 < n < 10**6]; objs = [objeto(Cosa(x), ns) for x in re.findall(r"// Field (\S+?\.\w+):L\S*/(?:Item|Block);", texto(e, "addEnergy"))]
    todos = [i for h in v["huecos"] if h["i"] == hueco["energyStack"] for d in h["deja"] or [] for i in (etiqueta(d[1:]) if d[0] == "#" else [d])]
    gasta = sorted(n for n in numeros(texto(e, "consumeEnergy")) if n > 5); paso, tope = escala("validateEnergyAmount")
    D = [{"campo": "energia", "hueco": hueco["energyStack"], "da": [[i, en[0] if i in objs else en[1]] for i in todos], "con_corriente": 5, "tope": tope, "minimo": numeros(texto(e, "hasRequiredEnergyAmount"))[0],
          "gasta": gasta[0], "gasta_corriente": gasta[-1], "cada": 1, "paso": paso, "exacto": False, "deja": "", "trabajando": False}]
    if "fluidStack" in hueco and texto(e, "fillWater"):
        q = 81; llena = min(n for n in numeros(texto(e, "fillWater")) if n > 5); paso, tope = escala("validateFluidAmount")   # Fabric cuenta 81 gotas por mB
        D.append({"campo": "agua", "hueco": hueco["fluidStack"], "da": [["minecraft:water_bucket", llena // q]], "con_corriente": 1, "tope": tope, "minimo": numeros(texto(e, "hasEnoughWater"))[0],
                  "gasta": numeros(texto(e, "consumeWater"))[0] // q, "gasta_corriente": numeros(texto(e, "consumeWater"))[0] // q, "cada": 1, "paso": paso, "exacto": False, "deja": "minecraft:bucket", "trabajando": False, "parte": q})
    tic = texto(e, "tick")
    if "radiantDustStack" in hueco:
        paso, tope = escala("checkForEnoughRadiantDustAndConsumeSingle"); obj = objeto(Cosa(re.search(r"// Field (\S+\.RADIANT_DUST)", tic)[1]), ns)
        D.append({"campo": "dustParticleCount", "hueco": hueco["radiantDustStack"], "da": [[obj, int(re.search(r"dustParticleCount:I\n.*sipush\s+(\d+)\n.*iadd", tic)[1])]], "con_corriente": 1, "tope": tope,
                  "minimo": int(re.search(r"dustParticleCount:I\n.*bipush\s+(\d+)\n.*if_icmp", tic)[1]), "gasta": 1, "gasta_corriente": 1, "cada": 20, "paso": paso, "exacto": True, "deja": "", "trabajando": True})
    if "redstoneStack" in hueco:
        paso, tope = escala("validateRedstoneAmount")
        D.append({"campo": "redstone", "hueco": hueco["redstoneStack"], "da": [["minecraft:redstone", 10]], "con_corriente": 1, "tope": tope, "minimo": 0, "gasta": 1, "gasta_corriente": 1, "cada": 20, "paso": paso, "exacto": False, "deja": "", "trabajando": True})
    dura = next(x for k, x in be.campos.items() if k.lower().startswith("maxprogress"))
    return {"depositos": D, "dura": dura, "sale": hueco["resultStack"], "entra": [hueco[k] for k in ("ingredientStack", "ingredientAfterStack") if k in hueco]}

def dibujos(e):
    """Los objetos que se ven encima de la máquina: (hueco, x, z, tamaño)."""
    c = next((c for c in P if any(n == "submit" for n, _ in P[c]["metodos"]) and any(f"L{e};" in d for (_, d) in P[c]["metodos"])), None)
    if not c: return None, []
    cod = texto(c, "extractRenderState"); orden = [int(a) if a else int(q[1]) if (q := re.search(r"iconst_(\d)", texto(e, b))) else None for a, b in re.findall(r"iconst_(\d)\n.*\.getItem:\(I\)|\.(\w+Stack):\(\)", cod)]; campo = re.findall(r"// Field \S*?\.(\w+RenderState):", texto(c, "extractRenderState")); cual = dict(zip(campo, orden)); fuera = []
    p = Papel(P, neutro); r = Obj(c); firma = next(d for (n, d) in P[c]["metodos"] if n == "submit" and "PoseStack" in d); st = Obj(next(x for x in re.findall(r"L([^;]+);", firma) if x in P))
    for k in cual: st.campos[k] = Cosa(k)
    ent = Obj("entidad"); st.campos["entity"] = ent; p.fuera = lambda q, c2, n, d, y, a: Cosa("mundo") if n == "getLevel" else neutro(q, c2, n, d, y, a)
    try: p.llama(c, "submit", firma, r, (st, Cosa("pose"), Cosa("cola"), Cosa("camara")))
    except Alto: return None, []
    tr, es = [], []
    for c2, n, y, a in p.llamadas:
        if n == "pushPose": tr, es = [], []
        elif n == "translate": tr.append(a)
        elif n == "scale": es.append(a[0])
        elif n == "submit" and isinstance(y, Cosa) and y.que in cual:
            q = 1.0
            for x in es: q *= x
            if cual[y.que] is not None and tr: fuera.append([cual[y.que], round(tr[-1][0], 4), round(tr[-1][1], 4), round(tr[-1][2], 4), round(q, 4)])
    return c, fuera

ms, fallan = [], []
for b, a in altas.items():
    c = a.get("clase"); nueva = next((x for x in re.findall(r"\bnew\b.*// class (\S+)", texto(c, "newBlockEntity")) if x in P), None) if c in P else None
    ns = next((q.parent.parent.parent.name for q in (raiz/"data").glob(f"*/sunrise/block/{b}.json")), None)
    if not nueva or not ns or "Guarda" in (a.get("piezas") or {}) or not texto(nueva, "createMenu"): continue
    try: v = ventana(b, nueva, ns)
    except (Alto, IndexError, KeyError, StopIteration, TypeError) as x: v = None; print(f"ventana de {b}: no se entiende ({type(x).__name__} {x})")
    if not v: fallan.append(b); continue
    v, be = v; t = trabajo(nueva, be, v, ns)
    if not t: fallan.append(b); continue
    # Sus recetas: las del tipo que usa la clase, leídas del .jar.
    campo = re.search(r"// Field (\S+)\.(\w+):L\S*RecipeType;", texto(nueva, "<init>")); tipo = campo and re.search(r"// String (\S+)\n(?:(?!.*// String).*\n)*?.*putstatic\s+#\d+\s+// Field (?:\S+?\.)?" + campo[2] + ":", texto(campo[1], "<clinit>"))
    tipo = tipo and (tipo[1] if ":" in tipo[1] else f"{ns}:{tipo[1]}"); recetas = []
    for f in sorted(nombres):
        if not re.match(r"data/[^/]+/recipe/.*\.json$", f): continue
        r = json.loads(z.read(f))
        if r.get("type") != tipo: continue
        res = next(x for x in r.values() if isinstance(x, dict) and "id" in x); entra = []
        for k, x in r.items():
            if k == "type" or x is res: continue
            entra.append([y for i in (x if isinstance(x, list) else [x]) for y in (etiqueta(i[1:]) if i[0] == "#" else [i])])
        recetas.append({"entra": entra, "sale": res["id"], "cuantos": res.get("count", 1)})
    bd = json.loads((raiz/f"data/{ns}/sunrise/block/{b}.json").read_text()); prop = next((k for k, x in bd.get("state_properties", {}).items() if x.get("type") == "enum"), None)
    valores = bd["state_properties"][prop]["values"] if prop else []; salen = {r["sale"] for r in recetas}
    # Texturas de la ventana: Starling solo dibuja las que están entre los `sprites`.
    def pasa(tx):
        if not tx or not tx.endswith(".png"): return tx
        n, _, r = tx.partition(":"); corto = r.removeprefix("textures/gui/").removesuffix(".png"); d = raiz/f"assets/{n}/textures/gui/sprites/{corto}.png"; f = f"assets/{n}/{r}"
        if f in nombres and not d.is_file(): d.parent.mkdir(parents=True, exist_ok=True); d.write_bytes(z.read(f))
        return f"{n}:{corto}"
    v["fondo"] = pasa(v["fondo"])
    for x in v["botones"] + v["barras"]: x["dibujo"] = pasa(x["dibujo"])
    for h in v["huecos"]:
        if h["deja"]: h["deja"] = sorted({i for d in h["deja"] for i in (etiqueta(d[1:]) if d[0] == "#" else [d])})
    pintor, encima = dibujos(nueva)
    ms.append({"bloque": f"{ns}:{b}", "tipo": f"{ns}:{b}", "ventana": v, **t, "recetas": recetas, "tipo_receta": tipo, "propiedad": prop,
               "valores": {i: x for x in valores for i in (f"{ns}:{x}", f"{ns}:{x}_block") if i in salen}, "vacio": bd.get("default_state", {}).get(prop) if prop else None,
               "corriente": next((k for k in bd.get("state_properties", {}) if "powered" in k), None), "giro": "getClockWise" in texto(c, "getStateForPlacement"), "pintor": pintor, "encima": encima})
    m = raiz/f"data/{ns}/sunrise/menu/{b}.json"; m.parent.mkdir(parents=True, exist_ok=True)
    m.write_text(json.dumps({"slots": len(v["huecos"]), "data_slots": 3 + 2 * len(t["depositos"]), "results": [t["sale"]]}) + "\n")
if ms or fallan: print("máquinas:", {m["bloque"]: f"{len(m['recetas'])} recetas, {len(m['ventana']['huecos'])} huecos, {len(m['ventana']['botones'])} botones, {len(m['ventana']['barras'])} barras" for m in ms}, "sin entender:", fallan)
acaba(ms)
