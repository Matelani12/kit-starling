#!/usr/bin/env python3
"""modelos.py SALIDA MOD.jar RECURSOS: el ASPECTO de las criaturas propias (modelo, textura y animación).

De cada `EntityType` con dibujo de criatura busca su clase de dibujo, su modelo y sus texturas. Los cubos salen de ejecutar en
papel su `create…Layer`. `setupAnim`, `setupRotations` y `scale` se traducen a Rust recorriendo el bytecode con valores que
pueden ser números o expresiones; cada `if` abre las dos ramas. Lo que no se sabe traducir se queda quieto y se apunta en
`modelos.json`. Escribe `piezas/modelos.json` para codigo.py."""
import json, pathlib, re, sys, zlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Alto, Cosa, Obj, Papel, _ins, tipos
from registro import con_librerias

R = lambda x: json.dumps(x, ensure_ascii=False)
BASE = "net/minecraft/client/renderer/entity/"
VIVOS = tuple(BASE + x for x in ("MobRenderer", "AgeableMobRenderer", "LivingEntityRenderer", "HumanoidMobRenderer"))
SNAKE = lambda n: re.sub(r"(?<!^)(?=[A-Z])", "_", n).lower()

def lee_ins(texto):
    ins, sal, sig, pc = _ins(texto)
    for p in sorted(ins):
        op, r = ins[p]; yield p, op, r.split("//", 1)[1].strip() if "//" in r else "", r.split("//")[0].split()

def miembro(com, c):
    """«Field a/B.x:T» o «Method a/B.n:(…)V» → (clase, nombre, tipo)."""
    x, _, t = re.sub(r"^(InterfaceMethod|Method|Field) ", "", com).rpartition(":"); k, _, n = x.replace('"', "").rpartition(".")
    return (k or c).strip('"'), n, t

class Mod:
    def __init__(s, jar):
        s.P, s.B, s.propias = con_librerias(jar)
    def madre(s, c): return s.P[c]["madre"] if c in s.P else ""
    def linea(s, c):
        while c:
            yield c; c = s.madre(c)
    def metodo(s, c, nombre, desc=None):
        for k in s.linea(c):
            for (n, d), t in s.P.get(k, {}).get("metodos", {}).items():
                if n == nombre and t and (desc is None or d == desc): return k, n, d, t
    def asa(s, c, com):
        """(REF, clase, nombre, descriptor) del método al que va un `invokedynamic`."""
        m = re.match(r"InvokeDynamic #(\d+):", com)
        for y in s.B.get(c, {}).get(int(m[1]), []) if m else []:
            if q := re.match(r"(REF_\w+) ([\w/$]+)\.\"?([\w$<>]+)\"?:(\S+)", y): return q.groups()
    def todos(s):
        for c, k in s.P.items():
            if c in s.propias:
                for (n, d), t in k["metodos"].items():
                    if t: yield c, n, d, t

    def nombres(s):
        """{(clase, campo): texto con el que se crea}: el último texto o campo ya conocido antes de guardarlo."""
        fuera = {}
        for _ in range(3):
            for c, n, d, t in s.todos():
                if n != "<clinit>": continue
                ultimo = None
                for _, op, com, _n in lee_ins(t):
                    if op.startswith("ldc") and com.startswith("String ") and re.fullmatch(r"(?:[a-z0-9_.-]+:)?[a-z0-9_./-]+", com[7:]): ultimo = ultimo or com[7:]
                    elif op == "getstatic": k, f, _t = miembro(com, c); ultimo = ultimo or fuera.get((k, f))
                    elif op == "putstatic":
                        k, f, _t = miembro(com, c)
                        if ultimo: fuera[(k, f)] = ultimo
                        ultimo = None
        return fuera

    def parejas(s):
        """Lo que el mod apunta: qué dibujo tiene cada tipo de criatura y qué método hace cada capa de modelo."""
        dibujos, capas = {}, {}
        for c, n, d, t in s.todos():
            tipo = capa = None
            for _, op, com, _n in lee_ins(t):
                if op == "getstatic":
                    k, f, tp = miembro(com, c)
                    if tp == "Lnet/minecraft/world/entity/EntityType;": tipo = (k, f)
                    elif tp.endswith("/ModelLayerLocation;"): capa = (k, f)
                elif op == "invokedynamic" and (a := s.asa(c, com)):
                    if a[0] == "REF_newInvokeSpecial" and tipo and any(x in VIVOS for x in s.linea(a[1])): dibujos[tipo] = a[1]; tipo = None
                    elif a[0] == "REF_invokeStatic" and capa and a[3].endswith("/LayerDefinition;"): capas[capa] = a[1:]; capa = None
                    elif a[0] == "REF_invokeStatic" and (tipo or capa) and (q := s.metodo(a[1], a[2], a[3])):
                        # `() -> Clase.create…()`: se sigue un paso.
                        for _, o2, c2, _n2 in lee_ins(q[3]):
                            if o2 == "invokestatic" and c2.endswith("/LayerDefinition;") and capa: capas[capa] = miembro(c2, a[1]); capa = None; break
        return dibujos, capas

    def modelo_de(s, dibujo):
        """(capa, clase del modelo) que se crean en el constructor del dibujo (o en el de sus madres del mod)."""
        for k in s.linea(dibujo):
            if k not in s.P: break
            for (n, d), t in s.P[k]["metodos"].items():
                if n != "<init>": continue
                capa = clase = None
                for _, op, com, _n in lee_ins(t):
                    if op == "new": clase = com.removeprefix("class ")
                    elif op == "getstatic" and com.endswith("/ModelLayerLocation;"):
                        capa = miembro(com, k)[:2]
                        if clase in s.P: return capa, clase
                if capa and clase in s.P: return capa, clase

