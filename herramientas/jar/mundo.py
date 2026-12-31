#!/usr/bin/env python3
"""mundo.py SALIDA MOD.jar RECURSOS: los minerales, plantas y criaturas que un mod pone en los biomas por código. En Fabric el
archivo dice cómo es la veta y el código en qué biomas sale (`BiomeModifications.addFeature`, `addSpawn`); Starling lee
eso mismo de archivos `neoforge/biome_modifier`, y aquí se escriben. Los tipos de rasgo y de filtro que el mod programa se
pasan a los del juego si al ejecutarlos en papel hacen lo mismo; si no, sus rasgos se dejan fuera (Starling no abriría).
Se lee con `javap`; si los biomas los elige un `Predicate`
del propio mod, se ejecuta en papel (`del_mod`)."""
import collections, json, os, pathlib, re, subprocess, sys, tempfile, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from reconocer import entero

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"; z = zipfile.ZipFile(jar)
env = {k: v for k, v in os.environ.items() if "JAVA" not in k}
FUERA = re.compile(r"(^|/)(compat|integration|datagen|jei|emi|rei)/")
def leer_clases(ns):
    ns = [n for n in ns if n in z.namelist()]
    if not ns: return ""
    with tempfile.TemporaryDirectory() as tmp:
        for i, n in enumerate(ns): (pathlib.Path(tmp)/f"{i}.class").write_bytes(z.read(n))
        return subprocess.run(["javap", "-p", "-c", *(f"{i}.class" for i in range(len(ns)))], capture_output=True, text=True, env=env, cwd=tmp).stdout
rec = pathlib.Path(sys.argv[3]); fuera = []
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
def datos(sub):   # {id: archivo} de un registro, del mod
    return {f"{p.relative_to(carry/'data').parts[0]}:{p.relative_to(carry/'data'/p.relative_to(carry/'data').parts[0]/sub).as_posix()[:-5]}": p for p in carry.glob(f"data/*/{sub}/**/*.json")}
TIPOS = {k: set(leer(rec/"registries.json")[f"minecraft:worldgen/{k}"]["entries"]) for k in ("feature_type", "placement_modifier_type")}
ajeno = lambda t, k: isinstance(t, str) and ":" in t and t.split(":")[0] not in ("minecraft", "neoforge") and t not in TIPOS[k]

