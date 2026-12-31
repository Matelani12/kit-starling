#!/usr/bin/env python3
"""efectos.py SALIDA MOD.jar: los efectos de estado que un mod da de alta (`new MobEffect(categoría, color)`).
Cada uno va a `data/*/sunrise/mob_effect/*.json`; lo que hace en cada tic (`shouldApplyEffectTickThisTick`,
`applyEffectTick`) se recorre en papel por todos sus caminos y sale como `if` de Rust (`comportamientos/efecto.rs`).
También los mixin de `Player.canEat` que dejan comer según un efecto. Lo que no se entiende entero se queda fuera (y se dice).
Antes de codigo.py."""
import json, os, pathlib, re, subprocess, sys, tempfile, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Cosa, Obj, desmontar, tipos
from registro import FALLOS, Registro, con_librerias

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"
R_ = lambda x: json.dumps(x, ensure_ascii=False)
class Raro(ValueError): pass
class Sym(Cosa):
    """Un valor que solo se sabe en el juego: `rs` es cómo se pregunta en Rust."""
    def __init__(s, rs, clase="n"): super().__init__("sym"); s.rs, s.clase = rs, clase
def rs(x):
    if isinstance(x, Sym): return x.rs
    if isinstance(x, (int, float)): return repr(x)
    raise Raro("valor que no se entiende")
SIGNO = {"eq": "==", "ne": "!=", "lt": "<", "ge": ">=", "gt": ">", "le": "<="}
OPERA = {"add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%"}

class Traza(Registro):
    camino = None   # las decisiones tomadas; None mientras no se está siguiendo un método
    otros = ()
    def raro(s, op, com, num, p, v, c):
        if s.camino is None: return super().raro(op, com, num, p, v, c)
        sim = lambda n: any(isinstance(x, Sym) for x in p[-n:])
        if op == "instanceof" and sim(1):
            if not com.endswith("world/entity/player/Player"): raise Raro("mira si es " + com.split("/")[-1])
            p.pop(); p.append(Sym("jugador", "b")); return None
        if op in ("lcmp", "fcmpl", "fcmpg", "dcmpl", "dcmpg") and sim(2): b, a = p.pop(), p.pop(); x = Sym("", "cmp"); x.de = (a, b); p.append(x); return None
        if (m := re.fullmatch(r"if(eq|ne|lt|ge|gt|le)", op)) and sim(1):
            x = p.pop()
            if x.clase == "b":
                if m[1] not in ("eq", "ne"): raise Raro("cuenta con un sí o no")
                return int(num[0]) if s.decide(x.rs) == (m[1] == "ne") else None
            a, b = x.de if x.clase == "cmp" else (x, 0)
            return int(num[0]) if s.decide(f"{rs(a)} {SIGNO[m[1]]} {rs(b)}") else None
        if (m := re.fullmatch(r"if_icmp(\w\w)", op)) and sim(2): b, a = p.pop(), p.pop(); return int(num[0]) if s.decide(f"{rs(a)} {SIGNO[m[1]]} {rs(b)}") else None
        if (m := re.fullmatch(r"[if](add|sub|mul|div|rem)", op)) and sim(2): b, a = p.pop(), p.pop(); p.append(Sym(f"({rs(a)} {OPERA[m[1]]} {rs(b)})")); return None
        if op in ("ineg", "fneg") and sim(1): p.append(Sym(f"-{p.pop().rs}")); return None
        return super().raro(op, com, num, p, v, c)
    def decide(s, cond):
        if s.hechos: raise Raro("pregunta después de haber hecho algo")
        i = len(s.camino)
        if i == len(s.plan): s.plan.append(False)
        if i > 12: raise Raro("demasiadas preguntas")
        s.camino.append((cond, s.plan[i])); return s.plan[i]
    def clave(s, x):
        if isinstance(x, Cosa) and (m := re.fullmatch(r"net/minecraft/world/effect/MobEffects\.(\w+)", x.que)): i = "minecraft:" + m[1].lower()
        elif not (i := next((k for k, o in s.efectos.items() if o is x), None)): raise Raro("efecto que no se conoce")
        if i not in s.otros: s.otros.append(i)
        return s.otros.index(i)
    def llama(s, c, nombre, desc, yo, args, hondo=0):
        if s.camino is None: return super().llama(c, nombre, desc, yo, args, hondo)
        u = c.rsplit("/", 1)[-1]; vivo = isinstance(yo, Sym)
        if vivo:
            v = {"getHealth": "salud", "getMaxHealth": "salud_max", "getFoodLevel": "nivel", "getSaturationLevel": "saturacion"}.get(nombre) or ("cansancio" if nombre.endswith("getExhaustionLevel") else None)
            if v: return Sym(v)
            if nombre == "isHurt": return Sym("(salud < salud_max)", "b")
            if nombre in ("getFoodData", "getAbilities", "getGameRules"): return Sym(nombre, "o")
            if nombre == "hasEffect": return Sym(f"tiene[{s.clave(args[0])}]", "b")
            if nombre in ("heal", "causeFoodExhaustion", "setReturnValue"):
                x = args[0]
                if nombre == "setReturnValue": x = int(x) if isinstance(x, (bool, int)) else s.n(x)
                s.hechos.append((nombre, rs(x))); return None
            if nombre == "get" and yo.rs == "getGameRules" and isinstance(args[0], Cosa) and args[0].que.startswith("net/minecraft/") and "GameRules." in args[0].que:
                return Sym("regla:minecraft:" + args[0].que.rsplit(".", 1)[1].lower(), "r")
            if nombre == "booleanValue" and yo.clase == "r": s.reglas.add(yo.rs[6:]); return Sym("regla_" + yo.rs.rsplit(":", 1)[1], "b")
            if nombre == "isClientSide": return 0
            raise Raro("llama a " + nombre)
        if nombre == "valueOf" and u == "Boolean": return args[0]
        if u == "Math" and nombre in ("min", "max") and any(isinstance(x, Sym) for x in args):
            return Sym(f"{ {'F': 'f32', 'I': 'i32'}[desc[-1]] }::{nombre}({rs(args[0])}, {rs(args[1])})")
        if nombre in ("applyEffectTick", "shouldApplyEffectTickThisTick") and u.endswith("MobEffect"): return int(nombre[0] == "a")
        if s.busca(c, nombre, desc): return super().llama(c, nombre, desc, yo, args, hondo)
        raise Raro("llama a " + u + "." + nombre)
    def caminos(s, c, nombre, desc, yo, args):
        """[(preguntas, lo hecho, lo devuelto)] de todos los caminos del método."""
        sale, s.plan = [], []
        while True:
            s.camino, s.hechos, s.pasos = [], [], 0
            try: r = super().llama(c, nombre, desc, yo, args); sale.append((s.camino, s.hechos, r))
            finally: s.camino = None
            while s.plan and s.plan[-1]: s.plan.pop()
            if not s.plan: return sale
            s.plan[-1] = True
            if len(sale) > 64: raise Raro("demasiados caminos")