# ── Los cubos: `create…Layer` ejecutado en papel ────────────────────────────────────────────────────────────────────────
GEOM = "net/minecraft/client/model/geom/"
NADA = (0.0, 0.0, 0.0)

def fuera_modelo(pp, k, n, d, yo, a):
    u = k.rsplit("/", 1)[-1]
    if not k.startswith(GEOM):
        if u == "Math" or u == "Mth": raise Alto(f"cuenta sin hacer: {u}.{n}")
        raise Alto(f"usa {u}.{n}, de Minecraft")
    def cosa(x, v=None):
        if isinstance(x, Obj): return x.campos.get("v", v)
        if isinstance(x, Cosa) and x.que.endswith(("CubeDeformation.NONE", "PartPose.ZERO")): return v
        raise Alto(f"valor que no se sabe: {x}")
    def obj(c, v): o = Obj(c); o.campos["v"] = v; return o
    def nueva(): return obj(GEOM + "builders/CubeListBuilder", {"uv": (0, 0), "espejo": False, "cubos": []})
    if n == "<init>":
        if u == "CubeDeformation": yo.campos["v"] = (float(a[0]),) * 3 if len(a) == 1 else tuple(map(float, a)); return None
        if u == "MeshDefinition": yo.campos["v"] = {"hijos": {}, "cubos": [], "pose": [0.0] * 6 + [1.0] * 3}; return None
        if u == "PartPose": yo.campos["v"] = list(map(float, a)) + [1.0] * (9 - len(a)); return None
        raise Alto(f"crea {u}")
    if u == "CubeDeformation" and n == "extend":
        g = cosa(yo, NADA); e = (a[0],) * 3 if len(a) == 1 else a
        return obj(k, tuple(x + y for x, y in zip(g, e)))
    if u == "CubeListBuilder":
        if n == "create": return nueva()
        v = yo.campos["v"]
        if n == "texOffs": v["uv"] = (a[0], a[1]); return yo
        if n == "mirror": v["espejo"] = bool(a[0]) if a else True; return yo
        if n == "addBox":
            t = tipos(d); a = list(a)
            if t[0] == "Ljava/lang/String;": t, a = t[1:], a[1:]
            if t[:6] != ["F"] * 6: raise Alto(f"addBox{d}")
            caja, resto, grow, espejo, uv = a[:6], t[6:], NADA, v["espejo"], v["uv"]
            if resto[:1] == [f"L{GEOM}builders/CubeDeformation;"]:
                grow = cosa(a[6], NADA)
                if resto[1:] == ["F", "F"]: raise Alto("textura escalada")
            elif resto == ["Z"]: espejo = bool(a[6])
            elif resto == ["I", "I"]: uv = (a[6], a[7])
            elif resto: raise Alto(f"addBox{d}")
            v["cubos"].append([uv[0], uv[1], int(espejo), *map(float, caja), *map(float, grow)])
            return yo
    if u == "PartPose":
        if n == "offset": return obj(k, [*map(float, a), 0.0, 0.0, 0.0, 1.0, 1.0, 1.0])
        if n == "rotation": return obj(k, [0.0, 0.0, 0.0, *map(float, a), 1.0, 1.0, 1.0])
        if n == "offsetAndRotation": return obj(k, [*map(float, a), 1.0, 1.0, 1.0])
        v = list(cosa(yo, [0.0] * 6 + [1.0] * 3))
        if n in ("scaled", "withScale"): e = (a[0],) * 3 if len(a) == 1 else a; return obj(k, v[:6] + [float(x) for x in e])
        if n == "translated": return obj(k, [x + y for x, y in zip(v[:3], a)] + v[3:])
    if u == "MeshDefinition" and n == "getRoot": return obj(GEOM + "builders/PartDefinition", yo.campos["v"])
    if u == "PartDefinition":
        v = yo.campos["v"]
        if n == "addOrReplaceChild":
            viejo = v["hijos"].get(a[0])
            h = {"hijos": viejo["hijos"] if viejo else {}, "cubos": list(a[1].campos["v"]["cubos"]), "pose": cosa(a[2], [0.0] * 6 + [1.0] * 3)}
            v["hijos"][a[0]] = h; return obj(k, h)
        if n == "getChild": return obj(k, v["hijos"][a[0]])
    if u == "LayerDefinition" and n == "create": return obj(k, (a[0].campos["v"], a[1], a[2]))
    raise Alto(f"usa {u}.{n}")

def cubos(mod, clase, nombre, desc):
    """[(madre, nombre, pose, cubos)], ancho, alto. La pieza 0 es la raíz."""
    pp = Papel(mod.P, fuera_modelo)
    r = pp.llama(clase, nombre, desc, None, ())
    if not (isinstance(r, Obj) and r.clase.endswith("/LayerDefinition")): raise Alto("no devuelve un modelo")
    raiz, w, h = r.campos["v"]; piezas = []
    def baja(p, nom, madre):
        i = len(piezas); piezas.append((madre, nom, p["pose"], p["cubos"]))
        for n, x in p["hijos"].items(): baja(x, n, i)
    baja(raiz, "", 0)
    return piezas, w, h

