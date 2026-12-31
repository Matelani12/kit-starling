#!/usr/bin/env python3
"""objetos.py SALIDA MOD.jar RECURSOS: da a los objetos convertidos lo que el mod les pone por código.

`sunrise-port-pack` deja una espada como un «palo» con su dibujo. Aquí se leen los números de los materiales del mod
(`new ToolMaterial(...)`, `new ArmorMaterial(...)`) y de cada objeto, y se copia el objeto de diamante de Minecraft con
esos números: daño, velocidad, durabilidad, qué puede minar, defensa, con qué se repara. También comida, rareza, a prueba
de fuego y cuántos se apilan. Quita además los objetos falsos: dibujos sueltos que no son objetos del mod."""
import copy, json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from altas import metodos
from reconocer import entero
from papel import Cosa, Obj
from registro import Registro, con_librerias

out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); carry = out/"carry"
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
normal = leer(rec/"items.json")
objetos = {f"{p.parent.parent.parent.name}:{p.stem}": p for p in carry.glob("data/*/sunrise/item/*.json")}
if not objetos: print("objetos: ninguno propio"); sys.exit()
cortos = {i.split(":")[1]: i for i in objetos}

# --- El código, como una lista de fichas: textos, números, campos y llamadas -------------------------------------------
def fichas(m):
    f = []
    for l in m.split("\n"):
        if x := re.search(r"// String (\S+)$", l): f.append(("s", x[1]))
        elif x := re.search(r"// (?:float|double) (-?[\d.]+(?:E-?\d+)?)[fd]?$", l): f.append(("f", float(x[1])))
        elif x := re.search(r": [fd]const_(\d)$", l): f.append(("f", float(x[1])))
        elif x := re.search(r"// int (-?\d+)$", l): f.append(("n", int(x[1])))
        elif re.search(r"\binvoke|\bnew\b", l) and (x := re.search(r"// (?:Interface)?Method (?:(\S+)\.)?\"?([\w$<>]+)\"?:(\S+)$|// class (\S+)$", l)):
            f.append(("new", x[4]) if x[4] else ("m", x[1] or "", x[2], x[3]))
        elif x := re.search(r"(get|put)static\s+#\d+\s+// Field (?:(\S+)\.)?(\w+):(\S+)$", l): f.append(("c" if x[1] == "get" else "p", x[2] or "", x[3], x[4]))
        elif (n := entero(l)) is not None and re.search(r": (?:iconst|bipush|sipush)", l): f.append(("n", n))
    return f
codigo, valor = [], {}   # valor: (clase, campo) -> las fichas que lo crean
for clase, m in metodos(jar, rb"world/item/|TagKey|ResourceKey", "Item$Properties", True):
    f = [(*x[:1], x[1] or clase, *x[2:]) if x[0] in "cp" else x for x in fichas(m)]; codigo.append(f); desde = 0
    for i, x in enumerate(f):
        if x[0] == "p": valor.setdefault((x[1], x[2]), f[desde:i]); desde = i + 1
textos = {x[1] for f in codigo for x in f if x[0] == "s"}

def crea(f, clase):
    """Las fichas entre `new Clase` y su constructor."""
    fin = next((i for i, x in enumerate(f) if x[0] == "m" and x[1].endswith(clase) and x[2] == "<init>"), None)
    if fin is None: return None
    ini = next((i for i in range(fin, -1, -1) if f[i][0] == "new" and f[i][1].endswith(clase)), 0)
    return f[ini:fin]
def etiqueta(x, tipo, ns):
    """`#mod:cosa` de un campo TagKey, si esa etiqueta existe."""
    if x[1].startswith("net/minecraft/"): return "#minecraft:" + x[2].lower().replace("mineable_with_", "mineable/")
    s = next((y[1] for y in valor.get(x[1:3], []) if y[0] == "s"), x[2].lower()); s = s if ":" in s else f"{ns}:{s}"
    for a in (s, "c:" + s.split(":")[1]):
        if (carry/f"data/{a.split(':')[0]}/tags/{tipo}/{a.split(':')[1]}.json").is_file(): return "#" + a
