#!/usr/bin/env python3
"""condiciones.py SALIDA MOD.jar RECURSOS: las tablas de botín que usan condiciones o cambios escritos en el código del mod.
Minecraft cierra el juego al arrancar si no los conoce. Una condición que solo mira con qué herramienta se ha roto (`test` con
`LootContextParams.TOOL`) se ejecuta en papel: se ve qué etiquetas acepta y pasa a `minecraft:match_tool`. Lo demás se quita (una
condición así no se cumple nunca) y queda en botin_fuera.json para informe.py. Antes de materiales.py."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Cosa, Obj
from registro import FALLOS, Registro, con_librerias

out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); raiz = out/"carry"
leer = lambda p: json.loads(p.read_text(encoding="utf-8")); reg = leer(rec/"registries.json")
sabe = {x for k in ("condition", "function", "pool_entry") for x in reg[f"minecraft:loot_{k}_type"]["entries"]}
tablas = {p: leer(p) for p in raiz.glob("data/*/loot_table/**/*.json")}
propio = lambda x: isinstance(x, dict) and isinstance(t := x.get("type"), str) and ":" in t and t not in sabe
class Raro(ValueError): pass
fuera, hechas, lector, hechas_copia = {}, {}, [], set()

def comunes(campo):   # SHEAR_TOOLS -> c:tools/shear, si esa etiqueta existe
    st = next((p/"crates/sunrise-world/data/convention_tags.json" for p in rec.resolve().parents if (p/"crates").is_dir()), None)
    texto = st.read_text() if st and st.is_file() else ""; *a, b = campo.lower().split("_"); a = "_".join(a)
    return next((f"c:{x}" for x in (f"{b}/{a}", f"{b}/{a}s", campo.lower()) if a and re.search(rf'"(c:)?{x}"', texto)), None)

class Prueba(Registro):
    si, vistas = None, []
    def contesta(s, p, k, n, d, yo, a):
        u = k.rsplit("/", 1)[-1]
        if s.si is not None and d.startswith("("):
            if n in ("getOptional", "getOptionalParameter", "getParameter", "getParamOrNull", "getParam") and u == "LootContext":
                if not repr(a[0]).endswith("LootContextParams.TOOL"): raise Raro("mira algo más que la herramienta")
                return MANO
            if yo is MANO and n in ("typeHolder", "getItemHolder", "getItem", "builtInRegistryHolder"): return MANO
            if yo is MANO and n == "is":
                e = s.etiqueta(a[0]); s.vistas.append(e); return int(e == s.si)
            if yo is MANO: raise Raro(f"{u}.{n}")
        return super().contesta(p, k, n, d, yo, a)
    def etiqueta(s, x):
        if n := s.nombre(x): return "#" + (n if ":" in n else "minecraft:" + n)
        m = re.fullmatch(r"([\w/$]+)\.(\w+)", x.que) if isinstance(x, Cosa) else None
        if m and m[1].endswith("/ItemTags") and m[1].startswith("net/minecraft/"): return "#minecraft:" + m[2].lower()
        if m and m[1].endswith("ConventionalItemTags") and (c := comunes(m[2])): return "#" + c
        raise Raro(f"etiqueta {x!r}"[:80])
MANO = Obj("net/minecraft/world/item/ItemInstance")

def condicion(x):
    if not lector:
        P, B, propias = con_librerias(jar); lector.append((Prueba(P, B), P, propias))
    L, P, propias = lector[0]; L.pasos = 0; camino = x["type"].split(":")[1]
    c = next((c for c in propias if "net/minecraft/world/level/storage/loot/predicates/LootItemCondition" in P[c]["trae"]
              and any(re.search(rf"// String {re.escape(camino)}\s*$", t or "", re.M) for t in P[c]["metodos"].values())), None)
    if not c: raise Raro("no se encuentra su clase")
    campos = {f: t for f, t in P[c]["campos"].items() if f in x}
    if set(campos) != set(x) - {"type"}: raise Raro("lee cosas que no se entienden")
    yo = Obj(c)
    for f, t in campos.items():
        e = t[1:-1]
        if e in P and P[e]["madre"] == "java/lang/Enum":
            v = [L.fijo(e, k, q) for k, q in P[e]["campos"].items() if q == t]
            yo.campos[f] = next(o for o in v if isinstance(o, Obj) and x[f] in (L.llama(e, "getSerializedName", "()Ljava/lang/String;", o, ()), str(o.args[0]).lower()))
        elif isinstance(x[f], (int, float)) or t == "Ljava/lang/String;": yo.campos[f] = x[f]
        else: raise Raro(f"campo {f}")
    n, d = next(q for q in P[c]["metodos"] if q[0] == "test" and "LootContext;" in q[1])
    def va(si): L.si, L.vistas, L.pasos = si, [], 0; r = L.llama(c, n, d, yo, (Cosa("botin"),)); return r, L.vistas
    r, vistas = va("")
    if r != 0 or not vistas: raise Raro("no depende solo de la herramienta")
    bien, mirar = [], list(vistas)
    while mirar:
        e = mirar.pop(0); r, otras = va(e); mirar += [o for o in otras if o not in vistas]; vistas += [o for o in otras if o not in vistas]
        if r == 1 and e not in bien: bien.append(e)
    L.si = None
    if not bien: raise Raro("ninguna herramienta vale")
    una = [{"type": "minecraft:match_tool", "predicate": {"items": e}} for e in bien]
    return una[0] if len(una) == 1 else {"type": "minecraft:any_of", "terms": una}

def cambia(x):
    k = json.dumps(x, sort_keys=True)
    if k not in hechas:
        try: hechas[k] = condicion(x)
        except (StopIteration, *FALLOS) as e: hechas[k] = None; fuera[x["type"]] = str(e) or type(e).__name__
    return hechas[k] or {"type": "minecraft:random_chance", "chance": 0.0}
def copia(x):
    """Una función que saca la pila que guarda la entidad del bloque roto (para no perder encantamientos ni desgaste) es
    copiar sus componentes. Se reconoce por el código: lee `BLOCK_ENTITY` y le pide una pila."""
    if not lector:
        P, B, propias = con_librerias(jar); lector.append((Prueba(P, B), P, propias))
    _, P, propias = lector[0]; camino = x["type"].split(":")[1]
    for c in propias:
        if not any(re.search(rf"// String {re.escape(camino)}\s*$", t or "", re.M) for t in P[c]["metodos"].values()) and not any(camino.replace("_", "") == c.rsplit("/", 1)[-1].lower().replace("function", "") for _ in (0,)): continue
        t = "\n".join(v or "" for v in P[c]["metodos"].values())
        if "LootContextParams.BLOCK_ENTITY:" in t and re.search(r"// Method [\w/$]+\.\w+:\(\)Lnet/minecraft/world/item/ItemStack;", t):
            return set(x) <= {"type", "conditions"} and {"type": "minecraft:copy_components", "source": "block_entity"}
def limpia(x):
    if isinstance(x, list): return [limpia(v) for v in x]
    if not isinstance(x, dict): return x
    y = {}
    for k, v in x.items():
        if k in ("condition", "term", "terms", "conditions"): v = [cambia(q) if propio(q) else q for q in v] if isinstance(v, list) else cambia(v) if propio(v) else v
        if k in ("modifier", "modifiers", "functions"):
            def una(q):
                if not propio(q): return q
                if n := copia(q): hechas_copia.add(q["type"]); return n
                fuera[q["type"]] = "cambia lo que sale"
            v = [n for q in v if (n := una(q))] if isinstance(v, list) else una(v)
            if v is None: continue
        y[k] = limpia(v)
    return y
for p, d in tablas.items():
    if (n := limpia(d)) != d: p.write_text(json.dumps(n, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
bien = {json.loads(k)["type"] + " " + ",".join(str(v) for q, v in json.loads(k).items() if q != "type"): json.dumps(v) for k, v in hechas.items() if v}
if bien: print("condiciones de botín del mod:", bien)
if hechas_copia: print("funciones de botín que copian lo guardado:", sorted(hechas_copia))
if fuera: print("botín con código del mod que se queda fuera:", fuera)
(out/"botin_fuera.json").write_text(json.dumps(fuera, ensure_ascii=False))
