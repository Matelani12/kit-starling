#!/usr/bin/env python3
"""propios.py SALIDA MOD.jar RECURSOS: declara los bloques que `sunrise-port-pack` dejó fuera por
tener propiedades que ningún bloque de Minecraft tiene. Pasarlo antes de limpiar.py y materiales.py.

De cada bloque saca, sin ejecutar nada del mod:
- propiedades y valores: de su blockstate;
- forma de cada estado: de las cajas de su modelo (aproximada: un giro raro queda como su caja recta);
- estado inicial, agua, dureza, sonido y luz: de las clases del .jar, leídas con `javap`.
Lo que el mod hace con código (apilarse, crecer, guardar cosas) no se convierte. Con `facing` y `open` la
base es una puerta de valla, así que se abre al tocarla."""
import collections, functools, itertools, json, math, os, pathlib, re, shutil, subprocess, sys, tempfile, zipfile

salida, jar, rec = map(pathlib.Path, sys.argv[1:4])
raiz = salida/"carry"
def leer(p): return json.loads(pathlib.Path(p).read_text(encoding="utf-8"))
def escribir(p, d):
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(d, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
defecto = leer(rec/"facts.json")["defaults"]
CUATRO = {"north", "south", "east", "west"}; BOOL = {"true", "false"}

# --- Clases del mod -----------------------------------------------------------------------------
def desmontar():
    with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(jar) as z:
        fs = []
        for i, n in enumerate(x for x in z.namelist() if x.endswith(".class")):
            d = z.read(n)
            if b"level/block/" in d:
                f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(str(f))
        env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
        return subprocess.run(["javap", "-p", "-c", *fs], capture_output=True, text=True, env=env, cwd=tmp).stdout if fs else ""
clases = {}
for trozo in re.split(r"(?m)^Compiled from .*\n", desmontar()):
    m = re.search(r"(?m)^(?:[a-z]+ )*class (\S+?)(?:<.*?>)?(?: extends (\S+?))?(?:<|\s|\{)", trozo)
    if m: clases[m[1].replace(".", "/")] = {"madre": (m[2] or "").replace(".", "/"), "metodos": re.split(r"\n\s*\n", trozo)}
CAMPO = r"// Field (?:(\S+?)\.)?(\w+):L\S*?/(?:Boolean|Enum|Integer|Direction)Property;"
ALIAS = {"horizontal_facing": "facing", "horizontal_axis": "axis", "door_hinge": "hinge", "rotation_16": "rotation", "stairs_shape": "shape"}
nombre_de = {}   # (clase, CAMPO) -> nombre de la propiedad
for c, k in clases.items():
    for m in k["metodos"]:
        if "static {}" not in m: continue
        for t in re.finditer(r"// String (\w+)\n(?:(?!.*// String).*\n)*?.*?Property\.create:.*\n(?:.*checkcast.*\n)?.*putstatic\s+#\d+\s+" + CAMPO, m):
            nombre_de[(t[2] or c, t[3])] = t[1]
        for t in re.finditer(r"getstatic\s+#\d+\s+" + CAMPO + r"\n.*putstatic\s+#\d+\s+" + CAMPO, m):
            nombre_de[(t[3] or c, t[4])] = nombre_de.get((t[1] or c, t[2])) or ALIAS.get(t[2].lower(), t[2].lower())
def propiedad(c, dueno, campo):
    d = dueno or c
    while d in clases:
        if (d, campo) in nombre_de: return nombre_de[(d, campo)]
        d = clases[d]["madre"]
    return ALIAS.get(campo.lower(), campo.lower())
def ancestro(c):
    while c in clases: c = clases[c]["madre"]
    return c.rsplit("/", 1)[-1]
def metodo(c, texto):
    while c in clases:
        for m in clases[c]["metodos"]:
            if texto in m: return m
        c = clases[c]["madre"]
    return ""
ENTERO = re.compile(r"\b(?:iconst_(\d)|bipush\s+(\d+)|sipush\s+(\d+))")
def entero(l): m = ENTERO.search(l); return next(g for g in m.groups() if g) if m else None
info, por_nombre, choque = {}, {}, set()
nombres = {f.relative_to(ns/"blockstates").with_suffix("").as_posix() for ns in (raiz/"assets").iterdir() for f in (ns/"blockstates").rglob("*.json")}
for c in clases:
    defi = metodo(c, " createBlockStateDefinition(")
    if not defi and ancestro(c) != "LanternBlock": continue
    props = {propiedad(c, a, b) for a, b in re.findall(CAMPO, defi)}
    d = {}; m = metodo(c, "registerDefaultState:")
    for t in re.finditer(r"getstatic\s+#\d+\s+" + CAMPO + r"\n((?:(?!setValue|getstatic\s+#\d+\s+// Field \S*:L\S*Property;).*\n)+?).*setValue:", m):
        p = propiedad(c, t[1], t[2]); l = t[3]; n = entero(l); e = re.search(r"// Field \S*?\.?([A-Z0-9_]+):", l)
        if "Boolean.valueOf" in l: d[p] = "true" if n == "1" else "false"
        elif e: d[p] = e[1].lower()
        elif n is not None: d[p] = n
    if ancestro(c) == "LanternBlock": props |= {"hanging", "waterlogged"}; d = {"hanging": "false", "waterlogged": "false"} | d
    info[c] = {"props": props, "defecto": d, "opuesto": "getOpposite" in metodo(c, " getStateForPlacement(")
               or "getClickedFace" in metodo(c, " getStateForPlacement("), "material": {}, "luz": None}
SONIDO = {"WOOD": "oak_planks", "METAL": "iron_block", "GLASS": "glass", "STONE": "stone", "WOOL": "white_wool", "GRASS": "grass_block",
          "BAMBOO": "bamboo", "BAMBOO_WOOD": "bamboo_planks", "LANTERN": "lantern", "CHAIN": "iron_chain", "CROP": "wheat", "SAND": "sand"}
for c, k in clases.items():
    for m in k["metodos"]:
        l = re.search(r" int lambda\$.*BlockState\)", m) and re.search(CAMPO + r"(?:.*\n)+?.*\bifeq\b.*\n(.*)\n.*ireturn", m)
        if l and entero(l[3]) and (l[1] or c) in info:
            info[l[1] or c]["luz"] = (propiedad(c, l[1], l[2]), int(entero(l[3])))
        # Varias altas pueden ir en un método: cada tramo empieza en Properties.of y es del primer nombre que siga.
        tramos = re.split(r"(?=.*BlockBehaviour\$Properties\.of:)", m)[1:]
        for tramo in tramos:
            f = re.search(r"((?:.*\n){1,2}).*Properties\.strength:\((F+)\)", tramo)
            if not f: continue
            v = [float(a or b) for a, b in re.findall(r"float (-?[\d.]+)f|fconst_(\d)", f[1])][-len(f[2]):]
            s = re.search(r"// Field \S*Sound(?:Type)?\.([A-Z_]+):", tramo); mat = {"requires_tool": "requiresCorrectToolForDrops" in tramo}
            if v: mat |= {"hardness": v[0], "explosion_resistance": v[-1]}
            if s and "minecraft:" + (b := SONIDO.get(s[1], s[1].lower())) in defecto: mat["sounds"] = "minecraft:" + b
            suyo = [x for x in re.findall(r"// String (\S+)", tramo) if x in nombres]
            quien = {x for x in re.findall(r"// class (\S+)", m) if x in info}
            if suyo: por_nombre[suyo[0]] = mat
            elif len(tramos) == 1 and len(quien) == 1:
                q = quien.pop()
                if info[q]["material"] not in ({}, mat): choque.add(q)
                info[q]["material"] = mat
for q in choque: info[q]["material"] = {}
def clase_de(props):
    hay = [(len(i["props"] - props), c) for c, i in info.items() if props <= i["props"]]
    return min(hay)[1] if hay else None

# --- Modelos y formas ---------------------------------------------------------------------------
@functools.cache
def modelo(n):
    ns, r = n.split(":", 1) if ":" in n else ("minecraft", n)
    for base in (raiz/"assets", rec/"assets"):
        if (p := base/ns/"models"/f"{r}.json").is_file():
            d = leer(p)
            return d["elements"] if d.get("elements") else (modelo(d["parent"]) if "parent" in d else [])
    return []
def girar(p, eje, grados, o=(8, 8, 8)):
    i, j = {"x": (1, 2), "y": (2, 0), "z": (0, 1)}[eje]; a = math.radians(grados); q = list(p); u, v = p[i]-o[i], p[j]-o[j]
    q[i], q[j] = o[i] + u*math.cos(a) - v*math.sin(a), o[j] + u*math.sin(a) + v*math.cos(a); return q
def cajas(n, x, y):
    fuera = []
    for e in modelo(n):
        a, b = e["from"], e["to"]; r = e.get("rotation") or {}
        ps = [[(a, b)[i][0], (a, b)[j][1], (a, b)[k][2]] for i in (0, 1) for j in (0, 1) for k in (0, 1)]
        giros = [(r["axis"], r.get("angle", 0))] if "axis" in r else [(k, r[k]) for k in "xyz" if r.get(k)]
        for eje, g in giros: ps = [girar(p, eje, g, r.get("origin", (8, 8, 8))) for p in ps]
        ps = [girar(girar(p, "x", -x), "y", -y) for p in ps]
        lo = [min(16, max(0, min(p[i] for p in ps))) for i in range(3)]; hi = [min(16, max(0, max(p[i] for p in ps))) for i in range(3)]
        fuera.append([round(v/16, 4) + 0.0 for v in lo + hi])
    return fuera
def forma(partes):
    cs = [c for n, x, y in partes for c in cajas(n, x, y)]
    llenas = [c for c in cs if all(c[i+3] - c[i] > 0.01 for i in range(3))] or \
             [[max(0, v - .03) for v in c[:3]] + [min(1, v + .03) for v in c[3:]] for c in cs]
    solas = sorted({tuple(c) for c in llenas}, key=lambda c: -math.prod(c[i+3]-c[i] for i in range(3)))
    dentro = lambda a, b: all(b[i] <= a[i] and a[i+3] <= b[i+3] for i in range(3))
    q = []
    for c in solas:
        if not any(dentro(c, o) for o in q): q.append(c)
    if len(q) > 10: q = [tuple(min(c[i] for c in q) for i in range(3)) + tuple(max(c[i] for c in q) for i in range(3, 6))]
    return [list(c) for c in q]
txt = lambda v: str(v).lower()
def cumple(w, e):
    if "OR" in w: return any(cumple(x, e) for x in w["OR"])
    if "AND" in w: return all(cumple(x, e) for x in w["AND"])
    return all((e.get(k) in txt(v).lstrip("!").split("|")) != txt(v).startswith("!") for k, v in w.items())
def partes(bs, e):
    primero = lambda a: a[0] if isinstance(a, list) else a
    if "multipart" in bs: r = [primero(p["apply"]) for p in bs["multipart"] if cumple(p.get("when", {}), e)]
    else: r = [primero(a) for k, a in bs["variants"].items() if all(e.get(q.split("=")[0]) == q.split("=")[1] for q in k.split(",") if q)][:1]
    return [(a["model"], a.get("x", 0), a.get("y", 0)) for a in r]
def valores(bs):
    v = collections.defaultdict(set)
    def ver(w):
        for k, x in w.items():
            if k in ("OR", "AND"): [ver(y) for y in x]
            else: v[k] |= set(txt(x).lstrip("!").split("|"))
    for k in bs.get("variants", {}):
        for q in filter(None, k.split(",")): a, b = q.split("="); v[a].add(b)
    for p in bs.get("multipart", []): ver(p.get("when", {}))
    return {k: (BOOL if x <= BOOL else x) for k, x in v.items()}

def volver(bs):
    """El mismo blockstate con `facing` al revés, si la base lo pone al contrario que el mod."""
    al = {"north": "south", "south": "north", "east": "west", "west": "east"}
    f = lambda s: "|".join(al.get(x, x) for x in s.split("|"))
    def w(d): return {k: [w(x) for x in v] if k in ("OR", "AND") else f(txt(v)) if k == "facing" else v for k, v in d.items()}
    if "multipart" in bs: return bs | {"multipart": [p | ({"when": w(p["when"])} if "when" in p else {}) for p in bs["multipart"]]}
    return bs | {"variants": {re.sub(r"(?<=facing=)\w+", lambda m: al[m[0]], k): v for k, v in bs["variants"].items()}}

# --- Declarar -----------------------------------------------------------------------------------
orden = lambda vs: sorted(vs, key=lambda v: (0, int(v), "") if v.isdigit() else (1, 0, v))
CUBOS = {"stone", "oak_log", "carved_pumpkin", "furnace", "redstone_lamp"}
def formas(bs, v):
    ks = sorted(v)
    return ks, {",".join(c): forma(partes(bs, dict(zip(ks, c)))) for c in itertools.product(*(orden(v[k]) for k in ks))}
def compacta(ks, tabla):
    if len({json.dumps(x) for x in tabla.values()}) == 1: return {"default": next(iter(tabla.values()))}
    return {"properties": ks, "values": tabla}
huecos = 0
hechos, sin_clase, no = collections.Counter(), [], {}
for ns in sorted((raiz/"assets").iterdir()):
    for f in sorted((ns/"blockstates").rglob("*.json")):
        n = f.relative_to(ns/"blockstates").with_suffix("").as_posix(); destino = raiz/f"data/{ns.name}/sunrise/block/{n}.json"
        bs = leer(f); v = valores(bs)
        if destino.exists():
            # Los que el convertidor hace sobre un cubo macizo, sin serlo: su forma, y que no tapen a los vecinos.
            d = leer(destino)
            if d["template"].split(":")[1] in CUBOS and "shapes" not in d and ("variants" in bs or "multipart" in bs):
                tabla = formas(bs, v)
                if any(x != [[0, 0, 0, 1, 1, 1]] for x in tabla[1].values()):
                    d["shapes"] = compacta(*tabla); d["properties"] = d.get("properties", {}) | {"occludes": False}; escribir(destino, d); huecos += 1
            continue
        if "variants" not in bs and "multipart" not in bs: no[n] = "formato desconocido"; continue
        c = clase_de(set(v)); i = info.get(c, {"props": set(), "defecto": {}, "opuesto": True, "material": {}, "luz": None})
        if not c: sin_clase.append(n)
        if CUATRO <= set(v): base, tiene = "oak_fence", {*CUATRO, "waterlogged"}
        elif v.get("facing") == CUATRO and v.get("open") == BOOL: base, tiene = "oak_fence_gate", {"facing", "open", "powered", "in_wall"}
        elif v.get("facing") == CUATRO: base, tiene = "white_glazed_terracotta", {"facing"}
        elif v.get("axis") == {"x", "y", "z"}: base, tiene = "bone_block", {"axis"}
        else: base, tiene = "stone", set()
        if (base == "oak_fence_gate" and i["opuesto"]) or (base == "white_glazed_terracotta" and not i["opuesto"]):
            bs = volver(bs); escribir(f, bs)
        propias = {k: x for k, x in v.items() if k not in tiene}
        if "waterlogged" in i["props"] and "waterlogged" not in tiene: propias["waterlogged"] = BOOL
        inicial = {k: (d if (d := i["defecto"].get(k)) in x else "false" if x == BOOL else orden(x)[0]) for k, x in propias.items()}
        d = {"template": f"minecraft:{base}",
             "properties": {"hardness": 1.0, "explosion_resistance": 1.0, "requires_tool": False, "push_reaction": "PUSH_PULL",
                            "sounds": "minecraft:oak_planks", "occludes": False} | i["material"] | por_nombre.get(n, {})}
        if propias:
            d["state_properties"] = {k: {"type": "boolean"} if x == BOOL else {"type": "enum", "values": orden(x)} for k, x in sorted(propias.items())}
            d["default_state"] = dict(sorted(inicial.items()))
        if base != "oak_fence":
            d["shapes"] = compacta(*formas(bs, v))
        # Encenderla es código del mod: sin él, mejor que salga encendida que apagada para siempre.
        if i["luz"] and i["luz"][0] in propias: d["default_state"][i["luz"][0]] = "true"
        if i["luz"] and i["luz"][0] in v: d["state_light"] = {"properties": [i["luz"][0]], "values": {"true": i["luz"][1]}, "default": 0}
        escribir(destino, d); hechos[base] += 1

# Recetas apartadas que ahora sí tienen todos sus objetos.
bloques = {f"{ns.name}:{p.relative_to(ns/'sunrise/block').with_suffix('').as_posix()}" for ns in (raiz/"data").iterdir() for p in (ns/"sunrise/block").rglob("*.json")}
vueltas = 0
for p in (salida/"outside/data").glob("*/recipe/**/*.json"):
    ns = p.relative_to(salida/"outside/data").parts[0]; r = leer(p); r.pop("type", None)
    if all(x in bloques for x in re.findall(rf'"({ns}:[\w/]+)"', json.dumps(r))):
        q = raiz/p.relative_to(salida/"outside"); q.parent.mkdir(parents=True, exist_ok=True); shutil.copy(p, q); vueltas += 1
print(f"declarados {sum(hechos.values())}: {dict(hechos)}; con forma añadida {huecos}; recetas recuperadas {vueltas}; sin clase clara: {sin_clase}; no: {no}")