# ── Traducir las cuentas a Rust ─────────────────────────────────────────────────────────────────────────────────────────
class E:
    """Un valor que solo se sabe al dibujar: su Rust y si es número con coma (f), entero (i) o sí/no (b)."""
    def __init__(s, t, k="f"): s.t, s.k = t, k
class U:
    def __init__(s, por): s.por = por
class Cmp:
    def __init__(s, a, b): s.a, s.b = a, b
class Pieza:
    def __init__(s, ruta): s.ruta = tuple(ruta)
class Reg:
    """Un objeto del mod hecho al vuelo (un registro con sus campos)."""
    def __init__(s, c): s.clase, s.campos = c, {}
class Fn:
    def __init__(s, asa, fijos): s.asa, s.fijos = asa, fijos
ESTADO, PILA = "estado", "pila"

# Campos del estado de dibujo de Minecraft y lo que son en Starling.
CAMPOS = {"ageInTicks": ("edad", "f"), "partialTick": ("parte", "f"), "walkAnimationPos": ("l.walk_animation_pos", "f"), "walkAnimationSpeed": ("l.walk_animation_speed", "f"),
    "yRot": ("l.y_rot", "f"), "xRot": ("l.x_rot", "f"), "bodyRot": ("l.body_rot", "f"), "deathTime": ("l.death_time", "f"), "scale": ("l.scale", "f"),
    "ageScale": ("l.age_scale", "f"), "isBaby": ("l.is_baby", "b"), "isInWater": ("l.is_in_water", "b"), "isUpsideDown": ("l.is_upside_down", "b")}
PARTES = {"x": "x", "y": "y", "z": "z", "xRot": "x_rot", "yRot": "y_rot", "zRot": "z_rot", "xScale": "x_scale", "yScale": "y_scale", "zScale": "z_scale", "visible": "visible"}
EJES = {"XP": (1, 0, 0), "YP": (0, 1, 0), "ZP": (0, 0, 1), "XN": (-1, 0, 0), "YN": (0, -1, 0), "ZN": (0, 0, -1)}

def num(x, k="f"):
    """El Rust de un valor como número con coma (k="f"), entero o sí/no."""
    if isinstance(x, E):
        if x.k == k: return x.t
        if k == "f": return f"(({x.t}) as i32 as f32)" if x.k == "b" else f"(({x.t}) as f32)"
        if k == "i": return f"(({x.t}) as i32)"
        return f"({x.t} != 0)"
    if isinstance(x, U): raise Alto(x.por)
    if not isinstance(x, (int, float)): raise Alto("un valor que no es un número")
    if k == "b": return "true" if x else "false"
    if k == "i": return str(int(x))
    if abs(x - 3.1415927) < 1e-6: return "std::f32::consts::PI"
    r = repr(float(x))
    return f"{r}f32" if x >= 0 else f"({r}f32)"