_papel = []
def papel():   # (ejecutor, clases, Cosa, Obj)
    if _papel: return _papel[0]
    from papel import Cosa, Obj
    from registro import Registro, con_librerias
    class Raro(ValueError): pass
    bloques = {f"{p.parts[-3]}:{p.stem}" for p in carry.glob("assets/*/blockstates/*.json")}
    class Mundo(Registro):   # un mundo de mentira: cada pregunta nueva se anota en `di` y la prueba la contesta
        di = None
        def fijo(s, c, campo, tipo=""):
            if c.startswith("net/minecraft/"): return s.fijos.setdefault((c, campo), Cosa(f"{c}.{campo}"))
            if s.di is not None and (b := [x for x in bloques if x.split(":")[1] == campo.lower()]): return Cosa("bloque", (b[0], {}))
            return super().fijo(c, campo, tipo)
        def bloque(s, x):
            if isinstance(x, Cosa) and (m := re.fullmatch(r"net/minecraft/world/level/block/Blocks\.(\w+)", x.que)): return "minecraft:" + m[1].lower()
            raise Raro(f"compara con {x!r}"[:80])
        def raro(s, op, com, num, p, v, c):
            if op in ("if_acmpeq", "if_acmpne") and any(isinstance(x, Cosa) and x.que == "es" for x in p[-2:]):
                a, b = p.pop(), p.pop(); mio, otro = (a, b) if isinstance(a, Cosa) and a.que == "es" else (b, a)
                return int(num[0]) if bool(s.di.setdefault((mio.args[0], s.bloque(otro)), False)) == (op == "if_acmpeq") else None
            return super().raro(op, com, num, p, v, c)
        def contesta(s, p, k, n, d, yo, a):
            if s.di is None: return super().contesta(p, k, n, d, yo, a)
            q = yo.que if isinstance(yo, Cosa) else None
            if q == "pos" and n in ("above", "below"): return Cosa("pos", (yo.args[0] + (1 if n == "above" else -1) * (a[0] if a else 1),))
            if q == "nivel" and n == "getBlockState": return Cosa("estado", (a[0].args[0],))
            if q == "nivel" and n == "getBiome": return Cosa("bioma")
            if q == "donde" and n == "getLevel": return Cosa("nivel")
            if q == "bioma" and n == "is": return int(s.di.setdefault(("bioma", s.nombre(a[0])), False))
            if q == "estado" and n == "getBlock": return Cosa("es", (yo.args[0],))
            if q == "estado" and n == "is": return int(s.di.setdefault((yo.args[0], s.bloque(a[0])), False))
            if q == "bloque":
                if n in ("get", "value", "defaultBlockState"): return yo
                if n == "setValue": return Cosa("bloque", (yo.args[0], yo.args[1] | {a[0].que.rsplit(".", 1)[-1].lower(): a[1].que.rsplit(".", 1)[-1].lower()}))
                if n == "canSurvive": return 1   # `simple_block` ya lo comprueba
            if n == "placeAt" and k.endswith("DoublePlantBlock") and a[0].que == "nivel": s.puestos.append((a[1], a[2].args[0])); return None
            if q == "nivel" and n == "setBlock": s.puestos.append((a[1], a[0].args[0])); return 1
            if q == "rasgo" and n == "isBound": return 1
            if q == "rasgo" and n == "value": return yo
            if q == "rasgo" and n == "place": s.llamados.append(yo.args[0]); return int(s.salen[yo.args[0]])
            if any(isinstance(x, Cosa) and x.que in ("nivel", "estado", "pos", "bioma", "es", "rasgo") for x in (yo, *a)): raise Raro(n)
            return super().contesta(p, k, n, d, yo, a)
    P, B, _ = con_librerias(jar); _papel.append((Mundo(P, B), P, Cosa, Obj, Raro)); return _papel[0]
def clase_de(tipo):   # la que se da de alta con ese nombre: `reg("nombre", Clase.CODEC)`
    _, P, *_ = papel(); ruta = re.escape(tipo.split(":")[1])
    for k in P.values():
        for t in k["metodos"].values():
            if m := re.search(rf"// String (?:[\w.]+:)?{ruta}\n(?:(?!// String ).*\n){{0,6}}?.*(?:// Field ([\w/$]+)\.CODEC:|new .*// class ([\w/$]+))", t or ""): return m[1] or m[2]
def montado(tipo, x, nombre):   # (ejecutor, método, objeto con los datos del archivo)
    L, P, Cosa, Obj, Raro = papel(); c = clase_de(tipo)
    q = next(((n, d) for (n, d), t in P.get(c, {}).get("metodos", {}).items() if n == nombre and "WorldGenLevel;" in d + (t or "") and d.endswith(")Z")
              and ("PlacementContext;" in d or "WorldGenLevel;" in d)), None)
    if not q: raise Raro("no se encuentra su código")
    return L, c, q, Obj(c), [k for k in x if k != "type"], {f: t for f, t in P[c]["campos"].items() if t.startswith("Lnet/minecraft/")}
def pruebas(L, va):   # todas las respuestas posibles a lo que pregunta
    atomos = []
    while True:
        salen = []
        for i in range(2 ** len(atomos)):
            si = {x: bool(i >> j & 1) for j, x in enumerate(atomos)}; L.di, L.pasos, L.puestos = dict(si), 0, []
            r = va(); nuevos = [x for x in L.di if x not in atomos]
            if nuevos: atomos += nuevos; break
            salen.append((si, r, L.puestos))
        else: L.di = None; return salen
        if len(atomos) > 4: raise ValueError("mira demasiadas cosas")
