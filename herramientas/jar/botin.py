"""botin.py: de lo que un mod monta por código para el botín (`LootPool.lootPool().setRolls(…).when(…).add(…)`) al archivo JSON
del juego. Lo usa placas.py. Si algo no se conoce se lanza `NoSe`: mejor avisar que repartir de más o de menos."""
import re
from papel import Cosa
class NoSe(Exception): pass

def es_botin(k): return "/storage/loot/" in k or "/advancements/predicates/" in k or "/advancements/criterion/" in k
def monta(k, n, d, yo, a):
    """Un paso del montaje. Lo que se le va diciendo a un mismo montador se guarda en él, aunque el mod no use lo que devuelve."""
    if yo is None: return Cosa("botin." + k.rsplit("/", 1)[-1] + "." + n, tuple(a))
    if n != "build" and isinstance(yo, Cosa) and yo.que.startswith("botin."): yo.args = (*yo.args, Cosa("paso." + n, tuple(a)))
    return yo if d.endswith(";") else None

def parte(x):   # (cómo empieza, con qué, pasos)
    if not isinstance(x, Cosa) or not x.que.startswith("botin."): raise NoSe(repr(x)[:80])
    return x.que[6:], [y for y in x.args if not (isinstance(y, Cosa) and y.que.startswith("paso."))], [(y.que[5:], y.args) for y in x.args if isinstance(y, Cosa) and y.que.startswith("paso.")]
def numero(x):
    if isinstance(x, (int, float)): return x
    q, a, pasos = parte(x); q = q.split(".")[-1]
    if pasos: raise NoSe(q)
    if q in ("exactly", "constant") and len(a) == 1: return numero(a[0])
    if q == "between" and len(a) == 2: return numero(a[0]) if a[0] == a[1] and isinstance(a[0], int) else {"type": "minecraft:uniform", "min": numero(a[0]), "max": numero(a[1])}
    if q == "binomial" and len(a) == 2: return {"type": "minecraft:binomial", "n": numero(a[0]), "p": numero(a[1])}
    raise NoSe(q)
OBJETO, NOMBRE = [None], [None]   # quién dice el id de un objeto o bloque, y el de una clave o etiqueta (los pone grupo)
def campo(x):
    if isinstance(x, Cosa): return x.args[0] if x.que.endswith("Property.create") else x.que.rsplit(".", 1)[-1].lower()
    raise NoSe(repr(x)[:80])
def etiqueta(x):
    if isinstance(x, Cosa) and x.que == "etiqueta" and (s := NOMBRE[0](x)): return "#" + s
    if isinstance(x, Cosa) and (q := re.search(r"/(?:Item|Block)Tags\.(\w+)$", x.que)): return "#minecraft:" + q[1].lower()
    raise NoSe(f"etiqueta {x!r}"[:80])
def estado(x):
    q, a, pasos = parte(x)
    if not q.endswith(".properties") or any(n != "hasProperty" or len(b) != 2 for n, b in pasos): raise NoSe(q)
    return {campo(b[0]): str(b[1]).lower() for _, b in pasos}
def pila(x):   # «con qué en la mano»
    q, a, pasos = parte(x)
    if not q.endswith(".item") or len(pasos) != 1 or pasos[0][0] != "of": raise NoSe(f"objeto: {[n for n, _ in pasos]}")
    return {"items": etiqueta(pasos[0][1][-1])}
def criatura(x):
    q, a, pasos = parte(x); r = {}
    if not q.endswith(".entity"): raise NoSe(q)
    for n, b in pasos:
        qq, _, pp = parte(b[0])
        if n == "equipment" and qq.endswith(".equipment") and pp and all(m == "mainhand" for m, _ in pp): r["minecraft:equipment"] = {m: pila(c[0]) for m, c in pp}
        elif n == "flags" and qq.endswith(".flags") and pp and all(m == "setOnFire" for m, _ in pp): r["minecraft:flags"] = {"is_on_fire": bool(pp[0][1][0])}
        else: raise NoSe(f"criatura: {n}")
    return r
