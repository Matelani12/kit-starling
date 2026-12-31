#!/usr/bin/env python3
"""traduce.py SALIDA MOD.jar RECURSOS: traduce a Rust las funciones sencillas de objetos y bloques, del mod que sean. Después de altas y
antes de codigo.py. Escribe `traducido.json`: el código (src/traducido.rs), en qué objeto o bloque va y lo que no se supo.

Cómo va: ejecuta la función en papel (papel.py) con valores que no se saben («el jugador», «lo que ha caído»). Lo que el
mod calcula con cosas fijas se calcula aquí; lo que depende del juego se queda como expresión de Rust. En cada `if` que
depende del juego vuelve a empezar por cada lado, y con todos los caminos arma el árbol de `if` de Rust. Lo que no conoce no
se lo inventa: la función entera se queda fuera y sale en QUE_FALTA.md."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import plantas
from cubre import CUBRE
from papel import Alto, Cosa, Obj, Papel, arranques, desmontar, tipos

class No(Exception): pass
class Fork(Exception): pass
class V:
    """Un valor que solo se sabrá jugando: tipo y expresión de Rust."""
    def __init__(s, t, e, **x): s.t, s.e, s.x = t, e, x
    def __repr__(s): return f"«{s.t} {s.e}»"
class Cmp:
    def __init__(s, a, b): s.a, s.b = a, b
R = lambda x: json.dumps(x, ensure_ascii=False)
NUM = {"i32", "i64", "f32", "f64", "bool"}; JAVA = {"I": "i32", "J": "i64", "F": "f32", "D": "f64", "Z": "bool", "B": "i32", "S": "i32", "C": "i32"}
HUECOS = {"MAINHAND": "MainHand", "OFFHAND": "OffHand", "FEET": "Feet", "LEGS": "Legs", "CHEST": "Chest", "HEAD": "Head"}; NUMERO = {"FEET": 100, "LEGS": 101, "CHEST": 102, "HEAD": 103, "OFFHAND": -106}
COLOR = {"BLACK", "DARK_BLUE", "DARK_GREEN", "DARK_AQUA", "DARK_RED", "DARK_PURPLE", "GOLD", "GRAY", "DARK_GRAY", "BLUE", "GREEN", "AQUA", "RED", "LIGHT_PURPLE", "YELLOW", "WHITE"}
FORMA = {"BOLD": "bold", "ITALIC": "italic", "UNDERLINE": "underlined", "STRIKETHROUGH": "strikethrough", "OBFUSCATED": "obfuscated"}
RESULTADO = {"SUCCESS": "Success", "SUCCESS_SERVER": "SuccessServer", "CONSUME": "Consume", "FAIL": "Fail", "PASS": "Pass", "TRY_WITH_EMPTY_HAND": "TryWithEmptyHand"}

class Texto:
    def __init__(s, base, estilo=(), hijos=()): s.base, s.estilo, s.hijos = base, tuple(estilo), tuple(hijos)
    def rust(s):
        c = next((x.lower() for x in reversed(s.estilo) if x in COLOR), ""); f = [FORMA[x] for x in FORMA if x in s.estilo]
        return (f"pinta({s.base}, {R(c)}, &[{', '.join(map(R, f))}])" if c or f else s.base) + "".join(f".append({h.rust()})" for h in s.hijos)

def const(x, t):
    if isinstance(x, V): return x.e
    if t == "bool": return "true" if x else "false"
    if t in ("f32", "f64"): return f"{float(x)!r}_{t}"
    return f"{int(x)}_{t}" if x >= 0 else f"({int(x)}_{t})"

class Traduce(Papel):
    No = No
    def __init__(s, clases, boots, ids, sonido):
        super().__init__(clases, s_fuera); s.boots, s.ids, s.sonido = boots, ids, sonido; s.ctx = {}; s.altas, s.de = {}, {}; s.blando = 0; s.vivos = {}; s.uno = None; s.empieza([])
    def empieza(s, plan): s.es_de = {}; s.plan, s.hechos, s.sabe, s.tramo, s.claves, s.n_let, s.omite, s.tiempo, s.pasos, s.rayos = list(plan), 0, {}, [], [], 0, set(), {}, 0, []
    def opcion(s, x): return x.e if x.x.get("talvez") else f"Some({x.e})"
    def obj_de(s, x):
        """El bloque del mod al que se refiere un valor (`ModBlocks.X.get()`), ya creado."""
        if isinstance(x, Obj) and id(x) in s.de: return x
        if isinstance(x, Cosa) and (m := re.search(r"([\w$/]+)\.([A-Z][A-Z0-9_]+)$", x.que)) and (m[1], m[2]) in s.campos_de:
            return s.cosas.get(("block", s.campos_de[(m[1], m[2])]))
    def bloque_de(s, o):
        n = next((n for (q, n), x in s.cosas.items() if q == "block" and x is o), None)
        if not n:   # el mismo bloque creado otra vez al leer el registro: vale si solo hay uno de su clase
            hay = [n for (q, n), x in s.cosas.items() if q == "block" and x.clase == o.clase]
            n = hay[0] if len(hay) == 1 else None
        if not n: raise No("bloque sin nombre")
        return s.clave("block", s.nombre_de(None, None, n))
    def nombre_de_bloque(s, o): return s.nombre_de(None, None, next(n for (q, n), x in s.cosas.items() if q == "block" and x is o))
    def llama(s, c, nombre, desc, yo, args, hondo=0):
        if s.blando and nombre in ("define", "defineInRange") and len(args) > 1 and isinstance(args[0], str): return Cosa("defecto", (args[1],))   # ajustes: su valor de fábrica
        if s.ctx.get("planta") and not s.blando:
            if isinstance(yo, V) and yo.t == "bloque" and (o := yo.x.get("de") or s.es_de.get(yo.e)) is not None: yo, c = o, o.clase
            elif isinstance(yo, Cosa) and (o := s.obj_de(yo)) is not None: yo, c = o, o.clase
            if desc and desc.endswith("Lnet/minecraft/core/Direction;)I") and (q := s.busca(c, nombre, desc)) and (r := cuenta_seguidos(s, q, args)) is not None: return r
            if nombre == "getGrowthSpeed" and (q := s.busca(c, nombre, desc)) and desc.endswith(")F") and (q[1], q[2]) in s.clases[q[0]]["fijos"]: return ritmo(s, q, args)
            if nombre == "defaultBlockState" and isinstance(yo, Obj) and yo.clase in s.clases and not s.busca(c, nombre): return plantas.de_serie(s, V, yo)
        return super().llama(c, nombre, desc, yo, args, hondo)
    # --- lo que depende del juego ---
    def decide(s, e, limpio=True):
        if e in ("true", "false"): return e == "true"
        if e in s.sabe: return s.sabe[e]
        if s.hechos >= len(s.plan): raise Fork(e)
        x = s.plan[s.hechos]; s.hechos += 1; s.tramo = []
        if limpio: s.sabe[e] = x
        return x
    def haz(s, r): s.tramo.append(r); s.sabe = {k: x for k, x in s.sabe.items() if re.fullmatch(r"v\d+( .*)?", k) or k.startswith("event.")}
    def deja(s, e, t):
        s.n_let += 1; n = f"v{s.n_let}"; s.tramo.append(f"let {n} = {e};"); return V(t, n)
    def clave(s, tipo, i):
        """Un nombre del registro que la pieza guarda ya resuelto."""
        if tipo == "effect" and i not in s.ids["minecraft:mob_effect"]: raise No(f"efecto {i}")
        k = s.uno.setdefault((tipo, i), len(s.uno)); return f"self.k{k}"
    # --- instrucciones con valores que no se saben ---
    def n(s, x):
        if isinstance(x, (int, float, V)): return x
        if s.blando: return 0
        raise No(f"número de {x}")
    def booleano(s, x): return x.e if x.t == "bool" else f"{x.e} != 0"
    def raro(s, op, com, num, p, v, c):
        if s.blando and op != "invokedynamic": return NotImplemented
        if op.startswith("ldc") and com.startswith("String "): p.append(com[7:]); return None
        if op == "invokedynamic":
            f = com.rpartition(":")[2]; ts = tipos(f); x = [p.pop() for _ in ts][::-1]; k = int(re.search(r"#(\d+)", com)[1]); b = s.boots.get(c, {}).get(k, [])
            if "makeConcatWithConstants" in com:
                q = iter(zip(x, ts)); partes = [next(q) if y == "\x01" else y for y in re.split("(\x01)", b[0].replace("\\u0001", "\x01") if b else "\x01" * len(x)) if y]
                if any(isinstance(y, tuple) and isinstance(y[0], V) for y in partes):
                    p.append(V("texto", "format!(" + R("".join("{}" if isinstance(y, tuple) else y.replace("{", "{{").replace("}", "}}") for y in partes)) + "".join(", " + (y[0].e if isinstance(y[0], V) else R(y[0])) for y in partes if isinstance(y, tuple)) + ")"))
                else: p.append("".join(y if isinstance(y, str) else str(y[0]) for y in partes))
            else:
                m = next((m for y in b if (m := re.match(r"(REF_\w+) ([\w/$]+)\.\"?([\w$<>]+)\"?:(\S+)", y))), None)
                p.append(Cosa("lambda", (m and (m[1], m[2], m[3], m[4]), tuple(x))))
            return None
        if m := re.fullmatch(r"if(eq|ne|lt|ge|gt|le)", op):
            x = p[-1]
            if not isinstance(x, (V, Cmp)): return NotImplemented
            p.pop(); k = m[1]
            if isinstance(x, Cmp): e = s.compara(k, x.a, x.b)
            elif x.t == "bool": return int(num[0]) if s.decide(x.e) == (k == "ne") else None
            else: e = s.compara(k, x, 0)
            return int(num[0]) if s.decide(e) else None
        if m := re.fullmatch(r"if_icmp(\w\w)", op):
            if not any(isinstance(x, V) for x in p[-2:]): return NotImplemented
            b, a = p.pop(), p.pop(); return int(num[0]) if s.decide(s.compara(m[1], a, b)) else None
        if op in ("if_acmpeq", "if_acmpne"):
            b, a = p.pop(), p.pop(); r = s.mismo(a, b); r = s.decide(r) if isinstance(r, str) else r
            return int(num[0]) if r == (op[-2:] == "eq") else None
        if op in ("ifnull", "ifnonnull") and isinstance(p[-1], V):
            x = p.pop(); hay = s.decide(f"{x.e}.is_some()") if x.x.get("puede_faltar") else True
            return int(num[0]) if (not hay) == (op == "ifnull") else None
        if op in ("lcmp", "fcmpl", "fcmpg", "dcmpl", "dcmpg") and any(isinstance(x, V) for x in p[-2:]): b, a = p.pop(), p.pop(); p.append(Cmp(a, b)); return None
        if (m := re.fullmatch(r"([ilfd])(add|sub|mul|div|rem|and|or|xor|shl|shr)", op)) and any(isinstance(x, V) for x in p[-2:]):
            b, a = s.n(p.pop()), s.n(p.pop()); t = {"i": "i32", "l": "i64", "f": "f32", "d": "f64"}[m[1]]; x, y = s.como(a, t), s.como(b, t)
            if m[2] in ("div", "rem") and t[0] == "i" and isinstance(b, V): raise No("división entre un número del juego")
            p.append(V(t, f"{x}.wrapping_{m[2]}({y})" if t[0] == "i" and m[2] in ("add", "sub", "mul") else f"({x} {dict(add='+', sub='-', mul='*', div='/', rem='%', xor='^', shl='<<', shr='>>', **{'and': '&', 'or': '|'})[m[2]]} {y})")); return None
        if m := re.fullmatch(r"([ilfd])2([ilfdbsc])", op):
            if not isinstance(p[-1], V): return NotImplemented
            t = {"i": "i32", "l": "i64", "f": "f32", "d": "f64"}.get(m[2])
            if not t: raise No(op)
            x = p.pop(); p.append(V(t, f"({s.como(x, x.t)} as {t})")); return None
        if re.fullmatch(r"[ilfd]neg", op) and isinstance(p[-1], V): x = p.pop(); p.append(V(x.t, f"(-{x.e})")); return None
        if op == "iinc": k, x = " ".join(num).replace(",", " ").split()[:2]; return NotImplemented if not isinstance(v.get(int(k)), V) else v.__setitem__(int(k), V("i32", f"{v[int(k)].e}.wrapping_add({x})"))
        if op == "instanceof" and isinstance(p[-1], V):
            x, k = p.pop(), com.rsplit("/", 1)[-1].removeprefix("class "); p.append(s.es_un(x, k)); return None
        if op == "instanceof" and isinstance(p[-1], Cosa): raise No(f"instanceof {com}")
        if op in ("getfield", "putfield") and c:
            x, _, tp = com.removeprefix("Field ").rpartition(":"); k, _, campo = x.rpartition("."); i = -1 if op == "getfield" else -2; o = p[i]
            if o is s.yo and campo in s.vivos:
                if op == "getfield": p.pop(); p.append(s.deja(f"self.{s.vivos[campo][0]}.load(Ordering::Relaxed)", JAVA[tp]))
                else: x = p.pop(); p.pop(); s.haz(f"self.{s.vivos[campo][0]}.store({s.como(x, JAVA[tp])}, Ordering::Relaxed);")
                return None
            if isinstance(o, V):
                if op == "putfield": raise No(f"escribir {campo}")
                p.pop(); p.append(s.campo(o, campo)); return None
        if op.endswith("switch") and isinstance(p[-1], V): raise No("switch")
        if op == "athrow": raise No("excepción")
        return NotImplemented
    def como(s, x, t):
        if isinstance(x, V): return x.e if x.t == t or x.t not in NUM else f"i32::from({x.e})" if x.t == "bool" and t == "i32" else f"({x.e} as {t})" if t != "bool" else f"({x.e} != 0)"
        return const(x, t)
    def compara(s, k, a, b):
        t = next(x.t for x in (a, b) if isinstance(x, V))
        if t == "bool":
            x, y = (a, b) if isinstance(a, V) else (b, a)
            if not isinstance(y, V): return x.e if bool(y) == (k == "eq") else f"!{x.e}"
        return f"{s.como(a, t)} {dict(eq='==', ne='!=', lt='<', ge='>=', gt='>', le='<=')[k]} {s.como(b, t)}"
    def mismo(s, a, b):
        if isinstance(b, V) and not isinstance(a, V): a, b = b, a
        if not isinstance(a, V):
            if isinstance(a, Cosa) and isinstance(b, Cosa): return repr(a) == repr(b)
            return a is b
        q = b.que.rsplit(".", 1)[-1] if isinstance(b, Cosa) else None
        if a.t == "hueco" and q in HUECOS and a.e == "event.slot": return "event.selected" if q == "MAINHAND" else f"event.slot == {NUMERO[q]}"
        if a.t == "ranura" and q in HUECOS: return f'rasgo(host, {a.e}, "slot").as_deref() == Some({R(q.lower())})'
        if a.t == "direccion" and q in plantas.DIRECCION: return f"{a.e} == Direction::{q.capitalize()}"
        if a.t == "bloque":
            if (o := s.obj_de(b)) is not None: s.es_de[a.e] = o
            return f"es_bloque({a.e}, {bloque(s, b)})"
        if a.t == "mano" and q in ("MAIN_HAND", "OFF_HAND"): return f"event.hand == Hand::{'Main' if q == 'MAIN_HAND' else 'Off'}"
        raise No(f"comparar {a} con {b}")
    def es_un(s, x, k):
        if x.t == "bloque" and s.ctx.get("planta"):
            hay = [o for (q, n), o in s.cosas.items() if q == "block" and s.es(o.clase, k)]
            if not hay: raise No(f"instanceof {k}: ningún bloque")
            x.x["de"] = s.es_de[x.e] = s.yo if s.es(s.yo.clase, k) else hay[0]
            return V("bool", " || ".join(f"es_bloque({x.e}, {s.bloque_de(o)})" for o in hay))
        if x.t == "jugador" and k in ("Player", "LivingEntity", "Entity", "ServerPlayer"): return 1
        if x.t == "mundo" and k in ("ServerLevel", "Level"): return 1
        if x.t == "pisa" and k == "LivingEntity": return V("bool", "nivel.entity_type_is_living(event.kind) == Some(true)")
        if x.t == "pisa" and k in ("Player", "ServerPlayer"): return V("bool", 'event.kind == "minecraft:player"')
        if x.t == "viva" and k == "Entity": return 1
        if x.t == "viva" and k in ("Player", "ServerPlayer"): return V("bool", f'es_un(host, {x.x["ent"]}, "minecraft:player")')
        if x.t == "viva" and k == "LivingEntity": return V("bool", f"host.living({x.x['ent']}).is_some()") if not x.x.get("vivo") else 1
        raise No(f"instanceof {k} de {x.t}")
    def fijo(s, c, campo, tipo=""):   # lo que se calcula al cargar el mod no depende del juego
        if c.endswith("/CommonComponents") and campo in ("EMPTY", "SPACE", "NEW_LINE"): return Texto(f"Text::literal({R({'EMPTY': '', 'SPACE': ' ', 'NEW_LINE': chr(10)}[campo])})")
        s.blando += 1
        try: return super().fijo(c, campo, tipo)
        except (No, Fork): return Cosa(f"{c}.{campo}")
        finally: s.blando -= 1
    def campo(s, o, campo):
        if o.t == "minecraft" and campo == "player": return yo_v()
        if o.t in ("jugador", "viva") and campo == "fallDistance": return s.deja(f"{o.x['ent']}.fall_distance(host).unwrap_or(0.0)", "f64")
        if o.t == "habil" and campo == "instabuild": return V("bool", f"{o.e}.has_infinite_materials(host).unwrap_or(false)")
        raise No(f"{o.t}.{campo}")
    def comps(s, o): return [c for x in (o.args or ()) if isinstance(x, Obj) for c in x.campos.get("comp", [])]
    def lam(s, f, *args):
        """Llama a una lambda del mod."""
        if not isinstance(f, Cosa) or f.que != "lambda" or not f.args[0]: raise No("lambda de fuera")
        (ref, c, n, d), fijos = f.args; x = (*fijos, *args)
        if ref == "REF_newInvokeSpecial": o = Obj(c); s.llama(c, "<init>", d, o, x); return o
        if ref == "REF_invokeStatic": return s.llama(c, n, d, None, x)
        return s.llama(x[0].clase if isinstance(x[0], Obj) else c, n, d, x[0], x[1:])

ultimo = lambda x: x.que.rsplit(".", 1)[-1] if isinstance(x, Cosa) else None
def ident(x, defecto="minecraft"):
    """Un nombre `mod:cosa` dentro de un valor."""
    if isinstance(x, str): return x if ":" in x else f"{defecto}:{x}"
    if isinstance(x, Cosa): return next((r for a in reversed(x.args) if (r := ident(a))), None)
def efecto(s, i):   # MobEffectInstance: (efecto, dura, nivel, ambiente, se ve, icono)
    a = i.args if isinstance(i, Obj) else None
    if not a or not ultimo(a[0]): raise No(f"efecto {i}")
    a = list(a) + [None] * 6; e = "minecraft:" + ultimo(a[0]).lower()
    return e, a[1] if a[1] is not None else 0, a[2] or 0, a[3] or 0, 1 if a[4] is None else a[4], a[5] if a[5] is not None else 1 if a[4] is None else a[4]

def s_fuera(s, c, nombre, desc, yo, args):
    r = puro(s, re.split(r"[/$]", c)[-1], nombre, desc, yo, args)
    if r is not NotImplemented or s.blando: return r
    r = planta(s, c, nombre, desc, yo, args) if s.ctx.get("planta") else NotImplemented
    if r is NotImplemented: r = juego(s, c.rsplit("/", 1)[-1], nombre, desc, yo, args)
    if r is NotImplemented: raise No(f"{c.rsplit('/', 1)[-1]}.{nombre}")
    return r

def puro(s, k, nombre, desc, yo, a):
    """Lo que se puede contestar sin el juego: listas, textos, nombres y cuentas."""
    if nombre == "<init>" and isinstance(yo, Obj):
        yo.args = a; s.llamadas.clear()
        if k in ("ArrayList", "HashMap", "LinkedHashMap", "Builder", "HashSet", "LinkedHashSet"): yo.campos["l"] = []
        return None
    if s.blando and nombre == "register" and a:   # un alta: el nombre y lo que se da de alta
        n = next((r for x in a if (r := ident(x)) and isinstance(x, (str, Cosa)) and (isinstance(x, str) or x.que == "clave")), None); o = a[-1]
        if isinstance(o, Cosa) and o.que == "lambda": o = s.lam(o, *[Cosa("propiedades")] * len(tipos(o.args[0][3])))
        if n and o is not None:
            if not isinstance(o, Obj): return Cosa("alta", (n,))
            q = next((x for y in a if (x := ultimo(y)) in ("ITEM", "BLOCK")), "ITEM" if "Item" in o.clase else "BLOCK").lower(); s.altas[(q, n.split(":")[1])] = o; s.de[id(o)] = (n.split(":")[1], o); return o
    if k == "Suppliers" and nombre == "memoize": return a[0]
    if nombre == "registerDefaultState" and s.blando and isinstance(yo, Obj): yo.campos["defecto"] = a[0]; return None
    if k in ("Holder", "Reference") and nombre == "value" and isinstance(yo, Cosa): return yo
    if k == "StatType" and nombre == "get": return Cosa("estadistica")
    if nombre == "getValue" and k.endswith("Registry") and len(a) == 1 and (r := ident(a[0])): return Cosa("registrado", (r,))
    if k == "Supplier" and nombre == "get" and isinstance(yo, Cosa) and yo.que == "defecto": return yo.args[0]
    if k == "Supplier" and nombre == "get" and isinstance(yo, Cosa) and yo.que != "lambda": return yo
    if k == "TagKey" and nombre == "create": return Cosa("etiqueta", (ident(a[1]),))
    if nombre in ("define", "defineInRange") and len(a) > 1 and isinstance(a[0], str) and s.blando: return Cosa("defecto", (a[1],))
    if k in ("Function", "Supplier", "BiFunction", "UnaryOperator") and nombre in ("apply", "get"): return s.lam(yo, *a)
    if k == "Properties" and s.blando:
        yo = yo if isinstance(yo, Obj) else Obj("Properties")
        if nombre == "component": yo.campos.setdefault("comp", []).append((a[0], a[1]))
        return yo
    if k == "ResourceKey" and nombre == "identifier": return ident(yo)
    if k == "Style" or isinstance(yo, Texto) and nombre == "withStyle" and isinstance(a[0], Obj) or k == "ComponentUtils" and nombre == "mergeStyles":
        if k == "Style":
            o = Obj("Style"); o.campos["e"] = (*(yo.campos.get("e", ()) if isinstance(yo, Obj) else ()), *(x for y in a if (x := ultimo(y)))); 
            if nombre.startswith("with") and nombre[4:].upper() in FORMA and a == (1,): o.campos["e"] += (nombre[4:].upper(),)
            return o
        x, e = (yo, a[0]) if k != "ComponentUtils" else a; return Texto(x.base, (*e.campos["e"], *x.estilo), x.hijos)
    if k in ("List", "Set", "ImmutableList", "ImmutableSet", "Arrays", "Lists") and nombre in ("of", "asList", "copyOf"): return list(a[0]) if len(a) == 1 and isinstance(a[0], list) else list(a)
    if k in ("Map", "ImmutableMap") and nombre in ("of", "copyOf"): return a[0] if nombre == "copyOf" else [(a[i], a[i + 1]) for i in range(0, len(a), 2)]
    if nombre == "builder" and k in ("ImmutableMap", "ImmutableList"): o = Obj("Builder"); o.campos["l"] = []; return o
    if isinstance(yo, Obj) and "l" in yo.campos:
        l = yo.campos["l"]
        if nombre == "put": l.append((a[0], a[1])); return yo
        if nombre == "add": l.append(a[0]); return 1 if desc.endswith("Z") else yo
        if nombre in ("build", "buildOrThrow", "buildKeepingLast"): return list(l)
        yo = l
    if isinstance(yo, list):
        if nombre in ("entrySet", "stream", "toList", "values", "keySet"): return [x[1] for x in yo] if nombre == "values" else [x[0] for x in yo] if nombre == "keySet" else yo
        if nombre in ("iterator", "listIterator"): o = Obj("Iterador"); o.campos |= {"q": yo, "i": 0}; return o
        if nombre == "size": return len(yo)
        if nombre == "isEmpty": return int(not yo)
        if nombre == "filter": return [x for x in yo if (r := s.lam(a[0], x)) and not isinstance(r, V)]
        if nombre in ("get",) and isinstance(a[0], V) and "I)" in desc: return V("lista", a[0].e, l=list(yo))
        if nombre in ("get", "getOrDefault", "getFirst"):
            if "I)" in desc or nombre == "getFirst": return yo[a[0] if a else 0]
            return next((x for q, x in yo if s.mismo(q, a[0]) is True), a[1] if len(a) > 1 else None)
        if nombre in ("allMatch", "anyMatch", "noneMatch"):
            for x in yo:
                r = s.lam(a[0], x); r = s.decide(s.booleano(r)) if isinstance(r, V) else bool(r)
                if r == (nombre != "allMatch"): return int(nombre == "anyMatch")
            return int(nombre != "anyMatch")
        if nombre == "forEach": [s.lam(a[0], x) for x in yo]; return None
        if nombre == "map": return [s.lam(a[0], x) for x in yo]
    if isinstance(yo, Obj) and yo.clase == "Iterador":
        if nombre == "hasNext": return int(yo.campos["i"] < len(yo.campos["q"]))
        if nombre == "next": yo.campos["i"] += 1; return yo.campos["q"][yo.campos["i"] - 1]
    if isinstance(yo, tuple) and nombre in ("getKey", "getValue"): return yo[nombre == "getValue"]
    if k == "Optional" and nombre in ("of", "ofNullable"): return a[0]
    if nombre in ("isPresent", "get", "orElseThrow") and k == "Optional": return 1 if nombre == "isPresent" else yo
    if k == "Component" or k == "MutableComponent":
        if nombre in ("literal", "nullToEmpty"): return Texto(f"Text::literal({a[0].e if isinstance(a[0], V) else R(a[0])})") if isinstance(a[0], (str, V)) else NotImplemented
        if nombre == "translatable" and isinstance(a[0], str): return Texto(f"Text::translate({R(a[0])}, vec![{', '.join(x.rust() if isinstance(x, Texto) else f'Text::literal({R(str(x))})' for x in (a[1] if len(a) > 1 and isinstance(a[1], list) else []))}])")
        if nombre == "empty": return Texto('Text::literal("")')
        if isinstance(yo, Texto):
            if nombre == "withStyle":
                q = [ultimo(x) for x in (a[0] if isinstance(a[0], list) else [a[0]])]
                if all(x in COLOR or x in FORMA for x in q): return Texto(yo.base, (*yo.estilo, *q), yo.hijos)
            if nombre == "append":
                h = a[0] if isinstance(a[0], Texto) else Texto(f"Text::literal({a[0].e if isinstance(a[0], V) else R(str(a[0]))})")
                yo.hijos += (h,); return yo
            if nombre == "copy": return Texto(yo.base, yo.estilo, yo.hijos)
    if k == "CommonComponents": return Texto('Text::literal(" ")')
    if k == "Identifier" or k == "ResourceLocation":
        if nombre == "fromNamespaceAndPath": return f"{a[0]}:{a[1]}"
        if nombre in ("withDefaultNamespace", "parse"): return a[0] if ":" in str(a[0]) else f"minecraft:{a[0]}"
        if isinstance(yo, str): return yo.split(":")[nombre == "getPath"] if nombre in ("getPath", "getNamespace") else yo if nombre == "toString" else yo.replace(":", ".")
    if k == "Util" and nombre == "make" and len(a) == 2: s.lam(a[1], a[0]); return a[0]
    if k == "Util" and nombre == "makeDescriptionId": return f"{a[0]}.{ident(a[1]).replace(':', '.').replace('/', '.')}"
    if k == "ResourceKey" and nombre == "create": return Cosa("clave", (a[1],))
    if k == "ArmorMaterial" and nombre == "assetId" and isinstance(yo, Obj): return next(x for x in reversed(yo.args) if ident(x))
    if k == "MobEffectInstance" and isinstance(yo, Obj):
        e = efecto(s, yo)
        if nombre in ("getDuration", "getAmplifier", "isAmbient", "isVisible", "showIcon"): return e[("", "getDuration", "getAmplifier", "isAmbient", "isVisible", "showIcon").index(nombre)]
        if nombre == "getEffect": return yo.args[0]
        if nombre == "getDescriptionId": return "effect." + e[0].replace(":", ".")
    if isinstance(yo, str) and nombre in ("equals", "length", "toString", "isEmpty"): return {"equals": lambda: int(yo == a[0]), "length": lambda: len(yo), "toString": lambda: yo, "isEmpty": lambda: int(not yo)}[nombre]()
    if k in ("Mth", "Math") and nombre in ("max", "min", "abs", "floor", "ceil", "clamp") and any(isinstance(x, V) for x in a):
        t = JAVA[desc[1]]; q = [s.como(x, t) for x in a]
        return V(t, f"{q[0]}.{nombre}({', '.join(q[1:])})") if nombre != "clamp" else V(t, f"{q[0]}.clamp({q[1]}, {q[2]})")
    if k in ("Mth", "Math") and nombre in ("max", "min") and not s.blando: return (max if nombre == "max" else min)(a)
    if isinstance(yo, V) and yo.t == "prop" and nombre in ("booleanValue", "intValue"): return V("bool", f'{yo.e}.as_deref() == Some("true")') if nombre[0] == "b" else V("i32", f"{yo.e}.and_then(|x| x.parse().ok()).unwrap_or(0_i32)")
    if k in ("Integer", "Boolean", "Float", "Double", "Long") and nombre in ("valueOf", "intValue", "booleanValue", "floatValue", "doubleValue", "longValue"): return a[0] if nombre == "valueOf" else yo
    return NotImplemented

def nombre_prop(x):
    if isinstance(x, Cosa): return next((q for q in x.args if isinstance(q, str)), re.sub(r"_\d+$", "", ultimo(x).lower()) if "BlockStateProperties." in x.que else ultimo(x).lower())
def pos3(x):
    if isinstance(x, V) and x.t == "pos": return x.e
    raise No("sitio")
def juego(s, k, nombre, desc, yo, a):
    """Lo que hace o pregunta el mod al juego. `host` es quien lo sabe en Rust."""
    if isinstance(yo, Obj) and yo is s.yo or yo is None and nombre == "<init>":   # `super.…`: lo de Minecraft, que ya hace la base
        if nombre == "useItemOn": return Cosa("InteractionResult.TRY_WITH_EMPTY_HAND")
        if nombre in ("use", "useOn", "useWithoutItem"): return Cosa("InteractionResult.PASS")
        if nombre == "updateShape": return a[0]
        if desc and desc.endswith(")V") and nombre in ("inventoryTick", "stepOn", "destroy", "setPlacedBy", "appendHoverText", "postHurtEnemy", "hurtEnemy", "fallOn", "neighborChanged", "onProjectileHit"): return None
        if nombre == "onHitEntity": s.haz("golpe(host, g);"); return None
        if nombre == "discard" and "onHitEntity" in s.yo.campos: s.haz("let _ = g.bala.discard(host);"); return None
    y = yo.t if isinstance(yo, V) else yo.clase.rsplit("/", 1)[-1] if isinstance(yo, Obj) else None
    if y == "ItemStack" and isinstance(yo, Obj) and nombre != "<init>": yo, y = V("pila", f"Some({pila(s, yo)})", talvez=True), "pila"
    if k == "ItemStack" and nombre == "isSameItem": return V("bool", f"mismo_objeto({la_pila(s, a[0])}, {la_pila(s, a[1])})")
    if nombre == "canSupportRigidBlock": return V("bool", f"{a[0].e}.block_face_sturdy(host, {pos3(a[1])}, BlockFace::Up, SupportType::Rigid).unwrap_or(false)")
    if k == "Block" and nombre == "defaultBlockState" and ultimo(yo) == "AIR": return V("estado", 'nivel.block_state_id("minecraft:air")', talvez=True)
    if y == "ItemEntity" and nombre in ("setDeltaMovement", "setDefaultPickUpDelay"): s.omite.add("el impulso de lo que salta"); return None
    if y == "rumbo":
        if nombre == "getOpposite": return yo
        if nombre in ("getStepX", "getStepZ"): s.omite.add("el impulso de lo que salta"); return 0
    if y == "inventario" and nombre == "add": s.haz(f"if let Some(x) = {la_pila(s, a[0])} {{ let _ = yo.give_stack(host, x); }}"); return 1
    if y in ("comidas", "efectos") and nombre == "forEach": s.haz(f"if let Some(x) = {yo.e} {{ {'come(host, yo, &x)' if y == 'comidas' else 'efectos_de_comer(host, vivo, &x)'}; }}"); return None
    if y == "consumible" and nombre == "onConsumeEffects": return V("efectos", yo.e)
    if y == "mundo":
        if nombre == "sendParticles": s.omite.add("las partículas"); return 0
        if nombre == "removeBlock": k_ = s.clave("block", "minecraft:air"); s.haz(f"if let Some(aire) = host.block_state_default({k_}) {{ let _ = {yo.e}.set_block(host, {pos3(a[0])}, aire, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS); }}"); return 1
        if nombre == "isClientSide": return int(s.cliente)
        if s.cliente: raise No("mundo en el cliente")
        if nombre == "getRandom": return V("azar", yo.e)
        if nombre == "getSeaLevel": return s.deja(f"{yo.e}.sea_level(host).unwrap_or(63)", "i32")
        if nombre == "getBlockState": return V("estado", f"{yo.e}.block_state(host, {pos3(a[0])})", talvez=True)
        if nombre == "destroyBlock": s.haz(f"let _ = {yo.e}.destroy_block(host, {pos3(a[0])}, {const(a[1], 'bool')}, None, None, false);"); return 1
        if nombre == "getWeatherData": return V("tiempo", yo.e)
        if nombre == "playSound":
            i = 1 if len(a) > 1 else 0; son = None if not isinstance(a[-4], Cosa) else s.sonido(ultimo(a[-4])) if "/SoundEvents." in a[-4].que else ident(a[-4]); fu = ultimo(a[-3])
            if not son or not fu: raise No("sonido")
            en = f"[{', '.join(s.como(x, 'f64') for x in a[1:4])}]" if len(a) == 8 else f"centro({pos3(a[1])})"
            if s.ctx.get("mudo"):
                p = en.replace("event.pos", "p")
                if re.search(r"event|self|host", p + repr(a[-2:])): raise No("sonido al pisar")
                s.haz(f"let p = event.pos; luego(Donde::De(event.entity as u32), move |host, nivel| {{ let _ = nivel.play_sound(host, {R(son)}, {p}, SoundSource::{fu.capitalize()}, {s.como(a[-2], 'f32')}, {s.como(a[-1], 'f32')}, None); }});"); return None
            s.haz(f"let _ = {yo.e}.play_sound(host, {R(son)}, {en}, SoundSource::{fu.capitalize()}, {s.como(a[-2], 'f32')}, {s.como(a[-1], 'f32')}, None);"); return None
        if nombre == "addFreshEntity" and isinstance(a[0], Obj):
            o, kl = a[0], a[0].clase.rsplit("/", 1)[-1]
            if kl == "LightningBolt" and "pos" in o.campos: s.rayos.append((o, f"{yo.e}.strike_lightning(host, {o.campos['pos']}, false);")); return 1   # cae al final: antes aún lo pueden quitar
            if kl == "ItemEntity": s.haz(f"let suelta = {pila(s, o.args[4])}; let _ = {yo.e}.spawn_item(host, {', '.join(s.como(x, 'f64') for x in o.args[1:4])}, suelta, 10);"); return 1
        if nombre == "gameEvent": s.omite.add("el aviso a los sensores de sculk"); return None
        if nombre == "setBlock": s.haz(f"let queda = {a[1].e}; let _ = {yo.e}.set_block(host, {pos3(a[0])}, queda, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);"); return 1
    if y == "LightningBolt" and isinstance(yo, Obj):
        if nombre in ("setPosRaw", "setPos", "moveTo", "snapTo") and len(a) >= 3: yo.campos["pos"] = f"[{', '.join(s.como(x, 'f64') for x in a[:3])}]"; return None
        if nombre == "discard": s.rayos = [x for x in s.rayos if x[0] is not yo]; return None
    if y == "tiempo":
        s.tiempo[nombre] = a[0]
        if set(s.tiempo) >= {"setRaining", "setRainTime", "setThundering", "setClearWeatherTime"}:
            t, s.tiempo = s.tiempo, {}; s.haz(f"let _ = {yo.e}.set_weather(host, {const(t['setClearWeatherTime'], 'i32')}, {const(t['setRainTime'], 'i32')}, {const(t['setRaining'], 'bool')}, {const(t['setThundering'], 'bool')});")
        return None
    if y == "azar":
        if nombre == "nextInt" and len(a) == 1: return s.deja(f"azar(host, {yo.e}, 0, {const(a[0], 'i32')} - 1)", "i32")
        if nombre == "nextInt" and len(a) == 2: return s.deja(f"azar(host, {yo.e}, {s.como(a[0], 'i32')}, ({s.como(a[1], 'i32')} - 1).max({s.como(a[0], 'i32')}))", "i32")
        if nombre == "nextIntBetweenInclusive": return s.deja(f"azar(host, {yo.e}, {const(a[0], 'i32')}, {const(a[1], 'i32')})", "i32")
    if y == "acierto" and nombre == "getEntity": return V("viva", "g.quien", vivo=None, ent="g.quien")
    if y == "danos" and nombre in ("arrow", "thrown", "mobAttack", "playerAttack", "magic", "generic"):
        quien = lambda x: "None" if x is None else "Some(g.bala)" if x is s.yo else f"Some({x.x['ent']})" if isinstance(x, V) and "ent" in x.x else None
        r = [quien(x) for x in (*a, None, None)[:2]] if nombre in ("arrow", "thrown") else ["None", "None"] if not a else [quien(a[0])] * 2
        if None in r: raise No("quién hace el daño")
        return V("dano", {"mobAttack": "minecraft:mob_attack", "playerAttack": "minecraft:player_attack"}.get(nombre, "minecraft:" + nombre), r=r)
    if y in ("jugador", "viva") and nombre == "damageSources": return V("danos", "")
    if y in ("jugador", "viva") and nombre in ("hurt", "hurtServer", "hurtOrSimulate") and isinstance(a[-2], V) and a[-2].t == "dano":
        return s.deja(f"{yo.x['ent']}.hurt(host, {R(a[-2].e)}, {s.como(a[-1], 'f32')}, {a[-2].x['r'][0]}, {a[-2].x['r'][1]}).unwrap_or(false)", "bool")
    if y in ("jugador", "viva") and nombre in ("setPos", "teleportTo", "setPosRaw") and len(a) == 3: s.haz(f"let _ = {yo.x['ent']}.teleport_to(host, [{', '.join(s.como(x, 'f64') for x in a)}], None);"); return None
    if y in ("jugador", "viva", "pisa"):
        q = yo.x; v = q.get("vivo")
        if nombre == "level": return s.mundo
        if nombre in ("getX", "getY", "getZ"): return s.deja(f"{q['ent']}.position(host).unwrap_or_default()[{'XYZ'.index(nombre[3])}]", "f64") if y != "pisa" else V("f64", f"f64::from(event.pos.{nombre[3].lower()})")
        if nombre == "addEffect":
            if y != "pisa" and not v: raise No("efecto a quien recibe el golpe")
            e, dura, nivel, amb, ve, icono = efecto(s, a[0]); k = s.clave("effect", e)
            if y == "pisa": s.haz(f"event.write_entity(EntityWrite::AddEffect {{ effect: {k}, duration: {s.como(dura, 'i32')}, amplifier: {int(nivel)} }});")
            else: s.haz(f"{v}.add_effect(host, &ActiveEffect::new({k}, {s.como(dura, 'i32')}, {s.como(nivel, 'i32')}, {const(amb, 'bool')}, {const(ve, 'bool')}, {const(icono, 'bool')}));")
            return 1
        if y == "pisa": raise No(f"{nombre} de quien pisa")
        if not v: raise No(f"{nombre} de quien recibe el golpe")
        if nombre in ("removeEffect", "hasEffect") and ultimo(a[0]):
            k = s.clave("effect", "minecraft:" + ultimo(a[0]).lower())
            if nombre == "hasEffect": return V("bool", f"{v}.effect(host, {k}).is_some()")
            s.haz(f"{v}.remove_effect(host, {k});"); return 1
        if nombre in ("hasInfiniteMaterials", "isCreative") and y == "jugador": return V("bool", f"{yo.e}.has_infinite_materials(host).unwrap_or(false)")
        if nombre == "hasInfiniteMaterials": return 0
        if nombre in ("isShiftKeyDown", "isCrouching", "isSecondaryUseActive"): return V("bool", f"{q['ent']}.is_crouching(host).unwrap_or(false)")
        if nombre == "getItemBySlot" and ultimo(a[0]) in HUECOS: h = f"EquipmentSlot::{HUECOS[ultimo(a[0])]}"; return V("pila", f"lleva(host, {v}, {h})", talvez=True, hueco=h)
        if nombre == "getEquipmentSlotForItem" and isinstance(a[0], V): return V("suhueco", a[0].e)
        if nombre == "getItemBySlot" and isinstance(a[0], V) and a[0].t == "suhueco": return V("puesta", f"lleva_puesto(host, {v}, {a[0].e})")
        if nombre == "getMainHandItem": return V("pila", f"lleva(host, {v}, EquipmentSlot::MainHand)", talvez=True, hueco="EquipmentSlot::MainHand")
        if nombre == "getItemInHand":
            q_ = ultimo(a[0]) if a else None
            return V("pila", f"lleva(host, {v}, EquipmentSlot::{HUECOS[q_.replace('_', '')]})", talvez=True) if q_ in ("MAIN_HAND", "OFF_HAND") and s.ctx.get("planta") else s.enmano
        if nombre == "canEat" and y == "jugador": return V("bool", f"{yo.e}.can_eat(host, {const(a[0], 'bool')}).unwrap_or(false)")
        if nombre == "getAbilities" and y == "jugador": return V("habil", yo.e)
        if nombre == "getInventory" and y == "jugador": return V("inventario", yo.e)
        if nombre == "getDirection": return V("rumbo", "")
        if nombre == "awardStat": s.omite.add("las estadísticas"); return None
        if nombre in ("sendOverlayMessage", "displayClientMessage") and isinstance(a[0], Texto): s.haz(f"let linea = {a[0].rust()}; let _ = {yo.e}.action_bar(host, linea);"); return None
    if y == "pila":
        t = yo.x.get("talvez"); h = yo.x.get("hueco"); e = yo.e if t else f"{yo.x.get('propia', yo.e + '.clone()')}" if yo.x.get("propia") else f"Some({yo.e}.clone())"
        if nombre == "isEmpty": return V("bool", f"{yo.e}.is_none()") if t else 0
        if nombre in ("getComponents", "getItem", "copy", "create"): return yo if nombre != "getItem" else V("objeto", e)
        if nombre == "has" and ultimo(a[0]): return V("bool", f"tiene_dato(host, {e}, {R('minecraft:' + ultimo(a[0]).lower())})")
        if nombre == "get" and ultimo(a[0]) == "CONSUMABLE": return V("consumible", e)
        if nombre == "getAllOfType": return V("comidas", e)
        if nombre == "getCraftingRemainder": return V("pila", f"{e}.and_then(|x| host.item_crafting_remainder(&x))", talvez=True, puede_faltar=True)
        if nombre == "getHoverName": return Texto(f"nombre_de_objeto(host, {e})")
        if nombre == "shrink" and yo.x.get("enmano"): s.haz(f"if let Some(x) = {e} {{ let _ = vivo.set_hand_item(host, event.click.hand, x.shrink({s.como(a[0], 'i32')} as u32)); }}"); return None
        if nombre == "get" or nombre == "getOrDefault": return V("equipable", e) if ultimo(a[0]) == "EQUIPPABLE" else NotImplemented
        if nombre == "getDamageValue": return V("i32", f"gastado({e})")
        if nombre == "getMaxDamage": return V("i32", f"aguante(host, {e})")
        if nombre == "getCount": return V("i32", f"cuantos({e})")
        if nombre == "is" and isinstance(a[0], Cosa) and a[0].que == "etiqueta": return V("bool", f"objeto_en_etiqueta(host, {e}, {R(a[0].args[0])})")
        if nombre == "is": q = objeto(s, a[0]); return V("bool", f"es_objeto({e}, {q})")
        if h and nombre == "hurtWithoutBreaking": s.haz(f"if !yo.has_infinite_materials(host).unwrap_or(false) {{ gasta(host, {a[1].x['vivo']}, {h}, {s.como(a[0], 'i32')}); }}"); return None
        if h and nombre == "setDamageValue": s.haz(f"pon_gasto(host, {yo.x.get('vivo', 'vivo')}, {h}, {s.como(a[0], 'i32')});"); return None
        if h and nombre == "hurtAndBreak": s.haz(f"let _ = {yo.x.get('vivo', 'vivo')}.hurt_and_break(host, {h}, {s.como(a[0], 'i32')});"); return None
    if k == "ItemStack" and nombre == "getItem": return NotImplemented
    if y == "puesta" and nombre == "equals": return V("bool", yo.e)
    if y == "equipable" and nombre == "assetId": return V("traje", yo.e)
    if y == "equipable" and nombre == "slot": return V("ranura", yo.e)
    if y == "traje" and nombre in ("get", "isPresent"): return yo if nombre == "get" else V("bool", f'rasgo(host, {yo.e}, "asset_id").is_some()')
    if y == "traje" and nombre == "equals" and ident(a[0]): return V("bool", f'rasgo(host, {yo.e}, "asset_id").as_deref() == Some({R(ident(a[0]))})')
    if y == "traje" and k == "Optional": return yo
    if y == "mano" and nombre == "equals": return V("bool", s.mismo(yo, a[0]))
    if y == "pos":
        if nombre in ("getX", "getY", "getZ"): return V("i32", f"{yo.e}[{'XYZ'.index(nombre[3])}]")
        if nombre in ("above", "below") and a and isinstance(a[0], V): return V("pos", f"[{yo.e}[0], {yo.e}[1] {'+' if nombre == 'above' else '-'} {a[0].e}, {yo.e}[2]]")
        if nombre in ("above", "below"): d = (a[0] if a else 1) * (1 if nombre == "above" else -1); return V("pos", f"[{yo.e}[0], {yo.e}[1] + ({d}), {yo.e}[2]]")
        if nombre == "immutable": return yo
    if y == "estado":
        e = yo.e if yo.x.get("talvez") else f"Some({yo.e})"
        if nombre == "is": return V("bool", f"es_bloque({e}, {bloque(s, a[0])})")
        if nombre == "isAir": return V("bool", f"es_bloque({e}, {s.clave('block', 'minecraft:air')})")
        if nombre == "getValue":
            t, pr = desc, nombre_prop(a[0]); return V("prop", f"propiedad(host, {e}, {R(pr)})")
        if nombre == "setValue" and isinstance(a[1], (int, V)):
            x = a[1].e + ".to_string()" if isinstance(a[1], V) else R(str(a[1])) if "Integer" in repr(a[0]) else None
            x = x or (R("true" if a[1] else "false") if es_sino(s, a[0]) else R(str(a[1]))); return V("estado", f"con(host, {yo.e}, {R(nombre_prop(a[0]))}, &{x})" if isinstance(a[1], V) else f"con(host, {yo.e}, {R(nombre_prop(a[0]))}, {x})")
        if nombre == "getBlock": return V("bloque", e)
        if nombre == "isFaceSturdy" and ultimo(a[2]): return V("bool", f"{a[0].e}.block_face_sturdy(host, {pos3(a[1])}, BlockFace::{ultimo(a[2]).capitalize()}, SupportType::Full).unwrap_or(false)")
        if nombre == "canSurvive" and isinstance(s.yo, Obj):
            q = s.busca(s.yo.clase, "canSurvive"); return 1 if not q else s.llama(s.yo.clase, "canSurvive", q[2], s.yo, (yo, *a))
    if y == "prop": raise No("propiedad")
    if y == "uso":
        q = {"getLevel": s.mundo, "getClickedPos": V("pos", "event.pos"), "getPlayer": s.quien, "getHand": V("mano", "event.hand"), "getItemInHand": s.enmano}
        if nombre in q: return q[nombre]
    if y == "lineas" and nombre == "accept" and isinstance(a[0], Texto): s.haz(f"let _ = event.lines.push(({a[0].rust()}, u32::MAX));"); return None
    if y == "lineas": raise No(f"línea {a}")
    if y == "proyectil" and nombre == "isOnFire": return V("bool", "bala.is_on_fire(host).unwrap_or(false)")
    if y == "golpe" and nombre == "getBlockPos": return V("pos", "event.block")
    if nombre in ("hasShiftDown", "hasControlDown", "hasAltDown") and s.ctx.get("cliente"): return V("bool", f"tecla(host, {R(nombre[3:-4].lower())})")
    if y == "pila" and nombre == "addToTooltip" and isinstance(s.yo, Obj):
        for q, x in s.comps(s.yo):
            if q is a[0] or repr(q) == repr(a[0]):
                if not isinstance(x, Obj): raise No(f"componente {x}")
                m = s.busca(x.clase, "addToTooltip"); r = [z for z in a[1:] if not isinstance(z, Cosa) or "TooltipDisplay" not in repr(z)]; s.llama(x.clase, "addToTooltip", m[2], x, (*r, None)[:len(tipos(m[2]))])
        return None
    if k == "Minecraft" and nombre == "getInstance": return V("minecraft", "host")
    return NotImplemented

def ritmo(s, q, a):
    """El `getGrowthSpeed` que el mod copia de Minecraft: nueve casillas en bucle. Se lee qué pide y cuánto da."""
    t = s.clases[q[0]]["metodos"][(q[1], q[2])]
    if not all(x in t for x in ("MOISTURE", "fdiv", "BlockPos.north", "fconst_1")) or re.findall(r"// float ([\d.]+)f", t) != ["3.0", "4.0"]: raise No("velocidad de crecer que no es la de Minecraft")
    tierra = re.search(r"BlockTags\.(\w+)", t)
    if re.search(r"Blocks\.\w+", t): raise No("velocidad de crecer sobre un bloque concreto")
    pos = a[2]
    return s.deja(f"ritmo(nivel, {pos3(pos)}, {R('minecraft:' + tierra[1].lower()) if tierra else 'None'}, 1.0, 3.0, {s.bloque_de(s.yo)})".replace('"minecraft', 'Some("minecraft', 1).replace('", 1.0', '"), 1.0') if tierra else f"ritmo(nivel, {pos3(pos)}, None, 1.0, 3.0, {s.bloque_de(s.yo)})", "f32")

def paso(x):
    if isinstance(x, Cosa) and "Direction." in x.que and (d := plantas.PASO.get(ultimo(x))): return d
    raise No("dirección")
def movido(e, d, n=1): return "[" + ", ".join(f"{e}[{i}]" + (f" + ({d[i] * n})" if d[i] else "") for i in range(3)) + "]"
def cuenta_seguidos(s, q, a):
    """El bucle «cuántos como yo hay seguidos hacia allí»: instanceof, sumar uno y avanzar."""
    t = s.clases[q[0]]["metodos"][(q[1], q[2])]; k = re.findall(r"instanceof\s.*// class (\S+)", t)
    llama = set(re.findall(r"invoke\w+ .*// (?:Interface)?Method (\S+?):", t))
    if len(k) != 1 or "iinc" not in t or "iconst_0" not in t or not {x.rsplit(".", 1)[-1] for x in llama} <= {"relative", "mutable", "getBlockState", "getBlock", "move"}: return None
    hay = [o for (que, n), o in s.cosas.items() if que == "block" and s.es(o.clase, k[0])]
    if not hay: raise No("contar bloques que no hay")
    return s.deja(f"seguidos(nivel, {pos3(a[-2])}, {list(paso(a[-1]))}, &[{', '.join(s.bloque_de(o) for o in hay)}])", "i32")

def planta(s, c, nombre, desc, yo, a):
    """Lo que una planta pregunta o hace, además de lo de `juego`."""
    k = c.rsplit("/", 1)[-1]
    if k == "FlowingFluid" and nombre == "getTickDelay": return 5
    if nombre == "scheduleTick" and len(a) == 3:
        if isinstance(a[1], Cosa) and "Fluids.WATER" in a[1].que: s.haz(f"let _ = nivel.schedule_fluid_tick({pos3(a[0])}, \"minecraft:water\", {s.como(a[2], 'i32')});"); return None
    if isinstance(yo, Obj) and yo.clase in s.clases:
        if plantas.es_planta(s, yo.clase) and (r := plantas.heredado(s, V, yo, nombre, a, c)) is not NotImplemented: return r
    y = yo.t if isinstance(yo, V) else None
    if k == "Mth" and nombre == "nextInt" and isinstance(a[0], V): return s.deja(f"azar(host, nivel, {s.como(a[1], 'i32')}, {s.como(a[2], 'i32')})", "i32")
    if y == "azar" and nombre == "nextFloat": return s.deja("azar_f(host, nivel)", "f32")
    if nombre == "popResource" and yo is None:
        s.haz(f"let suelta = {pila(s, a[2])}; let _ = nivel.spawn_item(host, f64::from({pos3(a[1])}[0]) + 0.5, f64::from({pos3(a[1])}[1]) + 0.25, f64::from({pos3(a[1])}[2]) + 0.5, suelta, 10);"); return None
    if y == "mundo":
        if nombre == "getRawBrightness": return s.deja(f"nivel.raw_brightness({pos3(a[0])}, {s.como(a[1], 'i32')})" if s.ctx["planta"] == "nivel" and "luego" not in s.ctx else _no("la luz"), "i32")
        if nombre == "canSeeSky": return V("bool", f"nivel.can_see_sky({pos3(a[0])}).unwrap_or(false)")
        if nombre == "hasChunksAt": return 1
        if nombre == "isEmptyBlock": return V("bool", f"es_bloque(nivel.block_state(host, {pos3(a[0])}), {s.clave('block', 'minecraft:air')})")
        if nombre == "getFluidState": return V("fluido", pos3(a[0]))
        if nombre in ("setBlock", "setBlockAndUpdate"):
            marca = a[2] if len(a) > 2 else 3
            if marca not in (2, 3): raise No(f"setBlock {marca}")
            queda = a[1].e if not a[1].x.get("talvez") else f"{a[1].e}.unwrap_or(event.state)"
            s.haz(f"let queda = {queda}; let _ = nivel.set_block(host, {pos3(a[0])}, queda, BlockUpdateFlags::{'NEIGHBORS | BlockUpdateFlags::CLIENTS' if marca == 3 else 'CLIENTS'});"); return 1
    if y == "pos" and nombre == "relative": return V("pos", movido(yo.e, paso(a[0]), a[1] if len(a) > 1 else 1))
    if y == "pos" and nombre == "mutable": return V("pos", yo.e)
    if y == "pos" and nombre == "move": yo.e = movido(yo.e, paso(a[0])); return yo
    if y == "pos" and nombre == "offset" and len(a) == 3: return V("pos", "[" + ", ".join(f"{yo.e}[{i}] + ({s.como(x, 'i32')})" for i, x in enumerate(a)) + "]")
    if y == "estado":
        if nombre == "setValue" and yo.x.get("talvez"): yo.e = f"{yo.e}.unwrap_or(event.state)"; yo.x["talvez"] = False
        if nombre == "getBlock": return V("bloque", s.opcion(yo))
        if nombre == "is" and isinstance(a[0], Cosa):
            x = a[0]
            if x.que == "etiqueta" or "Tags." in x.que:
                q = x.args[0] if x.que == "etiqueta" else "minecraft:" + ultimo(x).lower() if x.que.startswith("net/minecraft/tags/BlockTags.") else None
                if not q: raise No(f"etiqueta {x}")
                return V("bool", f"en_etiqueta(nivel, {s.opcion(yo)}, {R(q)})")
        if nombre == "isAir": return V("bool", f"es_bloque({s.opcion(yo)}, {s.clave('block', 'minecraft:air')})")
        if nombre == "isSolidRender": return V("bool", f"{s.opcion(yo)}.is_some_and(|s| nivel.block_states().is_solid_render(s) == Some(true))")
        if nombre == "canSurvive":
            o = yo.x.get("de") or s.es_de.get(yo.e) or s.yo
            r = s.llama(o.clase, "canSurvive", None, o, (yo, *a)); return r
    if y == "fluido":
        if nombre == "is" and ultimo(a[0]) == "WATER": return V("bool", f"en_fluido(nivel, {yo.e}, \"minecraft:water\")")
        if nombre == "getAmount": return s.deja(f"nivel.fluid_state({yo.e}).map_or(0, |f| i32::from(f.amount))", "i32")
    return NotImplemented
def _no(x): raise No(x)

def es_sino(s, x): return "Boolean" in repr(x) or any(q.que.startswith("net/minecraft") and ultimo(q) in ("WATERLOGGED", "LIT", "OPEN", "POWERED", "HANGING") for q in [x] if isinstance(q, Cosa))
def objeto(s, x):
    if isinstance(x, V) and x.t == "lista":
        l = [objeto(s, y) for y in x.x["l"]]; return f"[{', '.join(l)}][({x.e}).clamp(0, {len(l) - 1}) as usize]"
    if isinstance(x, Obj) and id(x) in s.de: return s.clave("item", s.nombre_de(None, None, s.de[id(x)][0]))
    if isinstance(x, Cosa) and x.que in ("registrado", "clave") and (r := ident(x.args[0])): return s.clave("item", r)
    if isinstance(x, Cosa) and (m := re.search(r"([\w$/]+)\.([A-Z][A-Z0-9_]+)$", x.que)): return s.clave("item", s.nombre_de(m[1], m[2], que="item"))
    raise No(f"objeto {x}")
def bloque(s, x):
    if isinstance(x, Obj) and id(x) in s.de: return s.clave("block", s.nombre_de(None, None, s.de[id(x)][0]))
    if isinstance(x, Cosa) and (m := re.search(r"([\w$/]+)\.([A-Z][A-Z0-9_]+)$", x.que)): return s.clave("block", s.nombre_de(m[1], m[2]))
    raise No(f"bloque {x}")
def la_pila(s, x):
    """Una pila, venga del mod (`new ItemStack`) o del juego, como `Option<ItemStack>`."""
    if isinstance(x, V) and x.t == "pila": return x.e if x.x.get("talvez") else f"Some({x.e}.clone())"
    return f"Some({pila(s, x)})"
def pila(s, o):
    if isinstance(o, Obj) and o.clase.endswith("/ItemStack"): return f"pila({objeto(s, o.args[0])}, {s.como(o.args[1], 'i32') + '.max(0) as u32' if len(o.args) > 1 and isinstance(o.args[1], V) else int(o.args[1]) if len(o.args) > 1 else 1})"
    raise No("pila")

# --- por dónde entra el juego a cada función, y qué es cada cosa allí ---
YO = "let Some(yo) = host.player({}) else {{ return{} }};\nlet Some(vivo) = host.living(yo.entity()) else {{ return{} }};\nlet Some(nivel) = yo.level(host) else {{ return{} }};\n"
yo_v = lambda: V("jugador", "yo", vivo="vivo", ent="yo.entity()")
USA = "let HostSide::Server(host) = host else { return CLIENTE };\n" + YO.format("event.player", *[" None"] * 3)
ENTRA = {   # método: (parte, firma, antes, qué es cada argumento por su tipo, más)
    "inventoryTick": ("item", "inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>)", "let ItemPlace::PlayerSlot { player, .. } = event.place else { return };\n" + YO.format("*player", "", "", ""),
        {"Entity": yo_v, "EquipmentSlot": lambda: V("hueco", "event.slot", puede_faltar=False)}, {}),
    "use": ("item", "use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult>", USA, {"Player": yo_v, "InteractionHand": lambda: V("mano", "event.hand")}, {"da": True}),
    "useOn": ("item", "use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult>", USA, {"UseOnContext": lambda: V("uso", "event")}, {"da": True}),
    "postHurtEnemy": ("item", "hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>)", "let Some(yo) = host.players().acting_player() else { return };\nlet Some(vivo) = host.living(yo.entity()) else { return };\nlet Some(nivel) = yo.level(host) else { return };\nlet Some(suyo) = host.entity(event.entity) else { return };\nlet Some(otro) = host.living(suyo) else { return };\n",
        {"LivingEntity": [lambda: V("viva", "suyo", vivo="otro", ent="suyo"), yo_v]}, {}),
    "appendHoverText": ("item", "tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_, '_>)", "", {"Consumer": lambda: V("lineas", "event.lines")}, {"cliente": True}),
    "stepOn": ("block", "step_on(&self, level: LevelRandomSide<'_>, event: &mut StepOnEvent<'_>)", "let LevelRandomSide::Server(nivel) = level else { return };\n", {"Entity": lambda: V("pisa", "event")}, {"mudo": True}),
    "setPlacedBy": ("block", "set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>)", "let nivel = event.level;\n", {}, {}),
    "destroy": ("block", "on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut OnDestroyedByPlayerEvent<'_>) -> Option<bool>", YO.format("event.player", *[" None"] * 3), {}, {"nada": "None"}),
    "fallOn": ("block", "fall_on(&self, level: &mut dyn LevelRandomHost, event: &mut FallOnEvent<'_>)", "", {}, {"luego": "Donde::Id(event.dimension.to_owned())"}),
    "neighborChanged": ("block", "neighbor_changed(&self, level: &mut dyn LevelWriteHost, event: &mut NeighborChangedEvent)", "", {}, {"luego": "Donde::Clave(level.dimension())"}),
    "tick": ("block", "tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow", "", {}, {"luego": "Donde::Clave(level.dimension())", "nada": "Flow::Cancel"}),
    "updateShape": ("block", "", "", {}, {"vacia": True}),
    "onProjectileHit": ("block", "choca(&self, host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>, nivel: LevelRef, estado: BlockState)", "let Some(bala) = host.entity(event.projectile) else { return };\n", {"Projectile": lambda: V("proyectil", "bala"), "BlockHitResult": lambda: V("golpe", "event")}, {"suelta": True}),
}
ENTRA["hurtEnemy"] = ENTRA["postHurtEnemy"]
DE_PLANTA = plantas.entradas(V, lambda: yo_v())
ENTRA["getBarColor"] = ("item", "item_bar(&self, _: &dyn ClientHost, event: &mut ItemBarEvent<'_>)", "", {}, {"cliente": True, "color": True})
ENTRA["onHitEntity"] = ("flecha", "da(&self, host: &mut dyn ServerHost, g: &Golpe)", "let nivel = g.nivel;\n", {"EntityHitResult": lambda: V("acierto", "g")}, {})
def explora(T, corre, plan=()):
    """El árbol de caminos: lista de líneas y de («si», condición, sí, no)."""
    T.empieza(plan); T.vueltas += 1
    if T.vueltas > 600: raise No("demasiados caminos")
    try: corre()
    except Fork as f:
        antes = T.tramo; return [*antes, ("si", str(f), explora(T, corre, (*plan, True)), explora(T, corre, (*plan, False)))]
    T.omitido |= T.omite; return T.tramo
def junta(q):
    """Quita condiciones que dan igual, junta las seguidas y saca lo que se repite al final de los dos lados."""
    fuera = []
    for x in q:
        if isinstance(x, str): fuera.append(x); continue
        _, c, a, b = x; a, b = junta(a), junta(b); cola = []
        while a and b and a[-1] == b[-1]: cola.insert(0, a.pop()); b.pop()
        while cola and any(re.search(rf"\b{v}\b", repr(cola)) for v in re.findall(r"let (v\d+) =", repr((a, b)))): x = cola.pop(0); a.append(x); b.append(x)   # usa algo calculado dentro
        if len(a) == 1 and a[0][0] == "si" and isinstance(a[0], tuple) and a[0][3] == b: c, a = " && ".join(f"({x})" if "||" in x else x for x in (c, a[0][1])), a[0][2]
        if len(b) == 1 and isinstance(b[0], tuple) and b[0][2] == a and a: c, b = f"{c} || {b[0][1]}", b[0][3]
        if b and not a: c, a, b = negada(c), b, []
        if len(a) == 1 and not b and isinstance(a[0], tuple) and not a[0][3]: c, a = " && ".join(f"({x})" if "||" in x else x for x in (c, a[0][1])), a[0][2]
        if a or b: fuera.append(("si", c, a, b))
        fuera += cola
    return fuera
def negada(c):
    if "&&" not in c and "||" not in c and (m := re.fullmatch(r"(.*) (==|!=|<|>=|>|<=) (.*)", c)) and (m[2] in ("==", "!=") or "i32" in c): return f"{m[1]} {dict(zip(('==', '!=', '<', '>=', '>', '<='), ('!=', '==', '>=', '<', '<=', '>')))[m[2]]} {m[3]}"
    return c[1:] if c.startswith("!") and "&&" not in c and "||" not in c else f"!({c})" if " " in c else "!" + c
def escribe(q, n=2):
    s = "    " * n; t = ""
    for x in q:
        if isinstance(x, str): t += s + x + "\n"; continue
        _, c, a, b = x
        if not a: c, a, b = negada(c), b, []
        t += f"{s}if {c} {{\n{escribe(a, n + 1)}{s}}}" + ("" if not b else f" else {escribe(b, n).strip()}" if len(b) == 1 and isinstance(b[0], tuple) else f" else {{\n{escribe(b, n + 1)}{s}}}") + "\n"
    return t

AYUDAS = {
"luego": """type Luego = Box<dyn FnOnce(&mut dyn ServerHost, LevelRef) + Send>;
/// En qué mundo: por su nombre, por su clave o donde esté una criatura.
enum Donde {
    Id(String),
    Clave(Option<mod_api::DimensionKey>),
    De(u32),
}
static PARA_LUEGO: std::sync::Mutex<Vec<(Donde, Luego)>> = std::sync::Mutex::new(Vec::new());
/// Al pisar, al caer o al cambiar un vecino Starling no deja sonar ni soltar objetos: se hace al acabar ese mismo instante.
fn luego(donde: Donde, que: impl FnOnce(&mut dyn ServerHost, LevelRef) + Send + 'static) {
    if let Ok(mut x) = PARA_LUEGO.lock() {
        x.push((donde, Box::new(que)));
    }
}
pub fn acaba(host: &mut dyn ServerHost) {
    let hay = PARA_LUEGO.lock().map(|mut x| std::mem::take(&mut *x)).unwrap_or_default();
    for (donde, que) in hay {
        let nivel = match donde {
            Donde::Id(x) => host.level(&x),
            Donde::Clave(x) => x.and_then(|x| x.id(host).map(str::to_owned)).and_then(|x| host.level(&x)),
            Donde::De(x) => host.entity(x).and_then(|x| x.level(host)),
        };
        if let Some(nivel) = nivel {
            que(host, nivel);
        }
    }
}""", "con": """fn con(host: &dyn Host, s: BlockState, p: &str, v: &str) -> BlockState {
    host.block_states().with(s, p, v).unwrap_or(s)
}""", "tecla": """/// En el teléfono no hay teclas que mantener: sale directamente el texto de mayúsculas.
fn tecla(host: &dyn ClientHost, cual: &str) -> bool {
    if cfg!(target_os = "android") {
        return cual == "shift";
    }
    match cual {
        "shift" => host.modifiers().shift(),
        "control" => host.modifiers().control(),
        _ => host.modifiers().alt(),
    }
}""",
"pinta": """fn pinta(mut t: Text, color: &str, forma: &[&str]) -> Text {
    if !color.is_empty() {
        t.style.color = Some(color.to_owned());
    }
    for x in forma {
        match *x {
            "bold" => t.style.bold = Some(true),
            "italic" => t.style.italic = Some(true),
            "underlined" => t.style.underlined = Some(true),
            "strikethrough" => t.style.strikethrough = Some(true),
            _ => t.style.obfuscated = Some(true),
        }
    }
    t
}""", "lleva": """fn lleva(host: &dyn Host, quien: LivingRef, donde: EquipmentSlot) -> Option<ItemStack> {
    quien.with_equipment(host, donde, |x| x.project()).flatten()
}""", "pila": """fn pila(que: ItemKey, n: u32) -> ItemStack {
    ItemStack::new(que, n).unwrap_or_else(|| ItemStack::of(que))
}""", "gastado": """fn gastado(x: Option<ItemStack>) -> i32 {
    x.map_or(0, |x| x.damage() as i32)
}""", "aguante": """fn aguante(host: &dyn Host, x: Option<ItemStack>) -> i32 {
    x.and_then(|x| host.max_damage(x.item())).unwrap_or(0) as i32
}""", "cuantos": """fn cuantos(x: Option<ItemStack>) -> i32 {
    x.map_or(0, |x| x.count() as i32)
}""", "es_objeto": """fn es_objeto(x: Option<ItemStack>, que: ItemKey) -> bool {
    x.is_some_and(|x| x.item() == que)
}""", "lleva_puesto": """/// Si es justo lo que lleva puesto.
fn lleva_puesto(host: &dyn Host, quien: LivingRef, x: &ItemStack) -> bool {
    [EquipmentSlot::Feet, EquipmentSlot::Legs, EquipmentSlot::Chest, EquipmentSlot::Head].iter().any(|h| lleva(host, quien, *h).as_ref() == Some(x))
}""", "rasgo": """/// Un dato de cómo se lleva puesto: `asset_id` (de qué armadura es) o `slot`.
fn rasgo(host: &dyn Host, x: Option<ItemStack>, cual: &str) -> Option<String> {
    match host.item_default_component(x?.item(), "minecraft:equippable")? {
        Tag::Compound(c) => match c.get(&cual.into())? {
            Tag::String(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        },
        _ => None,
    }
}""", "pon_gasto": """fn pon_gasto(host: &mut dyn ServerHost, quien: LivingRef, donde: EquipmentSlot, n: i32) {
    if let Some(mut x) = lleva(host, quien, donde) {
        x.set_damage(n.max(0) as u32);
        let _ = quien.set_equipment(host, donde, Some(x));
    }
}""", "gasta": """/// Gasta la herramienta sin llegar a romperla.
fn gasta(host: &mut dyn ServerHost, quien: LivingRef, donde: EquipmentSlot, n: i32) {
    let x = lleva(host, quien, donde);
    let (va, tope) = (gastado(x.clone()), aguante(host, x));
    if tope > 0 && n > 0 {
        pon_gasto(host, quien, donde, (va + n).min(tope - 1));
    }
}""", "es_bloque": """fn es_bloque(s: Option<BlockState>, que: BlockKey) -> bool {
    s.is_some_and(|s| s.block() == que)
}""", "propiedad": """fn propiedad(host: &dyn Host, s: Option<BlockState>, p: &str) -> Option<String> {
    Some(host.block_states().property(s?, p).ok()??.to_owned())
}""", "azar": """fn azar(host: &mut dyn ServerHost, nivel: LevelRef, de: i32, a: i32) -> i32 {
    nivel.with_random(host, |r| r.next_int_between_inclusive(de, a)).unwrap_or(de)
}""", "es_un": """fn es_un(host: &dyn Host, e: mod_api::EntityRef, que: &str) -> bool {
    e.kind(host).and_then(|k| k.id(host)).is_some_and(|k| k.to_string() == que)
}""", "mismo_objeto": """fn mismo_objeto(a: Option<ItemStack>, b: Option<ItemStack>) -> bool {
    a.map(|x| x.item()) == b.map(|x| x.item())
}""", "objeto_en_etiqueta": """fn objeto_en_etiqueta(host: &dyn Host, x: Option<ItemStack>, que: &str) -> bool {
    let t = host.tags();
    let clave = Identifier::parse(que).ok().and_then(|i| t.key(&i));
    x.zip(clave).is_some_and(|(x, k)| t.is_in_tag(x.item(), k.typed()) == Some(true))
}""", "tiene_dato": """fn tiene_dato(host: &dyn Host, x: Option<ItemStack>, cual: &str) -> bool {
    x.is_some_and(|x| host.item_default_component(x.item(), cual).is_some())
}""", "nombre_de_objeto": """fn nombre_de_objeto(host: &dyn Host, x: Option<ItemStack>) -> Text {
    x.and_then(|x| host.hover_name(&x).ok()).unwrap_or_else(|| Text::literal(""))
}""", "come": """/// Lo que alimenta comerse uno, leído del objeto (`minecraft:food`).
fn come(host: &mut dyn ServerHost, yo: PlayerRef, x: &ItemStack) {
    let Some(Tag::Compound(c)) = host.item_default_component(x.item(), "minecraft:food") else { return };
    let n = |k: &str| match c.get(&k.into()) {
        Some(Tag::Byte(v)) => f32::from(*v),
        Some(Tag::Short(v)) => f32::from(*v),
        Some(Tag::Int(v)) => *v as f32,
        Some(Tag::Float(v)) => f32::from_bits(*v),
        Some(Tag::Double(v)) => f64::from_bits(*v) as f32,
        _ => 0.0,
    };
    let (hambre, llena) = (n("nutrition"), n("saturation"));
    if hambre > 0.0 {
        let _ = yo.feed(host, hambre as i32, llena / (2.0 * hambre));
    }
}""", "efectos_de_comer": """/// Lo que hace además al comerlo (`consumable.on_consume_effects`), uno a uno.
fn efectos_de_comer(host: &mut dyn ServerHost, quien: LivingRef, x: &ItemStack) {
    for i in 0..16 {
        if !matches!(quien.apply_consume_effect(host, x, i), Ok(Some(_))) {
            break;
        }
    }
}""", "centro": """fn centro(p: [i32; 3]) -> [f64; 3] {
    p.map(|x| f64::from(x) + 0.5)
}"""}
LLAMAN = {"lleva_puesto": ("lleva",), "pon_gasto": ("lleva",), "gasta": ("lleva", "gastado", "aguante", "pon_gasto")}
TRAE = """ActiveEffect BlockFace BlockKey BlockMetadata BlockPart BlockState BlockUpdateFlags ClientHost EffectKey EntityWrite EquipmentSlot FallOnEvent Flow Hand Host HostBlockStates HostSide HurtEnemyEvent InteractionResult ItemBarEvent InventoryTickEvent
ItemKey ItemPart ItemPlace ItemStack LevelHost LevelRandomHost LevelRandomSide LevelRef LevelWriteHost LivingRef NeighborChangedEvent PlayerRef AnalogOutputEvent HasAnalogOutputEvent OnDestroyedByPlayerEvent ProjectileImpactEvent ServerHost SetPlacedByEvent SoundSource StepOnEvent SupportType Tag Text TickBlockEvent TooltipEvent UseItemEvent UseOnEvent""".split()

def traducir(T, obj, metodo, d):
    """Una función del mod en Rust: (firma, cuerpo, lo que se omite). `obj`: el objeto o bloque, ya creado en papel."""
    es = plantas.es_planta(T, obj.clase); de_bloque = es and metodo in DE_PLANTA or metodo in plantas.BLOQUE; parte, firma, antes, args, mas = DE_PLANTA[metodo] if de_bloque else ENTRA[metodo]
    T.ctx = mas | {"planta": "host"} if es and metodo == "tick" else mas; T.yo = obj; T.omitido = set()
    T.mundo = V("mundo", "nivel"); T.quien = yo_v(); T.enmano = V("pila", "event.click.stack.cloned()", talvez=True, enmano=True, hueco="mano_a_hueco(event.click.hand)", vivo="vivo") if de_bloque else V("pila", "event.stack", hueco="mano_a_hueco(event.hand)", vivo="vivo")
    def corre(cliente):
        vistos = {}; quedan = {k: list(x) if isinstance(x, list) else x for k, x in args.items()}; ar = []
        for t in tipos(d):
            k = t.rstrip(";").rsplit("/", 1)[-1]
            if k in quedan: ar.append(quedan[k].pop(0)() if isinstance(quedan[k], list) else quedan[k]())
            elif k in ("Level", "ServerLevel", "LevelAccessor", "LevelReader", "BlockGetter"): ar.append(T.mundo)
            elif k == "RandomSource": ar.append(V("azar", "nivel"))
            elif k == "Direction": ar.append(V("direccion", "event.direction"))
            elif mas.get("planta") and k == "BlockPos": ar.append(V("pos", "event.neighbour_pos" if sum(x.x.get("es") == "pos" for x in ar if isinstance(x, V)) else "p", es="pos"))
            elif mas.get("planta") and k == "BlockState": ar.append(V("estado", "event.neighbour" if sum(x.x.get("es") == "estado" for x in ar if isinstance(x, V)) else "event.state", es="estado", de=obj if not sum(x.x.get("es") == "estado" for x in ar if isinstance(x, V)) else None))
            elif mas.get("planta") and k == "ItemStack": ar.append(T.enmano)
            elif k == "BlockPos": ar.append(V("pos", "[event.pos.x, event.pos.y, event.pos.z]" if metodo == "stepOn" else "p" if mas.get("luego") else "event.pos"))
            elif k == "BlockState": ar.append(V("estado", "estado" if mas.get("luego") or mas.get("suelta") else "event.state"))
            elif k == "ItemStack": ar.append(V("pila", "event.stack", hueco="EquipmentSlot::MainHand" if "urt" in metodo else None, vivo="vivo", propia="event.stack.project()" if "urt" in metodo else None) if metodo != "inventoryTick" else V("pila", "event.place"))
            else: ar.append(Cosa(k))
        T.cliente = cliente; r = T.llama(obj.clase, metodo, d, obj, tuple(ar))
        for _, x in T.rayos: T.haz(x)
        if mas.get("vacia") and (T.tramo or not isinstance(r, Cosa) and not (isinstance(r, V) and r.e == "event.state")): raise No("cambia de forma")
        if mas.get("color"):
            if not isinstance(r, int): raise No("color que cambia")
            T.tramo.append(f"if let Some((_, color)) = event.bar {{ *color = 0x{r & 0xFFFFFFFF:08X}; }}")
        if dv := mas.get("devuelve"):
            if dv == "uso":
                q = ultimo(r)
                if q not in RESULTADO: raise No(f"resultado {r}")
                T.tramo.append("None" if q == "TRY_WITH_EMPTY_HAND" or q == "PASS" and metodo == "useWithoutItem" else f"Some(InteractionResult::{RESULTADO[q]})")
            elif dv == "estado":
                if not (isinstance(r, V) and r.t == "estado"): raise No(f"estado {r}")
                T.tramo.append("None" if not es and r.e == "event.state" else r.e if r.x.get("talvez") else f"Some({r.e})")   # sin cambio: que decida la plantilla
            elif dv == "senal": T.tramo.append(f"event.output = {T.como(r, 'i32')};")
            else:
                e = r.e if isinstance(r, V) and r.t == "bool" else "true" if r == 1 else "false" if r == 0 else None
                if e is None: raise No(f"respuesta {r}")
                T.tramo.append(f"event.success = {e};" if dv == "exito" else f"Some({e})")
        if mas.get("da"):
            q = ultimo(r)
            if q not in RESULTADO: raise No(f"resultado {r}")
            T.tramo.append("None" if q == "PASS" else f"Some(InteractionResult::{RESULTADO[q]})")
    if de_bloque and not es and metodo == "canSurvive" and T.busca(obj.clase, metodo) and re.search(r"invokespecial .*Method \S*canSurvive:", T.clases[T.busca(obj.clase, metodo)[0]]["metodos"][T.busca(obj.clase, metodo)[1:]]): raise No("canSurvive que también pregunta a Minecraft")
    T.vueltas = 0; cuerpo = junta(explora(T, lambda: corre(bool(mas.get("cliente")))))
    if mas.get("da"):
        try: T.vueltas = 0; en = junta(explora(T, lambda: corre(True))); en = en[0] if len(en) == 1 and isinstance(en[0], str) else "Some(InteractionResult::Success)"
        except No as x: en = "Some(InteractionResult::Success)"; T.omitido.add(f"lo que hace en el cliente ({x})")
        antes = antes.replace("CLIENTE", en)
    if not cuerpo or all(x == "None" for x in cuerpo): return ()   # no hace nada que se note
    if de_bloque and not es and metodo == "updateShape" and all("schedule_fluid_tick" in l or l.strip() in ("None", "}", "} else {") or l.strip().startswith("if ") for l in escribe(cuerpo).split("\n") if l): return ()   # solo mueve el agua: ya lo hace el juego
    if de_bloque and not es and metodo.startswith("use") and re.search(r"InteractionResult::(Success|Consume)", escribe(cuerpo)):   # sin respuesta en el cliente, este prueba luego con la otra mano
        try: T.vueltas = 0; en = junta(explora(T, lambda: corre(True)))
        except (No, Alto): en = []
        en = en[0] if len(en) == 1 and isinstance(en[0], str) else "Some(InteractionResult::Success)"
        antes = antes.replace("else { return None };", f"else {{ return {en} }};", 1)
    if de_bloque:
        x = plantas.acaba("".join("        " + l + "\n" for l in antes.split("\n") if l) + escribe(cuerpo + ([mas["nada"]] if mas.get("nada") and not mas.get("luego") else [])), T.ctx)
        if x is None: raise No("pide algo que este gancho no tiene")
        if not mas.get("luego"): return firma, x, sorted(T.omitido)
    if mas.get("vacia"): raise No("cambia de forma")
    if mas.get("luego"):
        x = escribe(cuerpo, 3); ks = sorted(set(re.findall(r"self\.(k\d+)", x)), key=lambda k: int(k[1:]))
        if "self." in re.sub(r"self\.k\d+", "", x): raise No("datos propios")
        x = re.sub(r"self\.(k\d+)", r"\1", x); t = "".join(f"        let {k} = self.{k};\n" for k in ks) + "        let (p, estado) = ([event.pos.x, event.pos.y, event.pos.z], event.state);\n"
        t += f"        luego({mas['luego']}, move |host, nivel| {{\n            if nivel.block_state(host, p) != Some(estado) {{\n                return;\n            }}\n{x}        }});\n" + (f"        {mas['nada']}\n" if mas.get("nada") else "")
        return firma, t, sorted(T.omitido)
    if mas.get("cliente") and re.search(r"\bvivo\b", str(cuerpo)): antes = "let Some(yo) = host.player(event.context.player) else { return };\nlet Some(vivo) = host.living(yo.entity()) else { return };\n"
    if mas.get("nada"): cuerpo.append(mas["nada"])
    return firma, "".join("        " + l + "\n" for l in antes.split("\n") if l) + escribe(cuerpo), sorted(T.omitido)

SOBREVIVE = "(Lnet/minecraft/world/level/block/state/BlockState;Lnet/minecraft/world/level/LevelReader;Lnet/minecraft/core/BlockPos;)Z"
def altas_de(salida): return json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
def completa(T, o, ns, n, raiz, hechas, no):
    """Cambia la plantilla de la planta si hace falta y pone lo que entonces hacía `wheat` sola."""
    if not (raiz/f"data/{ns}/sunrise/block/{n}.json").is_file(): return
    q = T.busca(o.clase, "getFluidState"); agua = bool(q) and "Fluids.WATER" in T.clases[q[0]]["metodos"][(q[1], q[2])] and "WATERLOGGED" not in T.clases[q[0]]["metodos"][(q[1], q[2])]
    if not plantas.forma(raiz, ns, n, agua, True): return
    hay = {m for m, _ in hechas}
    if "performBonemeal" not in hay and not (plantas.cultivo(T, o.clase) and not T.busca(o.clase, "performBonemeal")):   # sin saber qué hace el abono, no se deja gastar
        hechas[:] = [x for x in hechas if x[0] != "isValidBonemealTarget"]; hay.discard("isValidBonemealTarget")
    if "canSurvive" not in hay:
        try: hechas.append(("canSurvive", traducir(T, o, "canSurvive", SOBREVIVE)))
        except (No, Alto) as x: no.setdefault("block:canSurvive", {})[n] = str(x)
    for m in ("randomTick", "isValidBonemealTarget", "performBonemeal", "isBonemealSuccess"):
        if m in hay: continue
        x = None
        if plantas.cultivo(T, o.clase) and not T.busca(o.clase, m):
            try: T.empieza([]); T.ctx = {"planta": "nivel"}; T.yo = o; x = plantas.vanilla(T, V, m, o)
            except (No, Alto, Fork) as e: no.setdefault(f"block:{m}", {})[n] = str(e)
        # Sin saberlo: ni crece ni admite abono, en vez de portarse como la seta que hace de base.
        relleno = x is None
        if relleno: x = {"randomTick": "        Flow::Cancel\n", "isValidBonemealTarget": "        Some(false)\n"}.get(m)
        if x: hechas.append((m, (DE_PLANTA[m][1], x, [], relleno) if relleno else (DE_PLANTA[m][1], x, [])))

def de_serie_del_bloque(T, o, raiz, ns, n):
    """Los valores con los que nace (`registerDefaultState`), sobre las propiedades que ya tiene el bloque."""
    f = raiz/f"data/{ns}/sunrise/block/{n}.json"; x = o.campos.get("defecto")
    if not x or not f.is_file(): return
    d = json.loads(f.read_text()); props = d.get("state_properties") or {}; antes = dict(d.get("default_state") or {})
    while isinstance(x, Cosa) and x.que.endswith(".setValue") and len(x.args) == 3:
        x, p, val = x.args; q = nombre_prop(p); t = props.get(q) or {}
        v = ("true" if val else "false") if t.get("type") == "boolean" else str(val)
        if isinstance(val, int) and (t.get("type") == "boolean" or v in t.get("values", ())) and q not in o.campos.setdefault("puestas", set()):
            o.campos["puestas"].add(q); d.setdefault("default_state", {})[q] = v
    if d.get("default_state", {}) != antes: f.write_text(json.dumps(d, indent=1) + "\n")

def es_clase_bloque(T, c):
    while c in T.clases: c = T.clases[c]["madre"]
    return c.endswith("Block")
def dados(T):
    """Cada `registrar("nombre", x -> new Algo(...))` del mod: {nombre: el objeto creado en papel}."""
    fuera, campos = {}, {}; P = T.clases; T.blando += 1; par = plantas.pares(P); ref = None
    for c in P:
        for (m, d), t in P[c]["metodos"].items():
            ult = None
            for l in t.split("\n"):
                if x := re.search(r"// String ([a-z0-9_]+)$", l): ult, lej, ref = x[1], 0, None
                elif (x := re.search(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):", l)) and (x[1] or c, x[2]) in par: ref = par[(x[1] or c, x[2])]; ult = ref[0]
                elif x := re.search(r"putstatic\s.*// Field (?:(\S+)\.)?(\w+):", l):
                    if ult: campos[(x[1] or c, x[2])] = ult
                    ult = None
                elif ult and (x := re.search(r"invokedynamic .*InvokeDynamic #(\d+):\w+:\(\)", l)) and ult not in fuera:
                    b = next((q for y in T.boots.get(c, {}).get(int(x[1]), []) if (q := re.match(r"(REF_\w+) ([\w/$]+)\.\"?([\w$<>]+)\"?:(\S+)", y))), None)
                    if not b: continue
                    try: T.pasos = 0; o = T.lam(Cosa("lambda", ((b[1], b[2], b[3], b[4]), ())), *[Cosa("propiedades")] * (len(tipos(b[4])) - 0))
                    except (Alto, No, Fork, RecursionError, IndexError, KeyError, TypeError, AttributeError): continue
                    if isinstance(o, Obj) and o.clase in P: fuera[ref[1] if ref and not es_clase_bloque(T, o.clase) else ult] = o
    for c in P:   # y ejecutando en papel las clases que dan de alta cosas
        if any(re.search(r"Registry\.register:|DeferredRegister\S*\.register:", t) for t in P[c]["metodos"].values()):
            try: T.pasos = 0; k = next(iter(P[c]["campos"]), None); k and T.fijo(c, k, "?")
            except (Alto, No, Fork, RecursionError, IndexError, KeyError, TypeError, AttributeError, ValueError) as x: print("alta:", c, repr(x)[:150], file=sys.stderr)
    T.blando -= 1; return fuera, campos

from arcos import arcos
def main():
    salida, jar = map(pathlib.Path, sys.argv[1:3]); raiz = salida/"carry"; P = desmontar(jar); boots = arranques(jar, P)
    ids = json.loads((pathlib.Path(sys.argv[3])/"registries.json").read_text()); ids = {k: set(x["entries"]) for k, x in ids.items() if k in ("minecraft:mob_effect", "minecraft:sound_event")}
    def sonido(campo):
        hay = [x for x in ids["minecraft:sound_event"] if ("_" + x.split(":")[1].replace(".", "_").upper()).endswith("_" + campo)]; return min(hay, key=len) if hay else None
    T = Traduce(P, boots, ids, sonido); cosas, campos = dados(T)
    nss = [p.name for p in (raiz/"data").iterdir() if (p/"sunrise").is_dir()] if (raiz/"data").is_dir() else []
    def ns_de(n, que): return next((x for x in nss if (raiz/f"data/{x}/sunrise/{que}/{n}.json").is_file()), None)
    par = plantas.pares(P)
    def nombre_de(c, campo, n=None, que="block"):
        if c not in P and not n: return "minecraft:" + campo.lower()
        n = n or (par[(c, campo)][que == "item"] if (c, campo) in par else campos.get((c, campo)))
        if que == "block" and n and not ns_de(n, "block"): n = next((b for b, i in par.values() if i == n), n)
        ns = n and (ns_de(n, "block") or ns_de(n, "item"))
        if not ns: raise No(f"nombre de {campo}")
        return f"{ns}:{n}"
    T.nombre_de = nombre_de; piezas, usos, no = {}, [], {}
    altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
    bloques = {("block", n): o for n, o in cosas.items() if es_clase_bloque(T, o.clase)}
    cosas = {("item", n): o for n, o in cosas.items() if not es_clase_bloque(T, o.clase)} | {k: o for k, o in T.altas.items() if o.clase in P}
    for (q, n), o in bloques.items():
        if plantas.es_planta(T, o.clase) and n in altas: altas[n]["clase"] = o.clase   # su fábrica ejecutada dice su clase de verdad
        elif plantas.es_planta(T, o.clase) and (nss and any((raiz/f"data/{x}/sunrise/block/{n}.json").is_file() for x in nss)): cosas[(q, n)] = o
    for n, a in altas.items():   # los bloques: los de altas.json, con su objeto si se ha podido crear
        o = cosas.get(("block", n)) or bloques.get(("block", n)); c = a.get("clase")
        if (b := bloques.get(("block", n))) and b.clase in P and b.clase != c and not plantas.es_planta(T, b.clase):   # su fábrica ejecutada dice otra clase
            o, c = b, b.clase; a["clase"] = c; (a.get("piezas") or {}).pop("CambiaDibujo", None); (salida/"altas.json").write_text(json.dumps(altas, indent=1) + "\n")
        if o is not None and o.clase == c: cosas[("block", n)] = o   # con los datos que le dio su fábrica
        if c in P and (o is None or o.clase != c):
            try: T.blando += 1; T.pasos = 0; cosas[("block", n)] = T.crear(c, None, *[Cosa("propiedades")] * 6)
            except (Alto, No, Fork, KeyError, IndexError, TypeError, AttributeError): cosas[("block", n)] = Obj(c)
            finally: T.blando -= 1
    vacias, plantillas = [], []
    T.cosas, T.campos_de, T.mio = cosas, {**campos, **{k: x[0] for k, x in par.items()}}, None
    sembradas = plantas.semillas(raiz, ns_de, par)
    tiro = arcos(T, cosas, campos, nss, raiz)
    for f in tiro["flechas"]: cosas[("flecha", f["id"].split(":")[1])] = o = Obj(f["clase"]); o.campos |= {"tickCount": V("i32", "g.edad"), "onHitEntity": 1}
    for (que, n), o in sorted(cosas.items(), key=lambda x: x[0]):
        if ns := que == "flecha" and next(f["id"].split(":")[0] for f in tiro["flechas"] if f["id"].endswith(":" + n)) or ns_de(n, que) or ns_de(n, "block"):   # cada bloque trae su objeto
            hechas, T.uno = [], {}; c = o.clase; escritos = {}; T.mio = n; planta = que == "block" and plantas.es_planta(T, o.clase); entra = {**ENTRA, **(DE_PLANTA if planta else {m: DE_PLANTA[m] for m in plantas.BLOQUE} if que == "block" else {})}
            if que == "block": de_serie_del_bloque(T, o, raiz, ns, n)
            while c in P:   # los campos sueltos que cambia al jugar
                for (m, _), t in P[c]["metodos"].items():
                    if m not in ("<init>", "<clinit>"):
                        for x in re.finditer(r"putfield\s.*// Field (?:\S+\.)?(\w+):([IZ])\n", t): escritos[x[1]] = (re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", x[1]).lower(), x[2], int(o.campos.get(x[1], 0)) if isinstance(o.campos.get(x[1], 0), (int, bool)) else 0)
                c = P[c]["madre"]
            T.vivos = escritos
            f = raiz/f"data/{ns}/sunrise/item/{n}.json"
            if que == "item" and f.is_file() and (q := T.busca(o.clase, "isFoil")):   # brilla siempre, como encantado
                try: T.empieza([]); T.ctx = {}; T.yo = o; brilla = T.llama(o.clase, "isFoil", q[2], o, (V("pila", "x"),))
                except (No, Alto, Fork): brilla = 0
                if brilla == 1 and not isinstance(brilla, V):
                    j = json.loads(f.read_text()); j.setdefault("components", {})["minecraft:enchantment_glint_override"] = True; f.write_text(json.dumps(j, indent=1) + "\n"); vacias.append([que, f"{ns}:{n}", "isFoil"])
            for m, (parte, *_) in entra.items():
                q = T.busca(o.clase, m)
                if planta and m == "canSurvive" and not q and T.busca(o.clase, "mayPlaceOn"): q = (None, m, SOBREVIVE)
                ya = [x for x in (altas.get(n) or {}).get("piezas") or {} if que == "block" and m in CUBRE.get(x, ())]
                if parte != que or not q or ya and ya != ["CambiaDibujo"]: continue   # lo que dice el código vale más que «pasa al dibujo siguiente»
                try: r = traducir(T, o, m, q[2])
                except (No, Alto) as x:
                    if not ya: no.setdefault(f"{que}:{m}", {})[n] = str(x)
                    continue
                if ya and not (r and re.search(r"\b(come|can_eat|give_stack|spawn_item|destroy_block|block_state_default)\(", r[1])): continue   # solo pasa de dibujo: ya vale la pieza
                if ya: del altas[n]["piezas"]["CambiaDibujo"]; (salida/"altas.json").write_text(json.dumps(altas, indent=1) + "\n")
                if r == (): vacias.append([que, f"{ns}:{n}", m])
                if r and m == "getAnalogOutputSignal": hechas.append(("hasAnalogOutputSignal", ("has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent)", "        event.output = true;\n", [])))
                if r and m == "appendHoverText" and n.endswith("_smithing_template"): plantillas.append(f"{ns}:{n}")
                if r: hechas.append((m, r))
            if planta: completa(T, o, ns, n, raiz, hechas, no)
            if not hechas: continue
            codigo = "\n".join(f"    // {o.clase.rsplit('/', 1)[-1]}.{m}" + ("".join(f"; sin {y}" for y in r[2])) + f"\n    fn {r[0]} {{\n{r[1]}    }}" for m, r in hechas)
            usa = {k: v for k, v in escritos.items() if f"self.{v[0]}." in codigo}
            k = (que, codigo, json.dumps(usa), tuple(t for (t, _) in T.uno)); p = piezas.setdefault(k, {"clase": o.clase, "de": []}); p["de"].append(f"{ns}:{n}"); usos.append((que, f"{ns}:{n}", k, dict(T.uno), usa, [m for m, r in hechas if len(r) == 3]))   # el relleno no cuenta como hecho
    o_de = {i: i.split(":")[1] for _, i, *_ in usos}
    TIPO = {"effect": "EffectKey", "item": "ItemKey", "block": "BlockKey"}; texto = ""; poner = []; nombres = {}; chocan, sin_pieza = [], set()
    for i, (k, p) in enumerate(piezas.items()):
        que, codigo, usa, claves = k; usa = json.loads(usa); base = re.sub(r"\W", "", p["clase"].rsplit("/", 1)[-1]); n = base if base not in nombres.values() else f"{base}{i}"; nombres[k] = n
        texto += f"\npub struct {n} {{\n" + "".join(f"    pub k{j}: {TIPO[t]},\n" for j, t in enumerate(claves)) + "".join(f"    pub {v[0]}: Atomic{'I32' if v[1] == 'I' else 'Bool'},\n" for v in usa.values()) + "}\n"
        if que == "flecha": texto += f"impl AlDar for {n} {{\n{codigo}\n}}\n"
        elif que == "item": texto += f"#[mod_api::sunrise_part]\nimpl ItemPart for {n} {{\n{codigo}\n}}\n"
        else:
            suelta = "    // " + codigo[codigo.index("fn choca("):] if "fn choca(" in codigo else ""; resto = codigo
            if suelta: i0 = codigo.index("fn choca("); i0 = codigo.rindex("    // ", 0, i0); suelta, resto = codigo[i0:], codigo[:i0].rstrip()
            if suelta: texto += f"impl {n} {{\n{suelta}\n}}\n"; chocan.append(n)
            if resto: texto += f"#[mod_api::sunrise_part]\nimpl BlockPart for {n} {{\n{resto}\n}}\n"
            if not resto: sin_pieza.add(n)
    if plantillas:   # Starling pone el texto de las de Minecraft (6 líneas tras el nombre) a todo lo que se llame así: sobra
        texto += "\nstatic PLANTILLAS: std::sync::Mutex<Vec<ItemKey>> = std::sync::Mutex::new(Vec::new());\npub fn plantilla(que: ItemKey) {\n    if let Ok(mut x) = PLANTILLAS.lock() {\n        x.push(que);\n    }\n}\npub fn sin_repetir(event: &mut mod_api::ItemTooltipEvent<'_>) {\n    if event.lines.len() > 6 && PLANTILLAS.lock().is_ok_and(|x| x.contains(&event.stack.item())) {\n        for _ in 0..6 {\n            event.lines.remove(1);\n        }\n    }\n}\n"
        poner += [f"        let cual = r.item_key({R(x)});\n        traducido::plantilla(cual);" for x in plantillas]
    if chocan:   # un proyectil avisa al mod entero, no al bloque: aquí se busca de quién es
        texto += "\npub enum Choca {\n" + "".join(f"    {n}({n}),\n" for n in chocan) + "}\nstatic CHOCAN: std::sync::Mutex<Vec<(BlockKey, std::sync::Arc<Choca>)>> = std::sync::Mutex::new(Vec::new());\npub fn apunta(que: BlockKey, pieza: Choca) {\n    if let Ok(mut x) = CHOCAN.lock() {\n        x.retain(|y| y.0 != que);\n        x.push((que, std::sync::Arc::new(pieza)));\n    }\n}\n"
        texto += "pub fn choca(host: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {\n    if event.entity.is_some() {\n        return;\n    }\n    let Some(nivel) = host.level(event.dimension) else { return };\n    let Some(estado) = nivel.block_state(host, event.block) else { return };\n    let pieza = CHOCAN.lock().ok().and_then(|x| x.iter().find(|y| y.0 == estado.block()).map(|y| y.1.clone()));\n    match pieza.as_deref() {\n" + "".join(f"        Some(Choca::{n}(x)) => x.choca(host, event, nivel, estado),\n" for n in chocan) + "        None => {}\n    }\n}\n"
    for que, i, k, claves, usa, _ in usos:
        if que == "flecha": next(f for f in tiro["flechas"] if f["id"] == i)["al_dar"] = f"traducido::{nombres[k]} {{ " + ", ".join(f"k{j}: r.{t}_key({R(x)})" for (t, x), j in claves.items()) + " }"; continue
        poner.append(f"        let pieza = traducido::{nombres[k]} {{ " + ", ".join([f"k{j}: r.{t}_key({R(x)})" for (t, x), j in claves.items()] + [f"{v[0]}: std::sync::atomic::Atomic{'I32' if v[1] == 'I' else 'Bool'}::new({v[2] if v[1] == 'I' else str(bool(v[2])).lower()})" for v in usa.values()]) + " };")
        if nombres[k] in chocan: poner.append(poner.pop().replace("let pieza", "let suelta") + f"\n        let cual = r.block_key({R(i)});\n        traducido::apunta(cual, traducido::Choca::{nombres[k]}(suelta));")
        if nombres[k] in chocan and nombres[k] not in sin_pieza: poner.append(poner[-1].split("\n")[0].replace("let suelta", "let pieza"))
        if nombres[k] not in sin_pieza: poner[-1] += f"\n        let cual = r.{que}_key({R(i)});\n        r.{que}_part(cual, pieza);"
    if "mano_a_hueco(" in texto: AYUDAS["mano_a_hueco"] = "fn mano_a_hueco(m: Hand) -> EquipmentSlot {\n    if m == Hand::Main { EquipmentSlot::MainHand } else { EquipmentSlot::OffHand }\n}"
    AYUDAS.update(plantas.AYUDAS); LLAMAN.update(plantas.LLAMAN)
    van = [x for x in AYUDAS if re.search(rf"(?<![\w.]){x}\(", texto)]; van = [x for x in AYUDAS if x in van or any(x in LLAMAN.get(y, ()) for y in van)]
    ay = "\n".join(AYUDAS[x] for x in van); todo = texto + ay
    if texto:
        trae = [x for x in TRAE + plantas.TRAE if re.search(rf"\b{x}\b", todo) or x == "BlockMetadata" and "block_states()" in todo or x == "HostBlockStates" and "block_states()" in todo or x == "LevelHost" and ("entity_type_is_living" in todo or "level.dimension()" in todo)]
        texto = "//! Funciones de objetos y bloques traducidas por traduce.py de las clases del mod.\n#![allow(unused, clippy::all)]\nuse mod_api::{" + ", ".join(trae) + "};\n" + ("use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};\n" if "Atomic" in texto else "") + texto + "\n" + ay + "\n"
    if tiro["flechas"] and texto: texto = texto.replace("\nuse mod_api::{", "\nuse crate::flecha::{AlDar, Golpe, golpe};\nuse mod_api::{", 1)
    (salida/"arcos.json").write_text(json.dumps(tiro, indent=1) + "\n")
    (salida/"traducido.json").write_text(json.dumps({"codigo": texto, "poner": poner, "hecho": [[q, i, ms] for q, i, _, _, _, ms in usos], "vacias": vacias, "sin": sorted({(o_de[i], y) for (q, i, k, _, _, _) in usos for y in re.findall(r"(?m)^    // \S+; sin (.*)$", k[1])}), "clases": {f"{q}:{n}": o.clase for (q, n), o in cosas.items()}, "choca": bool(chocan), "plantillas": plantillas, "acaba": "luego(" in texto, "no": no}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print("traducido:", {f"{que}:{m}": sum(q == que and m in ms for q, _, _, _, _, ms in usos) for que, m in dict.fromkeys((q, m) for q, _, _, _, _, ms in usos for m in ms)}, "sin saber:", {k: next(iter(v.items())) for k, v in no.items()})
if __name__ == "__main__": main()
