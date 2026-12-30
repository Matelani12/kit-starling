#!/usr/bin/env python3
"""macetas.py SALIDA MOD.jar: bloques que guardan varias plantas y las dibujan, cada una en su sitio y a su tamaño.
Después de maquinas.py y antes de traduce.py. Escribe `macetas.json`, que usa codigo.py con `comportamientos/macetero.rs`.

Se reconoce por lo que tiene, no por el nombre: un bloque con entidad propia, una tabla de sitios (x, z, altura, tamaño) por
cada disposición y una función que dice qué bloques son plantas. Si falta algún dato se queda fuera y lo dice informe.py."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Alto, Cosa, Obj, Papel, desmontar, tipos

salida, jar = map(pathlib.Path, sys.argv[1:3]); raiz = salida/"carry"; z = zipfile.ZipFile(jar)
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
def acaba(ms):
    (salida/"macetas.json").write_text(json.dumps(ms, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if ms: print("maceteros:", [m["bloque"] for m in ms])
    sys.exit()
if not any(b"BlockEntityRenderer" in (d := z.read(n)) for n in z.namelist() if n.endswith(".class")): acaba([])
P = desmontar(jar); MUNDO = "net/minecraft/world/level/block/"
class Mira(Papel):   # el mismo campo es siempre el mismo valor, para poder comparar bloques
    uno = {}
    def fijo(s, c, campo, tipo=""):
        x = super().fijo(c, campo, tipo); return s.uno.setdefault(x.que, x) if isinstance(x, Cosa) and not x.args else x
def neutro(p, c, nombre, desc, yo, args): return Cosa("etiqueta", (args[1],)) if c.endswith("/TagKey") and nombre == "create" else Cosa("id", (":".join(args),)) if nombre == "fromNamespaceAndPath" else Cosa("id", (args[0],)) if nombre == "withDefaultNamespace" else NotImplemented
def firma(c, patron): return next(((n, d, t) for (n, d), t in P[c]["metodos"].items() if re.fullmatch(patron, d) and t), None)

def macetero(bloque, c, d):
    p = Mira(P, neutro)
    tabla = next((x for f in P[c]["campos"] if isinstance(x := p.fijo(c, f), list) and x and all(isinstance(y, list) and y and all(isinstance(o, Obj) and len(o.campos) == 4 and all(isinstance(v, float) for v in o.campos.values()) for o in y) for y in x)), None)
    es = firma(c, rf"\(L{MUNDO}Block;\)Z|\(Lnet/minecraft/world/item/BlockItem;\)Z"); toca = firma(c, r"\(.*BlockHitResult;\)I"); usa = firma(c, r"\(.*ItemStack;.*BlockHitResult;\)Z")
    if not (tabla and es and toca and usa) or len({len(y) for y in tabla}) > 1: return None
    props = {k: v["values"] for k, v in d.get("state_properties", {}).items() if "values" in v}; tope = len(tabla[0])
    cuantas = next((k for k, v in props.items() if v[-1] == str(tope) and v[0] != "0"), None)
    variante = next((k for k, v in props.items() if v == [str(i) for i in range(len(tabla))]), "") if len(tabla) > 1 else ""
    plantas = re.findall(rf"// Field {MUNDO}Blocks\.([A-Z0-9_]+):", es[2]); etiquetas = ["minecraft:" + x.lower() for x in re.findall(r"// Field net/minecraft/tags/BlockTags\.([A-Z0-9_]+):", es[2])]
    for f in re.findall(r"// Field (?:[\w$/]+\.)?(\w+):Lnet/minecraft/tags/TagKey;", es[2]):
        if f in P[c]["campos"] and isinstance(x := p.fijo(c, f), Cosa) and x.que == "etiqueta" and isinstance(x.args[0], Cosa): etiquetas.append(x.args[0].args[0])
    otra = set(re.findall(r"// Field net/minecraft/world/item/Items\.([A-Z0-9_]+):", usa[2])); cerca = re.search(r"// double ([\d.]+(?:E-?\d+)?)d", re.sub(r"// double 0\.5d", "", toca[2]))
    # Quien lo dibuja: la clase que lee la misma tabla y tiene `submit`.
    quien, pinta = next(((k, t) for k, x in P.items() for (n, _), t in x["metodos"].items() if n == "submit" and t and re.search(rf"// Field {re.escape(c)}\.\w+:\[\[", t)), (None, None))
    escala = pinta and re.search(r"// double ([\d.]+)d\n(?:.*\n){0,12}?.*dmul", re.sub(r"// double 0\.5d|// double -0\.5d", "", pinta))
    # Cuánto gira cada lado, tal como quedó en sus dibujos.
    ns, n = bloque.split(":"); f = raiz/f"assets/{ns}/blockstates/{n}.json"; giros = {}
    for k, v in (json.loads(f.read_text()).get("variants", {}) if f.is_file() else {}).items():
        m = re.search(r"facing=(\w+)", k)
        if m: giros.setdefault(m[1], set()).add((v[0] if isinstance(v, list) else v).get("y", 0))
    if not (cuantas and (variante or len(tabla) == 1) and (plantas or etiquetas) and len(otra) == 1 and cerca and escala) or set(giros) != {"north", "east", "south", "west"} or any(len(x) > 1 for x in giros.values()): return None
    talla = firma(c, rf"\(L{MUNDO}Block;\)[DF]"); otras = {}
    for b in dict.fromkeys(plantas + re.findall(rf"// Field {MUNDO}Blocks\.([A-Z0-9_]+):", talla[2]) if talla else []):
        if (x := p.llama(c, talla[0], talla[1], None, (p.fijo(MUNDO + "Blocks", b),))) != 1.0: otras["minecraft:" + b.lower()] = x
    agachado = (q := p.busca(c, "useWithoutItem")) and "isShiftKeyDown" in P[q[0]]["metodos"][q[1:]]
    return {"bloque": bloque, "pinta": quien, "cuantas": cuantas, "variante": variante if agachado else "", "disposicion": variante, "otra": "minecraft:" + otra.pop().lower(), "etiquetas": etiquetas, "plantas": ["minecraft:" + b.lower() for b in plantas],
            "tallas": otras, "sitios": [[list(o.campos.values()) for o in y] for y in tabla], "escala": float(escala[1]), "cerca": float(cerca[1]), "giros": [min(giros[x]) for x in ("north", "east", "south", "west")]}

ms = []
for f in sorted((raiz/"data").glob("*/sunrise/block/*.json")):
    c = altas.get(f.stem, {}).get("clase")
    if c in P and Papel(P).busca(c, "newBlockEntity"):
        try: m = macetero(f"{f.parts[-4]}:{f.stem}", c, json.loads(f.read_text()))
        except (Alto, KeyError, IndexError, TypeError, AttributeError) as e: m = None; print(f"macetas: {f.stem} sin entender ({type(e).__name__}: {e})")
        if m: ms.append(m)
acaba(ms)