def rasgo(x):
    L, P, Cosa, Obj, Raro = papel(); L, c, (n, d), yo, claves, campos = montado(x["type"], x, "place")
    args = [Cosa("nivel") if "WorldGenLevel;" in a else Cosa("pos", (0,)) if "BlockPos;" in a else Cosa("x") for a in re.findall(r"\[*(?:L[^;]+;|[A-Z])", d[1:d.index(")")])]
    va = lambda: L.llama(c, n, d, yo, tuple(args))
    listas = [f for f, t in campos.items() if t.endswith("/HolderSet;")]
    if listas:   # una lista de rasgos colocados: ¿los pone todos (`overlay`) o para al primero que falla (`sequence`)?
        if len(listas) != 1 or claves != listas: raise Raro("lee cosas que no se entienden")
        lista = Obj("List"); lista.campos["lista"] = [Cosa("rasgo", (i,)) for i in range(3)]; yo.campos[listas[0]] = lista
        vale = {"overlay": True, "sequence": True}
        for i in range(8):
            L.salen = [bool(i >> j & 1) for j in range(3)]; L.llamados = []; L.di, L.pasos = {}, 0; r = bool(va()); L.di = None
            vale["overlay"] &= L.llamados == [0, 1, 2] and r == any(L.salen)
            vale["sequence"] &= L.llamados == list(range(next((j + 1 for j, v in enumerate(L.salen) if not v), 3))) and r == all(L.salen)
        t = next((k for k, v in vale.items() if v), None)
        if not t: raise Raro("recorre su lista de otra manera")
        return {"type": f"minecraft:{t}", "features": x[listas[0]]}
    if claves: raise Raro("lee cosas que no se entienden")
    casos = pruebas(L, va); ponen = [c for c in casos if c[1] or c[2]]
    if len(ponen) != 1 or ponen[0][1] != 1 or len(ponen[0][2]) != 1 or ponen[0][2][0][1] != 0 or ponen[0][2][0][0].que != "bloque": raise Raro("no es un solo bloque con sus condiciones")
    si, _, [(estado, _)] = ponen[0]; miran = []
    for (alto, b), q in si.items():
        v = {"type": "minecraft:matching_blocks", "blocks": b} | ({"offset": [0, alto, 0]} if alto else {})
        miran.append(v if q else {"type": "minecraft:not", "predicate": v})
    bloque = {"id": estado.args[0]} | ({"properties": estado.args[1]} if estado.args[1] else {})
    return {"type": "minecraft:sequence", "features": [{"feature": {"type": "minecraft:simple_block", "to_place": {"type": "minecraft:simple", "state": bloque}},
            "placement": [{"type": "minecraft:block_predicate_filter", "predicate": {"type": "minecraft:all_of", "predicates": miran}}]}]}
def filtro_de_bioma(x):   # la etiqueta, si el filtro del mod solo pregunta si el bioma está en ella
    L, P, Cosa, Obj, Raro = papel(); L, c, (n, d), yo, claves, campos = montado(x["type"], x, "shouldPlace")
    etiquetas = [f for f, t in campos.items() if t.endswith("/TagKey;")]
    if len(etiquetas) != 1 or len(claves) != 1: raise Raro("lee cosas que no se entienden")
    e = x[claves[0]].lstrip("#"); yo.campos[etiquetas[0]] = Cosa("etiqueta", (e,))
    casos = pruebas(L, lambda: L.llama(c, n, d, yo, (Cosa("donde"), Cosa("x"), Cosa("pos", (0,)))))
    if [(list(si.items()), r) for si, r, _ in casos] != [([(("bioma", e), False)], 0), ([(("bioma", e), True)], 1)]: raise Raro("no solo mira la etiqueta del bioma")
    return "#" + e

def quita(i, p, por): p.unlink(); fuera.append(i); print(f"mundo: {i} se queda fuera: {por}"[:200])
for i, p in datos("worldgen/feature").items():
    x = leer(p)
    if not ajeno(x.get("type"), "feature_type"): continue
    try: p.write_text(json.dumps(rasgo(x), indent=2) + "\n")
    except Exception as e: quita(i, p, f"tipo {x['type']}: {e}")
