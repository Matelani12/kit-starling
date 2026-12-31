#!/usr/bin/env python3
"""antiguo.py MOD.jar STARLING: escribe en la salida la ruta del jar que debe leer el conversor. Un mod de 26.3 pasa tal cual.

Un mod Fabric viejo (1.x, con nombres intermediary `class_123`) se trae a lo que el conversor ya lee: sus clases se renombran a los
nombres de Mojang (tiny-remapper + intermediary + los mapeos oficiales de esa versión) y sus datos pasan al formato 26.3 (datos_antiguos.py).
Todo lo que se baja se comprueba con su sha1 y se guarda en STARLING/.local/antiguo: nada de eso va al repositorio."""
import hashlib, io, json, os, pathlib, re, subprocess, sys, tempfile, urllib.request, zipfile

FABRIC = "https://maven.fabricmc.net/net/fabricmc/"
MANIFIESTO = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
REMAPPER = "0.15.0"

def aviso(t): print(t, file=sys.stderr)
def baja(url, destino, sha1=None):
    """Baja `url` a `destino` y comprueba su sha1 (el dado, o el que publica el Maven al lado)."""
    f = pathlib.Path(destino)
    if sha1 is None:
        g = f.with_name(f.name + ".sha1")
        if not g.exists(): g.parent.mkdir(parents=True, exist_ok=True); g.write_bytes(urllib.request.urlopen(url + ".sha1", timeout=60).read())
        sha1 = g.read_text().split()[0]
    if not f.exists() or hashlib.sha1(f.read_bytes()).hexdigest() != sha1:
        d = urllib.request.urlopen(url, timeout=300).read()
        if hashlib.sha1(d).hexdigest() != sha1: sys.exit(f"antiguo: la descarga de {url} no cuadra con su sha1")
        f.parent.mkdir(parents=True, exist_ok=True); t = f.with_name(f.name + ".parte"); t.write_bytes(d); t.replace(f)
    return f

def es_antiguo(z):
    return any(b"net/minecraft/class_" in z.read(n) for n in z.namelist() if n.endswith(".class"))
def version(z, lista):
    """La versión de Minecraft que pide `fabric.mod.json`: la más alta que nombra como válida."""
    d = json.loads(z.read("fabric.mod.json"), strict=False).get("depends", {}).get("minecraft", "")
    halladas = []
    for t in (d if isinstance(d, list) else [d]):
        for op, v in re.findall(r"(<=|>=|<|>|=|~|\^)?\s*(1\.\d+(?:\.(?:\d+|x|\*))?)", t):
            if op == "<": continue
            if v.endswith(("x", "*")): v = next((i for i in lista if i == v[:-2] or i.startswith(v[:-1])), v[:-2])
            if v in lista: halladas.append(v)
    if not halladas: sys.exit(f"antiguo: no sé para qué versión de Minecraft es (depends.minecraft = {d!r})")
    return max(halladas, key=lambda v: [int(p) for p in v.split(".")])

