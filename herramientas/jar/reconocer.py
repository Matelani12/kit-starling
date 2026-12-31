"""Reconoce en las clases de un mod lo que hacen sus bloques, para darles las piezas de comportamientos/*.rs. Lo usa
propios.py; codigo.py escribe el resultado. Cada pieza es general: mira qué hace el código, no de qué mod es.

- Dana: tocar el bloque hace daño (`entity.hurt(damageSources().cactus(), 2)`).
- Enciende: una propiedad de sí o no que cambia con la mano, el mechero o la redstone.
- CambiaDibujo: tocarlo pasa al dibujo siguiente (una propiedad de número que vuelve a empezar).
- MeteObjeto: guarda un objeto de una lista, y con la mano vacía se recupera; quizá crece con polvo de hueso.
- Rellena: se llena a pasos con un objeto.
- Persiana: se abren y cierran juntas la columna y las de los lados."""
import re

CAMPO = r"(?:getstatic\s+#\d+\s+)// Field (?:(\S+?)\.)?(\w+):L\S*?/{}Property;"
CONST = re.compile(r"\b(?:iconst_(m1|\d)|bipush\s+(-?\d+)|sipush\s+(-?\d+))")
def entero(l): m = CONST.search(l); return None if not m else -1 if m[1] == "m1" else int(next(g for g in m.groups() if g))