# Ni uno de Minecraft (un árbol) que lleve dentro piezas del mod: una copa o un adorno propios tampoco existen.
def pieza_ajena(x):
    if isinstance(x, list): return next(filter(None, map(pieza_ajena, x)), None)
    if not isinstance(x, dict): return None
    t = x.get("type")
    if isinstance(t, str) and ":" in t and t.split(":")[0] not in ("minecraft", "neoforge"): return t
    return pieza_ajena(list(x.values()))
for i, p in datos("worldgen/feature").items():
    if q := pieza_ajena(leer(p)): quita(i, p, f"pieza {q} dentro del rasgo")
def arrastra():   # lo colocado que usa un rasgo que se ha quitado, se quita también
    while True:
        hubo = False
        for sub in ("worldgen/feature", "worldgen/placed_feature"):
            for i, p in datos(sub).items():
                if any(f'"{q}"' in p.read_text(encoding="utf-8-sig") and q not in datos("worldgen/feature") | datos("worldgen/placed_feature") for q in fuera): quita(i, p, "usa algo que se ha quedado fuera"); hubo = True
        for i, p in datos("worldgen/placed_feature").items():   # aunque el colocado se llame igual que su rasgo quitado
            f = leer(p).get("feature")
            if isinstance(f, str) and f in fuera and f not in datos("worldgen/feature"): quita(i, p, "usa algo que se ha quedado fuera"); hubo = True
        if not hubo: return

usan = [n for n in z.namelist() if n.endswith(".class") and not FUERA.search(n) and b"BiomeModifications" in z.read(n)]
textos = [leer_clases([n]) for n in usan]

# Un mod puede tener su propia función para darlos de alta (`overworld(clave)`): cada llamada se cuenta como si el cuerpo
# de esa función estuviera escrito allí, con lo que se le pasa en su sitio.
CARGA = re.compile(r"^\s*\d+: [ail]load(?:_|\s+)(\d+)\s*$")
def metodos(t): return re.split(r"\n\s*\n", t)
def nombre(m): x = re.search(r"^  [^\n(]*?([\w$]+)\(([^\n]*)\)[^\n]*;$", m, re.M); return x and x[1]
def cabecera(m): return next((l for l in m.split("\n") if re.search(r"\(.*;$", l)), "")
def con_huecos(m):   # da de alta algo que le pasan
    return "BiomeModifications." in m and re.search(r"\(\S", cabecera(m)) and any(CARGA.match(l) for l in m.split("\n"))
propias = {(n[:-6], nombre(m)): m for t, n in zip(textos, usan) for m in metodos(t) if nombre(m) and con_huecos(m)}
def ranuras(d, fija):   # en qué hueco va cada parámetro
    r, i = [], 0 if fija else 1
    for x in re.findall(r"\[*(?:L[^;]+;|[A-Z])", d): r.append(i); i += 2 if x in "JD" else 1
    return r
def sin_llamadas(t, dueno):
    salen = []
    for m in metodos(t):
        if (dueno, nombre(m)) in propias: continue
        lin, sale, desde = m.split("\n"), [], 0
        for l in lin:
            x = re.search(r": invoke(static|virtual|special).*// (?:Interface)?Method (?:(\S+)\.)?([\w$]+):\(([^)]*)\)(\S+)", l)
            cuerpo = propias.get((x[2] or dueno, x[3])) if x else None
            if cuerpo:
                hue = ranuras(x[4], x[1] == "static"); args = sale[len(sale) - len(hue):] if hue else []
                da = {h: a for h, a in zip(hue, args) if len(sale) - desde >= len(hue) and re.search(r": (getstatic|ldc|[bs]ipush|iconst|invokestatic .*:\(\))", a)}
                sale = sale[:len(sale) - len(da)] + [da.get(int(c[1]), c[0]) if (c := CARGA.match(b)) else b for b in cuerpo.split("\n")[1:]]
            else: sale.append(l)
            if cuerpo or x and x[5] == "V": desde = len(sale)
        salen.append("\n".join(sale))
    return "\n\n".join(salen)