def arbol(cs, hoja, hondo=0, sangre="                "):
    """Los caminos como `if` anidados."""
    if len(cs) == 1 and len(cs[0][0]) == hondo: return [sangre + x for x in hoja(cs[0])]
    cond = cs[0][0][hondo][0]; si = [c for c in cs if c[0][hondo][1]]; no = [c for c in cs if not c[0][hondo][1]]
    a, b = arbol(si, hoja, hondo + 1, sangre + "    "), arbol(no, hoja, hondo + 1, sangre + "    ")
    if a == b: return [x[4:] for x in a]
    return [f"{sangre}if {cond} {{", *a, *([f"{sangre}}} else {{", *b] if b else []), sangre + "}"]
def numero(x):
    if x in (0, 1): return "true" if x else "false"
    if isinstance(x, Sym) and x.clase == "b": return x.rs
    raise Raro("devuelve algo que no se entiende")

def mixines(jar):
    """[(clase, método)] que se meten en `Player.canEat` al empezar."""
    with zipfile.ZipFile(jar) as z: quizas = [n[:-6] for n in z.namelist() if n.endswith(".class") and (d := z.read(n)) and b"spongepowered/asm/mixin/Mixin" in d and b"canEat" in d]
    for c in quizas:
        t = subprocess.run(["javap", "-p", "-v", "-cp", jar, c.replace("/", ".")], capture_output=True, text=True, env={k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}).stdout
        if "class Lnet/minecraft/world/entity/player/Player;" not in t: continue
        for trozo in t.split("\n\n"):
            if 'method=["canEat"]' in trozo and 'value="HEAD"' in trozo and (m := re.search(r"(?m)^  (?:\w+ )*void ([\w$]+)\(.*\);\n    descriptor: (\(Z\S+)", trozo)): yield c, (m[1], m[2])

P, B, propias = con_librerias(jar); L = Traza(P, B); L.reglas = set()
altas = L.todo(propias)
L.efectos = {i: o for i, o in altas.items() if isinstance(o, Obj) and o.clase in P and len(o.args) == 2 and isinstance(o.args[0], Cosa) and "MobEffectCategory." in o.args[0].que}
fuera, partes, comer = {}, [], []
def mio(clase, nombre, desc):
    q = L.busca(clase, nombre, desc); return q if q and q[0] in P else None
