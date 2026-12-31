#!/usr/bin/env python3
"""gecko.py SALIDA MOD.jar [RECURSOS]: el ASPECTO de las criaturas hechas con GeckoLib (`.geo.json` y `.animation.json`).

El mod convertido no depende de GeckoLib: la geometría pasa a las mismas tablas de piezas y cubos que usa `modelos.py`, las
animaciones a tablas de claves que mueve `modelo.rs`, y qué animación toca sale de recorrer los `AnimationController` de la
criatura. Lo que no se entiende se queda fuera y se apunta en `gecko.json`. Escribe en `piezas/modelos.json`."""
import json, math, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import modelos
from modelos import Mod, R, lee_ins, miembro, corto_rs

PI_180 = math.pi / 180

# ── Geometría ───────────────────────────────────────────────────────────────────────────────────────────────────────────
# Marco de un modelo de Minecraft respecto al de Bedrock: x y z iguales, y' = 24 - y; los giros en grados, tal cual.
def giro(a, b, c):
    """Matriz Rz·Ry·Rx (radianes), el orden de `ModelPart`."""
    ca, sa, cb, sb, cc, sc = math.cos(a), math.sin(a), math.cos(b), math.sin(b), math.cos(c), math.sin(c)
    return [[cc * cb, cc * sb * sa - sc * ca, cc * sb * ca + sc * sa], [sc * cb, sc * sb * sa + cc * ca, sc * sb * ca - cc * sa], [-sb, cb * sa, cb * ca]]

