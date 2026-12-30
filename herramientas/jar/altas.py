"""Cómo da de alta cada bloque un mod, leído en sus clases con `javap` (sin ejecutarlas). Lo usan propios.py y
materiales.py. Cada autor lo escribe a su manera, así que en vez de buscar una forma concreta se lee cada método en
orden, con las funciones auxiliares (lambdas) metidas en su sitio, y se reparte lo que va saliendo:

- `new Clase(ofFullCopy(Blocks.X)..., "nombre")`: primero la copia y luego el nombre (Macaw's);
- `register("nombre", Clase::new, () -> ofFullCopy(Blocks.X))`: primero el nombre (Axperty);
- `new MCBlock("nombre", new Clase(ofFullCopy(BLOCK.getValue("minecraft", "x"))))`: por su id (Moar Concrete)."""
import os, pathlib, re, subprocess, tempfile, zipfile

SONIDO = {"WOOD": "oak_planks", "METAL": "iron_block", "GLASS": "glass", "STONE": "stone", "WOOL": "white_wool", "GRASS": "grass_block",
          "BAMBOO": "bamboo", "BAMBOO_WOOD": "bamboo_planks", "LANTERN": "lantern", "CHAIN": "iron_chain", "CROP": "wheat", "SAND": "sand",
          "GRAVEL": "gravel", "CHERRY_WOOD": "cherry_planks", "NETHER_WOOD": "crimson_planks", "COPPER": "copper_block"}
M = r"net/minecraft/world/level/block/"
MARCA = re.compile(
    rf"// String (?P<texto>\S+)$|Field {M}Blocks\.(?P<bloque>[A-Z0-9_]+):|Registry\.(?P<busca>getValue|get|getOptional):"
    r"|Properties\.(?P<copia>of(?:Full|Legacy)Copy):|Properties\.(?P<nueva>of):|Properties\.(?P<num>strength|destroyTime|explosionResistance):\((?P<fs>F+)\)"
    r"|Properties\.(?P<pico>requiresCorrectToolForDrops):|Properties\.(?P<facil>instabreak):|SoundType\.(?P<suena>[A-Z0-9_]+):"
    rf"|BlockSetType\.(?P<tipo>[A-Z0-9_]+):|(?P<clase>[\w/$]+)\.\"<init>\":\([^)]*{M}state/BlockBehaviour\$Properties;"
    r"|DyeColor\.(?P<color>[A-Z_]+):"
    r"|float (?P<f>-?[\d.]+)f|fconst_(?P<c>\d)", re.M)

