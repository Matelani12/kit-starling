#!/usr/bin/env python3
"""informe.py SALIDA MOD.jar: dice qué trae el mod original y qué NO ha pasado, en claro, y lo guarda en
SALIDA/QUE_FALTA.md. Se lee en las clases del mod (con `javap`, sin ejecutarlas): qué funciones del juego cambia cada
bloque u objeto, y qué cosas da de alta por código. Se descuenta lo que ya hacen nuestros comportamientos."""
import collections, json, os, pathlib, re, subprocess, sys, tempfile, zipfile

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"
z = zipfile.ZipFile(jar); datos = {n: z.read(n) for n in z.namelist() if n.endswith(".class")}
# Conexiones con otros mods y generadores de datos: no forman parte del juego.
datos = {n: d for n, d in datos.items() if not re.search(r"(^|/)(compat|integration|datagen|jei|jade|emi|rei)/|/data/(client|loot|tags|recipes)/|DataGenerator", n)}
HACE = {"useWithoutItem": "tocarlo con la mano", "useItemOn": "usar un objeto en él", "entityInside": "lo que hace al tocarlo o atravesarlo",
        "stepOn": "lo que hace al pisarlo", "fallOn": "caer encima", "neighborChanged": "reaccionar a redstone o vecinos", "randomTick": "crecer o cambiar con el tiempo",
        "tick": "acciones programadas", "animateTick": "partículas y sonidos de ambiente", "onProjectileHit": "que le dé un proyectil", "attack": "golpearlo",
        "newBlockEntity": "guardar cosas o datos dentro", "getSignal": "dar señal de redstone", "getAnalogOutputSignal": "señal para comparadores",
        "performBonemeal": "polvo de hueso", "playerWillDestroy": "algo especial al romperlo", "isFlammable": "arder", "getFlammability": "arder",
        "updateShape": "cambiar o caerse según lo que tenga al lado", "canSurvive": "dónde puede colocarse"}
OBJETO = {"use": "usarlo en la mano", "useOn": "usarlo sobre un bloque", "hurtEnemy": "efecto al golpear", "interactLivingEntity": "usarlo en una criatura",
          "inventoryTick": "efecto al llevarlo", "finishUsingItem": "efecto al terminar de usarlo", "appendHoverText": "textos de ayuda", "getBurnTime": "servir de combustible"}