class Traductor:
    def __init__(s, mod, clase, campos_modelo=None, banderas=None):
        s.mod, s.clase, s.banderas, s.notas = mod, clase, banderas or {}, set()
        s.campos = dict(campos_modelo or {}); s.ramas = s.n = 0
    def estado(s, campo, tp):
        if campo in CAMPOS: return E(*CAMPOS[campo])
        if campo in s.banderas: return E(f"b.{s.banderas[campo]}", "b")
        if tp == "Z": s.notas.add(f"«{campo}» no se sabe: se toma como «no»"); return 0
        return U(f"usa «{campo}» del estado de dibujo")
    def corre(s, q, yo, args, sigue, pasos=0):
        """Las órdenes de Rust de un método (q = clase, nombre, descriptor, código) y de lo que venga detrás (`sigue`)."""
        c, n, d, texto = q; ins, sal, sig, pc = _ins(texto)
        v = {}; i = 0
        if (n, d) not in s.mod.P[c]["fijos"]: v[0] = yo; i = 1
        for x, k in zip(args, tipos(d)): v[i] = x; i += 2 if k in "JD" else 1
        def va(pc, v, p, pasos):
            out = []
            while True:
                pasos += 1
                if pasos > 1500: raise Alto("tiene un bucle")
                op, r = ins[pc]; ir = sig.get(pc); com = r.split("//", 1)[1].strip() if "//" in r else ""; nn = r.split("//")[0].split()
                cond = None
                if m := re.fullmatch(r"([ilfda])load(?:_(\d))?", op): p.append(v.get(int(m[2] or nn[0]), U("variable sin valor")))
                elif m := re.fullmatch(r"([ilfda])store(?:_(\d))?", op):
                    x = p.pop()
                    if isinstance(x, E) and not re.fullmatch(r"[\w.]+", x.t):
                        nv = f"v{zlib.crc32(x.t.encode()) % 100000}"; out.append(f"let {nv} = {x.t};"); x = E(nv, x.k)
                    v[int(m[2] or nn[0])] = x
                elif m := re.fullmatch(r"iconst_(m?\d)", op): p.append(int(m[1].replace("m", "-")))
                elif op in ("bipush", "sipush"): p.append(int(nn[0]))
                elif m := re.fullmatch(r"([lfd])const_(\d)", op): p.append(int(m[2]) if m[1] == "l" else float(m[2]))
                elif op.startswith("ldc"):
                    k, _, x = com.partition(" ")
                    p.append(int(x.rstrip("l")) if k in ("int", "long") else float(x.rstrip("fd")) if k in ("float", "double") and re.match(r"-?[\d.]", x) else x if k == "String" else U(com))
                elif op == "aconst_null": p.append(None)
                elif op == "dup": p.append(p[-1])
                elif op == "dup_x1": p.insert(-2, p[-1])
                elif op == "pop": p.pop()
                elif op in ("nop", "checkcast", "f2d", "d2f", "i2l"): pass
                elif op in ("i2f", "i2d", "l2f"): x = p.pop(); p.append(x if isinstance(x, U) else E(num(x), "f") if isinstance(x, E) else float(x))
                elif op in ("f2i", "d2i"): x = p.pop(); p.append(x if isinstance(x, U) else E(f"(({num(x)}) as i32)", "i") if isinstance(x, E) else int(x))
                elif m := re.fullmatch(r"([ifd])(add|sub|mul|div|rem)", op):
                    b, a = p.pop(), p.pop(); k = "i" if m[1] == "i" else "f"; o = {"add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%"}[m[2]]
                    if isinstance(a, U) or isinstance(b, U): p.append(a if isinstance(a, U) else b)
                    elif isinstance(a, E) or isinstance(b, E): p.append(E(f"({num(a, k)} {o} {num(b, k)})", k))
                    else:
                        y = a + b if o == "+" else a - b if o == "-" else a * b if o == "*" else 0 if not b else a % b if o == "%" else a / b
                        p.append(int(y) if k == "i" else float(y))
                elif re.fullmatch(r"[ifd]neg", op): x = p.pop(); p.append(E(f"(-{x.t})", x.k) if isinstance(x, E) else x if isinstance(x, U) else -x)
                elif op == "iinc": k, x = r.split("//")[0].replace(",", " ").split()[:2]; y = v[int(k)]; v[int(k)] = E(f"({num(y, 'i')} + {x})", "i") if isinstance(y, E) else y + int(x)
                elif op in ("fcmpl", "fcmpg", "dcmpl", "dcmpg", "lcmp"): b, a = p.pop(), p.pop(); p.append(Cmp(a, b))
                elif m := re.fullmatch(r"if(eq|ne|lt|ge|gt|le)", op): cond = (m[1], p.pop(), 0)
                elif m := re.fullmatch(r"if_icmp(\w\w)", op): b, a = p.pop(), p.pop(); cond = (m[1], a, b)
                elif op in ("ifnull", "ifnonnull"):
                    x = p.pop()
                    if isinstance(x, (U, E)): raise Alto("pregunta si algo que no se sabe está vacío")
                    if (x is None) == (op == "ifnull"): ir = int(nn[0])
                elif op.startswith("goto"): ir = int(nn[0])
                elif op == "return": return out + sigue(None)
                elif op.endswith("return"): return out + sigue(p.pop())
                elif op in ("getstatic", "getfield", "putfield"):
                    k, f, tp = miembro(com, c)
                    if op == "getstatic":
                        p.append(f if k.endswith("/math/Axis") else U(f"usa {k.rsplit('/', 1)[-1]}.{f}"))
                    elif op == "getfield":
                        o = p.pop()
                        if o is ESTADO: p.append(s.estado(f, tp))
                        elif isinstance(o, Pieza):
                            if f not in PARTES: p.append(U(f"lee .{f} de una pieza"))
                            else:
                                s.n += 1; t = E(f"v{s.n}", "b" if f == "visible" else "f")
                                out.append(f"let v{s.n} = lee(m, &{ruta(o.ruta)}).{PARTES[f]};"); p.append(t)
                        elif isinstance(o, Reg): p.append(o.campos.get(f, U(f"campo .{f}")))
                        elif o is s: p.append(s.campos.get(f, U(f"usa this.{f}")))
                        else: p.append(U(f"campo .{f}"))
                    else:
                        x, o = p.pop(), p.pop()
                        if isinstance(o, Pieza):
                            if f not in PARTES: s.notas.add(f"no se cambia .{f} de una pieza")
                            elif isinstance(x, U): s.notas.add(x.por + ": esa pieza se queda quieta")
                            else: out.append(f"let v = {num(x, 'b' if f == 'visible' else 'f')}; pieza(m, &{ruta(o.ruta)}, |p| p.{PARTES[f]} = v);")
                        elif isinstance(o, Reg): o.campos[f] = x
                        elif o is s: s.campos[f] = x
                elif op == "new":
                    k = com.removeprefix("class "); p.append(Reg(k) if k in s.mod.P else U(f"crea {k.rsplit('/', 1)[-1]}"))
                elif op == "instanceof": p.pop(); raise Alto("pregunta de qué clase es algo")
                elif op == "invokedynamic":
                    f = com.rpartition(":")[2]; x = [p.pop() for _ in tipos(f)][::-1]; a = s.mod.asa(c, com)
                    p.append(Fn(a, x) if a else U("invokedynamic"))
                elif op.startswith("invoke"):
                    k, nom, f = miembro(com, c); a = [p.pop() for _ in tipos(f)][::-1]; o = p.pop() if op != "invokestatic" else None
                    ret = f[f.index(")") + 1:]
                    def luego(x, ir=ir, v=v, p=p, pasos=pasos, ret=ret):
                        v2, p2 = dict(v), list(p)
                        if ret != "V": p2.append(x)
                        return va(ir, v2, p2, pasos)
                    if isinstance(o, Fn) and o.asa and o.asa[1] in s.mod.P:
                        ref, kk, n2, d2 = o.asa; todos = [*o.fijos, *a]
                        q2 = s.mod.metodo(kk, n2, d2)
                        if q2: return out + s.corre(q2, todos.pop(0) if ref != "REF_invokeStatic" else None, todos, luego)
                        return out + luego(U(f"lambda {n2}"))
                    q2 = None
                    if op != "invokespecial" or nom == "<init>" or k in s.mod.P:
                        en = o.clase if isinstance(o, Reg) else s.clase if o is s and op != "invokespecial" else k
                        if nom == "<init>": en = k
                        if en in s.mod.P: q2 = s.mod.metodo(en, nom, f)
                    if q2 and o is not ESTADO and not isinstance(o, Pieza): return out + s.corre(q2, o, a, luego)
                    x = s.externo(k, nom, f, o, a, out)
                    if ret != "V": p.append(x)
                else: raise Alto(f"instrucción {op}")
                if cond:
                    que, a, b = cond
                    if isinstance(a, Cmp): a, b = a.a, a.b
                    if isinstance(a, U) or isinstance(b, U): raise Alto((a if isinstance(a, U) else b).por + " para decidir")
                    if not isinstance(a, E) and not isinstance(b, E):
                        if Papel.cmp(que, a or 0, b or 0): ir = int(nn[0])
                    else:
                        if isinstance(a, E) and a.k == "b" and b == 0 and que in ("eq", "ne"): t = f"!{a.t}" if que == "eq" else a.t
                        else:
                            k = "f" if "f" in (getattr(a, "k", None), getattr(b, "k", None)) or isinstance(a, float) or isinstance(b, float) else "i"
                            t = f"{num(a, k)} { {'eq': '==', 'ne': '!=', 'lt': '<', 'ge': '>=', 'gt': '>', 'le': '<='}[que]} {num(b, k)}"
                        s.ramas += 1
                        if s.ramas > 60: raise Alto("demasiadas ramas")
                        si = va(int(nn[0]), dict(v), list(p), pasos); no = va(ir, dict(v), list(p), pasos)
                        return out + junta(t, si, no)
                pc = ir
        return va(pc, v, [], pasos)
    def externo(s, k, nom, f, o, a, out):
        u = k.rsplit("/", 1)[-1]; F = num
        if nom == "<init>": return None
        if isinstance(o, Pieza):
            if nom == "getChild" and isinstance(a[0], str): return Pieza(o.ruta + (a[0],))
            s.notas.add(f"no se traduce ModelPart.{nom}"); return U(f"ModelPart.{nom}")
        if o is PILA or u == "PoseStack":
            if nom in ("translate", "scale") and len(a) == 3:
                try: out.append(f"draw.{nom}([{F(a[0])}, {F(a[1])}, {F(a[2])}]);")
                except Alto as e: s.notas.add(f"{e}: no se aplica un {nom}")
                return None
            if nom in ("rotate", "mulPose") and len(a) == 1 and isinstance(a[0], tuple):
                eje, g = a[0]
                try: out.append(f"draw.rotate_about({[float(x) for x in EJES[eje]]}, {F(g)}, [0.0; 3]);")
                except (Alto, KeyError) as e: s.notas.add(f"{e}: no se aplica un giro")
                return None
            s.notas.add(f"no se traduce PoseStack.{nom}"); return U(nom)
        if u == "Axis" and nom in ("rotationDegrees", "rotation") and isinstance(o, str):
            x = a[0]
            if nom == "rotation" and not isinstance(x, U): x = E(f"({F(x)}).to_degrees()") if isinstance(x, E) else x * 57.29577951308232
            return (o, x)
        if u in ("Mth", "Math"):
            if any(isinstance(x, U) for x in a): return next(x for x in a if isinstance(x, U))
            ent = f.endswith(")I")
            if nom in ("sin", "cos", "abs", "sqrt", "floor", "ceil"):
                x = a[0]
                if not isinstance(x, E):
                    import math
                    return abs(x) if nom == "abs" else int(getattr(math, nom)(x)) if nom in ("floor", "ceil") and ent else getattr(math, nom)(x)
                if nom in ("floor", "ceil") and ent: return E(f"(({F(x)}).{nom}() as i32)", "i")
                return E(f"({F(x, 'i' if nom == 'abs' and ent else 'f')}).{nom}()", "i" if nom == "abs" and ent else "f")
            if nom in ("min", "max"):
                t = "i" if ent else "f"; return E(f"({F(a[0], t)}).{nom}({F(a[1], t)})", t)
            if nom == "lerp" and len(a) == 3: return E(f"({F(a[1])} + {F(a[0])} * ({F(a[2])} - {F(a[1])}))")
            if nom == "clamp" and len(a) == 3:
                t = "i" if ent else "f"; return E(f"({F(a[0], t)}).clamp({F(a[1], t)}, {F(a[2], t)})", t)
        if u == "Boolean" and nom in ("booleanValue", "valueOf"): return o if nom == "booleanValue" else a[0]
        if nom == "setupRotations" and k.startswith(BASE): return None   # la de Minecraft la pone modelo.rs
        if o is s and nom in ("setupAnim", "resetPose") or k.startswith("net/minecraft/client/model/") and nom == "setupAnim":
            if not k.endswith("/EntityModel") and not k.endswith("/Model"): s.notas.add(f"la animación de {u}, de Minecraft, no se copia")
            return None
        if o is ESTADO:
            if f.endswith(")Z"): s.notas.add(f"«{nom}» no se sabe: se toma como «no»"); return 0
            return U(f"usa {nom} del estado de dibujo")
        s.notas.add(f"no se traduce {u}.{nom}")
        return U(f"usa {u}.{nom}")

