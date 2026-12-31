#!/usr/bin/env python3
"""tablas.py SALIDA MOD.jar RECURSOS: tablas de cortar (se deja el objeto encima y se usa una herramienta). Después de
macetas.py y antes de codigo.py. Escribe `piezas/tabla.json`, que usa codigo.py con `comportamientos/tabla.rs`, y lo que
ha leído en `tablas.json`.

Se reconoce por la forma del código, no por el nombre: un bloque con entidad propia sin ventana, que busca su receta con
dos pilas (lo guardado y la herramienta). Las recetas salen de los datos del mod; las que entiende la pieza se quitan de
data/ (Minecraft no conoce su tipo), incluidas las de objetos que no existen aquí, que se cuentan."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import desmontar

salida, jar, rec = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]); raiz = salida/"carry"
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
P = desmontar(jar)
codigo = lambda c, patron=".*": [t for (n, d), t in P[c]["metodos"].items() if re.fullmatch(patron, n + d) and t] if c in P else []
todo = lambda c: "\n".join(codigo(c))
VANILLA = {"WOOD_PLACE": "minecraft:block.wood.place", "WOOD_BREAK": "minecraft:block.wood.break", "SHEEP_SHEAR": "minecraft:entity.sheep.shear"}
CONVENCION = {"SHEAR_TOOLS": "c:tools/shear", "IGNITER_TOOLS": "c:tools/igniter"}
FLOTA = {"fconst_0": 0.0, "fconst_1": 1.0, "fconst_2": 2.0}
UNO = r"(?:ldc\w*\s+#\d+\s+// float ([\d.]+)f|(fconst_[012]))"
def numero(a, b): return float(a) if a else FLOTA[b]
def cadena_antes(c, campo):
    """El texto con el que el arranque de `c` crea su campo estático `campo`."""
    t = "\n".join(codigo(c, r"<clinit>.*")); m = re.search(rf"putstatic\s+#\d+\s+// Field (?:{re.escape(c)}\.)?{campo}:", t)
    s = m and re.findall(r"// String (\S+)", re.split(r"putstatic[^\n]*\n", t[:m.start()])[-1])
    return s[-1] if s else None
def sonido(c, campo, ns):
    if c.startswith("net/minecraft/"): return VANILLA.get(campo)
    n = cadena_antes(c, campo); return n and (n if ":" in n else f"{ns}:{n}")
def etiqueta(c, campo, ns):
    if c.startswith("net/minecraft/"): return "minecraft:" + campo.lower()
    if c.endswith("ConventionalItemTags"): return CONVENCION.get(campo)
    n = cadena_antes(c, campo)
    if not n: return None
    for x in ([n] if ":" in n else [f"{ns}:{n}", f"c:{n}"]):
        a, b = x.split(":")
        if (raiz/f"data/{a}/tags/item/{b}.json").is_file(): return x
    return None
def toca(t, ns):
    """Cada `playSound` de un método: (etiqueta que se mira antes, sonido, volumen, tono)."""
    fuera, desde = [], 0
    for m in re.finditer(rf"{UNO}\s*\n\s*\d+: {UNO}\s*\n\s*\d+: invoke\w+\s+#\d+\s+// Method \S*?[pP]laySound:", t):
        antes = t[desde:m.start()]; desde = m.end()
        s = re.findall(r"// Field ([\w/$]+)\.([A-Z0-9_]+):L(?:java/util/function/Supplier|net/minecraft/sounds/SoundEvent|net/minecraft/core/Holder\$Reference);", antes)
        e = re.findall(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", antes)
        fuera.append((etiqueta(*e[-1], ns) if e else None, sonido(*s[-1], ns) if s else None, numero(m[1], m[2]), numero(m[3], m[4])))
    return fuera

def forma(bloque, c):
    """Lo que dice el código de una tabla, o None si no lo es."""
    ns = bloque.split(":")[0]
    nuevo = "\n".join(codigo(c, r"newBlockEntity\(.*")); usa = "\n".join(codigo(c, r"useItemOn\(.*"))
    e = next((x for x in re.findall(r"instanceof\s+#\d+\s+// class ([\w/$]+)", usa) if x in P), None)   # la entidad que busca al tocarla
    if not (nuevo and e): return None
    t = todo(e)
    if not ("RecipeManager$CachedCheck" in str(P[e]) + t and re.search(r'"<init>":\(Lnet/minecraft/world/item/ItemStack;Lnet/minecraft/world/item/ItemStack;\)V', t)): return None
    suenan = toca(usa, ns)   # primero se recoge y después se deja
    proc = next((t for (n, d), t in P[e]["metodos"].items() if d.startswith("(Lnet/minecraft/sounds/SoundEvent;Lnet/minecraft/world/item/ItemStack;")), "")
    if len(suenan) != 2 or not proc or any(s is None for _, s, _, _ in suenan): return None
    quitar, poner = [(s, v, p) for _, s, v, p in suenan]
    corta = [(k, s, v, p) for k, s, v, p in toca(proc, ns) if s]
    # Tallar: la clase del mod que, agachado, llama a la entidad con solo la pila.
    llama = rf"// Method {re.escape(e)}\.\w+:\(Lnet/minecraft/world/item/ItemStack;\)Z"
    tallar = next((toca(todo(k), ns) for k in P if k not in (c, e) and re.search(llama, todo(k))), None)
    # Los que se ven tumbados: la etiqueta que mira quien lo dibuja.
    planos = None
    for k in P:
        for m in codigo(k, r"submit\(.*"):
            if e.rsplit("/", 1)[-1] in str(P[k]) and (x := re.search(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", m)): planos = etiqueta(x[1], x[2], ns)
    # Cuánto sube cada nivel de fortuna la probabilidad (valor por defecto de la configuración).
    fortuna = 0.0
    for r in re.findall(r"// Method ([\w/$]+)\.\w+:\(Lnet/minecraft/util/RandomSource;I\)Ljava/util/List;", t):
        for otra in re.findall(r"// Method ([\w/$]+)\.\w+:\(Lnet/minecraft/util/RandomSource;I\)Lnet/minecraft/world/item/ItemStack;", todo(r)):
            if m := re.search(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Ljava/util/function/Supplier;", todo(otra)):
                x = re.search(rf"// double ([\d.]+)d\n(?:(?!.*putstatic).*\n)*?.*putstatic\s+#\d+\s+// Field (?:\S+\.)?{m[2]}:", todo(m[1]))
                if not x: return None
                fortuna = float(x[1])
    idioma = raiz/f"assets/{ns}/lang/en_us.json"; claves = leer(idioma) if idioma.is_file() else {}
    aviso = lambda s: next((k for k in claves if k.endswith(s)), "") if re.search(rf"// String \S*{s}\s", t) else ""
    return {"bloque": bloque, "quitar": quitar, "poner": poner, "tallar": (tallar[0][1:] if tallar and tallar[0][1] else None), "corta": corta, "planos": planos or "",
            "fortuna": fortuna, "avisos": [aviso("invalid_item"), aviso("remaining_items")]}

# Las acciones de herramienta del mod: un enum con `(Holder)Z` que reparte entre etiquetas.
def acciones(ns):
    fuera = {}
    for k, x in P.items():
        q = x["madre"] == "java/lang/Enum" and next((t for (n, d), t in x["metodos"].items() if d == "(Lnet/minecraft/core/Holder;)Z" and t and "tableswitch" in t), None)
        if not q: continue
        nombres = [f for f, t in x["campos"].items() if t == f"L{k};"]
        lineas = {int(m[1]): q[m.start():] for m in re.finditer(r"(?m)^\s*(\d+): (?!\d)", q)}
        for i, a in re.findall(r"(?m)^\s+(\d+): (\d+)$", q[q.index("tableswitch"):q.index("}", q.index("tableswitch"))]):
            m = re.search(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", lineas.get(int(a), ""))
            if m and int(i) < len(nombres) and (e := etiqueta(*m.groups(), ns)): fuera[nombres[int(i)].lower()] = e
    return fuera

class Falta(ValueError): pass
def main():
    tablas = []
    for f in sorted(raiz.glob("data/*/sunrise/block/*.json")):
        c = altas.get(f.stem, {}).get("clase")
        if c in P and (x := forma(f"{f.parts[-4]}:{f.stem}", c)): tablas.append(x | {"fichero": str(f)})
    if not tablas: return
    # Las recetas: el único tipo de fuera con un ingrediente, herramienta y lista de resultados.
    sabidas = set(leer(rec/"registries.json")["minecraft:recipe_serializer"]["entries"]); tipos = {}
    with zipfile.ZipFile(jar) as z:   # del .jar: sunrise-port-pack no copia las que llevan ingredientes propios
        for n in sorted(z.namelist()):
            if re.fullmatch(r"data/[^/]+/recipe/.+\.json", n):
                d = json.loads(z.read(n).decode("utf-8-sig")); k = d.get("type", "")
                if ":" in k and k not in sabidas: tipos.setdefault(k, []).append((raiz/n, d))
    mias = {k: v for k, v in tipos.items() if all(len(d.get("ingredients", ())) == 1 and "tool" in d and isinstance(d.get("result"), list) for _, d in v)}
    if len(mias) != 1 or len(tablas) < 1: print(f"tablas: {[t['bloque'] for t in tablas]} sin un tipo de receta claro: {list(mias)}"); return
    tipo, recetas = next(iter(mias.items())); ns = tipo.split(":")[0]; hay_accion = acciones(ns)
    mios = {f"{p.parts[-4]}:{p.stem}" for k in ("item", "block") for p in raiz.glob(f"data/*/sunrise/{k}/*.json")}
    hay = lambda i: i in mios or (i.startswith("minecraft:") and i in juego)
    juego = leer(rec/"items.json")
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
        if set(x) == {"fabric:type", "action"} and x["action"] in hay_accion: return vale("#" + hay_accion[x["action"]])
        raise Falta("herramienta o ingrediente que no se entiende")
    bien, fuera = [], {}
    for p, d in recetas:
        nombre = p.relative_to(raiz/"data").as_posix()[:-5]
        try:
            for c in d.get("fabric:load_conditions", []):
                if c.get("condition") != "fabric:all_mods_loaded" or set(c["values"]) - {ns}: raise Falta("pide otro mod")
            entra, util = vale(d["ingredients"][0]), vale(d["tool"])
            if not entra or not util: raise Falta("objetos que no existen aquí")
            sale = []
            for r in d["result"]:
                o = r["item"]; o = {"id": o} if isinstance(o, str) else o
                if set(o) - {"id", "count"}: raise Falta("resultado con componentes")
                if not hay(o["id"]): raise Falta("objetos que no existen aquí")
                sale.append((o["id"], o.get("count", 1), r.get("chance", 1.0)))
            s = d.get("sound") or ""; s = s.get("sound_id", "") if isinstance(s, dict) else s
            bien.append({"id": nombre, "entra": entra, "util": util, "sale": sale, "sonido": s})
        except (Falta, KeyError, ValueError) as e: fuera[nombre] = str(e)
        p.unlink(missing_ok=True)
    R = lambda x: json.dumps(x, ensure_ascii=False); L = lambda xs: "&[" + ", ".join(xs) + "]"
    S = lambda x: f"({R(x[0])}, {float(x[1])}, {float(x[2])})"
    partes = ["        {", "            static RECETAS: &[tabla::Receta] = &["]
    partes += [f"                tabla::Receta {{ entra: {L(map(R, r['entra']))}, util: {L(map(R, r['util']))}, sale: {L(f'({R(i)}, {n}, {float(c)})' for i, n, c in r['sale'])}, sonido: {R(r['sonido'])} }}," for r in bien]
    partes += ["            ];"]
    for i, t in enumerate(tablas):
        d = leer(pathlib.Path(t["fichero"]))   # base sin reglas propias, que mira al jugador; el agua y el apoyo los pone la pieza
        d["template"] = "minecraft:white_glazed_terracotta"
        d.setdefault("properties", {}).update(occludes=False, push_reaction="IMMOVEABLE")
        d.setdefault("state_properties", {})["waterlogged"] = {"type": "boolean"}; d.setdefault("default_state", {})["waterlogged"] = "false"
        pathlib.Path(t["fichero"]).write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
        tallar = f"Some({S(t['tallar'])})" if t["tallar"] else "None"
        corta = L(f"({R(k or '')}, {R(s)}, {float(v)}, {float(p)})" for k, s, v, p in t["corta"])
        partes += [f"            static TABLA{i}: tabla::Tabla = tabla::Tabla {{ bloque: {R(t['bloque'])}, poner: {S(t['poner'])}, quitar: {S(t['quitar'])}, tallar: {tallar}, corta: {corta}, "
                   f"planos: {R(t['planos'])}, fortuna: {t['fortuna']}, no_sirve: {R(t['avisos'][0])}, quedan: {R(t['avisos'][1])}, recetas: RECETAS }};",
                   f"            tabla::registrar(r, &TABLA{i});"]
    partes += ["        }"]
    (salida/"piezas").mkdir(exist_ok=True)
    (salida/"piezas/tabla.json").write_text(json.dumps({"modulo": "tabla", "nombre": "Tabla", "cuenta": len(tablas), "partes": "\n".join(partes),
        "ganchos": {"right_click_block": "tabla::talla(host, event)", "server_tick": "tabla::caen(host);"}}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    (salida/"tablas.json").write_text(json.dumps({"tipo": tipo, "tablas": tablas, "acciones": hay_accion, "recetas": bien, "fuera": fuera}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    porque = {}
    for v in fuera.values(): porque[v] = porque.get(v, 0) + 1
    print(f"tablas: {[t['bloque'] for t in tablas]}; recetas de {tipo}: {len(bien)} de {len(recetas)}" + (f"; fuera: {porque}" if porque else ""))

main()
