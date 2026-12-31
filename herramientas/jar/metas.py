"""metas.py: los objetivos (`registerGoals`) de una criatura que va sobre una plantilla que no es la suya. Se ejecuta el método en
papel y cada objetivo conocido pasa a un `GoalSpec` (comportamientos/metas.rs); lo propio del mod solo se nombra."""
import re
from papel import Cosa, Obj

LANA = {"Slime": ("slime", "magma_cube"), "Zombie": ("zombie", "husk", "drowned", "zombie_villager", "zombified_piglin"), "Spider": ("spider", "cave_spider"), "AbstractFish": ("cod", "salmon", "tropical_fish", "pufferfish")}   # clase → especies de Minecraft
GENERICAS = {"Entity", "LivingEntity", "Mob", "PathfinderMob", "Monster", "Animal", "AgeableMob", "WaterAnimal", "AbstractSkeleton", "TamableAnimal", "Raider"}
def corto(x): return x.rsplit("/", 1)[-1]
def serpiente(x): return re.sub(r"(?<!^)(?=[A-Z])", "_", x).lower()
def texto(x): return x.que if isinstance(x, Cosa) else ""

def contesta(lector, k, n, d, yo, a):
    """Lo que hace falta de Minecraft para correr `registerGoals`; NotImplemented si no es de aquí."""
    if n in ("goalSelector", "targetSelector"): return Cosa(n)
    if n == "addGoal" and texto(yo) in ("goalSelector", "targetSelector") and len(a) == 2:
        lector.puestas.append((texto(yo), int(a[0]), a[1])); return None
    if n == "getAttributeValue" and a and texto(a[0]) == "Attributes.MOVEMENT_SPEED": return lector.velocidad
    if n == "setAlertOthers" and isinstance(yo, Obj): yo.campos["alerta"] = True; return yo
    if corto(k) == "Ingredient" and n == "of": return Cosa("ingrediente", tuple(a[0] if len(a) == 1 and isinstance(a[0], list) else a))
    if n == "<init>" and isinstance(yo, Obj) and k.endswith("Goal"): yo.args, yo.campos["desc"] = a, d; return None
    return NotImplemented