if propias:
    llaman = [n for n in z.namelist() if n.endswith(".class") and n not in usan and not FUERA.search(n) and any(c.encode() in (d := z.read(n)) and f.encode() in d for c, f in propias)]
    textos += [leer_clases([n]) for n in llaman]; usan += llaman
    textos = [sin_llamadas(t, n[:-6]) for t, n in zip(textos, usan)]

# Qué id tiene cada campo de claves del mod: `ORE_RUBY = clave("ore_ruby")`.
mio = json.loads((out/"check.json").read_text()).get("id") if (out/"check.json").is_file() else None
hay = {f"{p.relative_to(carry/'data').parts[0]}:{'/'.join(p.relative_to(carry/'data').parts[3:])[:-5]}" for p in (carry/"data").glob("*/worldgen/placed_feature/**/*.json")}
claves, vistas = {}, set()
def clave(clase, campo):
    if clase not in vistas:
        vistas.add(clase); ultimo = None
        for l in leer_clases([clase + ".class"]).split("\n"):
            if m := re.search(r"// String (\S+)$", l): ultimo = m[1]
            elif (m := re.search(r"putstatic\s+#\d+\s+// Field (?:\S+\.)?(\w+):", l)) and ultimo: claves[(clase, m[1])] = ultimo; ultimo = None
    s = claves.get((clase, campo), campo.lower())
    return s if s in hay else next((h for h in sorted(hay) if h.split(":")[1] == s.split(":")[-1]), None)

# Un selector propio del mod (`new MiSelector(min, max, permitidos, prohibidos)`): su `test` se ejecuta con cada respuesta
# posible a las etiquetas que mira y con cada temperatura de bioma que hay, y eso se escribe como conjunto de biomas.
def es_selector(c):
    return c + ".class" in z.namelist() and b"java/util/function/Predicate" in z.read(c + ".class")
def temperaturas():   # {bioma: temperatura base}, del juego y del mod
    sitios = [carry/"data", rec/"data"]
    return {f"{p.relative_to(d).parts[0]}:{'/'.join(p.relative_to(d).parts[3:])[:-5]}": json.loads(p.read_text(encoding="utf-8-sig")).get("temperature")
            for d in sitios for p in d.glob("*/worldgen/biome/**/*.json")}