def ruta(r): return "[" + ", ".join(R(x) for x in r) + "]"
def junta(cond, si, no):
    """`if`, sacando fuera lo que las dos ramas hacen igual al final."""
    cola = []
    while si and no and si[-1] == no[-1]: cola.insert(0, si.pop()); no.pop()
    if not si and not no: return cola
    if not si: cond = cond[1:] if cond.startswith("!") else f"!({cond})"; si, no = no, []
    sangra = lambda xs: ["    " + l for x in xs for l in x.split("\n")]
    return ["\n".join([f"if {cond} {{", *sangra(si), *(["} else {", *sangra(no)] if no else []), "}"])] + cola

# ── Juntar cada criatura ────────────────────────────────────────────────────────────────────────────────────────────────
def campos_del_modelo(mod, clase):
    """{campo: Pieza} siguiendo los `getChild` del constructor."""
    t = Traductor(mod, clase)
    q = mod.metodo(clase, "<init>")
    if q:
        try: t.corre(q, t, [Pieza(())] + [U("argumento")] * (len(tipos(q[2])) - 1), lambda x: [])
        except (Alto, IndexError, KeyError, RecursionError) as e: t.notas.add(f"constructor: {e}")
    return {k: x for k, x in t.campos.items() if isinstance(x, Pieza)}