def traduce_etiqueta(x, tipo, ns):   # lo mismo, de un valor ejecutado en papel
    if isinstance(x, Cosa) and x.que.startswith("#"): return x.que
    if isinstance(x, Cosa) and "." in x.que: return etiqueta(("c", *x.que.rsplit(".", 1), ""), tipo, ns)
    s = R.nombre(x)
    return next(("#" + a for a in (s, "c:" + s.split(":")[1]) if (carry/f"data/{a.split(':')[0]}/tags/{tipo}/{a.split(':')[1]}.json").is_file()), None) if s else None
def herramienta(x, ns):
    if x[1] == "@papel":
        o = papel[x[2]]; mina, dura, rapido, extra, encanta, repara = o.args
        return {"dura": dura, "encanta": encanta, "rapido": rapido, "extra": extra, "mina": traduce_etiqueta(mina, "block", ns), "repara": traduce_etiqueta(repara, "item", ns)} if dura else None
    if x[1].startswith("net/minecraft/"): return x[2].lower()   # un material de Minecraft
    f = crea(valor.get(x[1:3], []), "ToolMaterial")
    if not f: return None
    n, d = [y[1] for y in f if y[0] == "n"], [y[1] for y in f if y[0] == "f"]; t = [y for y in f if y[0] == "c" and y[3].endswith("TagKey;")]
    return {"dura": n[0], "encanta": n[-1], "rapido": d[0], "extra": d[1], "mina": etiqueta(t[0], "block", ns), "repara": etiqueta(t[-1], "item", ns)} if len(n) >= 2 and len(d) == 2 and t else None
def armadura(x, ns):
    if x[1] == "@papel":
        o = papel[x[2]]; dura, mapa, encanta, son, duro, firme, repara, traje = o.args; son = son.que.rsplit(".", 1)[-1] if isinstance(son, Cosa) else ""
        defensa = {k.que.rsplit(".", 1)[-1]: v for k, v in (getattr(mapa, "campos", {}).get("mapa") or {}).values() if isinstance(k, Cosa)}; s = R.nombre(traje)
        return {"dura": dura, "encanta": encanta, "defensa": defensa, "duro": duro, "firme": firme, "repara": traduce_etiqueta(repara, "item", ns),
                "traje": s if s and (carry/f"assets/{s.split(':')[0]}/equipment/{s.split(':')[1]}.json").is_file() else "minecraft:" + traje.que.rsplit(".", 1)[1].lower() if isinstance(traje, Cosa) and traje.que.startswith("net/minecraft/") else None,
                "sonido": "minecraft:item.armor.equip_" + son.lower().removeprefix("armor_equip_") if son.startswith("ARMOR_EQUIP_") else None} if defensa else None
    if x[1].startswith("net/minecraft/"): return x[2].lower()
    f = crea(valor.get(x[1:3], []), "ArmorMaterial")
    if not f: return None
    defensa, sueltos, i = {}, [], 0
    while i < len(f):
        if f[i][0] == "c" and "ArmorType" in f[i][3] and i + 1 < len(f) and f[i + 1][0] == "n": defensa[f[i][2]] = f[i + 1][1]; i += 1
        elif f[i][0] == "n": sueltos.append(f[i][1])
        i += 1
    if not defensa and len(sueltos) == 7: defensa = dict(zip(("BOOTS", "LEGGINGS", "CHESTPLATE", "HELMET", "BODY"), sueltos[1:6])); sueltos = [sueltos[0], sueltos[6]]   # makeDefense(...)
    d = [y[1] for y in f if y[0] == "f"]; t = [y for y in f if y[0] == "c" and y[3].endswith("TagKey;")]; a = [y for y in f if y[0] == "c" and y[3].endswith("ResourceKey;")]
    son = next((y[2] for y in f if y[0] == "c" and y[1].endswith("SoundEvents")), None)
    if len(sueltos) < 2 or len(d) != 2 or not defensa: return None
    traje = None
    if a:
        s = next((y[1] for y in valor.get(a[0][1:3], []) if y[0] == "s"), a[0][2].lower()); s = s if ":" in s else f"{ns}:{s}"
        if a[0][1].startswith("net/minecraft/"): traje = "minecraft:" + a[0][2].lower()
        elif (carry/f"assets/{s.split(':')[0]}/equipment/{s.split(':')[1]}.json").is_file(): traje = s
    return {"dura": sueltos[0], "encanta": sueltos[-1], "defensa": defensa, "duro": d[0], "firme": d[1], "repara": etiqueta(t[0], "item", ns) if t else None, "traje": traje,
            "sonido": "minecraft:item.armor.equip_" + son.lower().removeprefix("armor_equip_") if son and son.startswith("ARMOR_EQUIP_") else None}