def condicion(x):
    q, a, pasos = parte(x); c = base(q.split(".")[-1], a)
    for n, b in pasos:   # `.and(…)`, `.or(…)` y `.invert()` sobre la condición ya hecha
        if n in ("and", "or") and len(b) == 1: c = {"type": f"minecraft:{'all' if n == 'and' else 'any'}_of", "terms": [c, condicion(b[0])]}
        elif n == "invert" and not b: c = {"type": "minecraft:inverted", "term": c}
        else: raise NoSe(n)
    return c
def base(q, a):
    if q == "toolMatches" and len(a) == 1: return {"type": "minecraft:match_tool", "predicate": pila(a[0])}
    if q == "blockMatches" and len(a) == 3 and (b := OBJETO[0](a[1])): return {"type": "minecraft:match_block", "blocks": b, "state": estado(a[2])}
    if q == "hasProperties" and len(a) == 2: return {"type": "minecraft:entity_properties", "entity": campo(a[0]), "predicate": criatura(a[1])}
    if q == "randomChanceAndLootingBoost" and len(a) == 3:
        v, m = round(numero(a[1]), 6), round(numero(a[2]), 6)
        return {"type": "minecraft:random_chance_with_enchanted_bonus", "enchantment": "minecraft:looting", "unenchanted_chance": v, "enchanted_chance": {"type": "minecraft:linear", "base": round(v + m, 6), "per_level_above_first": m}}
    if q == "randomChance": return {"type": "minecraft:random_chance", "chance": round(numero(a[0]), 6)}
    if q in ("killedByPlayer", "survivesExplosion"): return {"type": {"k": "minecraft:killed_by_player", "s": "minecraft:survives_explosion"}[q[0]]}
    raise NoSe(q)
def arreglo(x):
    q, a, pasos = parte(x); q = q.split(".")[-1]
    if q == "setCount" and len(a) in (1, 2) and not (len(a) == 2 and a[1]): r = {"type": "minecraft:set_count", "count": numero(a[0])}
    elif q == "explosionDecay": r = {"type": "minecraft:explosion_decay"}
    else: raise NoSe(q)
    return con(r, pasos, ())
def con(r, pasos, propios):
    """Las condiciones (`when`) y los arreglos (`apply`), que valen para un grupo, un objeto o un arreglo."""
    cs, fs = [], []
    for n, a in pasos:
        if n in ("when", "conditionally") and len(a) == 1: cs.append(condicion(a[0]))
        elif n == "apply" and len(a) == 1: fs.append(arreglo(a[0]))
        elif n not in propios: raise NoSe(n)
    if cs: r["condition"] = cs[0] if len(cs) == 1 else {"type": "minecraft:all_of", "terms": cs}
    if fs: r["modifier"] = fs[0] if len(fs) == 1 else fs
    return r
def entrada(x, objeto, clave):
    q, a, pasos = parte(x)
    if q == "LootItem.lootTableItem": r = {"type": "minecraft:item", "name": objeto(a[0])}
    elif q == "EmptyLootItem.emptyItem": r = {"type": "minecraft:empty"}
    elif q == "NestedLootTable.lootTableReference": r = {"type": "minecraft:loot_table", "value": clave(a[0])}
    else: raise NoSe(q)
    if None in r.values(): raise NoSe(f"{q} {a}"[:200])
    for n, b in pasos:
        if n == "setWeight": r["weight"] = b[0]
        if n == "setQuality": r["quality"] = b[0]
    return con(r, pasos, ("setWeight", "setQuality"))
def grupo(x, objeto, clave):
    """Un `LootPool` entero. `objeto` y `clave` dan el id de un objeto y de una tabla, o None."""
    OBJETO[0], NOMBRE[0] = objeto, clave
    q, a, pasos = parte(x)
    if q != "LootPool.lootPool": raise NoSe(q)
    r = {"rolls": 1, "entries": []}
    for n, b in pasos:
        if n == "setRolls": r["rolls"] = numero(b[0])
        if n == "setBonusRolls": r["bonus_rolls"] = numero(b[0])
        if n in ("add", "with"): r["entries"].append(entrada(b[0], objeto, clave))
    if not r["entries"]: raise NoSe("grupo vacío")
    return con(r, pasos, ("setRolls", "setBonusRolls", "add", "with"))