def mapeo(v, inter, mojang, destino):
    """Junta intermediary (oficial → intermediary) con los de Mojang (nombre → oficial) en un tiny «intermediary → named»."""
    clases, miembros, nombres = {}, [], {}   # oficial → intermediary; (clase, m|f, desc, oficial, intermediary)
    actual = None
    for l in inter.splitlines()[1:]:
        p = l.split("\t")
        if p[0] == "c": actual = p[1]; clases[actual] = p[2]
        elif len(p) == 5 and p[1] in "mf": miembros.append((actual, p[1], p[2], p[3], p[4]))
    oficial = {}
    for l in mojang.splitlines():
        if (m := re.match(r"(\S+) -> (\S+):$", l)): oficial[m[1].replace(".", "/")] = m[2].replace(".", "/")
    PRIM = dict(zip("void boolean byte char short int long float double".split(), "VZBCSIJFD"))
    def desc(t):
        n = t.count("[]"); t = t.replace("[]", "")
        return "[" * n + (PRIM.get(t) or "L" + oficial.get(t.replace(".", "/"), t.replace(".", "/")) + ";")
    named = {}
    for l in mojang.splitlines():
        if (m := re.match(r"(\S+) -> (\S+):$", l)): actual = m[2].replace(".", "/"); named[actual] = m[1].replace(".", "/")
        elif (m := re.match(r"\s+(?:\d+:\d+:)?(\S+) ([\w$<>]+)(\((.*)\))?(?::\S+)? -> (\S+)$", l)):
            d = desc(m[1]) if m[3] is None else "(" + "".join(desc(x) for x in m[4].split(",") if x) + ")" + desc(m[1])
            nombres[(actual, d, m[5])] = m[2]
    a_inter = lambda d: re.sub(r"L([^;]+);", lambda m: f"L{clases.get(m[1], m[1])};", d)
    filas = {c: [f"c\t{i}\t{named.get(c, i)}"] for c, i in clases.items()}
    for c, q, d, o, i in miembros:
        if (n := nombres.get((c, d, o))): filas[c].append(f"\t{q}\t{a_inter(d)}\t{i}\t{n}")
    destino.write_text("tiny\t2\t0\tintermediary\tnamed\n" + "".join("\n".join(f) + "\n" for f in filas.values()))

def herramientas(v, cache):
    """tiny-remapper, el mapeo de la versión y el juego en nombres intermediary (hace falta para lo que el mod hereda)."""
    listas = cache/"manifiesto.json"
    meta = next((x for x in json.loads(listas.read_bytes())["versions"] if x["id"] == v), None)
    d = json.loads(baja(meta["url"], cache/v/"version.json", meta["sha1"]).read_bytes())
    if "client_mappings" not in d["downloads"]: sys.exit(f"antiguo: Mojang no publica los nombres de la {v}")
    tr = baja(f"{FABRIC}tiny-remapper/{REMAPPER}/tiny-remapper-{REMAPPER}-fat.jar", cache/"tiny-remapper.jar")
    ij = baja(f"{FABRIC}intermediary/{v}/intermediary-{v}-v2.jar", cache/v/"intermediary.jar")
    inter = zipfile.ZipFile(ij).read("mappings/mappings.tiny").decode()
    mo = baja(d["downloads"]["client_mappings"]["url"], cache/v/"client.txt", d["downloads"]["client_mappings"]["sha1"])
    juego = baja(d["downloads"]["client"]["url"], cache/v/"client.jar", d["downloads"]["client"]["sha1"])
    tiny = cache/v/"nombres.tiny"
    if not tiny.exists(): mapeo(v, inter, mo.read_text(), tiny)
    base = cache/v/"juego-intermediary.jar"
    if not base.exists():
        f = cache/v/"oficial.tiny"; f.write_text(inter); parte = cache/v/"juego.parte.jar"
        remapea(tr, juego, parte, f, "official", "intermediary", []); parte.replace(base)
    return tr, tiny, base

# Clases que cambiaron de nombre entre 1.20 y 26.3 (o que eran de Fabric API y hacen lo que una del juego): el resto del conversor
# solo conoce las de ahora.
AHORA = {b"net/minecraft/resources/ResourceLocation": b"net/minecraft/resources/Identifier", b"net/minecraft/world/item/UseAnim": b"net/minecraft/world/item/ItemUseAnimation",
         b"net/fabricmc/fabric/api/item/v1/FabricItemSettings": b"net/minecraft/world/item/Item$Properties",
         b"net/fabricmc/fabric/api/object/builder/v1/block/FabricBlockSettings": b"net/minecraft/world/level/block/state/BlockBehaviour$Properties"}
