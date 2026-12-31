"""registro.py: ejecuta en papel el alta de los objetos y bloques de un mod y apunta con qué propiedades se crea cada uno.

Para mods que no escriben los números al lado de cada objeto: los sacan de su configuración (se usan los valores por defecto), de
una clase de ayuda o de una librería que llevan dentro del jar."""
import io, pathlib, re, tempfile, zipfile
from papel import Alto, Cosa, Obj, Papel, arranques, desmontar, tipos

def con_librerias(jar):
    """Las clases del mod y las de las librerías que lleva dentro y usa de verdad."""
    P = desmontar(jar); B = arranques(jar, P); propias = set(P); usadas = set(re.findall(r"\b((?:[a-z_][\w]*/)+[A-Z][\w$]*)", "".join(t for k in P.values() for t in k["metodos"].values())))
    with zipfile.ZipFile(jar) as z, tempfile.TemporaryDirectory() as tmp:
        for x in z.namelist():
            if not re.match(r"META-INF/(jars|jarjar)/.*\.jar$", x): continue
            d = z.read(x); clases = {c[:-6] for c in zipfile.ZipFile(io.BytesIO(d)).namelist() if c.endswith(".class")}
            if not clases & usadas or any(c.startswith("net/fabricmc/") for c in clases): continue
            f = pathlib.Path(tmp)/"lib.jar"; f.write_bytes(d); q = desmontar(f); B |= arranques(f, q); P = q | P
    return P, B, propias