def del_mod(metodos_con):
    """[(biomas, etapa, clave)] de los `addFeature` con selector propio que hay en esos métodos."""
    from papel import Cosa, Obj, tipos
    from registro import FALLOS, Registro, con_librerias
    class Raro(ValueError): pass
    CTX, BIO = Obj("BiomeSelectionContext"), Obj("Biome")
    class Prueba(Registro):
        di, grados = None, 0.0
        def contesta(s, p, k, n, d, yo, a):
            if s.di is not None:
                if yo is CTX and n == "getBiomeHolder" or yo is BIO and n == "value": return BIO
                if yo is BIO and n == "getBaseTemperature": return s.grados
                if (yo is BIO and n == "is") or (yo is CTX and n == "hasTag"): return int(s.di.setdefault(s.atomo(a[0]), False))
                if any(x is CTX or x is BIO for x in (yo, *a)): raise Raro(n)
            return super().contesta(p, k, n, d, yo, a)
        def atomo(s, x):
            if i := s.nombre(x): return ("#" if x.que == "etiqueta" else "") + (i if ":" in i else "minecraft:" + i)
            m = re.fullmatch(r"([\w/$]+)\.(\w+)", x.que) if isinstance(x, Cosa) else None
            if m and m[1].startswith("net/minecraft/") and m[1].endswith(("/BiomeTags", "/Biomes")): return ("#" if m[1].endswith("Tags") else "") + "minecraft:" + m[2].lower()
            raise Raro(repr(x)[:80])
    P, B, _ = con_librerias(jar); L = Prueba(P, B); temps = temperaturas()
    def biomas(sel):
        if not temps or None in temps.values(): raise Raro("sin temperaturas")
        _, n, d = L.busca(sel.clase, "test"); atomos, todas, vale = [], frozenset(temps.values()), {}
        def va(si, t):
            L.di, L.grados, L.pasos = dict(si), t, 0; r = L.llama(sel.clase, n, d, sel, (CTX,)); visto, L.di = L.di, None
            return r, [x for x in visto if x not in atomos]
        while True:
            vale = {}
            for i in range(2 ** len(atomos)):
                si = {x: bool(i >> j & 1) for j, x in enumerate(atomos)}; pasan = set()
                for t in todas:
                    r, nuevos = va(si, t)
                    if nuevos: break
                    if r: pasan.add(t)
                if nuevos: atomos += nuevos; break
                if pasan: vale[frozenset(si.items())] = frozenset(pasan)
            else: break
            if len(atomos) > 6: raise Raro("mira demasiadas cosas")
        casos = set(vale.items())
        while True:   # dos casos que solo difieren en una respuesta: esa respuesta da igual
            par = next(((a, b) for a in casos for b in casos if a[1] == b[1] and len(a[0]) == len(b[0]) and len(a[0] - b[0]) == 1
                        and next(iter(a[0] - b[0]))[0] == next(iter(b[0] - a[0]))[0]), None)
            if not par: break
            casos -= set(par); casos.add((par[0][0] & par[1][0], par[0][1]))
        salen = []
        for si, pasan in sorted(casos, key=lambda c: (sorted(c[0]), sorted(c[1]))):
            v = [x if q else {"type": "neoforge:not", "value": x} for x, q in sorted(si, key=lambda y: (not y[1], y[0]))]
            if pasan != todas: v.append(sorted(b for b, t in temps.items() if t in pasan))
            salen.append({"type": "neoforge:any"} if not v else v[0] if len(v) == 1 else {"type": "neoforge:and", "values": v})
        if not salen: raise Raro("no vale ningún bioma")
        return salen[0] if len(salen) == 1 else {"type": "neoforge:or", "values": salen}
    listo = []
    for c, texto in metodos_con:
        for (n, d), t in P.get(c, {}).get("metodos", {}).items():
            if "BiomeModifications.addFeature:" not in t or not any(f'{x}."<init>"' in t for x in selectores): continue
            L.llamadas = []; L.pasos = 0
            try: L.llama(c, n, d, None if (n, d) in P[c]["fijos"] else Obj(c), tuple(Cosa("x") for _ in tipos(d)))
            except FALLOS: pass
            for k, nom, _, a in list(L.llamadas):
                if not (k.endswith("/BiomeModifications") and nom == "addFeature" and len(a) == 3 and isinstance(a[0], Obj) and a[0].clase in selectores): continue
                try:
                    donde = biomas(a[0]); paso, que = a[1].que.rsplit(".", 1)[1].lower(), a[2]
                    i = L.nombre(que) or ""; i = i if i in hay else clave(*que.que.rsplit(".", 1)) if "." in getattr(que, "que", "") else None
                    if i: listo.append((donde, paso, i))
                except (StopIteration, *FALLOS) as e: print(f"mundo: selector {a[0].clase.rsplit('/', 1)[-1]} sin traducir: {e}"[:200])
                L.di = None
    return listo