def traduce(mod, clase, nombre, nargs, args, campos=None, banderas=None):
    """Las líneas de Rust de `nombre`, o None si no se puede, y las notas."""
    t = Traductor(mod, clase, campos, banderas)
    for k in mod.linea(clase):
        for (n, d), texto in mod.P.get(k, {}).get("metodos", {}).items():
            if n == nombre and texto and len(tipos(d)) == nargs:
                try: return t.corre((k, n, d, texto), t, args(t), lambda x: []), sorted(t.notas)
                except (Alto, IndexError, KeyError, TypeError, RecursionError, ValueError) as e: return None, sorted(t.notas) + [f"{nombre} no se traduce: {e}"]
    return [], []

def banderas(mod, dibujo):
    """{campo del estado: (de dónde sale, clase del método)}, leyendo `extractRenderState`."""
    fuera = {}
    for k in mod.linea(dibujo):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n != "extractRenderState" or not t: continue
            ult = None
            for _, op, com, _n in lee_ins(t):
                if op.startswith("invoke") and com.startswith(("Method", "InterfaceMethod")):
                    q = miembro(com, k)
                    if q[0] in mod.P: ult = q
                elif op == "putfield":
                    if ult: fuera.setdefault(miembro(com, k)[1], ult)
                    ult = None
    return fuera

def clave_variante(mod, origen, claves):
    """La clave del archivo de variante de la que sale lo que devuelve ese método."""
    pend, visto = [origen], set()
    while pend:
        c, n, d = pend.pop(0)
        if SNAKE(n) in claves: return SNAKE(n)
        if (c, n) in visto or not (q := mod.metodo(c, n, d)): continue
        visto.add((c, n))
        for _, op, com, _n in lee_ins(q[3]):
            if op.startswith("invoke") and com.startswith(("Method", "InterfaceMethod")): pend.append(miembro(com, q[0]))

def textura_fija(mod, dibujo):
    """La textura si `getTextureLocation` devuelve siempre la misma, o el campo del estado del que sale."""
    q = None
    for k in mod.linea(dibujo):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n == "getTextureLocation" and t and "checkcast" not in t: q = q or (k, t)
    if not q: return None, None
    for _, op, com, _n in lee_ins(q[1]):
        if op == "getfield": return None, miembro(com, q[0])[1]
        if op == "getstatic":
            k, f, _t = miembro(com, q[0])
            def fuera(pp, c, n, d, yo, a):
                if c.endswith("/Identifier") and n == "fromNamespaceAndPath": return f"{a[0]}:{a[1]}"
                if c.endswith("/Identifier") and n in ("parse", "withDefaultNamespace"): return a[0] if ":" in a[0] else f"minecraft:{a[0]}"
                return NotImplemented
            x = Papel(mod.P, fuera).fijo(k, f, "Ljava/lang/Object;")
            return (x, None) if isinstance(x, str) else (None, None)
    return None, None

def sprite(t):
    ns, _, p = t.partition(":")
    return f"{ns}:{re.sub(r'^textures/|[.]png$', '', p)}"