DURA = {"HELMET": 11, "CHESTPLATE": 16, "LEGGINGS": 15, "BOOTS": 13, "BODY": 16}
TIPOS = ("sword", "pickaxe", "axe", "shovel", "hoe", "spear"); PIEZA = {"helmet": "HELMET", "chestplate": "CHESTPLATE", "leggings": "LEGGINGS", "boots": "BOOTS", "horse_armor": "BODY", "nautilus_armor": "BODY"}
red = lambda x: round(x, 4)
def poner(attr, tipo, cuanto):
    for a in attr:
        if a["type"] == tipo: a["amount"] = red(cuanto); return
    if cuanto: attr.append(dict(copy.deepcopy(attr[0]), type=tipo, amount=red(cuanto)))
def reparar(c, r):
    if r: c["minecraft:repairable"] = {"items": r}
    else: c["!minecraft:repairable"] = {}

def hacer(i, f):
    """(plantilla, componentes) de un objeto a partir de sus fichas."""
    ns, n = i.split(":"); c = {}; plantilla = None
    mat = next((x for x in f if x[0] == "c" and x[3].endswith("/ToolMaterial;")), None); arm = next((x for x in f if x[0] == "c" and x[3].endswith("/ArmorMaterial;")), None)
    llama = {x[2] for x in f if x[0] == "m"} | {x[1].rsplit("/", 1)[-1].lower().removesuffix("item") for x in f if x[0] == "m" and x[2] == "<init>"}
    tipo = next((t for t in TIPOS if t in llama), None) or next((t for t in TIPOS if n.endswith("_" + t) or n == t), None)
    pieza = next((x[2] for x in f if x[0] == "c" and x[3].endswith("/ArmorType;")), None); nombre = next((k for k in PIEZA if n.endswith(k)), None)
    if mat and tipo and (m := herramienta(mat, ns)):
        plantilla = f"minecraft:{'diamond' if isinstance(m, dict) else {'gold': 'golden', 'wood': 'wooden'}.get(m, m)}_{tipo}"
        if plantilla not in normal: return None
        d = [x[1] for x in f[f.index(mat):] if x[0] == "f"] if tipo == "spear" else [x[1] for x in f if x[0] == "f"]; v = copy.deepcopy(normal[plantilla]); extra = m["extra"] if isinstance(m, dict) else None
        if extra is None: extra = {"wooden": 0, "stone": 1, "iron": 2, "golden": 0, "copper": 1, "diamond": 3, "netherite": 4}.get(plantilla[10:].split("_")[0], 0)
        at = v["minecraft:attribute_modifiers"]
        if tipo == "spear" and len(d) >= 9:
            poner(at, "minecraft:attack_damage", extra); poner(at, "minecraft:attack_speed", 1 / d[0] - 4); k = v["minecraft:kinetic_weapon"]; tic = lambda x: int(x * 20)
            k |= {"damage_multiplier": red(d[1]), "delay_ticks": tic(d[2]), "dismount_conditions": {"max_duration_ticks": tic(d[3]), "min_speed": red(d[4])},
                  "knockback_conditions": {"max_duration_ticks": tic(d[5]), "min_speed": red(d[6])}, "damage_conditions": {"max_duration_ticks": tic(d[7]), "min_relative_speed": red(d[8])}}
            c |= {"minecraft:kinetic_weapon": k, "minecraft:attack_animation": {"type": "stab", "duration": tic(d[0])}, "minecraft:attribute_modifiers": at}
        elif len(d) >= 2: poner(at, "minecraft:attack_damage", d[0] + extra); poner(at, "minecraft:attack_speed", d[1]); c["minecraft:attribute_modifiers"] = at
        elif isinstance(m, dict): return None
        if isinstance(m, dict):
            c |= {"minecraft:max_damage": m["dura"], "minecraft:enchantable": {"value": max(1, m["encanta"])}}; reparar(c, m["repara"])
            if "minecraft:tool" in v and tipo != "sword":
                r = v["minecraft:tool"]["rules"]; r[0]["blocks"] = m["mina"] or r[0]["blocks"]; r[1]["speed"] = red(m["rapido"]); c["minecraft:tool"] = v["minecraft:tool"]
    elif arm and nombre and (m := armadura(arm, ns)):
        pieza = pieza or PIEZA[nombre]; plantilla = f"minecraft:{'diamond' if isinstance(m, dict) else {'gold': 'golden'}.get(m, m)}_{nombre}"
        if plantilla not in normal: return None
        if isinstance(m, dict):
            v = copy.deepcopy(normal[plantilla]); at = v["minecraft:attribute_modifiers"]; e = v["minecraft:equippable"]
            poner(at, "minecraft:armor", m["defensa"].get(pieza, 0)); poner(at, "minecraft:armor_toughness", m["duro"]); poner(at, "minecraft:knockback_resistance", m["firme"])
            if m["traje"]: e["asset_id"] = m["traje"]
            if m["sonido"]: e["equip_sound"] = m["sonido"]
            c |= {"minecraft:attribute_modifiers": at, "minecraft:equippable": e}
            if "minecraft:max_damage" in v: c |= {"minecraft:max_damage": m["dura"] * DURA[pieza], "minecraft:enchantable": {"value": max(1, m["encanta"])}}; reparar(c, m["repara"])
    # Lo suelto: rareza, fuego, durabilidad, montón y comida (escrita aquí o en un campo aparte).
    for k, x in enumerate(f):
        if x[0] != "m" or not x[1].endswith("Item$Properties"): continue
        antes = f[k - 1] if k else ("", None)
        if x[2] == "fireResistant": c["minecraft:damage_resistant"] = {"types": "#minecraft:is_fire"}
        elif x[2] == "rarity" and antes[0] == "c": c["minecraft:rarity"] = antes[2].lower()
        elif x[2] == "stacksTo" and antes[0] == "n": c["minecraft:max_stack_size"] = antes[1]
        elif x[2] == "durability" and antes[0] == "n" and antes[1] > 0 and not (mat or arm): c |= {"minecraft:max_damage": antes[1], "minecraft:damage": 0, "minecraft:max_stack_size": 1}
        elif x[2] == "enchantable" and antes[0] == "n" and antes[1] > 0: c["minecraft:enchantable"] = {"value": max(1, antes[1])}
        elif x[2] == "repairable" and antes[0] == "r" and antes[1]: c["minecraft:repairable"] = {"items": antes[1]}
        elif x[2] == "trimMaterial" and antes[0] == "r" and antes[1]: c["minecraft:provides_trim_material"] = antes[1]
        elif x[2] == "component" and antes[0] == "t": c["minecraft:tool"] = normal[antes[1]]["minecraft:tool"]
        elif x[2] == "food":
            g = f[:k]; q = next((y for y in reversed(g) if y[0] == "c" and y[3].endswith("/FoodProperties;")), None)
            if q and q[1].startswith("net/minecraft/"): 
                b = normal.get("minecraft:" + q[2].lower(), {}).get("minecraft:food")
                if b: c |= {"minecraft:food": b, "minecraft:consumable": {}}
                continue
            if q: g = valor.get(q[1:3], [])
            num = lambda que: next((g[j - 1][1] for j, y in enumerate(g) if y[0] == "m" and y[2] == que and g[j - 1][0] in "nf"), None); h, s = num("nutrition"), num("saturationModifier")
            if h: c |= {"minecraft:food": {"nutrition": h, "saturation": red(h * (s or 0) * 2)} | ({"can_always_eat": True} if any(y[0] == "m" and y[2] == "alwaysEdible" for y in g) else {}), "minecraft:consumable": {}}
    return (plantilla, c) if plantilla or c else None

