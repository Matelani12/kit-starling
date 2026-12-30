#!/usr/bin/env python3
"""papel.py: ejecuta «en papel» trozos del código de un mod, leídos con `javap`, sin Java ni Minecraft.

Lo que el mod llama y no es suyo (Minecraft, Fabric) no se ejecuta: se apunta en `llamadas` y devuelve algo neutro, salvo
lo que `fuera` sepa contestar. Así se saca de una ventana dónde va cada hueco, cada botón y cada dibujo."""
import os, pathlib, re, struct, subprocess, tempfile, zipfile

class Alto(Exception): pass
class Obj:
    """Un objeto: del mod (con campos) o de fuera (con lo que se le pasó al crearlo)."""
    def __init__(s, clase): s.clase, s.campos, s.args = clase, {}, ()
    def __repr__(s): return f"<{s.clase.rsplit('/', 1)[-1]} {s.args}>"
class Cosa:
    """Un valor de fuera del que solo se sabe de dónde sale."""
    def __init__(s, que, args=()): s.que, s.args = que, args
    def __repr__(s): return f"{s.que}{s.args or ''}"

def tipos(d): return re.findall(r"\[*(?:L[^;]+;|[A-Z])", d[1:d.index(")")])
def desmontar(jar, quiero=lambda datos: True):
    """{clase: {madre, metodos: {(nombre, descriptor): instrucciones}}} de las clases que interesen."""
    env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}; clases = {}
    with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(jar) as z:
        n = 0
        for x in z.namelist():
            if x.endswith(".class") and quiero(d := z.read(x)): (pathlib.Path(tmp)/f"{n}.class").write_bytes(d); n += 1
        t = subprocess.run(["javap", "-p", "-c", "-s", "-constants", *(f"{i}.class" for i in range(n))], capture_output=True, text=True, env=env, cwd=tmp).stdout if n else ""
    for trozo in re.split(r"(?m)^Compiled from .*\n", t):
        cab = next((l for l in trozo.split("\n") if re.match(r"(?:[a-z]+ )*(?:class|interface) ", l)), "")
        while "<" in cab and (corta := re.sub(r"<[^<>]*>", "", cab)) != cab: cab = corta   # sin genéricos
        m = re.search(r"(?:class|interface) ([\w.$/]+)(?: extends ([\w.$/]+))?", cab)
        if not m: continue
        de = re.search(r" (?:implements|(?<=interface )\S+ extends) ([\w.$/, ]+)", cab)
        k = clases[m[1].replace(".", "/")] = {"madre": (m[2] or "").replace(".", "/"), "metodos": {}, "campos": {}, "fijos": set(), "trae": re.split(r",\s*", de[1].strip().replace(".", "/")) if de else []}
        for f in re.finditer(r"(?m)^  ([^\n(]*?)(\S+?)(?:\((.*)\).*)?;\n    descriptor: (\S+)\n(    Code:\n((?:(?:      | +\d+: ).*\n)*))?", trozo):
            quien, desc = f[2], f[4]
            if not desc.startswith("("): k["campos"][quien.split("=")[0]] = desc; continue
            nombre = "<init>" if quien.replace(".", "/") == m[1].replace(".", "/") else quien
            k["metodos"][(nombre, desc)] = f[6] or ""
            if " static " in " " + f[1]: k["fijos"].add((nombre, desc))
        if s := re.search(r"(?m)^  static \{\};\n    descriptor: \(\)V\n    Code:\n((?:(?:      | +\d+: ).*\n)*)", trozo): k["metodos"][("<clinit>", "()V")] = s[1]
    return clases

SALTOS = re.compile(r"(\d+): (?:table|lookup)switch\s*\{.*\n((?:\s+(?:-?\d+|default): \d+\n)+)\s*\}")
def _ins(texto):
    sal = {int(m[1]): {a: int(b) for a, b in re.findall(r"(-?\d+|default): (\d+)", m[2])} for m in SALTOS.finditer(texto)}
    ins = {int(m[1]): (m[2], m[3]) for m in re.finditer(r"(?m)^\s+(\d+): ([a-z]\w*)[ \t]*(.*)$", SALTOS.sub(lambda m: f"{m[1]}: lookupswitch", texto))}
    orden = sorted(ins); return ins, sal, dict(zip(orden, orden[1:])), orden[0] if orden else None