def brilla(mod, dibujo):
    """Las capas añadidas que pintan el mismo modelo «encendido»: el campo del estado del que sale su textura."""
    fuera = []
    for k in mod.linea(dibujo):
        for (n, d), t in mod.P.get(k, {}).get("metodos", {}).items():
            if n != "<init>": continue
            nueva = None
            for _, op, com, _n in lee_ins(t):
                if op == "new": nueva = com.removeprefix("class ")
                elif "addLayer" in com and nueva in mod.P:
                    todo = "".join(x for x in mod.P[nueva]["metodos"].values())
                    if re.search(r"RenderTypes?\.(eyes|entityTranslucentEmissive|breezeEyes|emissive)", todo):
                        if m := re.search(r"getfield +#\d+ +// Field [\w/$]*RenderState\.(\w+):Lnet/minecraft/resources/Identifier;", todo): fuera.append(m[1])
                        else: fuera.append(None)
    return fuera

def todo(jar, salida=None):
    """(criaturas, modelos, avisos) de un jar."""
    mod = Mod(jar); nombres = mod.nombres(); dibujos, capas = mod.parejas()
    meta = re.search(r'^id\s*=\s*"([^"]+)"', (salida/"carry/sunrise-mod.toml").read_text(), re.M)[1] if salida else None
    criaturas, modelos, avisos = [], {}, []
    for tipo, dibujo in sorted(dibujos.items()):
        nom = nombres.get(tipo) or tipo[1].lower(); corto = nom.split(":")[-1]
        try:
            q = mod.modelo_de(dibujo)
            if not q: raise Alto("no se encuentra su modelo")
            capa, clase = q
            if capa not in capas: raise Alto(f"no se sabe qué método hace la capa {capa[1]}")
            if clase not in modelos:
                piezas, w, h = cubos(mod, *capas[capa])
                campos = campos_del_modelo(mod, clase)
                modelos[clase] = {"nombre": f"m{len(modelos)}", "piezas": piezas, "w": w, "h": h, "campos": campos, "capa": capas[capa]}
        except (Alto, IndexError, KeyError, TypeError, RecursionError, AttributeError, ValueError) as e:
            avisos.append(f"{corto}: sin modelo ({e})"); continue
        criaturas.append({"tipo": nom, "corto": corto, "dibujo": dibujo, "modelo": clase, "campo": tipo})
    return mod, criaturas, modelos, avisos

def main(salida, jar):
    mod, criaturas, modelos, avisos = todo(jar, salida)
    if not modelos:
        if avisos: print(f"modelos: 0 de {len(avisos)} ({avisos[0]})")
        return
    carry = salida/"carry"
    ns_mod = next((p.name for p in sorted((carry/"data").iterdir()) if p.name != "minecraft" and any(p.glob("*_variant"))), None) or \
        next((p.name for p in sorted((carry/"assets").iterdir()) if (p/"textures/entity").is_dir()), None)
    hay = lambda t: (carry/"assets"/t.split(":")[0]/f"textures/{t.split(':')[1]}.png").is_file()
    funciones, dibujos, hechas, con_anim = [], [], {}, set()
    for c in criaturas:
        m = modelos[c["modelo"]]; corto, ns = c["corto"], ns_mod
        if ":" in c["tipo"]: ns = c["tipo"].split(":")[0]
        de = banderas(mod, c["dibujo"])
        # Las variantes: data/ES/<criatura>_variant/*.json, como las de Minecraft.
        vs = []
        for p in sorted((carry/f"data/{ns}/{corto}_variant").glob("*.json")):
            vs.append((p.stem, json.loads(p.read_text())))
        vs.sort(key=lambda x: (x[1].get("order", 1 << 20), x[0]))
        claves = {k for _, x in vs for k in x}
        fija, campo = textura_fija(mod, c["dibujo"])
        def texturas(campo):
            k = campo and campo in de and clave_variante(mod, de[campo], claves)
            return [(n, sprite(x[k]) if isinstance(x.get(k), str) else None, x) for n, x in vs] if k else []
        lista = []
        if campo:
            luz = [texturas(g) for g in brilla(mod, c["dibujo"]) if g]
            for i, (n, t, x) in enumerate(texturas(campo)):
                if not t: continue
                g = next((l[i][1] for l in luz if i < len(l) and l[i][1]), None)
                lista.append((n, t, g if g and hay(g) else None, x))
        elif fija: lista = [("", sprite(fija), None, {})]
        lista = [x for x in lista if hay(x[1])]
        if not lista: avisos.append(f"{corto}: sin textura"); continue
        # Los sí/no del estado: de la variante (si es una clave suya) o de la propia criatura.
        ban, origen = {}, {}
        for f, q in de.items():
            k = clave_variante(mod, q, claves)
            if k and any(isinstance(x.get(k), bool) for _, x in vs): ban[f] = SNAKE(f); origen[SNAKE(f)] = ("variante", k)
            elif q[2].endswith(")Z"):
                ban[f] = SNAKE(f); origen[SNAKE(f)] = ("criatura", SNAKE(re.sub(r"^is(?=[A-Z])", "", q[1])))
                if origen[SNAKE(f)][1] != "trophy": avisos.append(f"{corto}: «{f}» es de la criatura y no llega al dibujo: se toma como «no»")
        an = hechas.get(c["modelo"])
        if an is None:
            lin, notas = traduce(mod, c["modelo"], "setupAnim", 1, lambda t: [ESTADO], m["campos"], ban)
            an = hechas[c["modelo"]] = (lin, notas)
            funciones.append(fn(f"anim_{m['nombre']}", "m: &mut ModelPart", lin or []))
        if an[0]: con_anim.add(corto)
        giro, n1 = traduce(mod, c["dibujo"], "setupRotations", 4, lambda t: [ESTADO, PILA, E("l.body_rot"), E("l.scale")], None, ban)
        esc, n2 = traduce(mod, c["dibujo"], "scale", 2, lambda t: [ESTADO, PILA], None, ban)
        # La llamada a la de Minecraft va siempre primero y la pone modelo.rs.
        funciones.append(fn(f"giro_{corto_rs(corto)}", "draw: &mut dyn BlockEntityDrawContext", giro or []))
        funciones.append(fn(f"talla_{corto_rs(corto)}", "draw: &mut dyn BlockEntityDrawContext", esc or []))
        for x in an[1] + n1 + n2: avisos.append(f"{corto}: {x}")
        dibujos.append({"tipo": f"{ns}:{corto}", "modelo": m["nombre"], "rs": corto_rs(corto), "texturas": [x[:3] for x in lista], "banderas": {
            b: [bool(x[3].get(k)) if de_ == "variante" else False for x in lista] for b, (de_, k) in origen.items()}, "origen": origen})
    usadas = sorted({b for d in dibujos for b in d["banderas"]} | {b for f in funciones for b in re.findall(r"\bb\.(\w+)", f)})
    datos = escribe(modelos, dibujos, funciones, usadas)
    anim = sum(d["tipo"].split(":")[1] in con_anim for d in dibujos)
    (salida/"modelos.json").write_text(json.dumps({"dibujos": dibujos, "avisos": sorted(set(avisos)), "animadas": anim, "total": len(criaturas)}, indent=1, ensure_ascii=False) + "\n")
    (salida/"piezas").mkdir(exist_ok=True)
    ganchos = {"register_entity_renderers": "modelo::registrar(event.renderers);"}
    if (salida/"piezas/criatura.json").is_file():   # qué variante es cada una lo sabe criaturas.py
        ganchos["entity_tick_post"] = "if let mod_api::HostSide::Client(c) = host { modelo::apuntar(event.entity, criatura::variante(c, event.entity), criatura::trofeo(c, event.entity)); }"
    (salida/"piezas/modelos.json").write_text(json.dumps({"modulo": "modelo", "partes": "", "nombre": "Modelo", "cuenta": len(dibujos), "archivos": {"modelo_datos.rs": datos},
        "ganchos": ganchos}, ensure_ascii=False) + "\n")
    print(f"modelos: {len(dibujos)} criaturas, {anim} con animación; avisos: {len(set(avisos))}")

