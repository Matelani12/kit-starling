#!/usr/bin/env python3
"""informe.py SALIDA MOD.jar: dice qué trae el mod original y qué NO ha pasado, en claro, y lo guarda en
SALIDA/QUE_FALTA.md. Se lee en las clases del mod (con `javap`, sin ejecutarlas): qué funciones del juego cambia cada
bloque u objeto, y qué cosas da de alta por código. Se descuenta lo que ya hacen nuestros comportamientos."""
import collections, json, os, pathlib, re, subprocess, sys, tempfile, zipfile

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"
z = zipfile.ZipFile(jar); datos = {n: z.read(n) for n in z.namelist() if n.endswith(".class")}
# Conexiones con otros mods y generadores de datos: no forman parte del juego.
datos = {n: d for n, d in datos.items() if not re.search(r"(^|/)(compat|integration|datagen|jei|jade|emi|rei)/|/data/(client|loot|tags|recipes)/|DataGenerator", n)}
OBJETO = {"use": "usarlo en la mano", "useOn": "usarlo sobre un bloque", "hurtEnemy": "efecto al golpear", "interactLivingEntity": "usarlo en una criatura",
          "inventoryTick": "efecto al llevarlo", "finishUsingItem": "efecto al terminar de usarlo", "appendHoverText": "textos de ayuda", "getTooltipImage": "dibujo en el texto de ayuda (con Control)", "postHurtEnemy": "efecto al golpear", "getBarColor": "color de la barra de desgaste", "isFoil": "brillo de encantado", "getBurnTime": "servir de combustible"}
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent)); from cubre import CUBRE, HACE, PIEZA; from papel import desmontar