def _r(t): return dict(x.split(":") for x in t.split())
# Métodos y campos que cambiaron de nombre, por la clase en la que se piden.
RENOMBRADOS = {
    "net/minecraft/world/effect/MobEffects": _r("MOVEMENT_SPEED:SPEED MOVEMENT_SLOWDOWN:SLOWNESS DIG_SPEED:HASTE DIG_SLOWDOWN:MINING_FATIGUE DAMAGE_BOOST:STRENGTH "
        "HEAL:INSTANT_HEALTH HARM:INSTANT_DAMAGE JUMP:JUMP_BOOST CONFUSION:NAUSEA DAMAGE_RESISTANCE:RESISTANCE"),
    "net/minecraft/world/food/FoodProperties$Builder": _r("saturationMod:saturationModifier alwaysEat:alwaysEdible"),
    "net/minecraft/world/item/Item$Properties": _r("maxCount:stacksTo maxDamage:durability maxDamageIfAbsent:durability defaultDurability:durability fireproof:fireResistant recipeRemainder:craftRemainder"),
    "net/minecraft/world/level/block/state/BlockBehaviour$Properties": _r("create:of copyOf:ofFullCopy copy:ofFullCopy nonOpaque:noOcclusion requiresTool:requiresCorrectToolForDrops "
        "sounds:sound luminance:lightLevel breakInstantly:instabreak dropsNothing:noLootTable hardness:destroyTime resistance:explosionResistance")}

def al_dia_clase(clase, sueltas):
    """Reescribe la tabla de constantes de una clase. `sueltas`: lo que se hereda a través de una librería que no está (GeckoLib,
    Fabric API) queda sin renombrar, y como cada `method_N`/`field_N` es único en todo el juego, se cambia por las buenas."""
    n = int.from_bytes(clase[8:10], "big"); i, k = 10, 1; tabla = [None] * n
    while k < n:
        t = clase[i]
        if t == 1:
            largo = int.from_bytes(clase[i+1:i+3], "big"); v = clase[i+3:i+3+largo]; v = sueltas.get(v, v)
            for a, b in AHORA.items(): v = v.replace(a, b)
            tabla[k] = [1, v]; i += 3 + largo
        else:
            largo = {3: 5, 4: 5, 5: 9, 6: 9, 7: 3, 8: 3, 15: 4, 16: 3, 19: 3, 20: 3}.get(t, 5); tabla[k] = [t, clase[i+1:i+largo]]; i += largo
            if t in (5, 6): k += 1
        k += 1
    u = lambda b, o=0: int.from_bytes(b[o:o+2], "big")
    for x in tabla[1:]:
        if x and x[0] in (9, 10, 11):
            dueno = tabla[u(tabla[u(x[1])][1])][1].decode("utf-8", "replace"); nat = tabla[u(x[1], 2)][1]
            if (nuevo := RENOMBRADOS.get(dueno, {}).get(tabla[u(nat)][1].decode("utf-8", "replace"))):
                tabla += [[1, nuevo.encode()], [12, len(tabla).to_bytes(2, "big") + nat[2:4]]]; x[1] = x[1][:2] + (len(tabla) - 1).to_bytes(2, "big")
    pool = b"".join(bytes([x[0]]) + (len(x[1]).to_bytes(2, "big") if x[0] == 1 else b"") + x[1] for x in tabla[1:] if x)
    return clase[:8] + len(tabla).to_bytes(2, "big") + pool + clase[i:]