SITIO = {"foundInOverworld": "#minecraft:is_overworld", "foundInTheNether": "#minecraft:is_nether", "foundInTheEnd": "#minecraft:is_end", "all": {"type": "neoforge:any"}}
junta, criaturas, sin = collections.OrderedDict(), [], 0
MIO, mios, selectores = object(), 0, set()
for t, dueno in zip(textos, usan):
    for m in re.split(r"\n\s*\n", t):
        pila, campos, etapa, num = [], [], None, []
        for l in m.split("\n"):
            if x := re.search(r"// Field (?:(\S+)\.)?(\w+):L(\S+);$", l):
                if "GenerationStep$Decoration" in x[3]: etapa = x[2].lower()
                else: campos.append((x[1] or dueno[:-6], x[2], x[3]))
            elif (n := entero(l)) is not None: num.append(n)
            elif x := re.search(r"BiomeSelectors\.(\w+):", l):
                bio = [("#" if "TagKey" in d else "") + "minecraft:" + c.lower() for o, c, d in campos if o.startswith("net/minecraft/") and "EntityType" not in o]
                if x[1] in SITIO: pila.append(SITIO[x[1]])
                elif x[1] in ("includeByKey", "tag") and bio: pila.append(bio[0] if len(bio) == 1 else bio)
                elif x[1] == "excludeByKey" and bio: pila.append({"type": "neoforge:not", "value": bio})
                else: pila.append(None)
                campos = []
            elif (x := re.search(r'invokespecial.*// Method "?([\w/$]+)"?\."<init>":', l)) and es_selector(x[1]):
                selectores.add(x[1]); pila.append(MIO); campos, num = [], []
            elif x := re.search(r"Predicate\.(and|or|negate):", l):
                pila = [None if p is MIO else p for p in pila]
                if x[1] == "negate": pila[-1:] = [{"type": "neoforge:not", "value": pila[-1]} if pila and pila[-1] else None]
                else: b, a = pila.pop() if pila else None, pila.pop() if pila else None; pila.append({"type": f"neoforge:{x[1]}", "values": [a, b]} if a and b else None)
            elif "BiomeModifications.addFeature:" in l:
                k = clave(*campos[-1][:2]) if campos else None; donde = pila[-1] if pila else None
                if donde is MIO: mios += 1   # lo hace `del_mod`
                elif k and donde and etapa: junta.setdefault((json.dumps(donde), etapa), []).append(k)
                else: sin += 1
                pila, campos, num = [], [], []
            elif "BiomeModifications.addSpawn:" in l:
                e = next((c for o, c, d in campos if d.endswith("/EntityType") and o.startswith("net/minecraft/")), None); donde = pila[-1] if pila else None
                if e and donde and donde is not MIO and len(num) >= 3: criaturas.append((donde, {"type": "minecraft:" + e.lower(), "weight": num[-3], "minCount": num[-2], "maxCount": num[-1]}))
                else: sin += 1
                pila, campos, num = [], [], []
            elif re.search(r"BiomeModifications\.(create|addCarver)", l): sin += 1; pila, campos, num = [], [], []
if mios:
    hechos = del_mod([(n[:-6], t) for t, n in zip(textos, usan)])
    for donde, etapa, k in hechos: junta.setdefault((json.dumps(donde), etapa), []).append(k)
    sin += max(0, mios - len(hechos))
ns = next(iter(hay), f"{mio}:").split(":")[0]; d = carry/f"data/{ns}/neoforge/biome_modifier"
def escribir(n, x): d.mkdir(parents=True, exist_ok=True); (d/f"{n}.json").write_text(json.dumps(x, indent=1) + "\n")
# Los filtros propios: uno que solo pide un bioma de cierta etiqueta sobra si el rasgo ya lleva `minecraft:biome` y todos
# los biomas donde se pone están en ella.
def etiquetas():
    e = collections.defaultdict(list)
    for d in (rec/"data", carry/"data"):
        for p in d.glob("*/tags/worldgen/biome/**/*.json"):
            e[f"{p.relative_to(d).parts[0]}:{p.relative_to(d/p.relative_to(d).parts[0]/'tags/worldgen/biome').as_posix()[:-5]}"] += [v if isinstance(v, str) else v["id"] for v in leer(p)["values"]]
    st = next((p/"crates/sunrise-world/data/convention_tags.json" for p in rec.resolve().parents if (p/"crates").is_dir()), None)
    for r in leer(st)["registries"] if st and st.is_file() else []:
        if r["registry"] == "worldgen/biome":
            for t in r["tags"]: e[t["id"]] += t["values"]
    return e
def biomas_de(x, e, todos, ya=()):
    if isinstance(x, list): return set().union(*(biomas_de(y, e, todos, ya) for y in x)) if x else set()
    if isinstance(x, str): return set() if x in ya else biomas_de(e[x[1:]], e, todos, (*ya, x)) if x.startswith("#") else {x}
    t = x["type"]
    if t == "neoforge:not": return todos - biomas_de(x["value"], e, todos, ya)
    if t == "neoforge:any": return set(todos)
    v = [biomas_de(y, e, todos, ya) for y in x["values"]]
    return set.intersection(*v) if t == "neoforge:and" else set.union(*v)