with tempfile.TemporaryDirectory() as tmp:
    fs = []
    for i, (n, d) in enumerate(datos.items()): f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(str(f))
    env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
    texto = subprocess.run(["javap", "-p", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout if fs else ""
clases = {}   # nombre -> (padre, funciones)
for t in re.split(r"(?m)^Compiled from .*\n", texto):
    c = re.match(r"(?:[\w]+ )*?(?:class|interface|enum) ([\w.$]+)(?:<.*?>)?(?: extends ([\w.$]+))?", t)
    if c: clases[c[1]] = (c[2], set(re.findall(r"^  (?:public|protected) (?!static|abstract).*?(\w+)\(", t, re.M)))
agua = {}   # `updateShape` que solo mueve el agua: eso ya lo hace el juego
def solo_agua(c):
    while c in clases and "updateShape" not in clases[c][1]: c = clases[c][0]
    if c not in agua:
        with tempfile.TemporaryDirectory() as tmp:
            f = pathlib.Path(tmp)/"a.class"; f.write_bytes(datos.get(c.replace(".", "/") + ".class", b"")); t = ""
            if c in clases: t = subprocess.run(["javap", "-p", "-c", str(f)], capture_output=True, text=True, env=env, cwd=tmp).stdout
        m = re.search(r"(?m)^  .* updateShape\(.*\n((?:.+\n)*)", t); usa = set(re.findall(r"// (?:Interface)?Method \S*?(\w+):", m[1])) if m else {"?"}
        agua[c] = usa <= {"getValue", "booleanValue", "getTickDelay", "scheduleTick", "updateShape"} and "Fluids.WATER" in (m[1] if m else "")
    return agua[c]
def lee_codigo(marca):
    """El código (`javap -c`) de las clases del mod que nombran `marca`."""
    with tempfile.TemporaryDirectory() as tmp:
        fs = []
        for i, d in enumerate(d for d in datos.values() if marca in d): f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(str(f))
        return subprocess.run(["javap", "-p", "-c", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout if fs else ""
def horno_normal(c):
    """`animateTick` que solo hace el humo, la llama y el ruido del horno del juego: eso ya lo hace la plantilla."""
    while c in clases and "animateTick" not in clases[c][1]: c = clases[c][0]
    t = lee_codigo(c.rsplit(".", 1)[-1].encode()) if c in clases else ""
    m = re.search(r"(?m)^  .* animateTick\(.*\n((?:.+\n)*)", next((x for x in re.split(r"(?m)^Compiled from .*\n", t) if re.search(rf"class {re.escape(c)}\b", x)), ""))
    usa = set(re.findall(r"(?:SoundEvents|ParticleTypes)\.(\w+):", m[1] if m else ""))
    return bool(usa) and usa <= {"FURNACE_FIRE_CRACKLE", "BLASTFURNACE_FIRE_CRACKLE", "SMOKER_SMOKE", "SMOKE", "FLAME"} and not re.search(r"invoke\w+ .*// Method (?!net/minecraft|java/)\S+\.", m[1])
def solo_reparte():
    """El aviso del texto de ayuda que solo llama a la interfaz propia del mod: esas líneas ya las pone pista.rs."""
    m = re.findall(r"(?m)^  .*ItemStack, \S*TooltipContext, .*List\S*\);\n((?:.+\n)*)", lee_codigo(b"TooltipContext") )
    m = [x for x in m if "invoke" in x]
    llama = [l for x in m for l in x.split("\n") if re.search(r": invoke(?!dynamic)", l) and not re.search(r'getItem:|"<init>"', l)]
    return bool(llama) and all(re.search(r"Method (?!net/minecraft|java/)\S+:\(Lnet/minecraft/world/item/ItemStack;L\S+;\)V", l) for l in llama)
def cambia(c):
    f = set()
    while c in clases: f |= clases[c][1]; c = clases[c][0]
    return f, c
altas = json.loads((out/"altas.json").read_text()) if (out/"altas.json").is_file() else {}
lib = carry/"src/lib.rs"; hecho = collections.defaultdict(set)
for i, k in re.findall(r'block_key\("[^":]+:([^"]+)"\);\s*let pieza = (\w+)', lib.read_text() if lib.is_file() else ""): hecho[i] |= {"animateTick"} if k.startswith("Ambiente") else CUBRE.get(k, set())
for i, a in altas.items():
    if "Guarda" in (a.get("piezas") or {}) and (carry/"src/guarda.rs").is_file(): hecho[i] |= CUBRE["Guarda"]
for m in json.loads((out/"cestas.json").read_text()) if (out/"cestas.json").is_file() else []: hecho[m["bloque"].split(":")[1]] |= {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal", "neighborChanged", "getStateForPlacement", "updateShape"}   # de cesta.py
maq = json.loads((out/"maquinas.json").read_text()) if (out/"maquinas.json").is_file() else []
for m in maq: hecho[m["bloque"].split(":")[1]] |= {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal", "tick", "neighborChanged"}   # de maquinas.py
mac = json.loads((out/"macetas.json").read_text()) if (out/"macetas.json").is_file() else []
for m in mac: hecho[m["bloque"].split(":")[1]] |= {"useItemOn", "useWithoutItem", "newBlockEntity", "playerWillDestroy"}   # de macetas.py
oll = json.loads((out/"ollas.json").read_text()) if (out/"ollas.json").is_file() else {"ollas": [], "fuera": {}}   # de ollas.py
for m in oll["ollas"]: hecho[m["bloque"].split(":")[1]] |= {"useItemOn", "newBlockEntity", "getAnalogOutputSignal", "updateShape", "animateTick", "tick", "affectNeighborsAfterRemoval", "getStateForPlacement"}
fog = json.loads((out/"fogones.json").read_text()) if (out/"fogones.json").is_file() else {}   # de fogones.py
for b in fog.get("clases", {}): hecho[b.split(":")[1]] |= {"useItemOn", "newBlockEntity", "getStateForPlacement", "animateTick", "tick", "updateShape", "setPlacedBy", "stepOn", "affectNeighborsAfterRemoval"}
tab = json.loads((out/"tablas.json").read_text()) if (out/"tablas.json").is_file() else {"tablas": [], "fuera": {}}   # de tablas.py
for m in tab["tablas"]: hecho[m["bloque"].split(":")[1]] |= {"useItemOn", "newBlockEntity", "getAnalogOutputSignal", "updateShape", "canSurvive", "affectNeighborsAfterRemoval"}
# de suelo.py: cada pieza hace solo lo suyo
SUELO = {"Pareja": {"getStateForPlacement", "setPlacedBy", "updateShape"}, "DosPartes": {"getStateForPlacement", "setPlacedBy", "updateShape", "playerWillDestroy"}, "Cuerda": {"getStateForPlacement", "updateShape"},
         "Caida": {"fallOn"}, "Reja": {"getStateForPlacement", "updateShape"}, "Porton": {"updateShape"}, "Arde": {"isFlammable", "getFlammability", "getFireSpreadSpeed"}}
for i, x in (json.loads((out/"suelo.json").read_text()) if (out/"suelo.json").is_file() else {}).items():
    for k in x: hecho[i.split(":")[1]] |= SUELO.get(k, set())
# de tierras.py
TIERRA = {"Composta": {"randomTick"}, "Rica": {"randomTick"}, "Labor": {"randomTick", "tick", "canSurvive", "getStateForPlacement", "fallOn"}}
for i, x in (json.loads((out/"tierras.json").read_text()) if (out/"tierras.json").is_file() else {}).items():
    for k in x: hecho[i.split(":")[1]] |= TIERRA.get(k, set())
trad = json.loads((out/"traducido.json").read_text()) if (out/"traducido.json").is_file() else {}; hecho_obj = collections.defaultdict(set)   # de traduce.py
for x in fog.get("sarten", []):
    ns, n = x["bloque"].split(":")   # la sartén también es un objeto con lo suyo (salvo la barra de lo que falta y la animación)
    if x.get("mano") and (c := trad.get("clases", {}).get(f"item:{n}")): hecho_obj[c.replace("/", ".")] |= {"use", "useOn", "getUseDuration", "releaseUsing", "finishUsingItem"}
quedan = {(k.split(":")[1], trad["clases"].get(f"{k.split(':')[0]}:{n}")) for k, v in trad.get("no", {}).items() for n in v}
for que, i, ms in trad.get("hecho", []) + [[q, i, [m]] for q, i, m in trad.get("vacias", [])]:
    i = i.split(":")[1]
    if que == "flecha": continue
    if que == "block": hecho[i] |= set(ms)
    else: hecho_obj[trad["clases"][f"item:{i}"].replace("/", ".")] |= {m for m in ms if (m, trad["clases"][f"item:{i}"]) not in quedan}
tiro = json.loads((out/"arcos.json").read_text()) if (out/"arcos.json").is_file() else {"flechas": [], "arcos": []}   # de arcos.py
for a in tiro["arcos"]: hecho_obj[a["clase"].replace("/", ".")] |= {"use", "releaseUsing"}
for p in carry.glob("data/*/sunrise/block/**/*.json"):   # la lámpara de Minecraft ya se apaga con su espera
    if json.loads(p.read_text()).get("template") == "minecraft:redstone_lamp" and "useWithoutItem" in hecho[p.stem]: hecho[p.stem].add("tick")
fuego = carry/"data/neoforge/data_maps/block/flammable.json"   # de materiales.py
for i, a in altas.items():
    if fuego.is_file() and a.get("arde"): hecho[i] |= {"isFlammable", "getFlammability"}
leido = json.loads((out/"leido.json").read_text()) if (out/"leido.json").is_file() else {}   # de placas.py
for i, c in leido.get("clases", {}).items():   # la clase de los bloques que se dan de alta en un bucle
    if (carry/f"data/{i.split(':')[0]}/sunrise/block/{i.split(':')[1]}.json").is_file() and not (altas.get(i.split(":")[1]) or {}).get("clase"): altas[i.split(":")[1]] = {**(altas.get(i.split(":")[1]) or {}), "clase": c}
for k, c in trad.get("clases", {}).items():   # las plantas que traduce.py ha creado con su fábrica: su clase de verdad
    n = k.split(":")[1]
    if k.startswith("block:") and any(carry.glob(f"data/*/sunrise/block/{n}.json")): altas[n] = {**(altas.get(n) or {}), "clase": c}
for p in (out/"piezas").glob("*.json"):   # de cubos.py, tijeras.py, placas.py: los que nombran en su alta
    x = json.loads(p.read_text())
    for que, i in re.findall(r'\b(block|item)_key\("((?!minecraft:)[^":]+:[^"]+)"\)', x["partes"]):
        hace, n = PIEZA.get(x["modulo"], set()), i.split(":")[1]
        if que == "block": hecho[n] |= hace
        if c := trad.get("clases", {}).get(f"item:{n}"):   # la pista a medias no cuenta
            hecho_obj[c.replace("/", ".")] |= hace - ({"appendHoverText"} if i in leido.get("pistas_sin_texto", []) else set())
bloques = {p.stem for p in carry.glob("data/*/sunrise/block/**/*.json")}
falta = collections.defaultdict(set); sin_metodo = set()   # (clase del mod, clase del juego, función): para pistas.py
for b in bloques:
    c = (altas.get(b) or {}).get("clase")
    if not c: continue
    c = c.replace("/", "."); f, _ = cambia(c)
    if solo_agua(c): f = f - {"updateShape"}
    p = next(carry.glob(f"data/*/sunrise/block/**/{b}.json"))
    if "animateTick" in f and json.loads(p.read_text()).get("template") in ("minecraft:furnace", "minecraft:blast_furnace", "minecraft:smoker") and horno_normal(c): f = f - {"animateTick"}
    for m in f & set(HACE) - hecho[b]:
        falta[HACE[m]].add(b); sin_metodo.add((c, cambia(c)[1], m))
lineas = [f"{len(v)} bloque{'s' if len(v) > 1 else ''}: {k} ({', '.join(sorted(v)[:3])}{'…' if len(v) > 3 else ''})" for k, v in sorted(falta.items(), key=lambda x: (-len(x[1]), x[0]))]
# Clases de bloque del mod que no se han podido unir a ningún bloque: también se dicen.
unidas, propias = set(), {re.sub("[/$]", ".", (a or {}).get("clase") or "") for a in altas.values()}
for c in propias:
    while c in clases: unidas.add(c); c = clases[c][0]
for c in sorted(set(clases) - unidas):
    f, base = cambia(c)
    if re.search(r"world\.level\.block\.(?!entity|state)[\w.]+$", base or "") and f & set(HACE): lineas.append(f"clase {c.rsplit('.', 1)[-1]} (no se sabe de qué bloques): {', '.join(sorted({HACE[m] for m in f & set(HACE)}))}")
obj = collections.defaultdict(set)
# El combustible que solo devuelve un número suyo ya lo pone objetos.py en el objeto.
if any('"minecraft:cooking_fuel": {' in q.read_text() for q in carry.glob("data/*/sunrise/item/*.json")):
    for c, x in desmontar(sys.argv[2], lambda d: b"getBurnTime" in d).items():
        if any(n == "getBurnTime" and t and "getfield" in t and "invoke" not in t for (n, _), t in x["metodos"].items()): hecho_obj[c.replace("/", ".")].add("getBurnTime")
for c in clases:
    f, base = cambia(c)
    if re.search(r"\.item\.", base or "") or re.search(r"Item$", (base or "").rsplit(".", 1)[-1]):
        for m in f & set(OBJETO) - hecho_obj[c]: obj[OBJETO[m]].add(c.rsplit(".", 1)[-1]); sin_metodo.add((c, base, m))
lineas += [f"objetos: {k} ({', '.join(sorted(v)[:4])})" for k, v in sorted(obj.items())]
sin_t = collections.defaultdict(set)
for i, y in trad.get("sin", []): sin_t[y].add(i)
for y, v in sin_t.items(): lineas.append(f"al traducir {', '.join(sorted(v)[:3])}{'…' if len(v) > 3 else ''} queda fuera: {y}")
# Cosas que se dan de alta por código: la clase que las nombra.
ALTA = [(r"StructureTemplatePool", "edificios añadidos a las aldeas del juego"), (r"entity/npc/(villager/)?VillagerProfession\b", "aldeanos con oficio propio"), (r"TradeOfferHelper|VillagerTradesEvent|WandererTradesEvent", "tratos de aldeano añadidos por código"),
        (r"EntityType\$Builder|EntityType\$EntityFactory", "criaturas o vehículos propios"), (r"inventory/MenuType\$MenuSupplier|IMenuTypeExtension|ExtendedScreenHandlerType|ExtendedMenuType", "ventanas propias (menús)"),
        (r"SimpleParticleType|FabricParticleTypes", "partículas propias"), (r"ItemTooltipCallback|ItemTooltipEvent", "textos de ayuda que se añaden al señalar un objeto"), (r"client/renderer/blockentity/BlockEntityRenderer\b", "bloques con dibujo animado"),
        (r"BiomeModifications|BiomeModifier", "cambios en los biomas"), (r"levelgen/feature/Feature\b", "generación del mundo hecha con código"),
        (r"world/effect/MobEffect\b(?!s)", "efectos de poción propios"), (r"CriterionTrigger\b", "logros con condiciones propias")]
hecho_ya = json.loads((out/"aldeas.json").read_text()) if (out/"aldeas.json").is_file() else {}   # de aldeas.py
if any(o["sonido"] for o in hecho_ya.get("oficios", [])): lineas.append("el sonido del aldeano al trabajar (con él, el mundo no abre a quien no tenga descargados los sonidos de Minecraft)")
recortados = json.loads((out/"encantamientos.json").read_text()) if (out/"encantamientos.json").is_file() else {}   # de materiales.py
if recortados: lineas.append(f"el efecto especial de {len(recortados)} encantamientos ({', '.join(sorted(recortados)[:4])})")
botin_fuera = json.loads((out/"botin_fuera.json").read_text()) if (out/"botin_fuera.json").is_file() else {}   # de condiciones.py
if botin_fuera: lineas.append(f"en el botín, lo que hace el código del mod con {', '.join(sorted(botin_fuera))}")
if oll["fuera"]: lineas.append(f"{len(oll['fuera'])} recetas de la olla que aquí no pueden hacerse")
if oll["ollas"]: lineas.append("de la olla: su libro de recetas, el dibujo y la barra del objeto lleno y su vapor propio")
if tab["fuera"]: lineas.append(f"{len(tab['fuera'])} recetas de la tabla de cortar que aquí no pueden hacerse")
ajenas = json.loads((out/"recetas_fuera.json").read_text()) if (out/"recetas_fuera.json").is_file() else {}   # de materiales.py
for m in maq: ajenas.pop(m["tipo_receta"], None)
for k, v in ajenas.items(): lineas.append(f"{len(v)} recetas de su máquina `{k}`")
objetos = json.loads((out/"objetos.json").read_text()) if (out/"objetos.json").is_file() else {}   # de objetos.py
if v := objetos.get("sin_comer"): lineas.append(f"{len(v)} comidas o bebidas sin algo de lo que hacen al tomarlas ({'; '.join(f'{i}: {chr(44).join(x)}' for i, x in list(v.items())[:6])})")
if (out/"efectos.json").is_file():
    for i, x in json.loads((out/"efectos.json").read_text())["fuera"].items(): lineas.append(f"efecto {i}: {x}")
if v := objetos.get("sin_puesto"): lineas.append(f"{len(v)} objetos sin algo que el mod les pone por código ({'; '.join(f'{i}: {chr(44).join(x)}' for i, x in list(v.items())[:6])})")
if objetos.get("sin"): lineas.append(f"{len(objetos['sin'])} herramientas o armaduras sin sus números ({', '.join(objetos['sin'][:4])}…)")
inventadas = json.loads((out/"texturas.json").read_text()) if (out/"texturas.json").is_file() else []   # de texturas.py
if inventadas: lineas.append(f"{len(inventadas)} texturas que el mod no trae, inventadas por parecido ({', '.join(x[0] for x in inventadas[:4])}): míralas")
biomas = json.loads((out/"mundo.json").read_text()) if (out/"mundo.json").is_file() else {}   # de mundo.py
def algunos(v): return f"{', '.join(v[:4])}{'…' if len(v) > 4 else ''}"
if v := leido.get("cofres_raros"): lineas.append(f"lo que añade a {len(v)} cofres o tablas de botín, que no se ha sabido leer ({algunos(v)})")
elif not leido.get("cofres") and (v := sorted(n.rsplit("/", 1)[-1][:-6] for n, d in datos.items() if re.search(rb"LootTableEvents|LootTableLoadEvent", d))):
    lineas.append(f"cosas que añade por código a cofres u otras tablas de botín, que no se han sabido leer (mira {algunos(v)})")
if v := leido.get("pistas_sin_texto"): lineas.append(f"líneas del texto de ayuda de {len(v)} objetos, que no se han sabido leer ({algunos(v)})")
if biomas.get("sin"): lineas.append(f"{biomas['sin']} cambios en los biomas que no se han sabido leer")
if v := biomas.get("sueltas"): lineas.append(f"{len(v)} minerales o plantas que no salen en ningún bioma ({algunos(v)}): puede que el mod tampoco los ponga")
# Con tamaño 1 o 2 la fórmula de Minecraft no llega al centro de ningún bloque (0 de 20000): la veta no sale, tampoco en Java.
def veta(p): d = json.loads(p.read_text(encoding="utf-8-sig")); d = d | d.get("config", {}); return d if d.get("type") == "minecraft:ore" else {}
vetas = [v for p in (out/"carry/data").glob("*/worldgen/*feature/*.json") if (v := veta(p))]
pone = lambda v: {(s if isinstance(s := t["state"], str) else s.get("Name") or s.get("id") or str(s)) for t in v.get("targets", [])}
salen = set().union(*(pone(v) for v in vetas if v.get("size", 9) > 2)); nunca = sorted(set().union(*(pone(v) for v in vetas if v.get("size", 9) <= 2)) - salen)
if nunca: lineas.append(f"{len(nunca)} minerales que nunca salen en el mundo, igual que en el mod original (vetas de tamaño 1 o 2): {', '.join(nunca[:6])}")
vuelan = {f["clase"].replace("/", "."): f for f in tiro["flechas"]}
for c, f in vuelan.items():
    if n := clases[c][1] & {"onHitEntity", "onHitBlock", "onHit", "tick", "doPostHurtEffects"} - ({"onHitEntity"} if f["al_dar"] else set()): lineas.append(f"la flecha {f['id']} vuela y pega, pero sin lo suyo ({', '.join(sorted(n))})")
if vuelan and not [c for c in clases if c not in vuelan and re.search(r"minecraft\.world\.entity\.", cambia(c)[1] or "")]: ALTA = [x for x in ALTA if "criaturas" not in x[1]]
if biomas: ALTA = [x for x in ALTA if "biomas" not in x[1]]
ALTA = [x for x in ALTA if not (hecho_ya.get("casas") and "aldeas" in x[1] or hecho_ya.get("oficios") and "oficio" in x[1])]
ef = json.loads((out/"efectos.json").read_text()) if (out/"efectos.json").is_file() else {}   # de efectos.py
if ef.get("efectos") and not ef["fuera"]: ALTA = [x for x in ALTA if "poción" not in x[1]]
for r, que in ALTA:
    q = [n for n, d in datos.items() if re.search((r + r"[;\x00-\x08]").encode() if r[-1] != "b" and "|" not in r or "Particle" in r else r.encode(), d)]
    # Nombrar un oficio o una partícula del juego no es traer uno propio: tiene que crearlo.
    if "oficio" in que and not re.search(r'VillagerProfession\."<init>"|VillagerProfessionBuilder', lee_codigo(b"VillagerProfession")): continue
    if "partículas" in que and not (any(re.match(r"assets/[^/]+/particles/", n) for n in z.namelist()) or re.search(r'FabricParticleTypes|SimpleParticleType\."<init>"', lee_codigo(b"ParticleType"))): continue
    if "hecha con código" in que: q = [n for n in q if (clases.get(n[:-6].replace("/", "."), ("",))[0] or "").endswith("levelgen.feature.Feature")]
    if maq and "menús" in que or (maq or mac) and "animado" in que:   # lo de las máquinas y maceteros ya está: quedan las ventanas y los dibujos de lo demás
        ya = {x for m in maq for x in (m["ventana"]["menu"], m["pintor"])} | {m["pinta"] for m in mac}; resto = [n for n in q if n[:-6] not in ya]
        hay = re.compile(b"world/inventory/AbstractContainerMenu" if "menús" in que else b"client/renderer/blockentity/BlockEntityRenderer\\b")
        otras = [n for n in resto if n[:-6] not in ya and hay.search(datos[n]) and re.search("Menu$|Handler$" if "menús" in que else "Renderer$", n[:-6]) and "abstract" not in n.lower()]
        if not otras and len(resto) < len(q) + ("menús" in que): continue
    if "animado" in que and fog:   # los dibujos de fogones y sartenes ya están (sus clases y la base de ellas)
        nombres = {e.rsplit("/", 1)[-1].replace("BlockEntity", "Renderer") for _, e in fog["clases"].values()}
        q = [n for n in q if n[:-6].rsplit("/", 1)[-1].removeprefix("Abstract") not in nombres]
    if "señalar" in que and leido.get("pistas") and solo_reparte(): continue
    if q: lineas.append(f"{que} ({', '.join(sorted({x.rsplit('/', 1)[-1][:-6].split('$')[0] for x in q})[:3])})")
# Sus criaturas (criaturas.py): cuántas van y qué les falta.
if (out/"criaturas.json").is_file() and (cr := json.loads((out/"criaturas.json").read_text()))["criaturas"]:
    if not cr["dejadas"]: lineas = [l for l in lineas if not l.startswith("criaturas o vehículos propios")]
    lineas.append(f"criaturas: {len(cr['criaturas'])} nacen con su talla, vida, huevo, variantes y aparición; se mueven como peces o como la plantilla de Minecraft, sin su comportamiento propio (bancos, ataques, cebo, cría)" + (f"; {n} de agua con los objetivos de su clase (presas, respuesta, golpe, huida, cebo) en vez de los de la plantilla, y sin hueso ni sentarse" if (n := sum('metas' in c for c in cr['criaturas'])) else "") + f", con su botín de trofeo y desapareciendo al alejarse" + "".join(f"; {k}: {v}" for k, v in sorted(cr["dejadas"].items())))
    nv = [a.removeprefix("variante ") for a in cr["avisos"] if a.startswith("variante ")]; resto = [a for a in cr["avisos"] if not a.startswith("variante ")]
    if nv: lineas.append(f"{len(nv)} variantes de criatura no salen solas (o solo en parte) y en el original sí: {'; '.join(nv)}")
    if cr.get("nunca"): lineas.append(f"{len(cr['nunca'])} variantes tampoco salen solas en el original")
    if resto: lineas.append(f"avisos de criaturas: {'; '.join(resto[:6])}")
# Las hechas con GeckoLib (gecko.py).
if (out/"gecko.json").is_file():
    g = json.loads((out/"gecko.json").read_text())
    lineas.append(f"criaturas de GeckoLib: {g['dibujos']} de {g['total']} dibujadas sin la librería; animaciones {g['animaciones'][0]} de {g['animaciones'][1]} enteras; sin transición entre animaciones")
    lineas += [f"  - {a}" for a in g["avisos"]]
# El dibujo de sus criaturas (modelos.py).
if (out/"modelos.json").is_file():
    md = json.loads((out/"modelos.json").read_text()); v = collections.defaultdict(list)
    for x in md["avisos"]: c, _, q = x.partition(": "); v[q].append(c)
    lineas.append(f"dibujo de criaturas: {len(md['dibujos'])} de {md['total']} con su modelo, {md['animadas']} con movimiento; sin sombra propia" + "".join(f"; {q} ({algunos(c)})" for q, c in sorted(v.items())))
# Sus pestañas del creativo (pestanas.py): solo se dice lo que no queda como en el original.
if (out/"pestanas.json").is_file() and ((pt := json.loads((out/"pestanas.json").read_text()))["de_reserva"] or pt["omitidos"]): lineas.append(f"pestañas: {len(pt['de_reserva'])} objetos van a la pestaña con el nombre del mod (en el original van en pestañas de Minecraft o no se ha podido leer dónde); {len(pt['omitidos'])} no salen en ninguna, como en el original: {', '.join(pt['omitidos'][:4])}")
# Un mod de 1.x (antiguo.py): lo que no se pudo pasar al formato de ahora, y lo que la versión nueva ya no hace igual.
if "antiguo.json" in z.namelist():
    an = json.loads(z.read("antiguo.json")); lineas += [f"mod de Minecraft {an['version']}: {x}" for x in an["notas"]]
    if (out/"criaturas.json").is_file() and (w := [c["id"].split(":")[1] for c in json.loads((out/"criaturas.json").read_text())["criaturas"] if c["base"] == "WaterAnimal"]):
        lineas.append(f"criaturas de agua sobre la plantilla del lobo ({len(w)}): se comportan como un lobo (no como en su código) y sus reglas propias de aparición no se leen")
# Lo que trae para el mundo como archivos sí pasa; se dice para poder probarlo.
nom = lambda n: n.split("/")
mundo = collections.Counter("/".join(nom(n)[2:4]) if nom(n)[2] == "worldgen" else nom(n)[2] for n in z.namelist()
    if n.startswith("data/") and len(nom(n)) > 3 and not n.endswith("/") and (nom(n)[2] in ("worldgen", "structure", "loot_modifiers", "villager_trade", "dimension", "dimension_type") or "biome_modifier" in n))
sin = sorted(n for n in z.namelist() if re.match(r"(assets|data)/[^/]+/.+[^/]$", n) and not (carry/n).exists() and not (carry/"sunrise-mod.toml").read_text().count("[[jar]]"))
tipo = lambda n: "/".join(n.split("/")[:3])
sin = collections.Counter(tipo(n) for n in sin)
import pistas; con_que = pistas.escribe(out, datos, sin_metodo)   # con qué hook o tipo de Starling se haría
# Un .smod sin contenido ni código no hace nada en el juego: se dice lo primero.
nada = [] if (carry/"src/lib.rs").is_file() or any(p.is_file() for d in ("data", "assets/minecraft") for p in (carry/d).rglob("*")) else ["OJO: el .smod que sale NO HACE NADA en el juego (no lleva ningún contenido ni ningún hook)"]
for l in nada: print(l)
print("QUÉ FALTA de lo que hace el mod original:" if lineas else "QUÉ FALTA: nada que se haya encontrado en el código del mod")
for l in lineas: print("  -", l)
if con_que: print(con_que[0]); print("".join(f"  - {l}\n" for l in con_que[1:]), end="")
if mundo: print("PARA EL MUNDO trae (los archivos pasan, hay que probarlo en el juego):", dict(mundo))
if sin: print("Archivos del mod que no van tal cual (sobrantes, viejos o cambiados):", dict(sin))
(out/"QUE_FALTA.md").write_text("".join(f"**{l}**\n\n" for l in nada) + "# Qué falta\n" + "".join(f"- {l}\n" for l in lineas or ["Nada que se haya encontrado."]) +
    ("\n## " + con_que[0] + "\n" + "".join(f"- {l}\n" for l in con_que[1:]) if con_que else "") +
    (f"\nPara el mundo trae: {dict(mundo)}\n" if mundo else "") + (f"\nArchivos que no van tal cual: {dict(sin)}\n" if sin else ""), encoding="utf-8")