hechos, sin = {}, []
for f in codigo:
    sitios = [k for k, x in enumerate(f) if x[0] == "s" and x[1].split(":")[-1] in cortos]
    for a, b in zip(sitios, sitios[1:] + [len(f)]):
        i = cortos[f[a][1].split(":")[-1]]; trozo = f[a + 1:b]; fin = next((k for k, x in enumerate(trozo) if x[0] == "p"), len(trozo))
        if i not in hechos and (h := hacer(i, trozo[:fin])): hechos[i] = h
# Lo que no está escrito al lado del objeto: se ejecuta en papel su alta (registro.py) y se leen las mismas fichas de lo que se pidió.
papel, R = [], None
def fichas_de(o):
    f = []
    def pon(x):
        if isinstance(x, bool): pass
        elif isinstance(x, float): f.append(("f", x))
        elif isinstance(x, int): f.append(("n", x))
        elif isinstance(x, Obj) and x.clase.endswith(("/ToolMaterial", "/ArmorMaterial")) and len(x.args) in (6, 8): papel.append(x); f.append(("c", "@papel", len(papel) - 1, x.clase + ";"))
        elif isinstance(x, Obj) and x.clase.endswith("FoodProperties"): f.extend(y for k, v in zip(("nutrition", "saturation"), x.args) for y in (("f" if isinstance(v, float) else "n", v), ("m", "", k, "")))
        elif isinstance(x, Obj) and (s := next((R.nombre(b[0]) for q in x.args if isinstance(q, Obj) for a, b in q.campos.get("pasos", []) if a == "setId"), None)): f.append(("r", s))
        elif isinstance(x, Cosa) and x.que == "etiqueta": f.append(("r", traduce_etiqueta(x, "item", "")))
        elif isinstance(x, Cosa) and x.que == "clave": f.append(("r", R.nombre(x)))
        elif isinstance(x, Cosa) and x.que.endswith("ShearsItem.createToolProperties"): f.append(("t", "minecraft:shears"))
        elif isinstance(x, Cosa) and re.fullmatch(r"[\w/$]+\.[A-Z][A-Z0-9_]*", x.que): c, n = x.que.rsplit(".", 1); f.append(("c", c, n, (c if c.endswith(("ToolMaterial", "ArmorType", "Rarity")) else "net/minecraft/world/item/ToolMaterial" if c.endswith("ToolMaterials") else "net/minecraft/x/ArmorMaterial" if c.endswith("ArmorMaterials") else "net/minecraft/x/FoodProperties" if c.endswith("/Foods") else c) + ";"))
    for p in o.args if isinstance(o, Obj) else ():
        for n, a in p.campos.get("pasos", []) if isinstance(p, Obj) else []:
            for x in a: pon(x)
            f.append(("m", "net/minecraft/world/item/Item$Properties", n, ""))
    return f
