"""Traduce a Rust la función `animateTick` de un bloque (sus partículas y sonidos de ambiente), sea del mod que sea.

No busca formas conocidas: recorre las instrucciones de la clase siguiendo cada camino, con los valores escritos como
expresiones de Rust. Cada `if` parte el camino en dos. Las funciones propias que llama se siguen por dentro. Si aparece
algo que no sabe traducir (un bucle sin fin conocido, leer otros bloques…), lo deja: mejor nada que mal."""
import re

ENUMS = r"/(Direction|AttachFace|Half|DoorHinge|DoubleBlockHalf|SlabType|Direction\$Axis|BellAttachType|ChestType)\.(\w+):"
NUM = {"d": "f64", "f": "f32", "i": "i32"}
class No(Exception): pass

def tipos(desc):
    return re.findall(r"\[*(?:L[^;]+;|[BCDFIJSZ])", desc)
def constante(op, resto):
    """(tipo, valor) si la instrucción mete un número."""
    if m := re.match(r"([idf])const_(m1|\d)$", op): return NUM[m[1]], float(-1 if m[2] == "m1" else m[2])
    if op in ("bipush", "sipush"): return "i32", float(resto.split()[0])
    if m := re.search(r"// (double|float|int) (-?[\d.]+(?:E-?\d+)?)[df]?$", resto): return {"double": "f64", "float": "f32", "int": "i32"}[m[1]], float(m[2])
def lit(t, v): return ("num", f"{int(v)}" if t == "i32" else f"{v!r}_{t}", t, v)