def arranques(jar, clases):
    """{clase: {número: [lo que lleva cada `invokedynamic`]}}: a qué método va cada lambda, y con qué se pega cada texto."""
    env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}; fuera = {}
    con = [c for c in clases if any("invokedynamic" in t for t in clases[c]["metodos"].values())]
    if not con: return fuera
    t = subprocess.run(["javap", "-v", "-p", "-cp", str(jar), *(c.replace("/", ".") for c in con)], capture_output=True, text=True, env=env).stdout
    for trozo in re.split(r"(?m)^Classfile ", t)[1:]:
        c = re.search(r"(?m)^\s+this_class: #\d+\s+// (\S+)", trozo); b = trozo.rpartition("\nBootstrapMethods:\n")[2]
        if c and b: fuera[c[1].strip('"')] = {int(m[1]): [re.sub(r"^\s+#\d+ ?", "", l) for l in m[2].split("\n") if re.match(r"\s+#", l)] for m in re.finditer(r"(?m)^  (\d+): .*\n    Method arguments:\n((?:      .*\n?)*)", b)}
    return fuera

class Papel:
    def raro(s, op, com, num, p, v, c): return NotImplemented   # lo amplía traduce.py: instrucciones con valores que no se saben
    def __init__(s, clases, fuera=None): s.clases, s.fuera, s.fijos, s.listas, s.llamadas, s.cache, s.pasos = clases, fuera or (lambda *a: NotImplemented), {}, set(), [], {}, 0
    def es(s, c, base):
        while c in s.clases:
            if c == base or c.endswith("/" + base) or any(s.es(x, base) for x in s.clases[c]["trae"]): return True
            c = s.clases[c]["madre"]
        return c == base or c.endswith("/" + base)
    def busca(s, c, nombre, desc=None):
        """Quién tiene el método: la clase, sus madres, o lo que traen hecho sus interfaces."""
        traen, visto = [], set()
        while c in s.clases:
            for (n, d), t in s.clases[c]["metodos"].items():
                if n == nombre and t and (desc is None or d == desc or d[:d.index(")")] == desc[:desc.index(")")]): return c, n, d
            traen += s.clases[c]["trae"]; c = s.clases[c]["madre"]
        while traen and nombre != "<init>":
            k = traen.pop(0)
            if k in s.clases and k not in visto:
                visto.add(k)
                if r := s.busca(k, nombre, desc): return r
    def crear(s, c, desc, *args):
        o = Obj(c); s.llama(c, "<init>", desc, o, args); return o
    def fijo(s, c, campo, tipo=""):
        d = c
        while d in s.clases and campo not in s.clases[d]["campos"]: d = s.clases[d]["madre"]
        if (d, campo) in s.fijos: return s.fijos[(d, campo)]
        # Los objetos y bloques que da de alta el mod se quedan en su nombre: no hace falta saber más.
        if d in s.clases and d not in s.listas and not re.search(r"/(Item|Block)(Like)?;$", tipo):
            s.listas.add(d)
            if ("<clinit>", "()V") in s.clases[d]["metodos"]:
                try: s.llama(d, "<clinit>", "()V", None, ())
                except Alto: pass
        return s.fijos.get((d, campo), 0 if tipo in tuple("IJFDZSBC") else Cosa(f"{d}.{campo}"))
    def llama(s, c, nombre, desc, yo, args, hondo=0):
        """El resultado de un método; lo que no es del mod lo contesta `fuera` o se queda en una Cosa con su nombre."""
        q = s.busca(c, nombre, desc) if nombre != "<init>" or c in s.clases else None
        if q and hondo < 40: return s.corre(q, yo, args, hondo)
        s.llamadas.append((c, nombre, yo, args)); r = s.fuera(s, c, nombre, desc, yo, args)
        if r is not NotImplemented: return r
        if nombre == "<init>":
            if isinstance(yo, Obj): yo.args = args
            return None
        f = desc[desc.index(")") + 1:]
        if f in tuple("IJZSBC"): return 0
        if f in "FD": return 0.0
        return yo if yo is not None and f != "V" and f == f"L{c};" else Cosa(f"{c}.{nombre}", ((yo,) if yo is not None else ()) + tuple(args))
    def corre(s, q, yo, args, hondo):
        c, n, d = q; t = s.clases[c]["metodos"][(n, d)]; ins, sal, sig, pc = s.cache.get(q) or s.cache.setdefault(q, _ins(t))
        v = {}; i = 0
        if (n, d) not in s.clases[c]["fijos"] and n != "<clinit>": v[0] = yo; i = 1
        for x, k in zip(args, tipos(d)): v[i] = x; i += 2 if k in "JD" else 1
        p = []; a32 = lambda x: (int(x) + 2**31) % 2**32 - 2**31
        while pc is not None:
            s.pasos += 1
            if s.pasos > 400000: raise Alto("demasiado largo")
            op, r = ins[pc]; ir = sig.get(pc); com = r.split("//", 1)[1].strip() if "//" in r else ""; num = r.split("//")[0].split()
            if (y := s.raro(op, com, num, p, v, c)) is not NotImplemented: pc = ir if y is None else y; continue
            if m := re.fullmatch(r"([ilfda])load(?:_(\d))?", op): p.append(v.get(int(m[2] or num[0]), 0))
            elif m := re.fullmatch(r"([ilfda])store(?:_(\d))?", op): v[int(m[2] or num[0])] = p.pop()
            elif m := re.fullmatch(r"iconst_(m?\d)", op): p.append(int(m[1].replace("m", "-")))
            elif op in ("bipush", "sipush"): p.append(int(num[0]))
            elif m := re.fullmatch(r"([lfd])const_(\d)", op): p.append(int(m[2]) if m[1] == "l" else float(m[2]))
            elif op.startswith("ldc"):
                k, _, x = com.partition(" ")
                p.append(int(x.rstrip("l")) if k in ("int", "long") else float(x.rstrip("fd")) if k in ("float", "double") and re.match(r"-?[\d.]", x) else x if k == "String" else Cosa(com))
            elif op == "aconst_null": p.append(None)
            elif op == "dup": p.append(p[-1])
            elif op == "dup_x1": p.insert(-2, p[-1])
            elif op == "dup2": p.extend(p[-2:] if not isinstance(p[-1], float) else p[-1:])
            elif op == "pop": p.pop()
            elif op == "pop2": p.pop()
            elif op == "swap": p[-1], p[-2] = p[-2], p[-1]
            elif op in ("nop", "checkcast", "i2l", "f2d", "d2f", "monitorenter", "monitorexit", "i2b", "i2s", "i2c"): pass
            elif op == "l2i": p.append(a32(s.n(p.pop())))
            elif op in ("i2f", "i2d", "l2f", "l2d"): p.append(float(s.n(p.pop())))
            elif op in ("f2i", "f2l", "d2i", "d2l"): p.append(int(s.n(p.pop())))
            elif m := re.fullmatch(r"([ilfd])(add|sub|mul|div|rem|and|or|xor|shl|shr)", op):
                b, a = s.n(p.pop()), s.n(p.pop()); f = m[1] in "fd"
                x = {"add": lambda: a + b, "sub": lambda: a - b, "mul": lambda: a * b, "div": lambda: (a / b if f else int(a / b)) if b else 0, "rem": lambda: a - b * int(a / b) if b else 0,
                     "and": lambda: a & b, "or": lambda: a | b, "xor": lambda: a ^ b, "shl": lambda: a << (b & 31), "shr": lambda: a >> (b & 31)}[m[2]]()
                p.append(a32(x) if m[1] == "i" else struct.unpack("f", struct.pack("f", x))[0] if m[1] == "f" else x)
            elif m := re.fullmatch(r"[ilfd]neg", op): p.append(-s.n(p.pop()))
            elif op == "iinc": k, x = r.split("//")[0].replace(",", " ").split()[:2]; v[int(k)] = s.n(v[int(k)]) + int(x)
            elif op in ("lcmp", "fcmpl", "fcmpg", "dcmpl", "dcmpg"): b, a = s.n(p.pop()), s.n(p.pop()); p.append((a > b) - (a < b))
            elif m := re.fullmatch(r"if(eq|ne|lt|ge|gt|le)", op): x = s.n(p.pop()); ir = int(num[0]) if s.cmp(m[1], x, 0) else ir
            elif m := re.fullmatch(r"if_icmp(\w\w)", op): b, a = s.n(p.pop()), s.n(p.pop()); ir = int(num[0]) if s.cmp(m[1], a, b) else ir
            elif op in ("if_acmpeq", "if_acmpne"): b, a = p.pop(), p.pop(); ir = int(num[0]) if (a is b) == (op[-2:] == "eq") else ir
            elif op in ("ifnull", "ifnonnull"): ir = int(num[0]) if (p.pop() is None) == (op == "ifnull") else ir
            elif op.startswith("goto"): ir = int(num[0])
            elif op.endswith("switch"): x = str(s.n(p.pop())); ir = sal[pc].get(x, sal[pc]["default"])
            elif op == "return": return None
            elif op.endswith("return"): return p.pop()
            elif op in ("getstatic", "putstatic", "getfield", "putfield"):
                x, _, tp = com.removeprefix("Field ").rpartition(":"); x = x.strip('"'); k, _, campo = x.rpartition("."); k = k or c
                if op == "getstatic": p.append(s.fijo(k, campo, tp))
                elif op == "putstatic": s.fijos[(k, campo)] = p.pop()
                elif op == "putfield": x = p.pop(); o = p.pop(); isinstance(o, Obj) and o.campos.__setitem__(campo, x)
                else:
                    o = p.pop(); y = o.campos.get(campo, NotImplemented) if isinstance(o, Obj) else NotImplemented
                    if y is NotImplemented: y = s.fuera(s, k, campo, tp, o, ())
                    p.append((0.0 if tp in "FD" else 0 if tp in tuple("IJZSBC") else None if isinstance(o, Obj) and k in s.clases else Cosa(f"{k}.{campo}", (o,))) if y is NotImplemented else y)
            elif op == "new": p.append(Obj(com.removeprefix("class ")))
            elif op in ("anewarray", "newarray"): p.append([None if op[0] == "a" else 0] * min(s.n(p.pop()), 4096))
            elif op == "arraylength": x = p.pop(); p.append(len(x) if isinstance(x, list) else 0)
            elif re.fullmatch(r"[ilfdabcs]aload", op): k, x = s.n(p.pop()), p.pop(); p.append(x[k] if isinstance(x, list) and 0 <= k < len(x) else 0 if op[0] != "a" else None)
            elif re.fullmatch(r"[ilfdabcs]astore", op):
                x, k, y = p.pop(), s.n(p.pop()), p.pop()
                if isinstance(y, list) and 0 <= k < len(y): y[k] = x
            elif op == "instanceof": x = p.pop(); p.append(int(isinstance(x, Obj) and s.es(x.clase, com.removeprefix("class "))))
            elif op == "athrow": raise Alto("excepción")
            elif op == "invokedynamic":
                f = com.rpartition(":")[2]; x = [p.pop() for _ in tipos(f)][::-1]; p.append(Cosa("lambda " + com, tuple(x)))
            elif op.startswith("invoke"):
                x, _, f = com.replace("InterfaceMethod ", "").replace("Method ", "").rpartition(":"); x = x.replace('"', ""); k, _, nom = x.rpartition("."); k = k or c
                w = [p.pop() for _ in tipos(f)][::-1]; o = p.pop() if op != "invokestatic" else None
                en = o.clase if op in ("invokevirtual", "invokeinterface") and isinstance(o, Obj) and s.busca(o.clase, nom, f) else k
                y = s.llama(en, nom, f, o, tuple(w), hondo + 1)
                if not f.endswith(")V"): p.append(y)
            else: raise Alto(f"instrucción {op}")
            pc = ir
    @staticmethod
    def n(x): return x if isinstance(x, (int, float)) else 0
    @staticmethod
    def cmp(k, a, b): return {"eq": a == b, "ne": a != b, "lt": a < b, "ge": a >= b, "gt": a > b, "le": a <= b}[k]
