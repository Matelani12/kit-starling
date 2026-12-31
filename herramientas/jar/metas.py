"""metas.py: las metas (`Goal`) de una criatura, del `registerGoals` del mod a `GoalSpec` de Starling. Lo usa criaturas.py.

Solo pasan las que son de Minecraft tal cual, con los valores por defecto de sus constructores de 26.3. Una meta escrita por el mod, una
de Minecraft a la que el mod le cambia algo, o una con una condición propia se queda fuera y se dice cuál."""
import json, math, re

class Fuera(Exception): pass
ANIMALES = {"wolf", "cat", "parrot"}   # plantillas en las que caben criar y seguir a los padres
SIN = {"FloatGoal": "Float", "ClimbOnTopOfPowderSnowGoal": "ClimbOnTopOfPowderSnow", "RandomLookAroundGoal": "RandomLookAround", "RestrictSunGoal": "RestrictSun",
    "EatBlockGoal": "EatBlock", "BreathAirGoal": "BreathAir", "TryFindWaterGoal": "TryFindWater"}
# Un filtro por clase de Minecraft coge también a las que descienden de ella; en Starling se nombran una a una.
FAMILIA = {"Camel": ["camel_husk"], "Llama": ["trader_llama"], "Squid": ["glow_squid"], "Guardian": ["elder_guardian"], "Spider": ["cave_spider"],
    "Zombie": ["drowned", "husk", "zombie_villager", "zombified_piglin"], "AbstractCow": ["cow", "mooshroom"], "AbstractFish": ["cod", "pufferfish", "salmon", "tropical_fish", "tadpole"],
    "AbstractSchoolingFish": ["cod", "salmon", "tropical_fish"], "AbstractSkeleton": ["bogged", "parched", "skeleton", "stray", "wither_skeleton"], "AbstractVillager": ["villager", "wandering_trader"],
    "AbstractIllager": ["evoker", "illusioner", "pillager", "vindicator"], "AbstractPiglin": ["piglin", "piglin_brute"]}
R = lambda x: json.dumps(x, ensure_ascii=False)

def num(x, t="f64"):
    if not isinstance(x, (int, float)) or not math.isfinite(x) or x < 0: raise Fuera("un número que no se sabe")
    return f"{int(x)}" if t == "i32" else f"{float(x)!r}_{t}"
def si(x):
    if x not in (0, 1): raise Fuera("una condición propia")
    return "true" if x else "false"
def clase(x):
    m = re.fullmatch(r"class ([\w$/]+)", getattr(x, "que", ""))
    if not m: raise Fuera("no se sabe a quién")
    return m[1]
def especies(c, conocidas):
    corto = c.rsplit("/", 1)[-1]; yo = "minecraft:" + re.sub(r"(?<!^)(?=[A-Z])", "_", corto).lower()
    v = [yo] * (yo in conocidas) + ["minecraft:" + x for x in FAMILIA.get(corto, ())]
    if not c.startswith("net/minecraft/") or not v or not set(v) <= conocidas: raise Fuera(f"contra {corto}")
    return v
def quien(x, conocidas):
    c = clase(x)
    if c.endswith("/Player"): return "mod_api::MobFilter::Player"
    return f"mod_api::MobFilter::Species(vec![{', '.join(f'{R(i)}.into()' for i in especies(c, conocidas))}])"
def objetos(x, nombre):
    """Los objetos de un `Ingredient.of(...)`."""
    if isinstance(x, (list, tuple)): return [i for y in x for i in objetos(y, nombre)]
    if getattr(x, "que", "").endswith("Ingredient.of"): return objetos(x.args, nombre)
    if m := re.fullmatch(r"net/minecraft/world/item/Items\.([A-Z0-9_]+)", getattr(x, "que", "")): return ["minecraft:" + m[1].lower()]
    if i := nombre(x): return [i]
    raise Fuera("no se sabe con qué objeto")