# Lo que el alta dice de comer y beber, leído de los pasos que apuntó el papel: vale se escriba como se escriba.
def vanilla(x, que):
    if isinstance(x, Cosa) and (m := re.fullmatch(r"net/minecraft/world/(?:%s)\.(\w+)" % que, x.que)): return "minecraft:" + m[1].lower()
def cual(x, que): return vanilla(x, que) or next((i for i, o in todos.items() if o is x and x is not None), None)
def efecto(e):
    if not isinstance(e, Obj) or not e.clase.endswith("/MobEffectInstance") or not (i := cual(e.args[0], "effect/MobEffects")): return None
    a = list(e.args[1:]); dura, nivel, ambiente, visible = (a + [0, 0, 0, 1][len(a):])[:4]; icono = a[4] if len(a) > 4 else visible
    return {"id": i, "duration": dura, "show_icon": bool(icono)} | ({"amplifier": nivel} if nivel else {}) | ({"ambient": True} if ambiente else {}) | ({} if visible else {"show_particles": False})
def al_acabar(e):
    k = e.clase.rsplit("/", 1)[-1] if isinstance(e, Obj) else ""; a = e.args if isinstance(e, Obj) else ()
    if isinstance(e, Obj) and e.clase.startswith("net/minecraft/"):
        if k == "ApplyStatusEffectsConsumeEffect":
            l = a[0].campos["lista"] if isinstance(a[0], Obj) and "lista" in a[0].campos else [a[0]]
            l = [efecto(x) for y in l for x in (y.args if isinstance(y, Cosa) and y.que.endswith(".of") else [y])]
            if l and None not in l: return {"type": "minecraft:apply_effects", "effects": l} | ({"probability": round(a[1], 4)} if len(a) > 1 and a[1] < 1 else {})
        if k == "ClearAllStatusEffectsConsumeEffect": return {"type": "minecraft:clear_all_effects"}
        if k == "RemoveStatusEffectsConsumeEffect" and (i := cual(a[0], "effect/MobEffects")): return {"type": "minecraft:remove_effects", "effects": i}
        if k == "TeleportRandomlyConsumeEffect": return {"type": "minecraft:teleport_randomly"} | ({"diameter": a[0]} if a else {})