def remapea(tr, entra, sale, tiny, de, a, clases):
    env = {k: w for k, w in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
    r = subprocess.run(["java", "-jar", str(tr), str(entra), str(sale), str(tiny), de, a, *map(str, clases), "--ignoreconflicts"],
                       capture_output=True, text=True, env=env)
    if r.returncode or not pathlib.Path(sale).exists(): sys.exit("antiguo: tiny-remapper falló: " + (r.stderr or r.stdout)[-600:])

def convierte(jar, cache):
    """El jar viejo, ya con nombres de Mojang y datos 26.3, en la caché."""
    lista = cache/"manifiesto.json"
    if not lista.exists(): cache.mkdir(parents=True, exist_ok=True); lista.write_bytes(urllib.request.urlopen(MANIFIESTO, timeout=60).read())
    with zipfile.ZipFile(jar) as z: v = version(z, [x["id"] for x in json.loads(lista.read_bytes())["versions"] if x["type"] == "release"])
    aviso(f"antiguo: mod de Minecraft {v}; paso sus nombres a los de Mojang y sus datos a 26.3")
    tr, tiny, base = herramientas(v, cache)
    propia = pathlib.Path(__file__).resolve().parent
    huella = hashlib.sha1(pathlib.Path(jar).read_bytes() + (propia/"antiguo.py").read_bytes() + (propia/"datos_antiguos.py").read_bytes()).hexdigest()
    final = cache/"jars"/huella/pathlib.Path(jar).name
    if final.exists(): return final
    final.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        t = pathlib.Path(tmp)
        def nombres(origen, n):
            sale = t/f"{n}.jar"; remapea(tr, origen, sale, tiny, "intermediary", "named", [base]); return sale
        r = zipfile.ZipFile(nombres(pathlib.Path(jar).resolve(), "mod"))
        ficheros = {n: r.read(n) for n in r.namelist() if not n.endswith("/")}
        # Las librerías que lleva dentro traen los mismos nombres viejos.
        for i, n in enumerate(x for x in ficheros if re.match(r"META-INF/jars/.*\.jar$", x)):
            d = t/f"dentro{i}.src.jar"; d.write_bytes(ficheros[n]); ficheros[n] = nombres(d, f"dentro{i}").read_bytes()
    sueltas = {p[3].encode(): p[4].encode() for l in tiny.read_text().splitlines() if (p := l.split("\t"))[0] == "" and len(p) == 5 and re.match(r"(method|field)_\d", p[3])}
    ficheros = {n: al_dia_clase(d, sueltas) if n.endswith(".class") else d for n, d in ficheros.items()}
    from datos_antiguos import al_dia, huevos
    ficheros, notas = al_dia(ficheros)
    # El conversor (y port-pack) toman como objetos los de la carpeta que se llama como el mod: si el mod se registra con otro
    # nombre de carpeta, ese es su nombre de verdad.
    f = json.loads(ficheros["fabric.mod.json"], strict=False)
    suyos = {m[1] for n in ficheros if (m := re.match(r"assets/([^/]+)/models/", n))} - {"minecraft"}
    if len(suyos) == 1 and f.get("id") not in suyos: notas.append(f"el mod se llama «{f['id']}» pero sus cosas son de «{min(suyos)}»: se usa este"); f["id"] = min(suyos); ficheros["fabric.mod.json"] = json.dumps(f).encode()
    with tempfile.TemporaryDirectory() as tmp:
        fs = []
        for i, d in enumerate(d for n, d in ficheros.items() if n.endswith(".class") and b"SpawnEggItem" in d):
            (pathlib.Path(tmp)/f"{i}.class").write_bytes(d); fs.append(f"{i}.class")
        env = {k: w for k, w in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
        if fs: huevos(ficheros, subprocess.run(["javap", "-c", "-p", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout)
    ficheros["antiguo.json"] = json.dumps({"version": v, "notas": notas}, ensure_ascii=False, indent=1).encode()
    quedan = sum(1 for n, d in ficheros.items() if n.endswith(".class") and re.search(rb"(method|field)_\d+|class_\d+", d))
    if quedan: aviso(f"antiguo: {quedan} clases conservan algún nombre intermediary")
    parte = final.with_suffix(".parte")
    with zipfile.ZipFile(parte, "w", zipfile.ZIP_DEFLATED) as s:
        for n, d in ficheros.items(): s.writestr(n, d)
    parte.replace(final)
    return final

if __name__ == "__main__":
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
    jar, st = sys.argv[1], pathlib.Path(sys.argv[2])
    with zipfile.ZipFile(jar) as z: viejo = "fabric.mod.json" in z.namelist() and es_antiguo(z)
    print(convierte(jar, st/".local"/"antiguo") if viejo else jar)