TODO = set(HACE); CUBRE = {"PuertaDoble": TODO, "PuertaEnrollable": TODO, "VallaApilable": {"updateShape", "neighborChanged"}, "CambiaConHerramienta": {"useItemOn"},
    "PuertaConSonido": {"useWithoutItem", "neighborChanged"}, "Dana": {"entityInside"}, "Enciende": {"useWithoutItem", "useItemOn", "neighborChanged"},
    "Guarda": {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal", "tick"}, "CambiaDibujo": {"useWithoutItem"}, "MeteObjeto": {"useItemOn"}, "Rellena": {"useItemOn"},
    "Persiana": {"useWithoutItem", "useItemOn", "neighborChanged"}}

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
def cambia(c):
    f = set()
    while c in clases: f |= clases[c][1]; c = clases[c][0]
    return f, c
altas = json.loads((out/"altas.json").read_text()) if (out/"altas.json").is_file() else {}
lib = carry/"src/lib.rs"; hecho = collections.defaultdict(set)
for i, k in re.findall(r'block_key\("[^":]+:([^"]+)"\);\s*let pieza = (\w+)', lib.read_text() if lib.is_file() else ""): hecho[i] |= {"animateTick"} if k.startswith("Ambiente") else CUBRE.get(k, set())
for i, a in altas.items():
    if "Guarda" in (a.get("piezas") or {}) and (carry/"src/guarda.rs").is_file(): hecho[i] |= CUBRE["Guarda"]
maq = json.loads((out/"maquinas.json").read_text()) if (out/"maquinas.json").is_file() else []
for m in maq: hecho[m["bloque"].split(":")[1]] |= {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal", "tick", "neighborChanged"}   # de maquinas.py
fuego = carry/"data/neoforge/data_maps/block/flammable.json"   # de materiales.py
for i, a in altas.items():
    if fuego.is_file() and a.get("arde"): hecho[i] |= {"isFlammable", "getFlammability"}
bloques = {p.stem for p in carry.glob("data/*/sunrise/block/**/*.json")}
falta = collections.defaultdict(set)
for b in bloques:
    c = (altas.get(b) or {}).get("clase")
    if not c: continue
    c = c.replace("/", "."); f, _ = cambia(c)
    if solo_agua(c): f = f - {"updateShape"}
    for m in f & set(HACE) - hecho[b]:
        falta[HACE[m]].add(b)
lineas = [f"{len(v)} bloque{'s' if len(v) > 1 else ''}: {k} ({', '.join(sorted(v)[:3])}{'…' if len(v) > 3 else ''})" for k, v in sorted(falta.items(), key=lambda x: -len(x[1]))]
# Clases de bloque del mod que no se han podido unir a ningún bloque: también se dicen.
unidas, propias = set(), {re.sub("[/$]", ".", (a or {}).get("clase") or "") for a in altas.values()}
for c in propias:
    while c in clases: unidas.add(c); c = clases[c][0]
for c in sorted(set(clases) - unidas):
    f, base = cambia(c)
    if re.search(r"world\.level\.block\.(?!entity|state)[\w.]+$", base or "") and f & set(HACE): lineas.append(f"clase {c.rsplit('.', 1)[-1]} (no se sabe de qué bloques): {', '.join(sorted({HACE[m] for m in f & set(HACE)}))}")
obj = collections.defaultdict(set)
for c in clases:
    f, base = cambia(c)
    if re.search(r"\.item\.", base or "") or re.search(r"Item$", (base or "").rsplit(".", 1)[-1]):
        for m in f & set(OBJETO): obj[OBJETO[m]].add(c.rsplit(".", 1)[-1])
lineas += [f"objetos: {k} ({', '.join(sorted(v)[:4])})" for k, v in sorted(obj.items())]
# Cosas que se dan de alta por código: la clase que las nombra.
ALTA = [(r"StructureTemplatePool", "edificios añadidos a las aldeas del juego"), (r"entity/npc/(villager/)?VillagerProfession\b", "aldeanos con oficio propio"),
        (r"EntityType\$Builder|EntityType\$EntityFactory", "criaturas o vehículos propios"), (r"inventory/MenuType\$MenuSupplier|IMenuTypeExtension|ExtendedScreenHandlerType|ExtendedMenuType", "ventanas propias (menús)"),
        (r"SimpleParticleType|FabricParticleTypes", "partículas propias"), (r"client/renderer/blockentity/BlockEntityRenderer\b", "bloques con dibujo animado"),
        (r"BiomeModifications|BiomeModifier", "cambios en los biomas"), (r"levelgen/feature/Feature\b", "generación del mundo hecha con código"),
        (r"world/effect/MobEffect\b(?!s)", "efectos de poción propios"), (r"CriterionTrigger\b", "logros con condiciones propias")]
hecho_ya = json.loads((out/"aldeas.json").read_text()) if (out/"aldeas.json").is_file() else {}   # de aldeas.py
if any(o["sonido"] for o in hecho_ya.get("oficios", [])): lineas.append("el sonido del aldeano al trabajar (con él, el mundo no abre a quien no tenga descargados los sonidos de Minecraft)")
recortados = json.loads((out/"encantamientos.json").read_text()) if (out/"encantamientos.json").is_file() else {}   # de materiales.py
if recortados: lineas.append(f"el efecto especial de {len(recortados)} encantamientos ({', '.join(sorted(recortados)[:4])})")
ajenas = json.loads((out/"recetas_fuera.json").read_text()) if (out/"recetas_fuera.json").is_file() else {}   # de materiales.py
for m in maq: ajenas.pop(m["tipo_receta"], None)
for k, v in ajenas.items(): lineas.append(f"{len(v)} recetas de su máquina `{k}`")
objetos = json.loads((out/"objetos.json").read_text()) if (out/"objetos.json").is_file() else {}   # de objetos.py
if objetos.get("sin"): lineas.append(f"{len(objetos['sin'])} herramientas o armaduras sin sus números ({', '.join(objetos['sin'][:4])}…)")
inventadas = json.loads((out/"texturas.json").read_text()) if (out/"texturas.json").is_file() else []   # de texturas.py
if inventadas: lineas.append(f"{len(inventadas)} texturas que el mod no trae, inventadas por parecido ({', '.join(x[0] for x in inventadas[:4])}): míralas")
biomas = json.loads((out/"mundo.json").read_text()) if (out/"mundo.json").is_file() else {}   # de mundo.py
if biomas.get("sin"): lineas.append(f"{biomas['sin']} cambios en los biomas que no se han sabido leer")
# Con tamaño 1 o 2 la fórmula de Minecraft no llega al centro de ningún bloque (0 de 20000): la veta no sale, tampoco en Java.
def veta(p): d = json.loads(p.read_text(encoding="utf-8-sig")); d = d | d.get("config", {}); return d if d.get("type") == "minecraft:ore" else {}
vetas = [v for p in (out/"carry/data").glob("*/worldgen/*feature/*.json") if (v := veta(p))]
pone = lambda v: {(s if isinstance(s := t["state"], str) else s.get("Name") or s.get("id") or str(s)) for t in v.get("targets", [])}
salen = set().union(*(pone(v) for v in vetas if v.get("size", 9) > 2)); nunca = sorted(set().union(*(pone(v) for v in vetas if v.get("size", 9) <= 2)) - salen)
if nunca: lineas.append(f"{len(nunca)} minerales que nunca salen en el mundo, igual que en el mod original (vetas de tamaño 1 o 2): {', '.join(nunca[:6])}")
if biomas: ALTA = [x for x in ALTA if "biomas" not in x[1]]
ALTA = [x for x in ALTA if not (hecho_ya.get("casas") and "aldeas" in x[1] or hecho_ya.get("oficios") and "oficio" in x[1])]
for r, que in ALTA:
    q = [n for n, d in datos.items() if re.search((r + r"[;\x00-\x08]").encode() if r[-1] != "b" else r.encode(), d)]
    if "hecha con código" in que: q = [n for n in q if (clases.get(n[:-6].replace("/", "."), ("",))[0] or "").endswith("levelgen.feature.Feature")]
    if maq and ("menús" in que or "animado" in que):   # lo de las máquinas ya está: quedan las ventanas y los dibujos de lo demás
        ya = {x for m in maq for x in (m["ventana"]["menu"], m["pintor"])}; resto = [n for n in q if n[:-6] not in ya]
        hay = re.compile(b"world/inventory/AbstractContainerMenu" if "menús" in que else b"client/renderer/blockentity/BlockEntityRenderer\\b")
        otras = [n for n in resto if n[:-6] not in ya and hay.search(datos[n]) and re.search("Menu$|Handler$" if "menús" in que else "Renderer$", n[:-6]) and "abstract" not in n.lower()]
        if not otras and len(resto) < len(q) + ("menús" in que): continue
    if q: lineas.append(f"{que} ({', '.join(sorted({x.rsplit('/', 1)[-1][:-6].split('$')[0] for x in q})[:3])})")
# Lo que trae para el mundo como archivos sí pasa; se dice para poder probarlo.
nom = lambda n: n.split("/")
mundo = collections.Counter("/".join(nom(n)[2:4]) if nom(n)[2] == "worldgen" else nom(n)[2] for n in z.namelist()
    if n.startswith("data/") and len(nom(n)) > 3 and not n.endswith("/") and (nom(n)[2] in ("worldgen", "structure", "loot_modifiers", "dimension", "dimension_type") or "biome_modifier" in n))
sin = sorted(n for n in z.namelist() if re.match(r"(assets|data)/[^/]+/.+[^/]$", n) and not (carry/n).exists() and not (carry/"sunrise-mod.toml").read_text().count("[[jar]]"))
tipo = lambda n: "/".join(n.split("/")[:3])
sin = collections.Counter(tipo(n) for n in sin)
print("QUÉ FALTA de lo que hace el mod original:" if lineas else "QUÉ FALTA: nada que se haya encontrado en el código del mod")
for l in lineas: print("  -", l)
if mundo: print("PARA EL MUNDO trae (los archivos pasan, hay que probarlo en el juego):", dict(mundo))
if sin: print("Archivos del mod que no van tal cual (sobrantes, viejos o cambiados):", dict(sin))
(out/"QUE_FALTA.md").write_text("# Qué falta\n" + "".join(f"- {l}\n" for l in lineas or ["Nada que se haya encontrado."]) +
    (f"\nPara el mundo trae: {dict(mundo)}\n" if mundo else "") + (f"\nArchivos que no van tal cual: {dict(sin)}\n" if sin else ""), encoding="utf-8")
