#!/usr/bin/env python3
"""cesta.py SALIDA MOD.jar: cestas (bloques con ventana de cofre que recogen lo tirado delante de su boca). Antes de
codigo.py. Escribe `piezas/cesta.json`, que usa codigo.py con `comportamientos/cesta.rs`, y lo que ha leído en `cestas.json`.

Se reconoce por la forma del código: entidad con ventana de cofre y reloj propio que busca objetos tirados en una zona por
cara y los descarta al meterlos, sin empujar nada fuera. Espera, huecos, zonas y forma hueca salen del código."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import desmontar

salida, jar = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]); raiz = salida/"carry"
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
with zipfile.ZipFile(jar) as z:
    if not any(b"world/entity/item/ItemEntity" in (d := z.read(n)) and b"getEntitiesOfClass" in d for n in z.namelist() if n.endswith(".class")): sys.exit()
P = desmontar(jar)
CARAS = ["DOWN", "UP", "NORTH", "SOUTH", "WEST", "EAST"]
NUM = r"(?:dconst_(\d)|ldc2_w\s+#\d+\s+// double (-?[\d.]+)d)"
def cadena(c):
    """`c`, sus madres e interfaces que sean del mod."""
    fuera, ver = [], [c]
    while ver:
        x = ver.pop(0)
        if x in P and x not in fuera: fuera.append(x); ver += [P[x]["madre"], *P[x]["trae"]]
    return fuera
texto = lambda c, patron=".*": "\n".join(t for x in cadena(c) for (n, d), t in P[x]["metodos"].items() if t and re.fullmatch(patron, n + d))
def cajas(t):
    """Cada `Block.box(...)` de un texto: (dónde empieza, sus seis números en bloques)."""
    for m in re.finditer(r"((?:\s*\d+: (?:dconst_\d|ldc2_w\s.*)\n){6})\s*\d+: invokestatic\s+#\d+\s+// Method \S*\.box:\(DDDDDD\)", t):
        yield m.start(), [float(a or b) / 16 for a, b in re.findall(NUM, m[1])]
def hueco(c):
    """La forma de cada cara: el cubo menos la caja que el mod apunta para esa dirección."""
    t = texto(c, r"<clinit>.*"); dentro = {}
    for donde, x in cajas(t):
        d = re.findall(r"// Field \S*core/Direction\.(\w+):", t[:donde])
        if d and d[-1] in CARAS: dentro[d[-1]] = x
    if len(dentro) != 6 or "BooleanOp.ONLY_FIRST:" not in texto(c): return None
    def resta(a):
        caja, fuera = [0, 0, 0, 1, 1, 1], []
        for e in (1, 0, 2):   # rodajas por cada eje, lo que queda fuera del hueco
            for lado, corte in ((0, a[e]), (3, a[e + 3])):
                if (corte > caja[e]) if lado == 0 else (corte < caja[e + 3]):
                    trozo = list(caja); trozo[e + (3 if lado == 0 else 0)] = corte; fuera.append(trozo); caja[e + lado] = corte
        return fuera
    return {k.lower(): resta(x) for k, x in dentro.items()}

def forma(c):
    usa = texto(c, r"useWithoutItem\(.*"); e = next((x for x in re.findall(r"instanceof\s+#\d+\s+// class ([\w/$]+)", usa) if x in P), None)
    pone = texto(c, r"getStateForPlacement\(.*")
    if not (e and "openMenu:" in usa and texto(c, r"getTicker\(.*") and "getNearestLookingDirection:" in pone and "Direction.getOpposite:" in pone
            and "hasNeighborSignal:" in texto(c, r"neighborChanged\(.*") and "Field ENABLED:" in texto(c)): return None
    t = texto(e)
    if not ("getEntitiesOfClass:" in t and "world/entity/item/ItemEntity" in t and "ItemEntity.discard:" in t and "ChestMenu" in texto(e, r"createMenu\(.*")): return None
    if re.search(r"getContainerAt:|BlockApiLookup\.find:", t): return None   # empuja o saca: no es esto
    n = re.search(r"(?:bipush|sipush)\s+(\d+)\n.*ItemStack\.EMPTY:.*\n.*NonNullList\.withSize:", t)
    espera = {int(x) for x in re.findall(r"bipush\s+(\d+)\n.*setCooldown:\(I\)V", t)}
    zonas = [x for _, x in cajas(texto(e, r"<clinit>.*"))]
    if not n or int(n[1]) not in (9, 18, 27, 36, 45, 54) or len(espera) != 1 or len(zonas) != 6: return None
    tipo = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", re.sub("BlockEntity$|Entity$", "", e.rsplit("/", 1)[-1])).lower()
    return {"tipo": tipo, "huecos": int(n[1]), "espera": espera.pop(), "zonas": zonas, "forma": hueco(c)}

grupos, hechos = {}, []
for f in sorted(raiz.glob("data/*/sunrise/block/*.json")):
    c = altas.get(f.stem, {}).get("clase")
    if c not in P or not (x := forma(c)): continue
    i = f"{f.parts[-4]}:{f.stem}"; d = json.loads(f.read_text(encoding="utf-8-sig"))
    d["template"] = "minecraft:oak_planks"   # base sin reglas ni estados propios: los pone la pieza
    d.setdefault("properties", {}).update(occludes=False, push_reaction="IMMOVEABLE")
    d["state_properties"] = d.get("state_properties", {}) | {"facing": {"type": "enum", "values": [k.lower() for k in CARAS]}, "enabled": {"type": "boolean"}, "waterlogged": {"type": "boolean"}}
    d["default_state"] = d.get("default_state", {}) | {"facing": "north", "enabled": "true", "waterlogged": "false"}
    if x["forma"]: d["shapes"] = {"properties": ["facing"], "values": x["forma"]}
    f.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
    grupos.setdefault((i.split(":")[0], x["tipo"], x["huecos"], x["espera"], json.dumps(x["zonas"])), []).append(i); hechos.append({"bloque": i} | x)
if not grupos: sys.exit()
R = lambda x: json.dumps(x, ensure_ascii=False); partes = []
for k, ((ns, tipo, n, espera, zonas), b) in enumerate(grupos.items()):
    z = ", ".join("[" + ", ".join(f"{float(v)}" for v in x) + "]" for x in json.loads(zonas))
    partes += ["        {", f"            static CESTA{k}: cesta::Cesta = cesta::Cesta {{ tipo: {R(ns + ':' + tipo)}, bloques: &[{', '.join(map(R, b))}], huecos: {n}, espera: {espera}, zonas: [{z}] }};",
               f"            cesta::registrar(r, &CESTA{k});", "        }"]
(salida/"piezas").mkdir(exist_ok=True)
(salida/"piezas/cesta.json").write_text(json.dumps({"modulo": "cesta", "nombre": "Cesta", "cuenta": len(hechos), "partes": "\n".join(partes), "ganchos": {}}, indent=1) + "\n", encoding="utf-8")
(salida/"cestas.json").write_text(json.dumps(hechos, indent=1) + "\n", encoding="utf-8")