def luz(cuerpo, valor):
    """Cuánta luz da un estado: ejecuta la función `lightLevel` con un valor de su única propiedad."""
    ins, sal = {}, {}
    SALTOS = r"(?m)^\s+(\d+): (?:lookup|table)switch.*\n((?:.*\n)*?)\s+\}"
    for m in re.finditer(r"(?m)^\s+(\d+): (\w+)[ \t]*(.*)$", re.sub(SALTOS, lambda m: f"\n {m[1]}: lookupswitch", cuerpo)): ins[int(m[1])] = (m[2], m[3])
    for m in re.finditer(SALTOS, cuerpo):
        sal[int(m[1])] = {a: int(b) for a, b in re.findall(r"(-?\d+|default): (\d+)", m[2])}
    orden = sorted(ins); sig = dict(zip(orden, orden[1:])); pila, var, pc = [], {}, orden[0] if orden else None
    for _ in range(200):
        if pc is None: return None
        op, resto = ins[pc]; pc_n = sig.get(pc)
        if op in ("aload_0", "checkcast", "nop") or op == "getstatic": pass
        elif "getValue:" in resto: pila.append(valor)
        elif re.search(r"\.(intValue|booleanValue):", resto): pass
        elif (n := entero(f"{op} {resto}")) is not None: pila.append(n)
        elif op.startswith("istore"): var[op[6:] + resto] = pila.pop()
        elif op.startswith("iload"): pila.append(var[op[5:] + resto])
        elif op in ("iadd", "isub", "imul", "idiv"): b, a = pila.pop(), pila.pop(); pila.append({"iadd": a + b, "isub": a - b, "imul": a * b, "idiv": a // b if b else 0}[op])
        elif op in ("ifeq", "ifne", "ifgt", "ifle", "iflt", "ifge"):
            a = pila.pop(); pc_n = int(resto.split()[0]) if {"ifeq": a == 0, "ifne": a != 0, "ifgt": a > 0, "ifle": a <= 0, "iflt": a < 0, "ifge": a >= 0}[op] else pc_n
        elif op.startswith("if_icmp"):
            b, a = pila.pop(), pila.pop(); pc_n = int(resto.split()[0]) if {"eq": a == b, "ne": a != b, "gt": a > b, "le": a <= b, "lt": a < b, "ge": a >= b}[op[7:]] else pc_n
        elif op == "goto": pc_n = int(resto.split()[0])
        elif op.endswith("switch"): a = pila.pop(); pc_n = sal[pc].get(str(a), sal[pc]["default"])
        elif op == "ireturn": return max(0, min(15, pila.pop()))
        else: return None
        pc = pc_n

class Lector:
    def __init__(s, clases, metodo, propiedad, sonido_mc, sonidos_mod, objetos, entera=lambda c, n: None):
        s.entera = entera
        s.clases, s.metodo, s.propiedad, s.sonido_mc, s.sonidos_mod, s.objetos = clases, metodo, propiedad, sonido_mc, sonidos_mod, objetos
    def cuerpo(s, c, nombre, hondo=0, tope=2):
        """El método, con las funciones propias que llama detrás."""
        m = s.metodo(c, f" {nombre}(") if c in s.clases else ""
        if hondo < tope:
            for f in dict.fromkeys(re.findall(r"// Method (\w+):\(", m)):
                if f != nombre and not f.startswith("get") and f not in ("defaultBlockState", "registerDefaultState"): m += "\n" + s.cuerpo(c, f, hondo + 1, tope)
        return m
    def props(s, c, m, tipo): return list(dict.fromkeys(s.propiedad(c, *x) for x in re.findall(CAMPO.format(tipo), m)))
    def limite(s, c, prop):
        """Valor mayor de una propiedad de número: `IntegerProperty.create("x", 0, 15)`."""
        while c in s.clases:
            for m in s.clases[c]["metodos"]:
                if "static {}" in m and (t := re.search(rf"// String {prop}\n(.*)\n(.*)\n.*IntegerProperty\.create:", m)): return entero(t[2])
            c = s.clases[c]["madre"]
    def sonidos(s, m):
        """[(sonido, volumen, tono)] en orden."""
        fuera = []
        for t in re.finditer(r"// Field \S*?(SoundEvents|\w*Sounds?\w*)\.(\w+):(?!\S*SoundSource)(.*(?:\n(?!.*SoundEvents\.).*){0,14}?)playSound:", m):
            if t[1] == "SoundSource": continue
            n = s.sonido_mc(t[2]) if t[1] == "SoundEvents" else next((k for k in s.sonidos_mod if ("_" + re.sub(r"\W", "_", k.split(":")[1])).endswith("_" + t[2].lower())), None)
            nums = [float(a or b) for a, b in re.findall(r"fconst_(\d)|// float (-?[\d.]+)f", t[3])]
            if n: fuera.append((n, *(nums + [1.0, 1.0][len(nums):])[:2]))
        return fuera
    def lista(s, c, m):
        """La lista fija de objetos que usa el método, en su orden (`VALID_FLOWERS`)."""
        for d, campo in re.findall(r"getstatic\s+#\d+\s+// Field (?:(\S+?)\.)?(\w+):Ljava/util/List;", m):
            k = d or c
            while k in s.clases:
                for e in s.clases[k]["metodos"]:
                    if "static {}" in e and (t := re.search(r"((?:.*\n)*?).*putstatic\s+#\d+\s+// Field " + campo + ":", e)):
                        trozo = re.split(r"anewarray|putstatic", t[1])[-1]
                        o = ["minecraft:" + x.lower() for x in re.findall(r"// Field \S*/(?:Items|Blocks)\.(\w+):", trozo)]
                        if len(o) > 1 and all(x in s.objetos for x in o): return o
                k = s.clases[k]["madre"]
        return []
    def defecto(s, c):
        """Estado inicial que pone el constructor: `registerDefaultState(... setValue(ON, false) ...)`."""
        fuera = {}
        while c in s.clases:
            for m in s.clases[c]["metodos"]:
                if "registerDefaultState:" not in m or re.search(r": if", m): continue
                for tipo in ("Boolean", "Integer"):
                    for d, campo, linea in re.findall(CAMPO.format(tipo) + r"\n(.*)\n.*valueOf:.*\n.*setValue:", m):
                        n = entero(linea)
                        if n is not None: fuera.setdefault(s.propiedad(c, d, campo), ("false", "true")[n] if tipo == "Boolean" and n < 2 else str(n))
            c = s.clases[c]["madre"]
        return fuera
    def arde(s, c):
        """True, False, None si no lo dice, o "?" si depende de cómo se crea el bloque."""
        m = s.metodo(c, " isFlammable(") if c in s.clases else ""
        if not m: return None
        return "?" if "getfield" in m else bool(re.search(r"iconst_1\n.*ireturn", m)) and ": if" not in m
    def piezas(s, c):
        fuera = {}
        dentro = s.cuerpo(c, "entityInside")
        q = re.findall(r"DamageSources\.(\w+):\(\)", dentro); n = re.findall(r"(?:fconst_(\d)|// float ([\d.]+)f).*\n.*Entity\.hurt\w*:", dentro)
        if len(q) == 1 and len(n) == 1 and not re.search(r": if", dentro):
            fuera["Dana"] = {"tipo": "minecraft:" + re.sub(r"(?=[A-Z])", "_", q[0]).lower(), "cantidad": float(n[0][0] or n[0][1])}
        mano, obj, red = s.cuerpo(c, "useWithoutItem"), s.cuerpo(c, "useItemOn"), s.cuerpo(c, "neighborChanged")
        CAMBIA = "setValue:" in mano or "cycle:" in mano
        solo = [p for p in s.props(c, mano, "Boolean") if p != "waterlogged"]; nums = s.props(c, mano, "Integer"); son = s.sonidos(mano)
        redp = [p for p in s.props(c, red, "Boolean") if p != "waterlogged"] if "hasNeighborSignal:" in red else []
        if CAMBIA and len(solo) == 1 and not nums and solo[0] != "open" and "getBlockEntity:" not in mano and "Player.openMenu" not in mano:
            tonos = [float(x) for x in re.findall(r"// float ([\d.]+)f", mano)]
            fuera["Enciende"] = {"propiedad": solo[0], "mano": True, "mechero": False, "redstone": solo[0] in redp, "testigo": "powered" if "powered" in redp else solo[0],
                "son_si": son[0][0] if son else "", "son_no": son[0][0] if son else "", "volumen": son[0][1] if son else 0.0,
                "tono_si": tonos[1] if len(tonos) == 3 else son[0][2] if son else 1.0, "tono_no": tonos[0] if len(tonos) == 3 else son[0][2] if son else 1.0}
        elif "Items.FLINT_AND_STEEL:" in obj and len(b := [p for p in s.props(c, obj, "Boolean") if p not in ("waterlogged", "hanging")]) == 1:
            x = s.sonidos(obj); a = next((k for k in x if "flint" in k[0]), None); f = next((k for k in x if "exting" in k[0]), None)
            fuera["Enciende"] = {"propiedad": b[0], "mano": False, "mechero": True, "redstone": b[0] in redp, "testigo": "powered" if "powered" in redp else b[0], "son_si": a[0] if a else "", "son_no": f[0] if f else "",
                "volumen": 1.0, "tono_si": 1.0, "tono_no": 1.0}
        if len(nums) == 1 and not solo and "iadd" in mano and "getBlockEntity:" not in mano:
            fuera["CambiaDibujo"] = {"propiedad": nums[0], "agachado": "isShiftKeyDown:" in mano, "sonido": son[0][0] if son else "", "tope": s.limite(c, nums[0])}
        # Persiana: al tocarla se mueven su columna y las de los lados, y las de abajo se esconden.
        toda = s.cuerpo(c, "useWithoutItem", tope=4); b = [p for p in s.props(c, toda, "Boolean") if p not in ("waterlogged", "open", "powered")]
        if len(b) == 1 and {"open", "powered"} <= set(s.props(c, toda, "Boolean")) and all(x in toda for x in ("BlockPos.above:", "BlockPos.below:(I)", "BlockPos.relative:")):
            radio = next((n for d, f in re.findall(r"// Method (\S+)\.(\w+):\(\)I", toda) if d in s.clases and (n := s.entera(d, f))), None)
            son = {k: next((n for f in re.findall(r"\.(\w+):L\S*SoundEvent;", toda) if k in f for n in s.sonidos_mod if re.sub(r"\W", "_", n.split(":")[1]).endswith("_" + f.lower())), "") for k in ("OPEN", "CLOSE")}
            if radio: fuera["Persiana"] = {"oculta": b[0], "radio": radio, "abre": son["OPEN"], "cierra": son["CLOSE"]}
        nums = s.props(c, obj, "Integer"); lista = s.lista(c, obj); son = s.sonidos(obj)
        if len(nums) == 1 and lista and "List.indexOf:" in obj and "getBlockEntity:" not in obj:
            crece = [p for p in s.props(c, obj, "Boolean") if p not in ("waterlogged", "hanging")] if "Items.BONE_MEAL:" in obj and "ShearsItem" in obj else []
            quita = [x[0] for x in son if re.search("break|ready", x[0])]; pone = [x[0] for x in son if x[0] not in quita and "shear" not in x[0]]
            fuera["MeteObjeto"] = {"propiedad": nums[0], "objetos": lista, "crece": crece[0] if len(crece) == 1 else "", "pone": pone[0] if pone else "", "quita": quita[0] if quita else ""}
        elif len(nums) == 1 and "iadd" in obj and "idiv" in obj and len(o := list(dict.fromkeys(re.findall(r"// Field \S*/Items\.(\w+):", obj)))) == 1:
            paso = [entero(x) for x in re.findall(r"(.*)\n.*: iadd", obj)]; tope = s.limite(c, nums[0])
            if paso and paso[0] and tope: fuera["Rellena"] = {"propiedad": nums[0], "objeto": "minecraft:" + o[0].lower(), "paso": paso[0], "tope": tope,
                "pone": next((x[0] for x in son if "break" not in x[0]), ""), "quita": next((x[0] for x in son if "break" in x[0]), "")}
        if x := s.guarda(c): fuera["Guarda"] = x
        return fuera
    def guarda(s, c):
        """Bloque con inventario de cofre: `newBlockEntity` crea una clase con 9 a 54 huecos cuya ventana es un `ChestMenu`."""
        nueva = s.metodo(c, " newBlockEntity(") if c in s.clases else ""; usa = s.cuerpo(c, "useWithoutItem")
        # La que crea; si la crea desde su registro (`TIPO.get().create(...)`), la que busca al tocarlo.
        e = next((x for x in re.findall(r"\bnew\b.*// class (\S+)", nueva) + (re.findall(r"instanceof\s+#\d+\s+// class (\S+)", usa) if nueva else []) if x in s.clases), None)
        if not e or "openMenu:" not in usa: return None
        cuantos = re.search(r"(.*)\n.*ireturn", s.metodo(e, " getContainerSize(")); n = entero(cuantos[1]) if cuantos else None
        if n not in (9, 18, 27, 36, 45, 54) or "ChestMenu" not in s.metodo(e, " createMenu("): return None
        # La tapa: el contador de quien mira es una clase de dentro, con lo que suena al abrir y al cerrar.
        dentro = [k for k in s.clases if k.startswith(e + "$")]; toca = lambda f: next((x[0][0] for k in dentro if (x := s.sonidos(s.metodo(k, f" {f}(")))), "")
        tapa = [p for m in s.clases[e]["metodos"] if "setBlock:" in m for p in s.props(e, m, "Boolean") if p != "waterlogged"]
        return {"tipo": re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", re.sub("BlockEntity$|Entity$", "", e.rsplit("/", 1)[-1])).lower(), "huecos": n, "abierto": tapa[0] if tapa else "", "abre": toca("onOpen"), "cierra": toca("onClose"),
            "boca": any(re.search("Direction\\.(getUnitVec3i|getNormal):", m) for m in s.clases[e]["metodos"] if "playSound:" in m)}