def metodos(jar):
    """Los métodos de las clases que dan de alta bloques, con las lambdas de la misma clase desplegadas."""
    with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(jar) as z:
        fs = []
        for i, n in enumerate(x for x in z.namelist() if x.endswith(".class")):
            d = z.read(n)
            if b"BlockBehaviour$Properties" in d: f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(str(f))
        env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
        texto = subprocess.run(["javap", "-p", "-v", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout if fs else ""
    for clase in re.split(r"(?m)^Classfile .*\n", texto):
        cuerpo, _, arranque = clase.partition("\nBootstrapMethods:\n")
        lam = {}   # número de InvokeDynamic -> lo que llama
        for t in re.finditer(r"(?m)^  (\d+): #.*\n((?:    .*\n)+)", arranque):
            r = re.search(r"REF_(?:invokeStatic|newInvokeSpecial|invokeSpecial|invokeVirtual) (\S+)", t[2]); lam[t[1]] = r[1] if r else ""
        partes = {}
        for m in re.split(r"\n\s*\n", cuerpo.partition("\n{\n")[2]):
            if (n := re.search(r"([\w$]+)\(.*\).*;\s*$|static \{\};", m.splitlines()[0] if m.strip() else "")): partes.setdefault(n[1] or "static", m)
        def abrir(m, hondo=0):
            def una(l):
                que = lam.get(l[1], ""); n = re.search(r"\.([\w$]+):", que)
                if n and n[1].startswith("lambda") and n[1] in partes and hondo < 4: return abrir(partes[n[1]], hondo + 1)
                return "// Method " + que
            return re.sub(r"// InvokeDynamic #(\d+):.*", una, m)
        yield from (abrir(m) for n, m in partes.items() if not n.startswith("lambda") or re.search(r"// String ", m))

def registros(jar, nombres, defecto):
    """nombre -> {clase, tipo, madre, hardness, explosion_resistance, requires_tool, sounds, nueva}, con lo que se sepa."""
    fuera, choca = {}, set()
    def guardar(r):
        n = r.pop("nombre", None)
        if not n or not ({"madre", "nueva"} & set(r)): return
        if n in fuera and fuera[n] != r:
            choca.add(n)   # repetido por error en el mod: vale el que se parece al nombre
            if not n.startswith(r.get("madre", "?").rsplit("_", 1)[0]): return
        fuera[n] = r
    for m in metodos(jar):
        r, textos, nums, ultimo = {}, [], [], None
        for t in MARCA.finditer(m):
            g = {k: v for k, v in t.groupdict().items() if v is not None}
            if "f" in g or "c" in g: nums.append(float(g.get("f") or g["c"]))
            elif "texto" in g:
                textos.append(g["texto"])
                if g["texto"] in nombres:
                    if r.get("nombre", g["texto"]) != g["texto"]: guardar(r); r = {}
                    r["nombre"] = g["texto"]
            elif "bloque" in g:
                ultimo = g["bloque"].lower()   # Blocks.WOOL es la colección de todos los colores; el suyo viene después
                if "minecraft:" + ultimo not in defecto and "minecraft:white_" + ultimo in defecto: ultimo = "white_" + ultimo
            elif "color" in g:
                if ultimo and ultimo.startswith("white_") and "minecraft:" + (b := g["color"].lower() + ultimo[5:]) in defecto: ultimo = b
            elif "busca" in g:
                if textos and "minecraft:" + textos[-1].removeprefix("minecraft:") in defecto: ultimo = textos[-1].removeprefix("minecraft:")
            elif "copia" in g or "nueva" in g:
                if "nombre" in r and {"madre", "nueva"} & set(r): guardar(r); r = {}
                if "nueva" in g: r["nueva"] = True
                elif ultimo and "minecraft:" + ultimo in defecto: r["madre"] = ultimo
            elif "num" in g:
                v = nums[-len(g["fs"]):]
                if v and g["num"] != "explosionResistance": r["hardness"] = v[0]
                if v and g["num"] != "destroyTime": r["explosion_resistance"] = v[-1]
            elif "facil" in g: r["hardness"] = r["explosion_resistance"] = 0.0
            elif "pico" in g: r["requires_tool"] = True
            elif "suena" in g:
                b = "minecraft:" + SONIDO.get(g["suena"], g["suena"].lower())
                if b in defecto: r["sounds"] = b
            elif "tipo" in g: r["tipo"] = g["tipo"].lower()
            elif "clase" in g and not g["clase"].endswith("/BlockItem"): r["clase"] = g["clase"]
        guardar(r)
    return fuera, choca

def familias(jar, defecto, propios=()):
    """Mods que arman los nombres al arrancar (material + forma): `stoneFamily(Blocks.ANDESITE, "andesite")` da la
    madre de todo bloque con «andesite» en el nombre. Devuelve palabra -> bloque."""
    fuera = {}
    with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(jar) as z:
        fs = []
        for i, n in enumerate(x for x in z.namelist() if x.endswith(".class")):
            d = z.read(n)
            if b"net/minecraft/world/level/block/Blocks" in d: f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(str(f))
        env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
        texto = subprocess.run(["javap", "-p", "-c", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout if fs else ""
    # La base puede ser de Minecraft o un bloque del propio mod (`ModBlocks.RAW_PURPUR`), con una conversión en medio.
    for c, b, n in re.findall(r"Field (\S+)\.([A-Z0-9_]+):L\S+;\n(?:.*invoke\w+ .*\n)?.*// String ([a-z0-9_]+)$", texto, re.M):
        if b.lower() in (propios if c != M + "Blocks" else ()) or c == M + "Blocks" and "minecraft:" + b.lower() in defecto: fuera.setdefault(n, b.lower())
    return fuera
