#!/usr/bin/env python3
"""criaturas.py SALIDA MOD.jar RECURSOS: las criaturas propias de un mod. Se ejecuta en papel el alta de sus tipos de entidad
(medidas, categoría), sus atributos, sonidos, variantes (`data/<ns>/<criatura>_variant`), talla de trofeo y apariciones.
La clase de Minecraft de la que desciende cada una decide con qué se imita (tabla CLASES). Escribe `entity_type`, cubos,
apariciones y `piezas/criatura.json` (para codigo.py, con `comportamientos/criatura.rs`). Después de mundo.py."""
import json, math, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import metas
from papel import Alto, Cosa, Obj, tipos
from registro import ES, FALLOS, Registro, con_librerias

salida, jar = map(pathlib.Path, sys.argv[1:3]); carry = salida/"carry"; z = zipfile.ZipFile(jar)
if sys.argv[-1] == "objetos":   # antes de objetos.py: el objeto que se llama como la criatura (el pez crudo) no lo declara nadie
    nuevos = 0
    for f in carry.glob("assets/*/lang/en_us.json"):
        ns = f.parts[-3]; t = json.loads(f.read_text(encoding="utf-8-sig"))
        for k in t:
            x = k.split(".")[-1]; p = carry/f"data/{ns}/sunrise/item/{x}.json"
            if k == f"entity.{ns}.{x}" and f"item.{ns}.{x}" in t and (carry/f"assets/{ns}/items/{x}.json").is_file() and not p.exists() and not (carry/f"data/{ns}/sunrise/block/{x}.json").exists():
                p.parent.mkdir(parents=True, exist_ok=True); p.write_text('{"template": "minecraft:stick"}\n'); nuevos += 1
    print("objetos con nombre de criatura:", nuevos); sys.exit()
if not any((q := z.read(n)) and (b"net/minecraft/world/entity/EntityType$Builder" in q or b"/entity/FabricEntityTypeBuilder" in q) for n in z.namelist() if n.endswith(".class")): sys.exit()

# Clase de Minecraft → (plantilla de Starling, nada, atributos de esa clase, sombra, sonidos). Starling no tiene plantilla de
# pez: los peces van sobre el vendedor errante (todo su comportamiento son metas) y nadar lo pone criatura.rs.
PEZ = {"minecraft:max_health": 3.0}
CLASES = {"AbstractFish": ("wandering_trader", True, PEZ, 0.3), "AbstractSchoolingFish": ("wandering_trader", True, PEZ, 0.3),
    "Cod": ("wandering_trader", True, PEZ, 0.3), "Salmon": ("wandering_trader", True, PEZ, 0.4), "TropicalFish": ("wandering_trader", True, PEZ, 0.3),
    **{c: (c.lower(), False, {}, None) for c in ("Cat", "Wolf", "Parrot", "Zombie", "Skeleton", "Drowned", "Villager", "WanderingTrader")}}
CLASES["WanderingTrader"] = ("wandering_trader", False, {}, None)
# Un animal de agua que no es un pez: anda como un lobo (Starling no ofrece otra plantilla de animal) y `anfibio.rs` lo deja respirar.
CLASES["WaterAnimal"] = ("wolf", False, {}, 0.3)
DE_TODOS = {"max_health", "follow_range", "movement_speed", "armor", "armor_toughness", "knockback_resistance"}   # los que tiene cualquier criatura
AI = ("AbstractSchoolingFish", "Cod", "Salmon", "TropicalFish")

