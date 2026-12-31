"""botin.py: de lo que un mod monta por código para el botín (`LootPool.lootPool().setRolls(…).when(…).add(…)`) al archivo JSON
del juego. Lo usa placas.py. Si algo no se conoce se lanza `NoSe`: mejor avisar que repartir de más o de menos."""
from papel import Cosa
class NoSe(Exception): pass

def es_botin(k): return "/storage/loot/" in k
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
def condicion(x):
    q, a, pasos = parte(x); q = q.split(".")[-1]
    if pasos: raise NoSe(q)
    if q == "randomChance": return {"type": "minecraft:random_chance", "chance": numero(a[0])}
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
    q, a, pasos = parte(x)
    if q != "LootPool.lootPool": raise NoSe(q)
    r = {"rolls": 1, "entries": []}
    for n, b in pasos:
        if n == "setRolls": r["rolls"] = numero(b[0])
        if n == "setBonusRolls": r["bonus_rolls"] = numero(b[0])
        if n in ("add", "with"): r["entries"].append(entrada(b[0], objeto, clave))
    if not r["entries"]: raise NoSe("grupo vacío")
    return con(r, pasos, ("setRolls", "setBonusRolls", "add", "with"))