class Ambiente:
    def __init__(s, clases, propiedad, particulas, sonido, entera):
        """particulas: ids del mod; sonido(clase, campo) -> id; entera(clase, metodo) -> valor de una opción del mod."""
        s.clases, s.propiedad, s.particulas, s.sonido, s.entera = clases, propiedad, particulas, sonido, entera

    def busca(s, c, nombre, n):
        while c in s.clases:
            for m in s.clases[c]["metodos"]:
                cab = next((l for l in m.split("\n") if "(" in l), "")
                if re.search(rf"[ .]{re.escape(nombre)}\(", cab) and "Code:" in m:
                    dentro = re.sub(r"<[^<>]*>", "", re.sub(r"<[^<>]*>", "", re.sub(r"<[^<>]*>", "", cab[cab.index("(") + 1:cab.rindex(")")])))
                    if len([x for x in dentro.split(",") if x.strip()]) == n: return c, m, " static " in cab.split("(")[0] + " "
            c = s.clases[c]["madre"]
        return None

    def traducir(s, c):
        """(líneas de Rust, partículas) o None."""
        h = s.busca(c, "animateTick", 4)
        if not h: return None
        s.usadas, s.props, s.n, s.pasos = [], {}, 0, 0; s.clase = c
        args = [("this",), ("estado",), ("nivel",), ("pos", "0", "0", "0"), ("azar",)]
        try: cuerpo = s.metodo(h, args, lambda v: "", 0)
        except (No, IndexError, KeyError): return None
        if not s.usadas and "play_local_sound" not in cuerpo: return None
        lee = "".join(f"        let Some({n}) = lee(\"{p}\"){extra} else {{ return }};\n" for (n, p, extra) in s.props.values())
        return lee, cuerpo, list(s.usadas)

    def metodo(s, h, args, sigue, hondo):
        if hondo > 6: raise No
        c, m, _ = h; ins, sal = {}, {}
        SALTOS = r"(?m)^\s+(\d+): (?:lookup|table)switch.*\n((?:.*\n)*?)\s+\}"
        for x in re.finditer(SALTOS, m): sal[int(x[1])] = {a: int(b) for a, b in re.findall(r"(-?\d+|default): (\d+)", x[2])}
        for x in re.finditer(r"(?m)^\s+(\d+): (\w+)[ \t]*(.*)$", re.sub(SALTOS, lambda q: f"\n {q[1]}: lookupswitch", m)): ins[int(x[1])] = (x[2], x[3])
        orden = sorted(ins); sig = dict(zip(orden, orden[1:])); var, i = {}, 0
        for a in args: var[i] = a; i += 2 if a[0] == "num" and a[2] == "f64" else 1
        return s.camino(c, ins, sig, sal, orden[0], [], var, sigue, hondo)

    def nueva(s, expr, t):
        s.n += 1; return f"let v{s.n} = {expr};\n", ("num", f"v{s.n}", t, None)
    def prop(s, p, tipo):
        k = {"bool": (f"b_{p}", ".map(|v| v == \"true\")"), "i32": (f"n_{p}", ".and_then(|v| v.parse::<i32>().ok())"), "txt": (f"t_{p}", "")}[tipo]
        s.props[(p, tipo)] = (k[0], p, k[1]); return k[0]
    def num(s, v, t=None):
        if v[0] == "prop": return s.prop(v[1], v[2]) if v[2] != "bool" else f"i32::from({s.prop(v[1], 'bool')})"
        if v[0] == "bool": return f"i32::from({v[1]})"
        if v[0] != "num": raise No
        return v[1]
    def si(s, op, a, b=None):
        """Condición de Rust, o True/False si ya se sabe."""
        c = {"eq": "==", "ne": "!=", "lt": "<", "ge": ">=", "gt": ">", "le": "<="}[op]
        if a[0] == "cmp": x, y = a[1], a[2]
        elif b is None and op in ("eq", "ne") and (a[0] == "bool" or a[0] == "prop" and a[2] == "bool"):
            e = a[1] if a[0] == "bool" else s.prop(a[1], "bool"); return e if op == "ne" else f"!({e})" if " " in e else f"!{e}"
        else: x, y = a, b or lit("i32", 0)
        if x[0] == y[0] == "num" and None not in (x[3], y[3]): return eval(f"{x[3]} {c} {y[3]}")
        return f"{s.num(x)} {c} {s.num(y)}"

    def camino(s, c, ins, sig, sal, pc, pila, var, sigue, hondo):
        fuera = ""; pila, var = list(pila), dict(var)
        while True:
            s.pasos += 1
            if s.pasos > 6000 or pc is None or len(fuera) > 40000: raise No
            op, resto = ins[pc]; sg = sig.get(pc); k = constante(op, resto); indice = lambda: int(op.split("_")[1]) if "_" in op else int(resto.split()[0])
            def ramas(cond, destino):
                if cond is True: return destino
                if cond is False: return sg
                a = s.camino(c, ins, sig, sal, destino, pila, var, sigue, hondo); b = s.camino(c, ins, sig, sal, sg, pila, var, sigue, hondo)
                return fuera + (f"if {cond} {{\n{a}}}" + (f" else {{\n{b}}}" if b else "") + "\n" if a or b else "")
            if k: pila.append(lit(*k))
            elif re.match(r"[aidf]load(_\d)?$", op): pila.append(var[indice()])
            elif re.match(r"[aidf]store(_\d)?$", op): var[indice()] = pila.pop()
            elif op == "iinc":
                a, b = map(int, resto.replace(" ", "").split(",")[:2]) if "," in resto else (0, 0); v = var[a]
                if v[0] != "num" or v[3] is None: raise No
                var[a] = lit("i32", v[3] + b)
            elif op in ("checkcast", "nop"): pass
            elif op == "pop": pila.pop()
            elif op == "dup": pila.append(pila[-1])
            elif re.match(r"[idf](add|sub|mul|div|rem)$", op):
                b, a = pila.pop(), pila.pop(); t = NUM[op[0]]; o = {"add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%"}[op[1:]]
                if a[0] == b[0] == "num" and None not in (a[3], b[3]) and o in "+-*": pila.append(lit(t, eval(f"{a[3]} {o} {b[3]}")))
                elif a[0] == "num" and a[3] == 0 and o == "+": pila.append(b)
                elif b[0] == "num" and b[3] == 0 and o in "+-": pila.append(a)
                else: pila.append(("num", f"({s.num(a)} {o} {s.num(b)})", t, None))
            elif re.match(r"[idf]neg$", op): a = pila.pop(); pila.append(lit(a[2], -a[3]) if a[0] == "num" and a[3] is not None else ("num", f"(-{s.num(a)})", NUM[op[0]], None))
            elif re.match(r"[idf]2[idf]$", op):
                a = pila.pop(); t = NUM[op[2]]
                if a[0] == "num" and a[3] is not None: pila.append(lit(t, int(a[3]) if t == "i32" else a[3]))
                else: pila.append(("num", f"({s.num(a)} as {t})", t, None))
            elif op in ("dcmpl", "dcmpg", "fcmpl", "fcmpg"): b, a = pila.pop(), pila.pop(); pila.append(("cmp", a, b))
            elif m := re.match(r"if_acmp(eq|ne)$", op):
                b, a = pila.pop(), pila.pop()
                if a[0] == "prop": a = ("txt", s.prop(a[1], "txt"))
                if b[0] == "prop": b = ("txt", s.prop(b[1], "txt"))
                if a[0] != "txt" or b[0] != "txt": raise No
                r = ramas(f"{a[1]} {'==' if m[1] == 'eq' else '!='} {b[1]}", int(resto.split()[0]))
                if isinstance(r, str): return r
                pc = r; continue
            elif m := re.match(r"if(?:_icmp)?(eq|ne|lt|ge|gt|le)$", op):
                b = pila.pop() if "icmp" in op else None; a = pila.pop(); r = ramas(s.si(m[1], a, b), int(resto.split()[0]))
                if isinstance(r, str): return r
                pc = r; continue
            elif op == "goto": pc = int(resto.split()[0]); continue
            elif op.endswith("switch"):
                a = pila.pop(); e = s.num(a)
                partes = [f"{'_' if v == 'default' else v} => {{\n{s.camino(c, ins, sig, sal, d, pila, var, sigue, hondo)}}}\n" for v, d in sorted(sal[pc].items(), key=lambda x: x[0] == "default")]
                return fuera + f"match {e} {{\n{''.join(partes)}}}\n"
            elif op == "return": return fuera + sigue(None)
            elif re.match(r"[aidf]return$", op): return fuera + sigue(pila.pop())
            elif op == "getstatic":
                m = re.search(r"// Field (?:(\S+?)\.)?([\w$]+):(\S+)$", resto); d, campo, desc = m[1] or c, m[2], m[3]
                if m2 := re.search(r"/(Boolean|Integer|Enum|Direction)Property;$", desc): pila.append(("propiedad", s.propiedad(c, m[1], campo), {"Boolean": "bool", "Integer": "i32"}.get(m2[1], "txt")))
                elif d.endswith("/ParticleTypes") and "SimpleParticleType" in desc: pila.append(("particula", "minecraft:" + campo.lower()))
                elif "Particle" in desc and (p := next((x for x in s.particulas if x.split(":")[1] == campo.lower()), None) or (s.particulas[0] if len(s.particulas) == 1 else None)): pila.append(("particula", p))
                elif m2 := re.search(ENUMS, resto): pila.append(("txt", f'"{m2[2].lower()}"'))
                elif desc.endswith("/SoundEvent;") and (x := s.sonido(d, campo)): pila.append(("sonido", x))
                elif desc.endswith("/SoundSource;"): pila.append(("fuente", campo))
                elif desc.endswith("BlockPos;"): raise No
                else: pila.append(("cosa", desc))
            elif op == "getfield":
                a = pila.pop(); m = re.search(r"// Field (?:\S+\.)?(\w+):(\S+)$", resto)
                if a[0] == "nivel" and m[1] == "random": pila.append(("azar",))
                else: pila.append(("cosa", m[2]))
            elif op.startswith("invoke") and op != "invokedynamic":
                m = re.search(r"// (?:Interface)?Method (?:(\S+?)\.)?\"?([\w$<>]+)\"?:\((.*)\)(\S+)$", resto)
                if not m: raise No
                d, nom, ts, vuelve = m[1] or c, m[2], tipos(m[3]), m[4]
                a = [pila.pop() for _ in ts][::-1]; yo = None if op == "invokestatic" else pila.pop(); r = None
                if d in s.clases:
                    if vuelve == "I" and not ts and (n := s.entera(d, nom)) is not None: r = lit("i32", n)
                    elif vuelve.endswith("Particle;") or vuelve.endswith("ParticleType;"):
                        r = next((x for x in a if x[0] == "particula"), None)
                    if r is None:
                        h = s.busca(s.clase if op == "invokevirtual" and yo == ("this",) else d, nom, len(ts))
                        if not h: raise No
                        resto_pila, resto_var, sig_pc = list(pila), dict(var), sg
                        return fuera + s.metodo(h, ([] if op == "invokestatic" else [yo]) + a, lambda v: s.camino(c, ins, sig, sal, sig_pc, resto_pila + ([v] if v else []), resto_var, sigue, hondo), hondo + 1)
                elif nom == "getValue" and yo[0] == "estado" and a[0][0] == "propiedad": r = ("prop", a[0][1], a[0][2])
                elif nom in ("booleanValue", "intValue", "valueOf", "getType", "get", "doubleValue", "floatValue"): r = yo or a[0]
                elif nom in ("getX", "getY", "getZ") and yo[0] == "pos": i = "XYZ".index(nom[-1]); r = ("num", f"(p[{i}]" + (f" + {yo[1 + i]})" if yo[1 + i] != "0" else ")"), "i32", None)
                elif nom in ("above", "below") and yo[0] == "pos" and not a: r = ("pos", yo[1], str(int(yo[2]) + (1 if nom == "above" else -1)), yo[3])
                elif nom in ("getStepX", "getStepY", "getStepZ") or nom == "getOpposite":
                    t = s.prop(yo[1], "txt") if yo[0] == "prop" else yo[1] if yo[0] == "txt" else None
                    if not t: raise No
                    r = ("txt", f"opuesto({t})") if nom == "getOpposite" else ("num", f"paso({t})[{'XYZ'.index(nom[-1])}]", "i32", None)
                elif nom == "getRandom" and yo[0] == "nivel": r = ("azar",)
                elif nom == "isClientSide": r = lit("i32", 1)
                elif nom.startswith("next") and yo and yo[0] == "azar":
                    f, t = {("nextDouble", 0): ("next_double()", "f64"), ("nextFloat", 0): ("next_float()", "f32"), ("nextBoolean", 0): ("next_boolean()", "bool"), ("nextInt", 0): ("next_int()", "i32"),
                            ("nextGaussian", 0): ("next_gaussian()", "f64"), ("nextInt", 1): ("next_int_bound({})", "i32"), ("nextInt", 2): ("next_int_range({}, {})", "i32"), ("nextIntBetweenInclusive", 2): ("next_int_between_inclusive({}, {})", "i32")}[(nom, len(a))]
                    l, r = s.nueva("event.random." + f.format(*(s.num(x) for x in a)), t); fuera += l
                    if t == "bool": r = ("bool", r[1])
                elif d == "java/lang/Math" and nom == "random": l, r = s.nueva("event.random.next_double()", "f64"); fuera += l
                elif d in ("java/lang/Math", "net/minecraft/util/Mth") and nom in ("sin", "cos", "abs", "sqrt") and vuelve in "DF": r = ("num", f"({s.num(a[0])} as {NUM[vuelve.lower()]}).{nom}()", NUM[vuelve.lower()], None)
                elif nom in ("addParticle", "addAlwaysVisibleParticle") and yo[0] == "nivel" and a[0][0] == "particula" and len(a) in (7, 8, 9):
                    if a[0][1] not in s.usadas: s.usadas.append(a[0][1])
                    n = [s.num(x) for x in a[-6:]]
                    fuera += f"host.add_particle(&ParticleOptions::simple(self.particulas[{s.usadas.index(a[0][1])}]), [{', '.join(n[:3])}], [{', '.join(n[3:])}]);\n"
                elif nom == "playLocalSound" and yo[0] == "nivel" and "sonido" in (x[0] for x in a):
                    x = [y for y in a if y[0] in ("num", "prop")]; z = next(y[1] for y in a if y[0] == "sonido")
                    donde = [s.num(y) for y in x[:3]] if a[0][0] != "pos" else [f"f64::from(p[{i}]) + 0.5" for i in range(3)]; vt = [s.num(y) for y in (x[3:5] if a[0][0] != "pos" else x[:2])]
                    fuera += f"let _ = host.play_local_sound(&SoundPlay::at(\"{z}\", SoundSource::Blocks, [{', '.join(donde)}]).with_volume({vt[0]}).with_pitch({vt[1]}), 0);\n"
                elif nom == "animateTick" and d.startswith("net/minecraft/world/level/block/") and d.rsplit("/", 1)[1] in ("Block", "BaseEntityBlock", "HorizontalDirectionalBlock", "FaceAttachedHorizontalDirectionalBlock"): pass
                else: raise No
                if vuelve != "V":
                    if r is None: raise No
                    pila.append(r)
            else: raise No
            pc = sg