ES = lambda x: isinstance(x, Cosa) and x.que == "lambda" and x.args and x.args[0]
FALLOS = (Alto, RecursionError, IndexError, KeyError, TypeError, AttributeError, ValueError)
class Registro(Papel):
    def __init__(s, P, B): super().__init__(P, s.contesta); s.boots, s.altas, s.hace = B, {}, {}
    def raro(s, op, com, num, p, v, c):
        if op == "invokedynamic":
            m = re.match(r"InvokeDynamic #(\d+):([\w$]+):(\S+)", com); a = s.boots.get(c, {}).get(int(m[1]), []); x = tuple([p.pop() for _ in tipos(m[3])][::-1])
            if m[2] == "makeConcatWithConstants":
                t, k = a[0] if a else "", iter(x); p.append(re.sub("\x01|\\\\u0001", lambda _: str(next(k, "")), t)); return None
            b = next((q for y in a if (q := re.match(r"(REF_\w+) ([\w/$]+)\.\"?([\w$<>]+)\"?:(\S+)", y))), None)
            p.append(Cosa("lambda", (b.groups() if b else None, x))); return None
        return NotImplemented
    def lam(s, f, *args):
        (ref, c, n, d), fijos = f.args; x = (*fijos, *args)
        if ref == "REF_newInvokeSpecial": o = Obj(c); s.llama(c, "<init>", d, o, x); return o
        if ref == "REF_invokeStatic": return s.llama(c, n, d, None, x)
        return s.llama(x[0].clase if isinstance(x[0], Obj) else c, n, d, x[0], x[1:])
    MATERIAL = ("incorrectBlocksForDrops", "durability", "speed", "attackDamageBonus", "enchantmentValue", "repairItems")
    normal = {}   # los objetos de Minecraft, para saber cuánto vale cada material suyo
    def material(s, x):
        if isinstance(x, Obj) and len(x.args) == 6: return x.args
        if not (isinstance(x, Cosa) and (q := re.fullmatch(r"net/minecraft/world/item/ToolMaterial\.([A-Z]+)", x.que))): return None
        t = "minecraft:" + {"WOOD": "wooden", "GOLD": "golden"}.get(q[1], q[1].lower()); e, p = s.normal.get(t + "_sword"), s.normal.get(t + "_pickaxe")
        if not (e and p): return None   # la espada pega 3 más lo que suma su material
        r = p["minecraft:tool"]["rules"]; d = next(float(m["amount"]) for m in e["minecraft:attribute_modifiers"] if m["type"] == "minecraft:attack_damage")
        return (Cosa(r[0]["blocks"]), e["minecraft:max_damage"], float(r[1]["speed"]), d - 3.0, e["minecraft:enchantable"]["value"], Cosa(e["minecraft:repairable"]["items"]))
    def quien_hace(s, c):
        """Quien cumple una interfaz del mod (su configuración): el que se puede crear sin nada y no depende de otra librería."""
        if c not in s.hace:
            s.hace[c] = None
            for k in s.clases:
                if c in s.clases[k]["trae"] and ("<init>", "()V") in s.clases[k]["metodos"] and s.clases[k]["madre"] in ("", "java/lang/Object"):
                    try: s.hace[c] = s.crear(k, "()V"); break
                    except FALLOS: continue
        return s.hace[c]
    def contesta(s, _, k, n, d, yo, a):
        u = k.rsplit("/", 1)[-1]
        if yo is not None and ES(yo) and n != "<init>" and not d.startswith("()Ljava/util/function"): return s.lam(yo, *a)
        if u == "Item$Properties":
            if n == "<init>": yo.campos["pasos"] = []; return None
            if isinstance(yo, Obj): yo.campos.setdefault("pasos", []).append((n, a)); return yo
        # Los constructores de comida y de «consumible» apuntan sus pasos igual, para saber qué se come y con qué efectos.
        if u.endswith(("FoodProperties$Builder", "Consumable$Builder")):
            if n == "<init>": yo.campos["pasos"] = []; return None
            if n == "build": return yo
            if isinstance(yo, Obj): yo.campos.setdefault("pasos", []).append((n, a)); return yo
        if u == "Consumables" and n.startswith("default") and not a: o = Obj("net/minecraft/world/item/component/Consumable$Builder"); o.campos.update(pasos=[], de=n[7:].lower()); return o
        if n == "<init>" and u in ("Enum",): yo.args = a; return None
        if k in s.clases and isinstance(yo, Cosa) and (o := s.quien_hace(k)): return s.llama(o.clase, n, d, o, a)
        if isinstance(yo, Obj) and n in ("ordinal", "name", "toString") and len(yo.args) >= 2 and isinstance(yo.args[1], int): return yo.args[1] if n == "ordinal" else yo.args[0]
        # Los números de un material, lo diga un `new ToolMaterial(...)` del mod o uno de Minecraft.
        if u == "ToolMaterial" and n in s.MATERIAL and not a and (m := s.material(yo)): return m[s.MATERIAL.index(n)]
        # El constructor de atributos devuelve lo que se le va sumando.
        if u == "ItemAttributeModifiers" and n == "builder": return Cosa("atributos")
        if u == "ItemAttributeModifiers$Builder" and isinstance(yo, Cosa) and yo.que == "atributos":
            if n == "add": return Cosa("atributos", (*yo.args, a))
            if n == "build": return yo
        if n == "clone" and isinstance(yo, list): return list(yo)
        if k == "java/lang/String" and isinstance(yo, str):
            if n in ("toLowerCase", "toUpperCase"): return yo.lower() if n[2] == "L" else yo.upper()
            if n == "equals": return int(yo == a[0])
        if n in ("valueOf", "intValue", "floatValue", "doubleValue", "booleanValue") and k.startswith("java/lang/"): return a[0] if a else yo
        # Mapas, listas y cómo se recorren: hay mods que dan de alta sus cosas en un bucle.
        if n == "<init>" and u in ("EnumMap", "HashMap", "LinkedHashMap", "TreeMap", "ConcurrentHashMap"): yo.campos["mapa"] = {}; return None
        if n == "<init>" and u in ("ArrayList", "LinkedList", "HashSet", "LinkedHashSet", "ArrayDeque", "ConcurrentLinkedQueue", "CopyOnWriteArrayList"):
            yo.campos["lista"] = list(a[0].campos["lista"]) if a and isinstance(a[0], Obj) and "lista" in a[0].campos else []; return None
        if isinstance(yo, Obj) and "mapa" in yo.campos:
            m = yo.campos["mapa"]; q = repr(a[0]) if a else ""
            if n in ("put", "putIfAbsent"): va = m[q][1] if q in m else None; m[q] = a if n == "put" or va is None else m[q]; return va
            if n in ("get", "getOrDefault"): return m[q][1] if q in m else a[1] if len(a) > 1 else None
            if n == "containsKey": return int(q in m)
            if n in ("size", "isEmpty"): return len(m) if n == "size" else int(not m)
            if n in ("entrySet", "keySet", "values"): o = Obj("List"); o.campos["lista"] = [Cosa("par", x) if n[0] == "e" else x[n[0] == "v"] for x in m.values()]; return o
            if n == "forEach": [s.lam(a[0], *x) for x in list(m.values()) if ES(a[0])]; return None
        if isinstance(yo, Obj) and "lista" in yo.campos:
            l = yo.campos["lista"]
            if n in ("add", "offer", "addLast") and len(a) == 1:
                if "Set" in yo.clase and any(x is a[0] or x == a[0] for x in l): return 0
                l.append(a[0]); return 1
            if n == "contains": return int(any(x is a[0] or x == a[0] for x in l))
            if n in ("size", "isEmpty"): return len(l) if n == "size" else int(not l)
            if n == "get": return l[a[0]]
            if n == "iterator": o = Obj("Iterator"); o.campos["quedan"] = list(l); return o
            if n == "forEach": [s.lam(a[0], x) for x in list(l) if ES(a[0])]; return None
        if isinstance(yo, Obj) and "quedan" in yo.campos: return int(bool(yo.campos["quedan"])) if n == "hasNext" else yo.campos["quedan"].pop(0) if n == "next" else None
        if n == "<init>" and u in ("AbstractMap$SimpleEntry", "AbstractMap$SimpleImmutableEntry"): yo.args = a; return None
        if n in ("getKey", "getValue") and isinstance(yo, (Obj, Cosa)) and len(yo.args) == 2: return yo.args[n == "getValue"]
        if n == "makeDefense" and len(a) == 5: o = Obj("Map"); o.campos["mapa"] = {x: (Cosa("ArmorType." + x), y) for x, y in zip(("BOOTS", "LEGGINGS", "CHESTPLATE", "HELMET", "BODY"), a)}; return o
        if n in ("of", "ofEntries", "copyOf", "entry") and u in ("Map", "ImmutableMap"):
            if n == "copyOf": return a[0]
            if n == "entry": return Cosa("par", a)
            o = Obj("Map"); a = [y for x in a[0] or () if isinstance(x, Cosa) for y in x.args] if n == "ofEntries" else a; o.campos["mapa"] = {repr(x): (x, y) for x, y in zip(a[::2], a[1::2])}; return o
        if u == "Util" and n == "make" and len(a) == 2 and ES(a[1]): s.lam(a[1], a[0]); return a[0]
        if u in ("Identifier", "ResourceLocation"):
            if n == "<init>" and isinstance(yo, Obj):   # 1.20: `new ResourceLocation(mod, nombre)` o ("mod:nombre")
                yo.args = (f"{a[0]}:{a[1]}" if len(a) == 2 else a[0] if ":" in str(a[0]) else f"minecraft:{a[0]}",); return None
            if n in ("fromNamespaceAndPath", "tryBuild"): return Cosa("id", (f"{a[0]}:{a[1]}",))
            if n in ("withDefaultNamespace",): return Cosa("id", (f"minecraft:{a[0]}",))
            if n in ("parse", "tryParse"): return Cosa("id", (a[0] if ":" in str(a[0]) else f"minecraft:{a[0]}",))
        if u == "ResourceKey" and n in ("create", "createRegistryKey"): return Cosa("clave", a[-1:])
        if u == "BlockItemId":   # el nombre de un bloque y el de su objeto, juntos
            if n == "<init>" and isinstance(yo, Obj) and len(a) == 2: yo.args = a; return None
            if n == "create" and 1 <= len(a) <= 2: o = Obj(k); o.args = (a[0], a[-1]); return o
            if n in ("block", "item") and isinstance(yo, Obj) and len(yo.args) == 2: return Cosa("clave", (yo.args[n == "item"],))
        if u == "ResourceKey" and n in ("identifier", "location") and isinstance(yo, Cosa) and yo.que == "clave": return yo.args[0]
        if n == "equals" and len(a) == 1 and s.nombre(yo) and s.nombre(a[0]): return int(yo.que == getattr(a[0], "que", "") and s.nombre(yo) == s.nombre(a[0]))   # dos claves o dos ids
        if u == "TagKey" and n == "create": return Cosa("etiqueta", a[-1:])
        if u == "Registry" and n in ("register", "registerForHolder") and len(a) == 3:
            if i := s.nombre(a[1]): s.altas[i] = a[2]
            return a[2]
        return NotImplemented
    def nombre(s, x):
        while isinstance(x, Cosa) and x.que in ("id", "clave", "etiqueta") and x.args: x = x.args[0]
        if isinstance(x, Obj) and x.clase.endswith(("/Identifier", "/ResourceLocation")): x = x.args[0] if x.args else None
        return x if isinstance(x, str) else None
    def prueba(s, f, *x):
        s.pasos = 0
        try: return f(*x)
        except FALLOS as y: s.fallos = getattr(s, "fallos", []) + [(x[0], repr(y)[:120])]
    def todo(s, propias):
        for c in propias:
            if ("<clinit>", "()V") in s.clases[c]["metodos"] and ("Item$Properties" in (s.clases[c]["metodos"][("<clinit>", "()V")] or "") or any(re.search(r"/(Item|Block);$", t) or s.es(t[1:-1], "Item") for t in s.clases[c]["campos"].values())):   # los campos pueden ser «Supplier<Item>»
                s.prueba(s.fijo, c, next(iter(s.clases[c]["campos"])), "?")
        for c in propias:   # los que recorren una lista para dar de alta: `for (… : FURNACES.entrySet()) registerFurnace(…)`
            for (n, d), t in s.clases[c]["metodos"].items():
                if d == "()V" and n != "<clinit>" and (n, d) in s.clases[c]["fijos"] and t and "java/util/Iterator.next" in t: s.prueba(s.llama, c, n, d, None, ())
        return s.altas