BEBER = {"animation": "drink", "has_consume_particles": False, "sound": "minecraft:entity.generic.drink"}
def consumible(x, i):
    if isinstance(x, Cosa) and (m := re.search(r"/Consumables\.DEFAULT_(FOOD|DRINK)$", x.que)): return dict(BEBER) if m[1] == "DRINK" else {}
    if not (isinstance(x, Obj) and x.clase.endswith("Consumable$Builder")): sin_comer.setdefault(i, set()).add("cómo se consume"); return None
    c = dict(BEBER) if x.campos.get("de") == "drink" else {}; efectos = []
    for n, a in x.campos.get("pasos", []):
        if n == "consumeSeconds": c["consume_seconds"] = round(a[0], 4)
        elif n == "animation" and isinstance(a[0], Cosa): c["animation"] = a[0].que.rsplit(".", 1)[-1].lower()
        elif n == "hasConsumeParticles": c["has_consume_particles"] = bool(a[0])
        elif n == "onConsume" and (e := al_acabar(a[0])): efectos.append(e)
        else: sin_comer.setdefault(i, set()).add(a[0].clase.rsplit("/", 1)[-1] if n == "onConsume" and isinstance(a[0], Obj) else n)
    return c | ({"on_consume_effects": efectos} if efectos else {})
def devuelve_al_comer(clase):
    while clase in P:
        if any(n == "finishUsingItem" and "getCraftingRemainder" in (t or "") for (n, _), t in P[clase]["metodos"].items()): return True
        clase = P[clase]["madre"]
def comer(i, o):
    """(componentes, sobra al fabricar) de un objeto."""
    pasos = [y for p in (o.args if isinstance(o, Obj) else ()) if isinstance(p, Obj) for y in p.campos.get("pasos", [])]
    c, sobra = {}, None
    for n, a in pasos:
        if n == "food" and isinstance(a[0], Obj) and a[0].clase.endswith(("FoodProperties$Builder", "FoodProperties")):
            f = a[0]; q = dict((k, v) for k, v in f.campos.get("pasos", []))
            h, sat, siempre = (q.get("nutrition", [0])[0], q.get("saturationModifier", [0.0])[0], "alwaysEdible" in q) if f.clase.endswith("Builder") else (f.args + (0,))[:3]
            sat = sat * h * 2 if f.clase.endswith("Builder") else sat   # el registro directo ya trae la saturación hecha
            c["minecraft:food"] = {"nutrition": h, "saturation": red(sat)} | ({"can_always_eat": True} if siempre else {})
            x = consumible(a[1], i) if len(a) > 1 else {}
            if f.clase.endswith("Builder") and x == {}:   # 1.20: los efectos y el comer deprisa los dice la propia comida
                antes = [(efecto(b[0]), b[1]) for m, b in f.campos.get("pasos", []) if m == "effect" and len(b) == 2]
                if any(e is None for e, _ in antes): sin_comer.setdefault(i, set()).add("un efecto de la comida")
                l = [{"type": "minecraft:apply_effects", "effects": [e]} | ({"probability": round(p, 4)} if p < 1 else {}) for e, p in antes if e]
                x = ({"consume_seconds": 0.8} if "fast" in q else {}) | ({"on_consume_effects": l} if l else {})
            if x is not None: c["minecraft:consumable"] = x
        elif n == "component" and isinstance(a[0], Cosa) and a[0].que.endswith("DataComponents.CONSUMABLE") and (x := consumible(a[1], i)) is not None: c["minecraft:consumable"] = x
        elif n == "craftRemainder": sobra = cual(a[0], "item/Items")
        elif n == "usingConvertsTo" and (x := cual(a[0], "item/Items")): c["minecraft:use_remainder"] = {"id": x}
    if sobra and "minecraft:consumable" in c and devuelve_al_comer(o.clase): c["minecraft:use_remainder"] = {"id": sobra}
    # Combustible: un objeto del mod que guarda cuánto arde y lo contesta él.
    c |= combustible(o)
    return c, sobra