def meta(k, a, o, plantilla, conocidas, nombre):
    """El `GoalSpec` de una meta de clase `k` creada con `a` (sin la criatura, que va la primera)."""
    n = len(a); G = "mod_api::GoalSpec::"
    if k in SIN: return G + SIN[k]
    if k == "PanicGoal" and n == 1: return f"{G}Panic {{ speed: {num(a[0])}, water_range: None }}"
    def paseo(cada=120, evita="None", nada="false", vuela="false"): return f"{G}Stroll {{ speed: {num(a[0])}, interval: {num(cada, 'i32')}, water_avoiding: {evita}, swim: {nada}, flying: {vuela} }}"
    if k == "RandomStrollGoal" and (n < 3 or n == 3 and a[2] == 1): return paseo(a[1] if n > 1 else 120)
    if k == "WaterAvoidingRandomStrollGoal" and n < 3: return paseo(evita=f"Some({num(a[1] if n > 1 else 0.001, 'f32')})")
    if k == "RandomSwimmingGoal" and n == 2: return paseo(a[1], nada="true")
    if k == "WaterAvoidingRandomFlyingGoal" and n == 1: return paseo(vuela="true")
    if k == "LookAtPlayerGoal" and 2 <= n <= 4:
        c = clase(a[0]); todos = c.endswith("/entity/Mob"); solo = [] if todos or c.endswith("/Player") else especies(c, conocidas)
        if len(solo) > 1: raise Fuera("mira a varias especies")
        return (f"{G}LookAtPlayer {{ range: {num(a[1], 'f32')}, probability: {num(a[2] if n > 2 else 0.02, 'f32')}, only_horizontal: {si(a[3] if n > 3 else 0)}, "
            f"mobs: {si(int(todos or bool(solo)))}, only: {f'Some({R(solo[0])}.into())' if solo else 'None'} }}")
    if k == "MeleeAttackGoal" and n == 2: return f"{G}MeleeAttack {{ speed: {num(a[0])}, follow_unseen: {si(a[1])} }}"
    if k == "LeapAtTargetGoal" and n == 1: return f"{G}LeapAtTarget {{ yd: {num(a[0], 'f32')} }}"
    if k == "AvoidEntityGoal" and n == 4: return f"{G}AvoidEntity {{ what: {quien(a[0], conocidas)}, max_dist: {num(a[1], 'f32')}, walk: {num(a[2])}, sprint: {num(a[3])} }}"
    if k == "TemptGoal" and n == 3 and (v := objetos(a[1], nombre)): return f"{G}Tempt {{ speed: {num(a[0])}, items: vec![{', '.join(f'{R(i)}.into()' for i in v)}], can_scare: {si(a[2])} }}"
    if k in ("BreedGoal", "FollowParentGoal") and n == 1:
        if plantilla not in ANIMALES: raise Fuera(f"la plantilla {plantilla} no es un animal")
        return f"{G}{k[:-4]} {{ speed: {num(a[0])} }}"
    if k == "FollowMobGoal" and n == 3: return f"{G}FollowMob {{ speed: {num(a[0])}, stop: {num(a[1], 'f32')}, area: {num(a[2], 'f32')} }}"
    if k == "FleeSunGoal" and n == 1: return f"{G}FleeSun {{ speed: {num(a[0])} }}"
    if k == "NearestAttackableTargetGoal" and n in (2, 3, 5):
        if n == 5: cada, ve, llega, cond = a[1:]
        else: cada, ve, llega, cond = 10, a[1], a[2] if n == 3 and isinstance(a[2], int) else 0, None if n == 2 or isinstance(a[2], int) else a[2]
        if cond is not None: raise Fuera("con una condición propia")
        # `reducedTickDelay`: Minecraft parte por dos lo que se le pasa, y Starling lo quiere ya partido.
        return f"{G}NearestTarget {{ prey: {quien(a[0], conocidas)}, must_see: {si(ve)}, must_reach: {si(llega)}, interval: {num(-(-cada // 2), 'i32')} }}"
    if k == "HurtByTargetGoal" and n <= 1 and not (a and a[0]):
        if o.campos.get("avisa"): raise Fuera("avisa a los demás menos a algunos")
        return f"{G}HurtByTarget {{ alert: {si(int('avisa' in o.campos))} }}"
    raise Fuera("con datos que no se conocen")