def corto_rs(x): return re.sub(r"\W", "_", x)
def fn(nombre, primero, lineas):
    return f"fn {nombre}({primero}, l: &LivingRenderState, edad: f32, parte: f32, b: &Banderas) {{\n" + "".join(f"    {x}\n" for y in lineas for x in y.split("\n")) + "}\n"

# Donde gecko.py pone sus tablas.
SIN_GECKOS = "static GECKOS: &[Gecko] = &[];\n"

def escribe_modelo(m):
    """El `static` de Rust con las piezas y los cubos de un modelo."""
    F = lambda x: f"{float(x)!r}"
    fila = lambda xs: "[" + ", ".join(F(x) for x in xs) + "]"
    t = f"static {m['nombre'].upper()}: Modelo = Modelo {{ clave: {R(m['nombre'])}, ancho: {m['w']}, alto: {m['h']}, piezas: &[\n"
    for madre, nom, pose, cs in m["piezas"]:
        t += f"    ({madre}, {R(nom)}, {fila(pose)}, &[{', '.join(f'({c[0]}, {c[1]}, {R(bool(c[2]))}, {fila(c[3:])})' for c in cs)}]),\n"
    return t + "]};\n"

def escribe(modelos, dibujos, funciones, usadas):
    t = "// Generado por modelos.py y gecko.py: los cubos y las cuentas de dibujo sacados del mod.\n"
    t += "#[derive(Clone, Copy, Default)]\npub struct Banderas {\n" + "".join(f"    pub {b}: bool,\n" for b in usadas) + "}\n"
    t += "".join(escribe_modelo(m) for m in modelos.values())
    t += "".join(funciones)
    t += "static DIBUJOS: &[Dibujo] = &[\n"
    for d in dibujos:
        v = []
        for i, (n, tx, luz) in enumerate(d["texturas"]):
            ban = ", ".join([f"{b}: {R(x[i])}" for b, x in d["banderas"].items() if x[i]] + (["..NINGUNA"]))
            v.append(f"        Variante {{ nombre: {R(n)}, textura: {R(tx)}, brillo: {'Some(' + R(luz) + ')' if luz else 'None'}, banderas: Banderas {{ {ban} }} }},")
        t += f"    Dibujo {{ tipo: {R(d['tipo'])}, modelo: &{d['modelo'].upper()}, anima: anim_{d['modelo']}, gira: giro_{d['rs']}, talla: talla_{d['rs']}, variantes: &[\n" + "\n".join(v) + "\n    ] },\n"
    t += "];\n"
    t += "const NINGUNA: Banderas = Banderas { " + ", ".join(f"{b}: false" for b in usadas) + " };\n"
    t += "#[allow(unused_variables)]\nfn marcar(b: &mut Banderas, trofeo: bool) {\n" + "".join(f"    b.{b} = trofeo;\n" for b in sorted({b for d in dibujos for b, o in d["origen"].items() if o == ("criatura", "trophy")})) + "}\n"
    return t + SIN_GECKOS

if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
