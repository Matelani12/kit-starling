#!/usr/bin/env python3
"""ollas.py SALIDA MOD.jar RECURSOS: ollas que cocinan sobre algo caliente. Después de objetos.py (necesita lo que deja
cada objeto) y antes de codigo.py. Escribe `piezas/olla.json`, que usa codigo.py con `comportamientos/olla.rs`, el menú,
la tabla de botín y lo que ha leído en `ollas.json`.

Se reconoce por la forma del código, no por el nombre: un bloque cuya entidad tiene ventana, mira el calor con dos
etiquetas y `lit`, y pierde avance sin él. Huecos, sitios, etiquetas, sonidos y recetas salen del .jar. Las recetas que
entiende la pieza se quitan de data/; las que no, también (Minecraft no conoce su tipo) y se cuentan."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Alto, Obj, Cosa, Papel, desmontar, tipos

salida, jar, rec = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]); raiz = salida/"carry"
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
P = desmontar(jar)
codigo = lambda c, patron=".*": [t for (n, d), t in P[c]["metodos"].items() if re.fullmatch(patron, n + d) and t] if c in P else []
todo = lambda c: "\n".join(codigo(c))
R = lambda x: json.dumps(x, ensure_ascii=False); L = lambda xs: "&[" + ", ".join(xs) + "]"

def cadena_antes(c, campo):
    """El texto con el que el arranque de `c` crea su campo estático `campo`."""
    t = "\n".join(codigo(c, r"<clinit>.*")); m = re.search(rf"putstatic\s+#\d+\s+// Field (?:{re.escape(c)}\.)?{campo}:", t)
    s = m and re.findall(r"// String (\S+)", re.split(r"putstatic[^\n]*\n", t[:m.start()])[-1])
    return s[-1] if s else None
def etiquetas_de(t, ns):
    return [x if ":" in x else f"{ns}:{x}" for c, f in re.findall(r"getstatic\s+#\d+\s+// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", t) if (x := cadena_antes(c, f))]

# El calor: un método (nivel, sitio) que mira dos etiquetas de bloque y `lit`.
CALOR = {n: t for c in P for (n, d), t in P[c]["metodos"].items() if t and re.fullmatch(r"\(Lnet/minecraft/world/level/Level;Lnet/minecraft/core/BlockPos;\)Z", d) and "BlockStateProperties.LIT" in t and t.count("TagKey;") >= 2}

def huecos(e, ns):
    """Los sitios de la ventana: se ejecuta en papel el constructor del menú."""
    nueva = re.search(r"\bnew\b.*// class (\S+)", "\n".join(codigo(e, r"createMenu.*"))); menu = nueva and nueva[1]
    if menu not in P: return None
    p = Papel(P, lambda p, c, n, d, yo, a: a[0] if n == "addSlot" else NotImplemented)
    ini = max((d for (n, d) in P[menu]["metodos"] if n == "<init>" and "ContainerData;" in d), key=len)
    be = Obj(e); jug = Cosa("jugador")
    p.llama(menu, "<init>", ini, Obj(menu), tuple(jug if "Inventory;" in t else 1 if t == "I" else be if f"L{e};" == t else Cosa("datos") for t in tipos(ini)))
    mios, suyo = [], []
    for s in [a[0] for c, n, _, a in p.llamadas if n == "addSlot"]:
        nums = [x for x in s.args if isinstance(x, int)]; h = {"i": nums[0], "en": nums[1:3], "clase": s.clase}
        (suyo if any(x is jug for x in s.args) else mios).append(h)
    mios.sort(key=lambda h: h["i"]); suyo.sort(key=lambda h: (h["i"] < 9, h["i"]))
    return menu, mios, [h["en"] for h in suyo]

def forma(bloque, c):
    ns = bloque.split(":")[0]
    if not codigo(c, r"newBlockEntity\(.*"): return None
    e = next((x for x in re.findall(r"(?:new|instanceof|checkcast)\s+#\d+\s+// class ([\w/$]+)", todo(c)) if x in P and codigo(x, r"createMenu.*")), None)
    if not e or not codigo(e, r"createMenu.*"): return None
    t = todo(e); calor = next((q for n, q in CALOR.items() if re.search(rf"// Method \S*?{n}:\(Lnet/minecraft/world/level/Level;Lnet/minecraft/core/BlockPos;\)Z", t)), None)
    baja = re.search(r"iconst_(\d)\n\s*\d+: isub\n(?:.*\n){0,5}?.*Mth\.clamp", t)
    if not calor or not baja: return None
    q = huecos(e, ns)
    if not q: return None
    menu, mios, jugador = q
    ver = [h["i"] for h in mios if h["clase"] in P and any(n == "mayPickup" for n, _ in P[h["clase"]]["metodos"])]
    if len(jugador) != 36 or len(ver) != 1 or [h["i"] for h in mios] != list(range(ver[0] + 3)): return None
    calor_e = list(dict.fromkeys(etiquetas_de(calor, ns))); bandeja = next((x[0] for m in codigo(c) if "areturn" in m and ".below:" in m and len(x := etiquetas_de(m, ns)) == 1), "")
    pant = next((k for k in P for (n, d) in P[k]["metodos"] if n == "<init>" and f"L{menu};" in d and codigo(k, r"extractBackground.*")), None)
    if len(calor_e) != 2 or not pant: return None
    estatico = "\n".join(codigo(pant, r"<clinit>.*")); cajas = {m[2]: [int(x) for x in re.findall(r"(?:bipush|sipush)\s+(\d+)|iconst_(\d)", m[1]) for x in x if x] for m in re.finditer(r"// class java/awt/Rectangle\n((?:.*\n){1,8}?).*// Field (\w+):Ljava/awt/Rectangle;", estatico)}
    fondo = next((f"{a}:{b}" for a, b in re.findall(r"// String (\S+)\n.*// String (textures/\S+\.png)", estatico)), None)
    pinta = "\n".join(codigo(pant, r"extractBackground.*"))
    flot = [float(a) if a else float(b) for a, b in re.findall(r"// float ([\d.]+)f|fconst_([012])", pinta)][2:]   # tras el fondo (0, 0)
    calor_r, flecha = (cajas.get(n) for n in ("HEAT_ICON", "PROGRESS_ARROW"))
    if not fondo or not calor_r or not flecha or len(flot) != 4: return None
    titulo = re.search(r"(?:bipush|sipush)\s+(\d+)\n.*// Field titleLabelX:I", "\n".join(codigo(pant, r"init\(\).*")))
    # El hueco del envase puede enseñar un dibujo cuando está vacío.
    icono = next((f"{a}:{b}" for a, b in re.findall(r"// String (\S+)\n.*// String (container/\S+)", todo(menu))), "")
    ids = {}   # los sonidos propios que hace al hervir
    for m in codigo(c, r"animateTick.*") + codigo(e, r"animationTick.*"):
        for k, f in re.findall(r"getstatic\s+#\d+\s+// Field ([\w/$]+)\.(\w+):Ljava/util/function/Supplier;", m):
            if (n := cadena_antes(k, f)) and "SOUP" in f.upper(): ids["sopa"] = f"{ns}:{n}"
            elif n and "BOIL" in f.upper(): ids["agua"] = f"{ns}:{n}"
    # Lo que deja cada ingrediente que el mod añade por su cuenta a lo que ya deja el juego.
    sobra = {f"minecraft:{a.lower()}": f"minecraft:{b.lower()}" for a, b in re.findall(r"// Field net/minecraft/world/item/Items\.(\w+):\S+\n\s*\d+: getstatic\s+#\d+\s+// Field net/minecraft/world/item/Items\.(\w+):\S+\n.*Map\.entry", todo(e))}
    return {"bloque": bloque, "clase": c, "entidad": e, "huecos": mios, "jugador": jugador, "ver": ver[0], "baja": int(baja[1]), "calor": calor_e, "bandeja": bandeja,
            "fondo": fondo, "calor_en": calor_r, "flecha_en": flecha, "calor_uv": flot[:2], "flecha_uv": flot[2:], "titulo": int(titulo[1]) if titulo else 8,
            "icono": icono, "sonidos": ids, "sobra": sobra}

def apila(c, ns, nombre):
    """El `stacksTo` con el que se crea el objeto del bloque."""
    for k in P:
        t = todo(k)
        m = re.search(rf"// Field \S*?Blocks\.{nombre.upper()}:L\S+;\n(?:(?!putstatic|getstatic).*\n){{0,8}}?.*(?:iconst_|bipush\s+)(\d+)\n.*Properties\.stacksTo", t)
        if m: return int(m[1])

def main():
    ollas = []
    for f in sorted(raiz.glob("data/*/sunrise/block/*.json")):
        c = altas.get(f.stem, {}).get("clase")
        try: x = c in P and forma(f"{f.parts[-4]}:{f.stem}", c)
        except (Alto, IndexError, KeyError, ValueError, TypeError) as z: x = None; print(f"ollas: {f.stem} no se entiende ({type(z).__name__} {z})")
        if x: ollas.append(x | {"fichero": str(f)})
    if not ollas: return
    propias = {"type", "ingredients", "result", "container", "cookingtime", "experience", "recipe_book_tab", "group", "category", "fabric:load_conditions"}
    sabidas = set(leer(rec/"registries.json")["minecraft:recipe_serializer"]["entries"]); de_tipo = {}
    with zipfile.ZipFile(jar) as z:
        nombres = set(z.namelist())
        for n in sorted(nombres):
            if re.fullmatch(r"data/[^/]+/recipe/.+\.json", n):
                d = json.loads(z.read(n).decode("utf-8-sig")); k = d.get("type", "")
                if ":" in k and k not in sabidas: de_tipo.setdefault(k, []).append((raiz/n, d))
        mias = {k: v for k, v in de_tipo.items() if all(set(d) <= propias and isinstance(d.get("ingredients"), list) for _, d in v)}
        if len(mias) != 1 or len(ollas) != 1: print(f"ollas: {[o['bloque'] for o in ollas]} sin un tipo de receta claro: {list(mias)}"); return
        o = ollas[0]; ns = o["bloque"].split(":")[0]; nombre = o["bloque"].split(":")[1]; tipo, recetas = next(iter(mias.items()))
        def dibujo(x):   # lo que se enseña en la ventana tiene que estar entre los `sprites`
            a, r = x.split(":"); corto = r.removeprefix("textures/gui/").removesuffix(".png")
            d = raiz/f"assets/{a}/textures/gui/sprites/{corto}.png"
            f = f"assets/{a}/{r}" if r.startswith("textures/") else f"assets/{a}/textures/gui/sprites/{r}.png"
            if f in nombres and not d.is_file(): d.parent.mkdir(parents=True, exist_ok=True); d.write_bytes(z.read(f))
            return f"{a}:{corto}" if d.is_file() else ""
        o["fondo"] = dibujo(o["fondo"]); o["icono"] = o["icono"] and dibujo(o["icono"])
        claves = json.loads(z.read(f"assets/{ns}/lang/en_us.json")) if f"assets/{ns}/lang/en_us.json" in nombres else {}
    # La clase que lee las recetas dice lo que valen si no lo ponen.
    ser = next((todo(k) for k in P if "// String cookingtime" in todo(k) and "// String experience" in todo(k)), "")
    m = re.search(r"// String cookingtime\n(?:.*\n){0,4}?.*(?:sipush|bipush)\s+(\d+)", ser); tiempo = int(m[1]) if m else 200
    juego = leer(rec/"items.json")
    mios = {f"{p.parts[-4]}:{p.stem}": p for k in ("block", "item") for p in raiz.glob(f"data/*/sunrise/{k}/*.json")}
    hay = lambda i: i in mios or (i.startswith("minecraft:") and i in juego)
    def vale(x):
        """Un ingrediente como lista de objetos y `#etiquetas`; vacía si nada de ello existe."""
        if isinstance(x, list): return [z for y in x for z in vale(y)]
        if isinstance(x, str):
            if not x.startswith("#"): return [x] if hay(x) else []
            a, b = x[1:].split(":"); p = raiz/f"data/{a}/tags/item/{b}.json"
            vs = [v["id"] if isinstance(v, dict) else v for v in leer(p)["values"]] if p.is_file() else None
            return [x] if vs is None or a in ("c", "minecraft") or any(vale(v) for v in vs) else []
        if "item" in x: return vale(x["item"])
        if "tag" in x: return vale("#" + x["tag"])
        if x.get("fabric:type") == "fabric:any": return vale(x["ingredients"])
        raise ValueError("ingrediente que no se entiende")
    DEL_JUEGO = {f"minecraft:{a}": f"minecraft:{b}" for a, b in (("water_bucket", "bucket"), ("lava_bucket", "bucket"), ("milk_bucket", "bucket"), ("honey_bottle", "glass_bottle"), ("dragon_breath", "glass_bottle"))}
    propio = {i: d["crafting_remainder"] for i, p in mios.items() if "crafting_remainder" in (d := leer(p))}
    def deja(i): r = DEL_JUEGO.get(i) or propio.get(i); return r.get("id") if isinstance(r, dict) else r
    bien, fuera = [], {}
    for p, d in recetas:
        nom = p.relative_to(raiz/"data").as_posix()[:-5]
        try:
            for c in d.get("fabric:load_conditions", []):
                if c.get("condition") != "fabric:all_mods_loaded" or set(c["values"]) - {ns}: raise ValueError("pide otro mod")
            entra = [vale(x) for x in d["ingredients"]]
            res = d["result"]; res = {"id": res} if isinstance(res, str) else res
            if set(res) - {"id", "count"}: raise ValueError("resultado con componentes")
            if not all(entra) or not hay(res["id"]): raise ValueError("objetos que no existen aquí")
            env = d.get("container"); env = env.get("id") if isinstance(env, dict) else env
            env = env or deja(res["id"]) or o["sobra"].get(res["id"]) or ""
            if env and not hay(env): raise ValueError("envase que no existe aquí")
            bien.append({"id": nom, "entra": entra, "sale": res["id"], "cuantos": res.get("count", 1), "envase": env, "tiempo": d.get("cookingtime", tiempo), "exp": float(d.get("experience", 0))})
        except (KeyError, ValueError) as x: fuera[nom] = str(x)
        p.unlink(missing_ok=True)
    pide = sorted({i for r in bien for x in r["entra"] for i in x})
    sobras = {i: s for i in set(DEL_JUEGO) | set(propio) | set(o["sobra"]) if (s := deja(i) or o["sobra"].get(i)) and hay(s)}
    d = leer(pathlib.Path(o["fichero"]))
    if n := apila(o["clase"], ns, nombre): d.setdefault("components", {})["minecraft:max_stack_size"] = n; o["apila"] = n
    pathlib.Path(o["fichero"]).write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
    # Al romperla se lleva lo cocinado: la tabla de botín copia el hueco y el envase a los datos del objeto.
    botin = raiz/f"data/{ns}/loot_table/blocks/{nombre}.json"
    if botin.is_file():
        t = leer(botin)
        for pool in t.get("pools", []):
            for ent in pool.get("entries", []):
                if ent.get("name") != o["bloque"]: continue
                nom = {"type": "minecraft:copy_components", "include": ["minecraft:custom_name"], "source": "block_entity"}
                datos = {"type": "minecraft:copy_custom_data", "source": "block_entity", "ops": [{"source": f"Items[{{Slot:{o['ver']}b}}]", "target": "comida", "op": "replace"}, {"source": "envase", "target": "envase", "op": "replace"}]}
                ent.pop("functions", None); ent["modifier"] = [nom, datos]
        botin.write_text(json.dumps(t, indent=1) + "\n", encoding="utf-8")
    (raiz/f"data/{ns}/sunrise/menu").mkdir(parents=True, exist_ok=True)
    (raiz/f"data/{ns}/sunrise/menu/{nombre}.json").write_text(json.dumps({"slots": len(o["huecos"]), "data_slots": 4, "results": [o["ver"] + 2]}) + "\n")
    texto = lambda fin: next((k for k in claves if k.endswith("." + nombre + "." + fin)), "")
    F = lambda x: repr(float(x)); V = lambda xs: "[" + ", ".join(F(x) for x in xs) + "]"
    partes = ["        {", "            static RECETAS: &[olla::Receta] = &["]
    partes += [f"                olla::Receta {{ id: {R(r['id'])}, entra: &{L(L(map(R, x)) for x in r['entra'])[1:]}, sale: {R(r['sale'])}, cuantos: {r['cuantos']}, envase: {R(r['envase'])}, tiempo: {r['tiempo']}, exp: {F(r['exp'])} }}," for r in bien]
    partes += ["            ];",
               f"            static OLLA: olla::Olla = olla::Olla {{ bloque: {R(o['bloque'])}, ver: {o['ver']}, baja: {o['baja']}, calor: {R(o['calor'][0])}, conduce: {R(o['calor'][1])}, bandeja: {R(o['bandeja'])},",
               f"                fondo: {R(o['fondo'])}, icono: {R(o['icono'])}, titulo: {F(o['titulo'])}, huecos: &{L(V(h['en']) for h in o['huecos'])[1:]}, jugador: &{L(map(V, o['jugador']))[1:]},",
               f"                calor_en: {V(o['calor_en'])}, calor_uv: {V(o['calor_uv'])}, flecha_en: {V(o['flecha_en'])}, flecha_uv: {V(o['flecha_uv'])},",
               f"                envases: {'&' + R(sorted({r['envase'] for r in bien if r['envase']}))}, sirve: {R(next((f'{ns}:{p.stem}' for p in raiz.glob(f'data/{ns}/tags/item/serving_containers.json')), ''))},",
               f"                sobras: {'&[' + ', '.join(f'({R(a)}, {R(b)})' for a, b in sorted(sobras.items())) + ']'}, sonido_sopa: {R(o['sonidos'].get('sopa', ''))}, sonido_agua: {R(o['sonidos'].get('agua', ''))},",
               f"                textos: [{R(texto('heated'))}, {R(texto('not_heated'))}, {R(texto('served_on'))}], recetas: RECETAS }};",
               "            olla::registrar(r, &OLLA);", "        }"]
    (salida/"piezas").mkdir(exist_ok=True)
    (salida/"piezas/olla.json").write_text(json.dumps({"modulo": "olla", "nombre": "Olla", "cuenta": 1, "partes": "\n".join(partes), "ganchos": {}}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    (salida/"ollas.json").write_text(json.dumps({"tipo": tipo, "ollas": ollas, "recetas": bien, "fuera": fuera}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    porque = {}
    for v in fuera.values(): porque[v] = porque.get(v, 0) + 1
    print(f"ollas: {[x['bloque'] for x in ollas]}; recetas de {tipo}: {len(bien)} de {len(recetas)}" + (f"; fuera: {porque}" if porque else ""))

main()