def modulo(hechos):
    """src/ambiente.rs con una pieza por cada función distinta. hechos: {clase: (leer, cuerpo, partículas)}. Devuelve (texto, {clase: pieza})."""
    nombres, partes = {}, []
    for c, (lee, cuerpo, _) in sorted(hechos.items()):   # siempre en el mismo orden
        n = "Ambiente" + re.sub(r"\W", "", c.rsplit("/", 1)[-1])
        nombres[c] = n; campo = "    pub particulas: Vec<ParticleKey>,\n"
        partes.append(f"""
/// `{c.rsplit('/', 1)[-1]}.animateTick`.
pub struct {n} {{
{campo}}}
#[mod_api::sunrise_part]
impl BlockPart for {n} {{
    fn animate_tick(&self, host: &mut dyn ClientHost, event: &mut AnimateTickEvent<'_>) {{
        let p = [event.pos.x, event.pos.y, event.pos.z];
        let m = host.block_states();
        let lee = |k: &str| m.property(event.state, k).ok().flatten();
{lee}{cuerpo}    }}
}}
""")
    t = "".join(partes); trae = ["AnimateTickEvent", "BlockMetadata", "BlockPart", "ClientHost", "Host", "HostBlockStates", "ParticleKey", "ParticleOptions"] + (["SoundPlay", "SoundSource"] if "SoundPlay" in t else [])
    ayuda = """
/// Un paso hacia ese lado.
fn paso(lado: &str) -> [i32; 3] {
    match lado {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        "east" => [1, 0, 0],
        "down" => [0, -1, 0],
        _ => [0, 1, 0],
    }
}
""" if "paso(" in t else ""
    ayuda += """
fn opuesto(lado: &str) -> &'static str {
    match lado {
        "north" => "south",
        "south" => "north",
        "west" => "east",
        "east" => "west",
        "down" => "up",
        _ => "down",
    }
}
""" if "opuesto(" in t else ""
    return ("//! Partículas y sonidos de ambiente, traducidos por ambiente.py de las clases del mod.\n#![allow(unused_parens, unused_imports, clippy::all)]\n"
        f"use mod_api::{{{', '.join(trae)}}};\n" + ayuda + t), nombres