class Lector(Registro):
    bandera = 0; apariciones = []; variantes = {}; metas = None
    def contesta(s, p, k, n, d, yo, a):
        u = k.rsplit("/", 1)[-1]
        if s.metas is not None and (x := s.de_metas(n, d, yo, a)) is not NotImplemented: return x
        if u == "EntityType$Builder":
            if n == "of": o = Obj("Tipo"); o.campos.update(fabrica=a[0], categoria=getattr(a[1], "que", "").rsplit(".", 1)[-1]); return o
            if isinstance(yo, Obj):
                if n == "sized": yo.campos["tam"] = (a[0], a[1])
                if n == "eyeHeight": yo.campos["ojos"] = a[0]
                if n == "clientTrackingRange": yo.campos["rastro"] = a[0]
                return yo
        if u == "FabricEntityTypeBuilder":   # 1.20: el constructor de tipos de Fabric API
            if n in ("create", "createLiving", "createMob"):
                o = Obj("Tipo"); o.campos.update(fabrica=next((x for x in a if ES(x)), None), categoria=next((x.que.rsplit(".", 1)[-1] for x in a if isinstance(x, Cosa) and "MobCategory." in x.que), "")); return o
            if isinstance(yo, Obj):
                if n == "dimensions" and isinstance(a[0], Obj) and "tam" in a[0].campos: yo.campos.update(tam=a[0].campos["tam"])
                if n in ("trackRangeChunks", "trackRangeBlocks"): yo.campos["rastro"] = a[0]
                return yo
        if u == "EntityDimensions":
            if n in ("fixed", "scalable"): o = Obj("Dim"); o.campos.update(tam=(a[0], a[1]), ojos=a[1] * 0.85); return o
            if isinstance(yo, Obj) and yo.clase == "Dim":
                if n in ("width", "height"): return yo.campos["tam"][n == "height"]
                if n == "withEyeHeight": o = Obj("Dim"); o.campos.update(yo.campos, ojos=a[0]); return o
            elif n == "withEyeHeight": o = Obj("Dim"); o.campos.update(tam=None, ojos=a[0]); return o
        if u == "SynchedEntityData" and n == "get": return s.bandera
        if u == "AttributeSupplier$Builder" and n == "add": o = Cosa("atr", (*(yo.args if getattr(yo, "que", "") == "atr" else ()), tuple(a))); return o
        if u == "BiomeSelectors":
            if n == "tag": return Cosa("bioma", ("#" + s.nombre(a[0]),)) if s.nombre(a[0]) else Cosa("?")
            return Cosa("?")
        if u == "BiomeModifications" and n == "addSpawn" and len(a) == 6: s.apariciones.append(a); return None
        if u == "BootstrapContext" and n == "register" and len(a) == 2: s.variantes[s.nombre(a[0]) or ""] = a[1]; return None
        x = super().contesta(p, k, n, d, yo, a)
        # Mientras se leen las metas, un número que solo se sabe jugando no puede pasar por un cero.
        return math.nan if x is NotImplemented and s.metas is not None and d.rpartition(")")[2] in ("F", "D") else x
    def de_metas(s, n, d, yo, a):
        lista = getattr(yo, "que", "")
        if d.endswith("/GoalSelector;") and n in ("goalSelector", "targetSelector"): return Cosa(n)
        if lista in ("goalSelector", "targetSelector"):
            if n != "addGoal": raise Alto("toca las metas de otra manera")
            s.metas.append((lista[0] == "t", a[0], a[1])); return None
        if n == "registerGoals": s.hereda = True; return None
        if n in ("getAttributeValue", "getAttributeBaseValue") and getattr(a[0], "que", "").startswith("Attributes."): return s.valores.get("minecraft:" + a[0].que.split(".")[1].lower(), math.nan)
        if n == "setAlertOthers" and isinstance(yo, Obj): yo.campos["avisa"] = a[0]; return yo
        return NotImplemented
    def raro(s, op, com, num, p, v, c):
        if op == "getstatic" and (m := re.search(r"Field (net/minecraft/\S+?/(?:Attributes|SoundEvents|Biomes))\.(\w+):", com)):
            p.append(Cosa(f"{m[1].rsplit('/', 1)[-1]}.{m[2]}")); return None
        # Los números que el código pide a la configuración (pesos y cantidades de aparición): los de por defecto.
        if op == "getfield" and "Config" in com and (m := re.search(r"Field ([\w/$]+)\.(\w+):[IFDZ]$", com.strip())) and (m[1], m[2]) in config:
            p.pop(); p.append(config[(m[1], m[2])]); return None
        return super().raro(op, com, num, p, v, c)

config = {}
P, B, propias = con_librerias(jar); R = Lector(P, B)
def llama(c, n, d, yo=None, args=()):
    R.pasos = 0
    try: return R.llama(c, n, d, yo, args)
    except FALLOS: return None