def lee(lector, llama, P, c, vida, velocidad, especies, avisos, quien):
    lector.puestas, lector.velocidad = [], velocidad
    llama(c, "registerGoals", "()V", Obj(c))
    puestas, lector.puestas = lector.puestas, []
    sale = {"vida": vida, "metas": [], "caza": [], "huida": [], "crias": [], "propias": []}

    def falta(t): avisos.add(f"{quien}: {t}")
    def de_clase(x):
        """"jugador", la lista de especies, o None si no se puede nombrar."""
        k = texto(x).removeprefix("class ")
        if not texto(x).startswith("class "): return None
        if corto(k) == "Player": return "jugador"
        if k in P: return sorted(i for q, i in especies if _hija(P, q, k)) or None
        if corto(k) in GENERICAS or not k.startswith("net/minecraft/"): return None
        return [f"minecraft:{e}" for e in LANA.get(corto(k), (serpiente(corto(k)),))]
    def solo_crias(f):
        if texto(f).startswith("net/minecraft/") and texto(f).endswith("Turtle.BABY_ON_LAND_SELECTOR"): return True
        if texto(f) != "lambda" or not f.args[0]: return False
        _, k, n, d = f.args[0]; t = P.get(k, {}).get("metodos", {}).get((n, d), "")
        return re.findall(r"invoke\w+ .*// \w*Method [\w/$\"]*?\.?(\w+):", t) == ["isBaby"] and "if" not in t
    def herido(clase):
        """El `shouldPanic` propio: la fracción de vida por debajo de la cual huye de quien le pega; None si es otra cosa."""
        for (n, d), t in P[clase]["metodos"].items():
            if n == "shouldPanic" and t:
                llamadas = set(re.findall(r"// Method (?:[\w/$]+\.)?(\w+):", t))
                m = re.findall(r"// double ([\d.]+)d\n\s*\d+: dmul", t)
                return float(m[0]) if len(m) == 1 and llamadas == {"isFreezing", "isOnFire", "getHealth", "getMaxHealth", "getLastHurtByMob"} else False

    for sel, prio, g in puestas:
        if not isinstance(g, Obj): falta("un objetivo que no se ha podido leer"); continue
        k, propia = g.clase, None
        while k in P: propia = propia or k; k = P[k]["madre"]
        que, a, desc = corto(k), list(g.args), g.campos.get("desc", "")
        if propia: sale["propias"].append(corto(propia))
        nums = [x for x in a[1:] if isinstance(x, (int, float))]
        meta = None
        if que == "MeleeAttackGoal" and len(nums) == 2: meta = ("Golpe", float(nums[0]), bool(nums[1]))
        elif que == "PanicGoal" and nums:
            f = herido(propia) if propia else None
            if f: sale["huida"] = [prio, f, float(nums[0])]; continue
            if f is False: falta(f"{corto(propia)}: su `shouldPanic` no se entiende; no se pone"); continue
            meta = ("Panico", float(nums[0]))
        elif que == "AvoidEntityGoal" and len(nums) == 3 and (q := de_clase(a[1])): meta = ("Evita", [] if q == "jugador" else q, *map(float, nums))
        elif que == "TemptGoal" and len(a) == 4 and texto(a[2]) == "ingrediente":
            cosas = [re.fullmatch(r"net/minecraft/world/item/Items\.(\w+)", texto(x)) for x in a[2].args]
            if cosas and all(cosas): meta = ("Atrae", float(a[1]), [f"minecraft:{m[1].lower()}" for m in cosas], bool(a[3]))
        elif que == "RandomStrollGoal" and nums: meta = ("Paseo", float(nums[0]), int(nums[1]) if len(nums) > 1 else 120, None, False)
        elif que == "WaterAvoidingRandomStrollGoal" and nums: meta = ("Paseo", float(nums[0]), 120, float(nums[1]) if len(nums) > 1 else 0.001, False)
        elif que == "RandomSwimmingGoal" and len(nums) == 2: meta = ("Paseo", float(nums[0]), int(nums[1]), None, True)
        elif que == "LookAtPlayerGoal" and len(a) >= 3 and de_clase(a[1]) == "jugador": meta = ("Mira", float(a[2]), float(a[3]) if len(a) > 3 else 0.02)
        elif que == "RandomLookAroundGoal": meta = ("Alrededor",)
        elif que in ("BreedGoal", "FollowParentGoal", "FleeSunGoal") and nums: meta = ({"BreedGoal": "Cria", "FollowParentGoal": "SigueMadre", "FleeSunGoal": "HuyeSol"}[que], float(nums[0]))
        elif que == "FollowMobGoal" and len(nums) == 3: meta = ("Sigue", *map(float, nums))
        elif que in ("RestrictSunGoal", "EatBlockGoal", "BreathAirGoal"): meta = ({"RestrictSunGoal": "EvitaSol", "EatBlockGoal": "Pasta", "BreathAirGoal": "Respira"}[que],)
        elif que == "FloatGoal": meta = ("Flota",)
        elif que == "TryFindWaterGoal": meta = ("BuscaAgua",)
        elif que == "LeapAtTargetGoal" and nums: meta = ("Salta", float(nums[0]))
        elif que == "HurtByTargetGoal": meta = ("Contesta", bool(g.campos.get("alerta")))
        elif que == "NearestAttackableTargetGoal" and len(a) > 2:
            tipos = re.findall(r"L[^;]+;|[A-Z]", desc[1:desc.index(")")])[2:]; resto = a[2:]
            intervalo = int(resto[0]) if tipos[0] == "I" else 10
            banderas = [bool(v) for t, v in zip(tipos, resto) if t == "Z"]
            filtro = resto[-1] if tipos[-1] != "Z" else None
            q = de_clase(a[1]); nombre = corto(texto(a[1]))
            if not q: falta(f"caza «{nombre}»: no se puede nombrar sus especies; no la caza"); continue
            if filtro is not None and not solo_crias(filtro): falta(f"caza «{nombre}» con una condición que no se entiende; no la caza"); continue
            if filtro is not None: sale["crias"] += [] if q == "jugador" else q
            meta = ("Presa", [] if q == "jugador" else q, banderas[0] if banderas else True, banderas[1] if len(banderas) > 1 else False, (intervalo + 1) // 2)   # Starling lo quiere ya partido (`reducedTickDelay`)
        if meta: sale["caza" if sel == "targetSelector" else "metas"].append([prio, *meta])
        elif not propia or que not in ("Goal", "MoveToBlockGoal"): falta(f"objetivo {que}{f' ({corto(propia)})' if propia else ''}: no se traduce")
        else: falta(f"objetivo propio {corto(propia)} (para otro paso)")
    return sale

def _hija(P, q, k):
    while q in P:
        if q == k: return True
        q = P[q]["madre"]
    return False

def rust(x):
    if x is None: return "None"
    if isinstance(x, bool): return "true" if x else "false"
    if isinstance(x, float): return repr(x)
    if isinstance(x, str): return f'"{x}"'
    if isinstance(x, list): return "&[" + ", ".join(map(rust, x)) + "]"
    return str(x)

def pieza(criaturas):
    """La pieza para codigo.py: la ficha de objetivos de cada criatura con plantilla prestada."""
    def meta(m):
        prio, que, *a = m
        if que == "Paseo": a[2] = f"Some({a[2]!r})" if a[2] is not None else "None"; dentro = [rust(a[0]), rust(a[1]), a[2], rust(a[3])]
        else: dentro = [rust(v) for v in a]
        return f"({prio}, metas::Meta::{que}{'(' + ', '.join(dentro) + ')' if dentro else ''})"
    filas = []
    for c in criaturas:
        m = c["metas"]; h = "Some(({}, {!r}, {!r}))".format(*m["huida"]) if m["huida"] else "None"
        filas.append(f"""            metas::Bicho {{ id: "{c['id']}", vida: {m['vida']!r}, vida_trofeo: {float((c['trofeo'] or (0, 0))[1])!r}, metas: &[{", ".join(map(meta, m['metas']))}],
                caza: &[{", ".join(map(meta, m['caza']))}], huida: {h}, crias: {rust(sorted(set(m['crias'])))} }},
""")
    ganchos = {"mob_spawn_position_check": "metas::sitio(event);"}
    if any(c["metas"]["huida"] for c in criaturas): ganchos.update(living_damage_post="metas::herido(event);", server_tick="metas::heridos(host);")
    if any(c["metas"]["crias"] for c in criaturas): ganchos["living_change_target"] = "metas::solo_crias(host, event)"
    return {"modulo": "metas", "nombre": "Metas", "cuenta": len(criaturas), "ganchos": ganchos,
        "partes": "        static BICHOS: &[metas::Bicho] = &[\n" + "".join(filas) + "        ];\n        metas::registrar(r, BICHOS);"}