def caras(o, s, g, espejo, uv, w, h):
    """[(4 esquinas, [u0, v0, u1, v1] en dieciseisavos)] de un cubo con UV por cara, como las dibuja GeckoLib."""
    x0, y0, z0 = (o[i] - g for i in range(3)); x1, y1, z1 = (o[i] + s[i] + g for i in range(3))
    # En el marco de Minecraft: «up» es la cara de y menor; este y oeste son las de x mayor y menor de Bedrock.
    lados = {"north": [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0)], "south": [(x1, y0, z1), (x0, y0, z1), (x0, y1, z1), (x1, y1, z1)],
             "west": [(x0, y0, z1), (x0, y0, z0), (x0, y1, z0), (x0, y1, z1)], "east": [(x1, y0, z0), (x1, y0, z1), (x1, y1, z1), (x1, y1, z0)],
             "up": [(x0, y0, z1), (x1, y0, z1), (x1, y0, z0), (x0, y0, z0)], "down": [(x0, y1, z0), (x1, y1, z0), (x1, y1, z1), (x0, y1, z1)]}
    fuera = []
    for nom, f in uv.items():
        if nom not in lados or "uv" not in f: continue
        lado = {"east": "west", "west": "east"}.get(nom, nom) if espejo else nom
        u, v = f["uv"]; du, dv = f.get("uv_size", [0, 0])
        e = lados[lado]
        if espejo: e = [e[1], e[0], e[3], e[2]]
        for _ in range(int(f.get("uv_rotation", 0)) // 90 % 4): e = e[1:] + e[:1]
        fuera.append((e, [u * 16 / w, v * 16 / h, (u + du) * 16 / w, (v + dv) * 16 / h]))
    return fuera

def geometria(j):
    """(piezas como las de modelos.py, ancho, alto, caras [(pieza, esquinas, uv)], {hueso: pieza}) de un `.geo.json`."""
    g = j["minecraft:geometry"][0] if "minecraft:geometry" in j else next(v for k, v in j.items() if k.startswith("geometry."))
    d = g.get("description", g); w, h = int(d.get("texture_width", d.get("texturewidth", 64))), int(d.get("texture_height", d.get("textureheight", 64)))
    huesos = {b["name"]: b for b in g.get("bones", [])}
    nada = [0.0] * 6 + [1.0] * 3
    piezas, sueltas, indice = [(0, "", nada, [])], [], {}
    def marco(p): return [p[0], 24 - p[1], p[2]]
    def baja(nom, madre, sitio_madre):
        b = huesos[nom]; p = marco(b.get("pivot", [0, 0, 0])); rot = [x * PI_180 for x in b.get("rotation", [0, 0, 0])]
        i = len(piezas); cubos = []; indice[nom] = i
        piezas.append((madre, nom, [p[k] - sitio_madre[k] for k in range(3)] + rot + [1.0] * 3, cubos))
        for n, c in enumerate(b.get("cubes", [])):
            o, s = c["origin"], c.get("size", [0, 0, 0]); infl = float(c.get("inflate", b.get("inflate", 0.0)))
            espejo = bool(c.get("mirror", b.get("mirror", False))); uv = c.get("uv", [0, 0])
            girado = any(c.get("rotation", [0, 0, 0]))
            pivote = marco(c.get("pivot", [0, 0, 0])) if girado else p
            caja = [o[0] - pivote[0], 24 - o[1] - s[1] - pivote[1], o[2] - pivote[2]]
            donde = i
            if girado:   # Minecraft gira piezas, no cubos: el cubo girado va en una suya
                donde = len(piezas)
                piezas.append((i, f"{nom}_r{n}", [pivote[k] - p[k] for k in range(3)] + [x * PI_180 for x in c["rotation"]] + [1.0] * 3, []))
            if isinstance(uv, dict):
                sueltas.extend((donde, e, t) for e, t in caras(caja, s, infl, espejo, uv, w, h))
            else:
                if any(x != int(x) for x in s): caja_uv = True   # GeckoLib redondea hacia abajo el UV de caja
                piezas[donde][3].append([int(uv[0]), int(uv[1]), int(espejo), *map(float, caja), *map(float, s), infl, infl, infl])
        for hijo, x in huesos.items():
            if x.get("parent") == nom: baja(hijo, i, p)
    for nom, b in huesos.items():
        if b.get("parent") not in huesos: baja(nom, 0, [0, 0, 0])
    return piezas, w, h, sueltas, indice

# ── Molang y claves ─────────────────────────────────────────────────────────────────────────────────────────────────────
FUN = {"sin": ("({0}).to_radians().sin()", 1), "cos": ("({0}).to_radians().cos()", 1), "abs": ("({0}).abs()", 1), "sqrt": ("({0}).sqrt()", 1),
       "floor": ("({0}).floor()", 1), "ceil": ("({0}).ceil()", 1), "round": ("({0}).round()", 1), "trunc": ("({0}).trunc()", 1), "exp": ("({0}).exp()", 1),
       "pow": ("({0}).powf({1})", 2), "min": ("({0}).min({1})", 2), "max": ("({0}).max({1})", 2), "mod": ("({0}) % ({1})", 2),
       "clamp": ("({0}).max({1}).min({2})", 3), "lerp": ("({0}) + (({1}) - ({0})) * ({2})", 3)}

def molang(texto):
    """El Rust (en `t`, segundos de la animación) de una cuenta sencilla, o ValueError."""
    fichas = re.findall(r"\d+\.?\d*(?:e-?\d+)?|\.\d+|[A-Za-z_][\w.]*|\S", texto.strip().rstrip(";").lower())
    pos = 0
    def ve(x=None):
        nonlocal pos
        f = fichas[pos] if pos < len(fichas) else ""
        if x is not None:
            if f != x: raise ValueError(f"se esperaba {x}")
            pos += 1
        return f
    def toma():
        nonlocal pos
        f = ve(); pos += 1; return f
    def suma():
        a = producto()
        while ve() in ("+", "-"): op = toma(); a = f"({a} {op} {producto()})"
        return a
    def producto():
        a = uno()
        while ve() in ("*", "/"): op = toma(); a = f"({a} {op} {uno()})"
        return a
    def uno():
        f = toma()
        if f == "-": return f"(-{uno()})"
        if f == "+": return uno()
        if f == "(": a = suma(); ve(")"); return a
        if re.match(r"\.?\d", f): return f"{float(f)!r}_f32"
        if f in ("query.anim_time", "q.anim_time", "query.life_time", "q.life_time"): return "t"
        if f == "math.pi": return "std::f32::consts::PI"
        if f.startswith("math.") and f[5:] in FUN:
            forma, n = FUN[f[5:]]; ve("("); a = [suma()]
            while ve() == ",": toma(); a.append(suma())
            ve(")")
            if len(a) != n: raise ValueError(f)
            return "(" + forma.format(*a) + ")"
        raise ValueError(f"no se sabe «{f}»")
    r = suma()
    if pos != len(fichas): raise ValueError("sobra texto")
    return r

CURVAS = ["linear", "step", "catmullrom"] + [f"ease{a}{b}" for b in ("sine", "quad", "cubic", "quart", "quint", "expo", "circ", "back", "elastic", "bounce") for a in ("in", "out", "inout")]

def valor(x):
    if isinstance(x, (int, float)): return ("k", float(x))
    try: return ("k", float(x))
    except ValueError: return ("f", molang(x))

def claves(canal):
    """[(tiempo, [x, y, z], curva, argumento)] de un canal de una animación."""
    if not isinstance(canal, dict) or set(canal) & {"vector", "pre", "post"}: canal = {"0": canal}
    fuera = []
    def pon(t, v, curva, arg):
        if isinstance(v, dict):
            curva = str(v.get("lerp_mode", v.get("easing", curva))).lower(); arg = (v.get("easingArgs") or [arg])[0]
            dos = "pre" in v and "post" in v   # un salto: justo antes y justo después; si no, en su momento
            if "pre" in v: pon(t - 0.0001 * dos, v["pre"], curva, arg)
            if "vector" in v: pon(t, v["vector"], curva, arg)
            if "post" in v: pon(t + 0.0001 * dos, v["post"], curva, arg)
            return
        if not isinstance(v, list): v = [v]
        v = [valor(x) for x in v]
        v += [v[0]] * (3 - len(v))
        curva = "linear" if curva == "none" else curva
        if curva not in CURVAS: raise ValueError(f"curva «{curva}»")
        fuera.append((t, v[:3], CURVAS.index(curva), None if arg is None else float(arg)))
    for t, v in sorted(canal.items(), key=lambda x: float(x[0])): pon(float(t), v, "linear", None)
    return fuera

def animaciones(j, indice, avisos, quien):
    """{nombre: (largo, bucle, [(pieza, qué, claves)])}; bucle: 0 una vez, 1 repite, 2 se queda al final."""
    fuera = {}
    for nom, a in j.get("animations", {}).items():
        canales, mal = [], []
        for hueso, ch in a.get("bones", {}).items():
            if hueso not in indice: mal.append(f"no hay hueso {hueso}"); continue
            for i, que in enumerate(("rotation", "position", "scale")):
                if que not in ch: continue
                try: canales.append((indice[hueso], i, claves(ch[que])))
                except (ValueError, TypeError, IndexError, AttributeError) as e: mal.append(f"{hueso}.{que}: {e}")
        if mal: avisos.append(f"{quien}: de «{nom}» no se hace {', '.join(sorted(set(mal))[:4])}")
        largo = float(a.get("animation_length") or max([c[2][-1][0] for c in canales if c[2]] + [0.0]))
        bucle = {True: 1, "true": 1, "loop": 1, "hold_on_last_frame": 2}.get(a.get("loop"), 0)
        fuera[nom] = (largo, bucle, canales, bool(mal))
    return fuera

# ── Recorrer el código ──────────────────────────────────────────────────────────────────────────────────────────────────
BITS = {"moving": 1, "water": 2, "swing": 4, "baby": 8, "stopped": 16}
SINONIMOS = {"isMoving": "moving", "method_5799": "water", "method_5681": "water", "method_5816": "water", "isInWater": "water", "isSwimming": "water",
             "isInWaterOrBubble": "water", "isUnderWater": "water", "method_6109": "baby", "isBaby": "baby", "field_6252": "swing", "swinging": "swing"}
RECURSOS = ("/class_2960", "/ResourceLocation", "/Identifier")
args_de = lambda d: re.findall(r"\[*(?:L[^;]+;|[ZBCSIJFD])", d[1:d.index(")")])

class Camino:
    """Recorre un método del mod por todas sus ramas. Cada camino: (condiciones, efectos, devuelto)."""
    def __init__(s, mod): s.mod, s.fijos, s.banderas, s.pasos = mod, {}, set(), 0

    def fijo(s, clase, campo):
        if clase not in s.fijos:
            s.fijos[clase] = {}
            q = s.mod.P.get(clase, {}).get("metodos", {}).get(("<clinit>", "()V"))
            if q:
                for _, ef, _r in s.corre(clase, q, []):
                    for e in ef:
                        if e[0] == "putstatic": s.fijos[e[1]][e[2]] = e[3]
                    break
        return s.fijos[clase].get(campo)

    def corre(s, clase, texto, args, hondo=0):
        ins = list(lee_ins(texto)); donde = {p: i for i, (p, *_x) in enumerate(ins)}
        local = {}; i = 0
        for a in args: local[i] = a; i += 1
        fuera, pila_de_caminos, vueltas = [], [(0, [], local, {}, [])], 0
        while pila_de_caminos and len(fuera) < 96:
            i, pila, local, cond, ef = pila_de_caminos.pop()
            while i < len(ins):
                vueltas += 1; s.pasos += 1
                if vueltas > 20000: return fuera
                pc, op, com, crudo = ins[i]; i += 1
                saca = lambda: pila.pop() if pila else None
                num = [t for t in crudo if re.fullmatch(r"-?\d+,?", t)]
                m = re.match(r"([aildf])(load|store)(?:_(\d))?$", op)
                if m:
                    n = int(m[3]) if m[3] is not None else int(num[-1])
                    if m[2] == "load": pila.append(local.get(n))
                    else: local[n] = saca()
                elif op.startswith("ldc"):
                    t, _, v = com.partition(" ")
                    if t == "String": pila.append(v)
                    elif t in ("float", "double", "long", "int"): pila.append(float(v.rstrip("dfl")))
                    else: pila.append(None)
                elif re.match(r"[ifd]const_", op): pila.append(float(op.split("_")[1].replace("m1", "-1")))
                elif op in ("bipush", "sipush"): pila.append(float(num[-1]))
                elif op == "aconst_null": pila.append(None)
                elif op == "dup":
                    if pila: pila.append(pila[-1])
                elif op in ("pop", "pop2"): saca()
                elif op == "new":
                    c = com.removeprefix("class ").strip('"'); pila.append(["nuevo", c])
                elif op in ("anewarray", "newarray"): saca(); pila.append(None)
                elif op == "aastore": saca(); saca(); saca()
                elif op == "getstatic":
                    k, f, _t = miembro(com, clase)
                    if f == "STOPPED": pila.append(("STOPPED",))
                    elif k.endswith("$LoopType"): pila.append(("bucle", {"PLAY_ONCE": 0, "LOOP": 1, "HOLD_ON_LAST_FRAME": 2}.get(f)))
                    elif k in s.mod.propias and hondo < 3: pila.append(s.fijo(k, f))
                    else: pila.append(("campo", f))
                elif op == "putstatic": k, f, _t = miembro(com, clase); ef.append(("putstatic", k, f, saca()))
                elif op == "getfield":
                    k, f, t = miembro(com, clase); saca()
                    pila.append(("si", SINONIMOS.get(f, f)) if t == "Z" else ("campo", f))
                elif op == "putfield": saca(); saca()
                elif op.startswith("invoke"):
                    s.llama(clase, op, com, pila, ef, hondo)
                elif op.startswith("if") or op.startswith("tableswitch") or op.startswith("lookupswitch"):
                    if "switch" in op: break
                    salto = donde.get(int(num[-1]))
                    if op.startswith("if_"): b, a = saca(), saca(); v = a if b == ("STOPPED",) else b if a == ("STOPPED",) else None; v = ("si", "stopped") if v else None
                    else: v = saca()
                    # La condición es cierta cuando se salta (salta=True) o cuando se sigue.
                    salta = op in ("ifne", "if_acmpeq", "if_icmpeq", "ifnonnull")
                    if isinstance(v, tuple) and v[0] == "si": nombre = v[1]
                    elif isinstance(v, tuple) and v[0] == "cmp": nombre = f"alt{pc}"
                    else: nombre = f"otra{pc}"
                    if op in ("ifnull", "ifnonnull"): nombre = "nulo"; salta = op == "ifnonnull"
                    if isinstance(v, float) and op in ("ifeq", "ifne"):
                        if (v == 0) == (op == "ifeq") and salto is not None: i = salto
                        continue
                    valores = [True, False]
                    if nombre in cond: valores = [cond[nombre]]
                    elif nombre == "nulo": valores = [True]
                    elif nombre not in BITS and not nombre.startswith("alt"):
                        if not nombre.startswith("otra"): s.banderas.add(nombre)
                        valores = [False]
                    for x in valores[1:]:
                        j = salto if x == salta else i
                        if j is not None: pila_de_caminos.append((j, list(pila), dict(local), {**cond, nombre: x}, list(ef)))
                    cond = {**cond, nombre: valores[0]}
                    if valores[0] == salta and salto is not None: i = salto
                elif op.startswith("goto"):
                    j = donde.get(int(num[-1]))
                    if j is None: break
                    i = j
                elif op.endswith("return"):
                    fuera.append((cond, ef, None if op == "return" else saca())); break
                elif op.startswith("dcmp") or op.startswith("fcmp") or op == "lcmp": saca(); saca(); pila.append(("cmp",))
                elif re.match(r"[ifd](add|sub|mul|div|rem)$", op): b, a = saca(), saca(); pila.append(None)
                elif op == "athrow": break
        return fuera

    def llama(s, clase, op, com, pila, ef, hondo):
        saca = lambda: pila.pop() if pila else None
        if op == "invokedynamic":
            d = com.rsplit(":", 1)[-1]
            a = [saca() for _ in args_de(d)][::-1]
            h = s.mod.asa(clase, com)
            pila.append(("lambda", h, a)); return
        k, n, d = miembro(com, clase)
        a = [saca() for _ in args_de(d)][::-1]
        yo = None if op == "invokestatic" else saca()
        ret = d.split(")")[1]
        pon = lambda v: pila.append(v) if ret != "V" else None
        if n == "<init>":
            if isinstance(yo, list) and yo[0] == "nuevo":
                c = yo[1]
                if c.endswith(RECURSOS):
                    t = f"{a[0]}:{a[1]}" if len(a) == 2 else a[0] if a and ":" in str(a[0]) else f"minecraft:{a[0] if a else ''}"
                    v = ("recurso", t)
                elif c.endswith("/AnimationController"): v = ("control", a); ef.append(v)
                else: v = ("objeto", c, a)
                for j, x in enumerate(pila):
                    if x is yo: pila[j] = v
            return
        if k.endswith(RECURSOS):
            if len(a) == 2: pon(("recurso", f"{a[0]}:{a[1]}"))
            elif a and isinstance(a[0], str): pon(("recurso", a[0] if ":" in a[0] else f"minecraft:{a[0]}"))
            else: pon(None)
            return
        if k.endswith("/RawAnimation"):
            if n == "begin": pon(("anim", ()))
            elif n in ("then", "thenLoop", "thenPlay", "thenPlayAndHold", "thenPlayXTimes") and isinstance(yo, tuple) and yo[0] == "anim":
                b = a[1][1] if n == "then" and isinstance(a[1], tuple) else {"thenLoop": 1, "thenPlayAndHold": 2}.get(n)
                pon(("anim", yo[1] + ((a[0], b),)))
            else: pon(yo)
            return
        if n in ("setAnimation", "setAndContinue"):
            ef.append(("pon", a[-1] if a else None))
            pon(("campo", "CONTINUE") if n == "setAndContinue" else None); return
        if n == "forceAnimationReset": ef.append(("reinicia",)); return
        if n == "setAnimationSpeed": ef.append(("velocidad", a[0] if a and isinstance(a[0], float) else None)); pon(yo); return
        if n in ("method_22905", "scale") and ret == "V" and d.startswith("(FFF)"):
            ef.append(("talla", a[0] if isinstance(a[0], float) else None)); return
        if n in ("withScale",): ef.append(("talla", a[0] if a and isinstance(a[0], float) else None)); pon(yo); return
        if n == "addRenderLayer" and a and isinstance(a[0], tuple) and a[0][0] == "objeto": ef.append(("capa", a[0][1])); pon(None); return
        if n == "equals" and ("STOPPED",) in (yo, a[0] if a else None): pon(("si", "stopped")); return
        if op != "invokespecial" or n != "<init>":
            q = s.mod.metodo(k, n, d) if k in s.mod.propias else None
            if q and ret.endswith("/PlayState;") and hondo < 3:
                caminos = s.corre(q[0], q[3], ([yo] if op != "invokestatic" else []) + a, hondo + 1)
                ef.append(("llama", caminos)); pon(None); return
        if ret == "Z": pon(("si", SINONIMOS.get(n, n)))
        elif ret != "V": pon(None)

def aplana(caminos):
    """Une cada camino con los de los métodos que llama."""
    for cond, ef, r in caminos:
        pend = [(cond, [])]
        for e in ef:
            if e[0] == "llama":
                pend = [({**c, **c2}, x + y) for c, x in pend for c2, y, _r in aplana(e[1]) if all(c.get(k, v) == v for k, v in c2.items())][:96]
            else: pend = [(c, x + [e]) for c, x in pend]
        for c, x in pend: yield c, x, r

def controles(mod, camino, entidad):
    """[[regla]] de los `AnimationController` de la criatura. Regla: (sí, no, animación|None=parar, bucle, velocidad, reinicia, toca)."""
    q = mod.metodo(entidad, "registerControllers")
    if not q: return []
    nuevos = []
    for _, ef, _r in camino.corre(q[0], q[3], [None, None])[:1]:
        nuevos = [e[1] for e in ef if e[0] == "control"]
    fuera = []
    for a in nuevos:
        fn = next((x for x in a if isinstance(x, tuple) and x[0] == "lambda"), None)
        if not fn or not fn[1]: continue
        _ref, k, n, d = fn[1]
        m = mod.metodo(k, n, d)
        if not m: continue
        yo = [None] if _ref != "REF_invokeStatic" else []
        reglas = []
        for cond, ef, r in aplana(camino.corre(m[0], m[3], yo + fn[2] + [None] * len(args_de(m[2])))):
            si = sum(b for k_, b in BITS.items() if cond.get(k_) is True); no = sum(b for k_, b in BITS.items() if cond.get(k_) is False)
            anim = bucle = None; vel = None; reinicia = False; toca = "mantiene"
            for e in ef:
                if e[0] == "pon" and isinstance(e[1], tuple) and e[1][0] == "anim" and e[1][1]: anim, bucle = e[1][1][0]; toca = "pon"
                elif e[0] == "velocidad": vel = e[1]
                elif e[0] == "reinicia": reinicia = True
            if isinstance(r, tuple) and r == ("campo", "STOP"): toca = "para"
            regla = (si, no, anim, bucle, vel, reinicia, toca)
            if regla not in reglas: reglas.append(regla)
        if any(x[6] == "pon" for x in reglas): fuera.append(reglas)
    return fuera

def genericos(nombres):
    """Sin controladores legibles: por el final del nombre de la animación."""
    def busca(*f): return next((n for x in f for n in nombres if n.rsplit(".", 1)[-1].lower() == x), None)
    quieto, anda, nada, ataca = busca("idle"), busca("walk", "move", "run"), busca("swim"), busca("attack")
    base = []
    if nada: base.append((3, 0, nada, 1, None, False, "pon"))
    if anda: base.append((1, 0, anda, 1, None, False, "pon"))
    base.append((0, 0, quieto, 1, None, False, "pon" if quieto else "para"))
    return ([base] if any(x[2] for x in base) else []) + ([[(20, 0, ataca, 0, None, True, "pon"), (0, 4, None, None, None, False, "mantiene")]] if ataca else [])

# ── Qué criaturas hay y con qué ─────────────────────────────────────────────────────────────────────────────────────────
def hija_de(mod, c, *finales):
    return any(x.endswith(finales) for x in mod.linea(c)) or any(mod.madre(x).endswith(finales) for x in mod.linea(c))

def parejas(mod):
    """{(clase, campo del tipo): clase del dibujo de GeckoLib} y los nombres con que se crean los tipos."""
    dibujos, nombres = {}, {}
    for c, n, d, t in mod.todos():
        tipo = None; textos = []
        for _, op, com, _n in lee_ins(t):
            if op.startswith("ldc") and com.startswith("String "): textos.append(com[7:])
            elif op == "putstatic" and n == "<clinit>":
                k, f, tp = miembro(com, c)
                if tp.endswith(("/class_1299;", "/EntityType;")):
                    validos = [x for x in textos if re.fullmatch(r"(?:[a-z0-9_.-]+:)?[a-z0-9_./-]+", x)]
                    if validos: nombres[(k, f)] = validos[-2:] if len(validos) > 1 and ":" not in validos[-1] else validos[-1:]
                textos = []
            elif op == "getstatic":
                k, f, tp = miembro(com, c)
                if tp.endswith(("/class_1299;", "/EntityType;", "/RegistryObject;", "/DeferredHolder;", "/RegistrySupplier;", "/Supplier;")): tipo = (k, f)
            elif op == "invokedynamic" and tipo and (a := mod.asa(c, com)):
                if a[0] == "REF_newInvokeSpecial" and hija_de(mod, a[1], "/GeoEntityRenderer"): dibujos[tipo] = a[1]; tipo = None
    return dibujos, nombres

def recurso(mod, camino, clase, final, nombre):
    """El recurso que devuelve el método `nombre` de `clase` (el camino en que nada especial pasa)."""
    for k in mod.linea(clase):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n != nombre or not t or "checkcast" in t and "getfield" not in t and "ldc" not in t and "getstatic" not in t: continue
            cs = [(c, r) for c, _e, r in camino.corre(k, t, [None] * 4) if isinstance(r, tuple) and r[0] == "recurso" and r[1].endswith(final)]
            if cs: return min(cs, key=lambda x: sum(x[0].values()))[1][1]

def datos_de(mod, camino, dibujo):
    """(geo, textura, animación, clase de la criatura, talla, talla de cría, brilla)."""
    iniciales = []
    for k in mod.linea(dibujo):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n == "<init>": iniciales += camino.corre(k, t, [None] * 8)[:1]
    efectos = [e for _, ef, _r in iniciales for e in ef]
    modelo = None; base = None
    for k in mod.linea(dibujo):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n != "<init>" or modelo: continue
            for _, op, com, _n in lee_ins(t):
                if op == "new":
                    c = com.removeprefix("class ").strip('"')
                    if c in mod.P and hija_de(mod, c, "/GeoModel", "/DefaultedEntityGeoModel", "/DefaultedGeoModel"): modelo = c
                    if "/Defaulted" in c or (c in mod.P and "/Defaulted" in mod.madre(c)): base = c
    nom = {"geo": ("getModelResource", ".geo.json"), "tex": ("getTextureResource", ".png"), "anim": ("getAnimationResource", ".animation.json")}
    r = {k: modelo and recurso(mod, camino, modelo, f, n) for k, (n, f) in nom.items()}
    r["tex"] = recurso(mod, camino, dibujo, ".png", "getTextureLocation") or recurso(mod, camino, dibujo, ".png", "method_3931") or r["tex"]
    if base:   # modelos «por convenio»: un solo nombre para los tres archivos
        ids = []
        for c, f in ((dibujo, None), (modelo, None)):
            for (n, d), t in mod.P.get(c or "", {}).get("metodos", {}).items():
                if n == "<init>":
                    textos = [com[7:] for _, op, com, _n in lee_ins(t) if op.startswith("ldc") and com.startswith("String ")]
                    if textos: ids.append(":".join(textos[-2:]) if len(textos) > 1 else textos[0])
        if ids:
            ns, _, p = ids[0].partition(":")
            for k, f in (("geo", f"geo/entity/{p}.geo.json"), ("tex", f"textures/entity/{p}.png"), ("anim", f"animations/entity/{p}.animation.json")):
                r[k] = r[k] or f"{ns}:{f}"
    entidad = None
    for c in (dibujo, modelo):
        for (n, d), t in mod.P.get(c or "", {}).get("metodos", {}).items():
            for x in args_de(d):
                x = x[1:-1] if x.startswith("L") else ""
                if x in mod.propias and mod.metodo(x, "registerControllers"): entidad = entidad or x
    # La talla: lo que escala el constructor, y lo que escala al dibujar según sea cría o no.
    base_t = math.prod([e[1] for e in efectos if e[0] == "talla" and e[1]] or [1.0])
    talla = [base_t, base_t]
    for (n, d), t in mod.P[dibujo]["metodos"].items():
        if not t or not re.search(r"method_22905|PoseStack\.scale", t) or "bridge" in n: continue
        cs = camino.corre(dibujo, t, [None] * 12)
        for i, cria in enumerate((False, True)):
            c = min((x for x in cs if x[0].get("baby", cria) == cria), key=lambda x: sum(v for k, v in x[0].items() if k != "baby"), default=None)
            if c: talla[i] *= math.prod([e[1] for e in c[1] if e[0] == "talla" and e[1]] or [1.0])
    brilla = any(e[0] == "capa" and e[1].endswith("AutoGlowingGeoLayer") for e in efectos)
    return r["geo"], r["tex"], r["anim"], entidad, talla, brilla

def lee_json(assets, t):
    ns, _, p = (t or ":").partition(":")
    f = assets/ns/p
    return json.loads(f.read_bytes().decode("utf-8-sig")) if p and f.is_file() else None

# ── Salida ──────────────────────────────────────────────────────────────────────────────────────────────────────────────
def rust_claves(cs):
    def v(x): return f"V::K({x[1]!r})" if x[0] == "k" else f"V::F(|t: f32| {x[1]})"
    return "&[" + ", ".join(f"Clave {{ t: {t!r}, v: [{', '.join(map(v, xs))}], curva: {c}, arg: {'None' if a is None else f'Some({a!r})'} }}" for t, xs, c, a in cs) + "]"

def rust_gecko(i, g):
    op = lambda x: "None" if x is None else f"Some({x!r})"
    t = f"static G{i}_ANIM: &[Anim] = &[\n"
    for nom, (largo, bucle, canales, _m) in g["anims"].items():
        t += f"    Anim {{ largo: {largo!r}, bucle: {bucle}, canales: &[\n" + "".join(f"        ({p}, {q}, {rust_claves(cs)}),\n" for p, q, cs in canales) + "    ] },\n"
    t += f"];\nstatic G{i}_CONTROL: &[&[Regla]] = &[\n"
    orden = list(g["anims"])
    for reglas in g["controles"]:
        t += "    &[\n"
        for si, no, anim, bucle, vel, reinicia, toca in reglas:
            a = orden.index(anim) if anim in orden else None
            que = 1 if toca == "para" or (toca == "pon" and a is None) else 0 if toca == "mantiene" else 2
            t += f"        Regla {{ si: {si}, no: {no}, que: {que}, anim: {a or 0}, bucle: {op(bucle)}, vel: {op(vel)}, reinicia: {str(reinicia).lower()} }},\n"
        t += "    ],\n"
    t += "];\n"
    caras_t = "".join(f"    ({p}, [{', '.join('[' + ', '.join(repr(float(x)) for x in e) + ']' for e in es)}], [{', '.join(repr(float(x)) for x in uv)}]),\n" for p, es, uv in g["caras"])
    return t + f"static G{i}_CARAS: &[Cara] = &[\n{caras_t}];\n"

def main(salida, jar):
    mod = Mod(jar); dibujos, nombres = parejas(mod)
    if not dibujos: return
    carry = salida/"carry"; assets = carry/"assets"; camino = Camino(mod)
    conocidos = {(p.parents[2].name, p.stem) for p in carry.glob("data/*/sunrise/entity_type/*.json")}
    pieza_c = salida/"piezas/criatura.json"
    declarado = pieza_c.read_text() if pieza_c.is_file() else ""
    hay = lambda t: (assets/t.split(":")[0]/f"textures/{t.split(':')[1]}.png").is_file()
    geckos, modelos_g, avisos, total_a, hechas_a = [], {}, [], 0, 0
    for tipo, dibujo in sorted(dibujos.items(), key=lambda x: x[1]):
        ident = nombres.get(tipo) or [tipo[1].lower()]
        corto = ident[-1].split(":")[-1]; ns = ident[-1].split(":")[0] if ":" in ident[-1] else ident[0] if len(ident) > 1 else None
        try:
            geo, tex, anim, entidad, talla, brilla = datos_de(mod, camino, dibujo)
            ns = ns or next((n for n, x in conocidos if x == corto), None) or (geo or ":").split(":")[0]
            ns = next((n for n, x in conocidos if x == corto and (n == ns or (ns, corto) not in conocidos)), ns)
            if (ns, corto) not in conocidos and f"{ns}:{corto}" not in declarado: avisos.append(f"{corto}: el mod convertido no tiene esa criatura: no se dibuja"); continue
            j = lee_json(assets, geo)
            if j is None: avisos.append(f"{corto}: no se sabe su geometría"); continue
            textura = tex and modelos.sprite(tex)
            if not textura or not hay(textura): avisos.append(f"{corto}: sin textura"); continue
            piezas, w, h, sueltas, indice = geometria(j)
            nom_m = modelos_g.setdefault(geo, {"nombre": f"g{len(modelos_g)}", "piezas": piezas, "w": w, "h": h})["nombre"]
            ja = lee_json(assets, anim)
            anims = animaciones(ja, indice, avisos, corto) if ja else {}
            if not ja: avisos.append(f"{corto}: sin animaciones")
            camino.banderas = set()
            ctl = controles(mod, camino, entidad) if entidad else []
            if not any(r[2] in anims for c in ctl for r in c):
                ctl = genericos(list(anims))
                if anims: avisos.append(f"{corto}: no se leen sus controladores: animaciones por el nombre")
            usadas = {r[2] for c in ctl for r in c if r[2]}
            if sin := sorted(set(anims) - usadas): avisos.append(f"{corto}: no se usan (dependen de algo que no se convierte): {', '.join(sin)}")
            if camino.banderas: avisos.append(f"{corto}: condiciones que se toman como «no»: {', '.join(sorted(camino.banderas))}")
            total_a += len(anims); hechas_a += sum(not a[3] for a in anims.values())
            luz = f"{textura}_glowmask" if brilla and hay(f"{textura}_glowmask") else None
            geckos.append({"tipo": f"{ns}:{corto}", "modelo": nom_m, "textura": textura, "brillo": luz, "talla": talla,
                           "caras": sueltas, "anims": anims, "controles": ctl})
        except (ValueError, KeyError, IndexError, TypeError, AttributeError, RecursionError, StopIteration) as e:
            avisos.append(f"{corto}: sin modelo ({type(e).__name__}: {e})")
    (salida/"gecko.json").write_text(json.dumps({"dibujos": len(geckos), "total": len(dibujos), "animaciones": [hechas_a, total_a], "avisos": sorted(set(avisos)),
        "criaturas": [{k: g[k] for k in ("tipo", "textura", "brillo", "talla", "controles")} | {"animaciones": list(g["anims"])} for g in geckos]}, indent=1, ensure_ascii=False) + "\n")
    print(f"geckolib: {len(geckos)} de {len(dibujos)} criaturas, animaciones {hechas_a}/{total_a}; avisos: {len(set(avisos))}")
    if geckos: escribe(salida, modelos_g, geckos)

def escribe(salida, modelos_g, geckos):
    """Añade las tablas de GeckoLib a la pieza de dibujo (la de modelos.py si ya está)."""
    p = salida/"piezas/modelos.json"; p.parent.mkdir(exist_ok=True)
    pieza = json.loads(p.read_text()) if p.is_file() else {"modulo": "modelo", "partes": "", "nombre": "Modelo", "cuenta": 0,
        "archivos": {"modelo_datos.rs": modelos.escribe({}, [], [], [])}, "ganchos": {"register_entity_renderers": "modelo::registrar(event.renderers);"}}
    t = "".join(modelos.escribe_modelo(m) for m in modelos_g.values()) + "".join(rust_gecko(i, g) for i, g in enumerate(geckos))
    t += "static GECKOS: &[Gecko] = &[\n" + "".join(
        f"    Gecko {{ tipo: {R(g['tipo'])}, modelo: &{g['modelo'].upper()}, textura: {R(g['textura'])}, brillo: {'Some(' + R(g['brillo']) + ')' if g['brillo'] else 'None'}, "
        f"talla: {float(g['talla'][0])!r}, talla_cria: {float(g['talla'][1])!r}, caras: G{i}_CARAS, anims: G{i}_ANIM, control: G{i}_CONTROL }},\n" for i, g in enumerate(geckos)) + "];\n"
    pieza["archivos"]["modelo_datos.rs"] = pieza["archivos"]["modelo_datos.rs"].replace(modelos.SIN_GECKOS, t)
    pieza["cuenta"] += len(geckos); pieza["partes"] += "\n        modelo::preparar(r);"
    g = pieza["ganchos"]
    g["living_damage_post"] = "modelo::golpe(event.source.causing);"
    g["entity_tick_post"] = (g.get("entity_tick_post", "") + " modelo::latido(host, event.entity);").strip()
    p.write_text(json.dumps(pieza, ensure_ascii=False) + "\n")

if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