def claves(): return "".join(f"            let otro{i} = r.effect_key({R_(x)});\n" for i, x in enumerate(L.otros))
for i, o in L.efectos.items():
    ns, n = i.split(":", 1); f = carry/f"data/{ns}/sunrise/mob_effect/{n}.json"; f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(json.dumps({"category": o.args[0].que.rsplit(".", 1)[1].lower(), "color": o.args[1] & 0xFFFFFF}, indent=1) + "\n")
    hace = {k[0]: k[1] for c in [o.clase] for k in P[c]["metodos"]}
    d_toca, d_hace = hace.get("shouldApplyEffectTickThisTick"), hace.get("applyEffectTick")
    if extra := sorted(set(hace) - {"<init>", "<clinit>", "shouldApplyEffectTickThisTick", "applyEffectTick"}): fuera[i] = "también define " + ", ".join(extra)
    if not (d_toca and d_hace): continue
    try:
        L.otros, L.reglas = [], set()
        toca = L.caminos(o.clase, "shouldApplyEffectTickThisTick", d_toca, o, (Sym("tic"), Sym("fuerza")))
        jugador = Sym("vivo", "v"); args = tuple(Sym("fuerza") if t == "I" else jugador if t.endswith("Entity;") else Sym("mundo", "o") for t in tipos(d_hace))
        tic = L.caminos(o.clase, "applyEffectTick", d_hace, o, args)
        cuerpo = arbol(toca, lambda c: [f"ev.apply = {numero(c[2])};"])
        dentro = arbol(tic, lambda c: [f"ev.{ {'heal': 'heal', 'causeFoodExhaustion': 'add_exhaustion'}[q] }({x});" for q, x in c[1]] + ["ev.keep = false;"] * (c[2] == 0))
        usa = " ".join(dentro); pre = []
        if re.search(r"\b(jugador|nivel|saturacion|cansancio)\b", usa):
            pre += ["let jugador = ev.food.is_some();", "let (nivel, saturacion, cansancio) = ev.food.map_or((0, 0.0_f32, 0.0_f32), |f| (f.level, f.saturation, f.exhaustion));"]
        if re.search(r"\bsalud", usa): pre += ["let (salud, salud_max) = (ev.health, ev.max_health);"]
        if "tiene[" in usa: pre += [f"let tiene = [{', '.join(f'ev.has_effect(otro{k})' for k in range(len(L.otros)))}];"]
        pre += [f"let regla_{g.split(':')[1]} = efecto::regla(host, ev.dimension, {R_(g)});" for g in sorted(L.reglas)]
        partes.append(f"        {{\n            let cual = r.effect_key({R_(i)});\n{claves()}            let _ = r.mob_effect_part(&cual, efecto::Efecto {{\n                toca: |ev| {{\n                    let (tic, fuerza) = (ev.tick_count, ev.amplifier);\n    "
                      + "\n    ".join(cuerpo) + "\n                },\n                hace: Box::new(move |host, ev| {\n                    let fuerza = ev.amplifier;\n" + "".join(f"                    {x}\n" for x in pre) + "\n".join("    " + x for x in dentro) + "\n                }),\n            });\n        }")
    except (Raro, *FALLOS) as e: fuera[i] = str(e)[:150]
for c, m in mixines(jar):
    try:
        q = desmontar(jar, lambda d: c.split("/")[-1].encode() in d); P.update({c: q[c]}); L.otros = []
        cs = L.caminos(c, *m, Sym("vivo", "v"), (Sym("siempre", "o"), Sym("vuelta", "o")))
        hojas = arbol(cs, lambda x: [f"return Some({numero(int(v))});" for _, v in x[1]])
        if hojas: comer.append("        {\n            let vivo = host.living(event.player.entity());\n            let tiene = [" + ", ".join(f"vivo.zip(host.effect_key({R_(x)})).is_some_and(|(l, k)| l.effect(host, k).is_some())" for x in L.otros) + "];\n" + "\n".join(x[4:] for x in hojas) + "\n        }")
    except (Raro, *FALLOS) as e: fuera[c.split("/")[-1]] = str(e)[:150]
if partes or comer:
    (out/"piezas").mkdir(exist_ok=True)
    (out/"piezas/efecto.json").write_text(json.dumps({"modulo": "efecto", "nombre": "Efecto", "cuenta": len(partes) + len(comer), "partes": "\n".join(partes), "ganchos": {"can_eat": "\n".join(comer).strip()} if comer else {}}, indent=1) + "\n")
if L.efectos or fuera:
    (out/"efectos.json").write_text(json.dumps({"efectos": sorted(L.efectos), "con_tic": len(partes), "comer": len(comer), "fuera": fuera}, ensure_ascii=False) + "\n")
    print("efectos:", len(L.efectos), "con lo que hacen:", len(partes), "de comer:", len(comer), *(["fuera:", fuera] if fuera else []))