def filtros():
    e, todos, donde_va = None, None, collections.defaultdict(list)
    for (donde, _), f in junta.items():
        for k in f: donde_va[k].append(json.loads(donde))
    for p in carry.glob("data/*/neoforge/biome_modifier/**/*.json"):
        x = leer(p); f = x.get("features", [])
        for k in f if isinstance(f, list) else [f]: donde_va[k].append(x.get("biomes"))
    for i, p in datos("worldgen/placed_feature").items():
        x = leer(p); propios = [q for q in x.get("placement", []) if ajeno(q.get("type"), "placement_modifier_type")]
        if not propios: continue
        try:
            for q in propios:
                etiqueta = filtro_de_bioma(q)
                if e is None: e, todos = etiquetas(), set(temperaturas())
                if {"type": "minecraft:biome"} not in x["placement"] or not biomas_de(donde_va[i], e, todos) <= biomas_de(etiqueta, e, todos): raise ValueError("su filtro cambia dónde sale")
                x["placement"].remove(q)
            p.write_text(json.dumps(x, indent=2) + "\n")
        except Exception as err: quita(i, p, f"filtro {propios[0]['type']}: {err}")
    arrastra()
    for k, f in list(junta.items()): junta[k] = [x for x in f if x not in fuera]
    for k in [k for k, f in junta.items() if not f]: del junta[k]
# Un bioma puede pedir un tinte de hierba que el mod añade a Minecraft con código: con un valor que no existe el mundo no abre.
for i, p in datos("worldgen/biome").items():
    x = leer(p); e = x.get("effects", {})
    if e.get("grass_color_modifier") not in (None, "none", "dark_forest", "swamp"):
        print(f"mundo: {i}: sin su tinte de hierba propio ({e.pop('grass_color_modifier')})"); p.write_text(json.dumps(x, indent=2) + "\n")
arrastra(); filtros()
# Un bioma propio va solo con rasgos de Minecraft: los del mod se comprueban al abrir y uno que no cuadre cierra el juego.
for i, p in datos("worldgen/biome").items():
    x = leer(p); f = x.get("features", [])
    n = [[k for k in paso if not isinstance(k, str) or k.startswith(("minecraft:", "#"))] if isinstance(paso, list) else paso for paso in f]
    if n != f: print(f"mundo: {i}: sin sus rasgos propios"); x["features"] = n; p.write_text(json.dumps(x, indent=2) + "\n")
if not usan: print("mundo: nada por código"); sys.exit()
sin += len(fuera)
for i, ((donde, etapa), f) in enumerate(junta.items()): escribir(f"del_codigo_{i}_{etapa}", {"type": "neoforge:add_features", "biomes": json.loads(donde), "features": list(dict.fromkeys(f)), "step": etapa})
for i, (donde, s) in enumerate(criaturas): escribir(f"del_codigo_criatura_{i}", {"type": "neoforge:add_spawns", "biomes": donde, "spawners": s})
# Lo que trae archivo y no sale en ningún bioma (ni lo usa otra pieza del mundo): lo dirá informe.py.
usos = "\n".join(p.read_text(encoding="utf-8-sig") for p in (carry/"data").rglob("*.json") if "biome_modifier" in p.parts or "worldgen" in p.parts)
sueltas = [h for h in sorted(hay) if f'"{h}"' not in usos and h not in fuera]
(out/"mundo.json").write_text(json.dumps({"sueltas": sueltas, "puestas": sum(map(len, junta.values())), "criaturas": len(criaturas), "sin": sin}))
print("mundo:", {f"{k[0][:60]} {k[1]}": len(v) for k, v in junta.items()}, f"criaturas {len(criaturas)}, sin traducir {sin}" + (f", no salen en ningún bioma: {sueltas}" if sueltas else ""))