def combustible(o):
    if isinstance(o, Obj) and o.clase in P and any(n == "getBurnTime" for n, _ in P[o.clase]["metodos"]):
        t = [v for k, v in o.campos.items() if isinstance(v, int) and re.search("burn|fuel", k, re.I)]
        if len(t) == 1 and t[0] > 0: return {"minecraft:cooking_fuel": {"burn_time": t[0], "speed_multiplier": 1.0}}
    return {}
# Lo que el alta pone hecho con `.attributes(...)` y `.component(...)`: herramientas propias. O se entiende entero o no se pone.
def campo(x, clase):
    if isinstance(x, Cosa) and (m := re.search(r"/%s\.(\w+)$" % clase, x.que)): return m[1].lower()
def atributos(x):
    r = []
    for attr, m, hueco in x.args:
        t, s = campo(attr, "Attributes"), campo(hueco, "EquipmentSlotGroup")
        ident, cuanto, op = m.args
        ident = R.nombre(ident) or (lambda b: b and "minecraft:" + b.removesuffix("_id"))(campo(ident, "Item")); op = campo(op, "AttributeModifier\\$Operation")
        if not (t and s and ident and op and isinstance(cuanto, float)): return None
        r.append({"type": "minecraft:" + t, "amount": red(cuanto), "id": ident, "operation": op, "slot": s})
    return r
def bloques(x):
    if isinstance(x, Cosa) and x.que.endswith(".getOrThrow"): return traduce_etiqueta(x.args[-1], "block", "")
def herramienta_puesta(x):
    lista, rapido, dano, creativo = x.args
    lista = () if lista.que.endswith(".emptyList") else lista.args if lista.que.endswith("List.of") else None
    if lista is None or (len(lista) == 1 and isinstance(lista[0], list)): return None
    reglas = []
    for r in lista:
        n = r.que.rsplit(".", 1)[-1]; b = bloques(r.args[0])
        if not b or n not in ("deniesDrops", "minesAndDrops", "overrideSpeed"): return None
        reglas.append({"blocks": b} | ({"correct_for_drops": n == "minesAndDrops"} if n != "overrideSpeed" else {}) | ({"speed": float(f"{r.args[1]:.8g}")} if len(r.args) > 1 else {}))
    return {"rules": reglas} | ({"default_mining_speed": red(rapido)} if rapido != 1 else {}) | ({"damage_per_block": dano} if dano != 1 else {}) | ({} if creativo else {"can_destroy_blocks_in_creative": False})