for c in propias:
    for f, t in P[c]["campos"].items():
        if t == "Lnet/minecraft/world/entity/EntityType;": R.prueba(R.fijo, c, f, t); break
tipos_ = {i: o for i, o in R.altas.items() if isinstance(o, Obj) and o.clase == "Tipo" and "tam" in o.campos}

def cadena(c):
    """Las clases del mod hasta la primera de Minecraft, y el nombre de esa."""
    v = []
    while c in P: v.append(c); c = P[c]["madre"]
    return v, c.rsplit("/", 1)[-1]
def clase_de(o):
    f = o.campos.get("fabrica")
    return f.args[0][1] if ES(f) and f.args[0][1] in P else None
def metodo(clases, nombre):
    for c in clases:
        for (n, d), t in P[c]["metodos"].items():
            if n == nombre and t: return c, n, d
def sonido_de(x):
    if isinstance(x, Cosa):
        if x.que.startswith("SoundEvents."):
            q = x.que.split(".")[1].lower(); a, _, b = q.rpartition("_"); return f"minecraft:entity.{a}.{b}" if a else None
        if x.que == "id": return x.args[0]
        for y in x.args:
            if r := sonido_de(y): return r

# Los números de la configuración por defecto, por nombre.
for c in propias:
    if "Config" in c and ("<init>", "()V") in P[c]["metodos"]:
        try: config |= {(c, k): v for k, v in R.crear(c, "()V").campos.items()}
        except FALLOS: pass
def de_config(texto, antes):
    m = re.search(r"getfield .*// Field ([\w/$]+)\.(\w+):[FDI]\n(?:\s+\d+: \w+.*\n){0,2}\s+\d+: " + antes, texto)
    return config.get((m[1], m[2])) if m else None

def leer(p): return json.loads(p.read_text(encoding="utf-8-sig"))

CONOCIDAS = set(leer(pathlib.Path(sys.argv[3])/"entity-types.json"))
RETOQUES = {"<init>", "<clinit>", "getAttackReachSqr"}   # el alcance del golpe (1.20) ya no se decide en la meta
def metas_de(c, plantilla, atributos, misma):
    """(sus metas en Rust, o None si se queda con las de la plantilla; las que no pasan) de una criatura, por su `registerGoals`."""
    q = metodo(cadena(c)[0], "registerGoals"); R.metas, R.hereda, R.valores, R.pasos = [], False, atributos, 0
    try:
        if q: R.llama(*q, Obj(c), ())
        leidas = R.metas
    except FALLOS: return None, ["no se entiende cómo las pone: se queda con las de la plantilla"]
    finally: R.metas = None
    if misma and (not q or R.hereda): return None, ["las suyas se suman a las de la plantilla y no se ponen"] * bool(leidas)
    van, fuera = [], []
    for objetivo, orden, g in leidas:
        mias, k = cadena(g.clase) if isinstance(g, Obj) else ([], "?")
        try:
            if k in ("?", "Goal"): raise metas.Fuera("es del mod")
            if any(t and n not in RETOQUES and not n.startswith(("lambda$", "access$")) for m in mias for (n, _), t in P[m]["metodos"].items()): raise metas.Fuera(f"{k} cambiada por el mod")
            van.append(f"({'true' if objetivo else 'false'}, {int(orden)}, {metas.meta(k, g.args[1:], g, plantilla, CONOCIDAS, R.nombre)})")
        except (metas.Fuera, TypeError, ValueError) as e: fuera.append(f"{re.split(r'[/$]', mias[0] if mias else k)[-1]} ({e})")
    return van, fuera
def escribir(p, d): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(d, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

# Condiciones de aparición de una variante: del `spawn_settings` de su archivo de datos, a `criatura::Condicion`.
def rango(x, lo, hi):
    return (x, x) if isinstance(x, (int, float)) else (x.get("min", lo), x.get("max", hi))
def lista(x): return [x] if isinstance(x, str) else list(x or [])
def condicion(c):
    """La condición en Rust, o el nombre de lo que no se sabe expresar (`NoSe`)."""
    if c is None: return "criatura::Condicion::Todas(&[])"
    tipo = c.get("type", "?"); que = tipo.split(":")[-1]
    q = lambda v: "&[" + ", ".join(R_(x) for x in lista(v)) + "]"
    if que in ("all_of", "any_of"): return f"criatura::Condicion::{'Todas' if que == 'all_of' else 'Alguna'}(&[{', '.join(condicion(x) for x in c['terms'])}])"
    if que == "inverted": return f"criatura::Condicion::No(&{condicion(c['term'])})"
    if que == "probability": return f"criatura::Condicion::Probabilidad({float(c['chance'])})"
    if que == "random_chance": return f"criatura::Condicion::UnoDe({int(c['chance'])})"
    if que in ("is_day", "is_night", "see_sky"): return {"is_day": "criatura::Condicion::Dia", "is_night": "criatura::Condicion::Noche", "see_sky": "criatura::Condicion::Cielo"}[que]
    if que == "is_raining": return f"criatura::Condicion::Lluvia({'Some(' + str(c['thundering']).lower() + ')' if 'thundering' in c else 'None'})"
    if que == "biome": return f"criatura::Condicion::Bioma({q(c['biomes'])})"
    if que == "moon_brightness": return "criatura::Condicion::Luna({!r}, {!r})".format(*map(float, rango(c["range"], 0.0, 1.0)))
    if que == "height": return "criatura::Condicion::Altura({}, {})".format(*rango(c["height"], -30000000, 30000000))
    if que == "sky_darken": return "criatura::Condicion::Oscurecido({}, {})".format(*rango(c["darken"], 0, 15))
    if que == "sky_brightness": return "criatura::Condicion::LuzCielo({}, {})".format(*rango(c["brightness"], 0, 15))
    if que in ("block_range", "minimum_block_range"):
        return f"criatura::Condicion::Cerca {{ bloques: {q(c.get('blocks'))}, fluidos: {q(c.get('fluids'))}, radio: {c['range']}, cuantos: {c.get('size', 1)} }}"
    if que == "has_beehive": return f"criatura::Condicion::Colmena {{ distancia: {c['distance']}, miel: {c.get('honey_level', 5)} }}"
    extra = c.get("continentalness") or c.get("mob_effect") or c.get("attribute") or ""
    raise NoSe(f"{que} {extra}".strip())
class NoSe(Exception): pass
def R_(x): return json.dumps(x, ensure_ascii=False)
def condiciones(c):
    if "never" in json.dumps(c): raise NoSe("never")
    return condicion(c)

criaturas, dejadas, avisos, nunca = [], {}, set(), []
for i, o in sorted(tipos_.items()):
    c = clase_de(o)
    if not c or o.campos.get("categoria") == "MISC": continue
    ns, nombre = i.split(":"); mias, base = cadena(c)
    if base not in CLASES: dejadas[i] = f"desciende de {base}, que no se sabe imitar"; continue
    plantilla, nada, atr, sombra = CLASES[base]
    w, h = o.campos["tam"]; registrada = (w, h, o.campos.get("ojos", h * 0.85))
    def medida(bandera):
        R.bandera = bandera
        q = metodo(mias, "getDefaultDimensions"); x = llama(*q, Obj(c), (Cosa("pose"),)) if q else None
        R.bandera = 0
        if isinstance(x, Obj) and x.clase == "Dim": return (*(x.campos["tam"] or registrada[:2]), x.campos["ojos"])
        return registrada
    normal, grande = medida(0), medida(1)
    # Atributos: el método que devuelve el constructor de atributos, el más cercano en la cadena.
    atributos = dict(atr)
    q = next(((k, n, d) for k in mias for (n, d), t in P[k]["metodos"].items() if d.endswith("AttributeSupplier$Builder;") and t), None)
    x = llama(*q) if q else None
    for a in getattr(x, "args", ()) if getattr(x, "que", "") == "atr" else ():
        if not (getattr(a[0], "que", "").startswith("Attributes.") and isinstance(a[1], (int, float))): continue
        atr_ = a[0].que.split(".")[1].lower()
        if atr_ in DE_TODOS or (plantilla != "wandering_trader" and atr_.startswith("attack_") and atr_ != "attack_speed"): atributos["minecraft:" + atr_] = float(a[1])
        elif not (nada and atr_.startswith(("attack_", "tempt_"))): avisos.add(f"atributo minecraft:{atr_}: la plantilla {plantilla} no lo tiene")
    sonidos = {}
    for clave, m in (("ambient", "getAmbientSound"), ("hurt", "getHurtSound"), ("death", "getDeathSound")):
        if (q := metodo(mias, m)) and (s := sonido_de(llama(*q, Obj(c), tuple(Cosa("daño") for _ in tipos(q[2]))))): sonidos[clave] = s
    # Trofeo: su probabilidad y su vida salen de la configuración, por dónde se comparan y dónde se ponen.
    todo = list(mias) + [t for k in mias for t in P[k]["trae"] if t in P]
    codigo = [t for k in todo for t in P[k]["metodos"].values() if t]
    prob = next((v for t in codigo if "nextFloat" in t and (v := de_config(t, "fcmp")) is not None), None)
    vida = next((v for t in codigo if "setBaseValue" in t and "Attributes.MAX_HEALTH" in t and (v := de_config(t, "(?:f2d|i2d|invoke)")) is not None), None)
    trofeo = (prob, vida) if prob is not None and vida is not None else None
    # Variantes: el orden, los ids y las condiciones, de sus archivos.
    fichas = {f"{ns}:{p.stem}": leer(p) for p in sorted((carry/f"data/{ns}/{nombre}_variant").glob("*.json"))}
    variantes = []
    for v, f in sorted(fichas.items(), key=lambda x: (x[1].get("order", 0), x[0])):
        sel = f.get("spawn_settings", {}).get("entity", f.get("spawn_conditions"))
        # Sin ajustes propios vale el `fallback(0)` de su códec: sale siempre, con prioridad 0.
        if sel is None: sel = [{"priority": 0}]
        validos, faltan = [], []
        for s in sel:
            try: validos.append((condiciones(s.get("condition")), int(s.get("priority", 0))))
            except NoSe as e:
                if str(e) == "never": nunca.append(v)
                else: faltan.append(str(e))
        if not sel: nunca.append(v)
        if faltan: avisos.add(f"variante {v}: {'en parte, ' if validos else ''}falta «{', '.join(faltan)}»")
        variantes.append({"id": v, "textura": f.get("texture"), "sale": validos})
    if variantes and not any(x["sale"] for x in variantes): variantes[0]["sale"] = [("criatura::Condicion::Todas(&[])", 0)]; avisos.add(f"{i}: no se han leído las condiciones de sus variantes")
    # Huevo y cubo: por el nombre del objeto, como los de Minecraft.
    objetos = {k for k in (f"{ns}:{nombre}_spawn_egg", f"{ns}:{nombre}_bucket") if (carry/f"assets/{ns}/items/{k.split(':')[1]}.json").is_file()}
    huevo = next((k for k in objetos if k.endswith("_egg")), ""); cubo = next((k for k in objetos if k.endswith("_bucket")), "") if nada else ""
    ficha = {"template": "minecraft:" + plantilla, "attributes": atributos}
    if plantilla == "wandering_trader": ficha["allowed_in_peaceful"] = True
    if sombra: ficha["shadow_radius"] = sombra
    if nada: sonidos.setdefault("step", "none")
    if sonidos: ficha["sounds"] = sonidos
    escribir(carry/f"data/{ns}/sunrise/entity_type/{nombre}.json", ficha)
    for k in (huevo, cubo):
        if k: escribir(carry/f"data/{ns}/sunrise/item/{k.split(':')[1]}.json", {"template": "minecraft:stick"} | ({"max_stack_size": 1} if k == cubo else {}))
    pone, faltan = (None, []) if nada else metas_de(c, plantilla, atributos, base.lower() == plantilla.replace("_", ""))
    criaturas.append({"id": i, "clase": c, "base": base, "metas": pone, "metas_fuera": faltan, "nada": nada, "tam": normal, "tam_trofeo": grande, "trofeo": trofeo, "variantes": variantes,
        "huevo": huevo, "cubo": cubo, "atributos": atributos, "sonidos": sonidos, "categoria": o.campos.get("categoria"), "rastro": o.campos.get("rastro")})

# Apariciones por código (`BiomeModifications.addSpawn`).
for k in propias:
    for (n, d), t in P[k]["metodos"].items():
        if "BiomeModifications.addSpawn:" in (t or ""): llama(k, n, d, None if (n, d) in P[k]["fijos"] else Obj(k), tuple(Cosa("x") for _ in tipos(d)))
puestas = 0
for sel, _, tipo, peso, mini, maxi in R.apariciones:
    i = next((c["id"] for c in criaturas if tipos_[c["id"]] is tipo), None)
    if not (i and getattr(sel, "que", "") == "bioma"): continue
    puestas += 1; ns, nombre = i.split(":")
    escribir(carry/f"data/{ns}/neoforge/biome_modifier/criatura_{nombre}_{puestas}.json",
        {"type": "neoforge:add_spawns", "biomes": sel.args[0], "spawners": {"type": i, "weight": peso, "minCount": mini, "maxCount": maxi}})
for c in criaturas: c["apariciones"] = len(list(carry.glob(f"data/{c['id'].split(':')[0]}/neoforge/biome_modifier/criatura_{c['id'].split(':')[1]}_*.json")))
if puestas and (salida/"mundo.json").is_file():
    m = leer(salida/"mundo.json"); m["sin"] = max(0, m["sin"] - puestas); m["criaturas"] += puestas; (salida/"mundo.json").write_text(json.dumps(m))

# Botín: predicados del mod sobre la criatura que muere (trofeo, variante) pasan a etiquetas suyas; una marca de sí o no
# que no sabemos poner es siempre «no». Las entradas propias que son una etiqueta de objetos pasan a la de Minecraft.
mios = {c["id"] for c in criaturas}; marcas, entradas = set(), set()
def limpia(x, quien):
    if isinstance(x, list): return [limpia(v, quien) for v in x]
    if not isinstance(x, dict): return x
    y = {k: limpia(v, quien) for k, v in x.items()}
    t = str(y.get("type", ""))
    if t and not t.startswith("minecraft:") and str(y.get("items", "")).startswith("#"):
        k = next((k for k in propias if any(f'// String {t.split(":")[1]}\n' in (m or "") for m in P[k]["metodos"].values()) and P[k]["madre"].endswith("ExpandableContainerBase")), None)
        entradas.add(t); y = {k: v for k, v in y.items() if k != "items"} | {"type": "minecraft:tag", "name": y["items"][1:]}
    if y.get("type") == "minecraft:entity_properties" and y.get("entity") == "this" and quien:
        pred = dict(y.get("predicate", {})); tags = []
        for k, v in list(pred.items()):
            if k == "minecraft:components":
                resto = {a: b for a, b in v.items() if a.startswith("minecraft:")}
                tags += [f"v.{b}".replace(":", ".") for a, b in v.items() if a.endswith("/variant")]
                pred.pop(k)
                if resto: pred[k] = resto
            elif not k.startswith("minecraft:") and isinstance(v, dict) and len(v) == 1 and isinstance(next(iter(v.values())), bool):
                nom, si = next(iter(v.items())); pred.pop(k)
                if nom == "trophy": tags.append("trofeo" if si else "!trofeo")
                else: marcas.add(k); tags += ["nunca"] * si
        if tags:
            nbt = [t for t in tags if t[0] != "!"]; no = [t[1:] for t in tags if t[0] == "!"]
            lista = lambda v: "{Tags:[" + ",".join(json.dumps(t) for t in v) + "]}"
            v = [{**y, "predicate": pred}] if pred else []
            if nbt: v.append({"type": "minecraft:entity_properties", "entity": "this", "predicate": {"minecraft:nbt": lista(nbt)}})
            v += [{"type": "minecraft:inverted", "term": {"type": "minecraft:entity_properties", "entity": "this", "predicate": {"minecraft:nbt": lista([t])}}} for t in no]
            return v[0] if len(v) == 1 else {"type": "minecraft:all_of", "terms": v}
        y["predicate"] = pred
    return y
def extra(x, objeto=None):
    """(objeto, mínimo, máximo) de cada `set_count` atado al trofeo; lo quita de la tabla."""
    if isinstance(x, list):
        sale = []
        for y in list(x):
            if isinstance(y, dict) and str(y.get("type", "")).endswith("set_count") and re.search(r'"trophy": true', json.dumps(y.get("condition", {}))) and objeto:
                sale.append((objeto, *map(int, rango(y["count"], 0, 0)))); x.remove(y)
            else: sale += extra(y, objeto)
        return sale
    if not isinstance(x, dict): return []
    if str(x.get("type", "")).endswith(":item"): objeto = x.get("name", objeto)
    return [s for v in x.values() for s in extra(v, objeto)]
botin = {}
for p in carry.glob("data/*/loot_table/**/*.json"):
    d = leer(p); quien = p.parent.name == "entities" and f"{p.relative_to(carry/'data').parts[0]}:{p.stem}" in mios
    antes = json.dumps(d); q = extra(d)
    if quien and q: botin[f"{p.relative_to(carry/'data').parts[0]}:{p.stem}"] = q
    if (n := limpia(d, quien)) != d or antes != json.dumps(d): escribir(p, n)

def F(v): return ", ".join(repr(float(x)) for x in v)
def variante(v):
    sale = ", ".join(f"({pr}, {cnd})" for cnd, pr in v["sale"])
    return f"criatura::Variante {{ id: {R_(v['id'])}, sale: &[{sale}] }}"
if criaturas:
    filas = "".join(f"""            criatura::Criatura {{ id: {R_(c['id'])}, nada: {R_(c['nada'])}, tam: [{F(c['tam'][:2])}], tam_trofeo: [{F(c['tam_trofeo'][:2])}],
                prob_trofeo: {float((c['trofeo'] or (0, 0))[0])}, vida_trofeo: {float((c['trofeo'] or (0, 0))[1])}, huevo: {R_(c['huevo'])}, cubo: {R_(c['cubo'])}, botin: &[{", ".join(f"({R_(o)}, {a}, {b})" for o, a, b in botin.get(c["id"], []))}], lejos: {64 if "WATER_AMBIENT" in str(c["categoria"]) else 128}.0, atributos: &[{", ".join(f"({R_(k)}, {float(v)})" for k, v in c['atributos'].items())}],
                variantes: &[{", ".join(map(variante, c['variantes']))}],
                metas: {"None" if c['metas'] is None else f"Some(|| vec![{', '.join(c['metas'])}])"} }},
""" for c in criaturas)
    escribir(salida/"piezas/criatura.json", {"modulo": "criatura", "nombre": "Criatura", "cuenta": len(criaturas),
        "partes": "        static CRIATURAS: &[criatura::Criatura] = &[\n" + filas + "        ];\n        criatura::registrar(r, CRIATURAS);",
        "ganchos": {"entity_join_level": "criatura::llega(host, event)", "entity_size": "criatura::medida(host, event);",
            "living_breathe": "criatura::respira(host, event);", "living_drops": "criatura::suelta(host, event)", "mob_despawn": "criatura::lejos(host, event);", "mob_spawn_position_check": "criatura::sitio(event);", "entity_interact": "criatura::tocar(host, event)",
            "living_entity_use_item_start": "criatura::no_bebe(host, event)"}})
    if anfibios := [c["id"] for c in criaturas if c["base"] == "WaterAnimal"]:
        escribir(salida/"piezas/anfibio.json", {"modulo": "anfibio", "nombre": "Anfibio", "cuenta": len(anfibios), "partes": f"        anfibio::registrar(&{R_(anfibios)});",
            "ganchos": {"living_breathe": "anfibio::respira(host, event);"}})
(salida/"criaturas.json").write_text(json.dumps({"criaturas": criaturas, "dejadas": dejadas, "nunca": nunca, "avisos": sorted(avisos), "marcas": sorted(marcas), "entradas": sorted(entradas)}, ensure_ascii=False, indent=1))
print("criaturas:", len(criaturas), "variantes", sum(len(c["variantes"]) for c in criaturas), "apariciones", puestas, "cubos", sum(bool(c["cubo"]) for c in criaturas), "huevos", sum(bool(c["huevo"]) for c in criaturas), ("dejadas " + str(dejadas)) if dejadas else "")