def puestos(i, o):
    c = {}
    for n, a in [y for p in (o.args if isinstance(o, Obj) else ()) if isinstance(p, Obj) for y in p.campos.get("pasos", [])]:
        que = a[0].que.rsplit("/", 1)[-1] if n == "component" and a and isinstance(a[0], Cosa) else ""; x = a[1] if que else None; v = clave = None
        if n == "attributes": clave, v = "minecraft:attribute_modifiers", atributos(a[0]) if isinstance(a[0], Cosa) and a[0].que == "atributos" else None
        elif que == "DataComponents.TOOL" and isinstance(x, Obj) and x.clase.endswith("/Tool") and len(x.args) == 4: clave, v = "minecraft:tool", herramienta_puesta(x)
        elif que == "DataComponents.TOOL": continue   # el de las tijeras se lee aparte
        elif que == "DataComponents.WEAPON":
            clave = "minecraft:weapon"
            if isinstance(x, Obj) and x.args: v = ({"item_damage_per_attack": x.args[0]} if x.args[0] != 1 else {}) | ({"disable_blocking_for_seconds": red(x.args[1])} if len(x.args) > 1 and x.args[1] else {})
        elif n == "repairable" and (e := traduce_etiqueta(a[0], "item", "")): clave, v = "minecraft:repairable", {"items": e}
        elif n == "repairable": clave = "minecraft:repairable"
        elif n in ("durability", "enchantable") and not (a and isinstance(a[0], int) and a[0] > 0): clave = "minecraft:max_damage" if n == "durability" else "minecraft:enchantable"
        else: continue
        if v is None: sin_puesto.setdefault(i, set()).add(clave)
        else: c[clave] = v
    return c
P, B, propias = con_librerias(jar); R = Registro(P, B); R.normal = normal; sobras, sin_comer, sin_puesto = {}, {}, {}
todos = R.todo(propias)
for i, o in todos.items():
    if i not in objetos: continue
    v = hechos.get(i, (None, {}))
    if h := hacer(i, fichas_de(o)): v = hechos[i] = h[0] or v[0], v[1] | h[1]
    if p := puestos(i, o): v = hechos[i] = v[0], v[1] | p
    c, sobra = comer(i, o)
    if sobra: sobras[i] = sobra
    if c: hechos[i] = v[0], v[1] | c
# El objeto de un bloque no tiene ficha propia: lo que arde se apunta en la del bloque.
for i, o in todos.items():
    p = carry/f"data/{i.split(':')[0]}/sunrise/block/{i.split(':')[-1]}.json"
    if i not in objetos and (c := combustible(o)) and p.is_file():
        d = leer(p); d["components"] = d.get("components", {}) | c; p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
nombres = {k for p in carry.glob("assets/*/lang/*.json") for k in leer(p)}
usados = set(re.findall(r'"([\w.-]+:[\w/.-]+)"', "".join(p.read_text(encoding="utf-8") for k in ("recipe", "loot_table", "tags", "villager_trade") for p in carry.glob(f"data/*/{k}/**/*.json"))))
falsos = [i for i in objetos if f"item.{i.replace(':', '.')}" not in nombres and f"block.{i.replace(':', '.')}" not in nombres and i.split(":")[1] not in textos and i not in textos and i not in usados]
for i in falsos: objetos.pop(i).unlink()
for i, p in objetos.items():
    d = leer(p)
    if i in hechos:
        t, c = hechos[i]; d["template"] = t or d["template"]; viejo = d.get("components", {})
        if "minecraft:max_stack_size" in c: d["max_stack_size"] = c.pop("minecraft:max_stack_size")
        if "minecraft:rarity" in c: d["rarity"] = c.pop("minecraft:rarity")
        if d["components"] if "components" in d else c: d["components"] = viejo | c
        if t: d.pop("max_stack_size", None)
        p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
    if i in sobras: p.write_text(json.dumps(d | {"crafting_remainder": sobras[i]}, indent=1) + "\n", encoding="utf-8")
    n = i.split(":")[1]
    if d["template"] == "minecraft:stick" and (any(n.endswith("_" + t) for t in TIPOS) or any(n.endswith("_" + t) for t in PIEZA)): sin.append(i)
(out/"objetos.json").write_text(json.dumps({"hechos": len(hechos), "falsos": len(falsos), "sin": sorted(sin), "sin_puesto": {i: sorted(v) for i, v in sorted(sin_puesto.items()) if i in objetos}, "comida": sum("minecraft:food" in (leer(p).get("components") or {}) for p in objetos.values()), "sin_comer": {i: sorted(v) for i, v in sorted(sin_comer.items())}}))
print(f"objetos: {len(objetos)}; con sus números {sum(1 for t, _ in hechos.values() if t)}; con algún dato más {sum(1 for t, _ in hechos.values() if not t)}; falsos quitados {len(falsos)}; herramientas sin números {len(sin)}: {sin[:5]}")
