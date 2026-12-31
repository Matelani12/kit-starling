#!/usr/bin/env python3
"""suelo.py SALIDA MOD.jar RECURSOS: bloques de suelo y decoración (comportamientos/suelo.rs). Después de
traduce.py y antes de codigo.py. Escribe `piezas/suelo.json`.

Se reconocen por la forma del código, no por el nombre: cada función tiene que llamar exactamente a lo que
llama la que la pieza sabe hacer. Con una llamada de más o de menos el bloque se queda fuera entero."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import desmontar
import plantas

FORMAS = {
"pareja": {"getStateForPlacement": "defaultBlockState getBlock getBlockState getClickedFace getClickedPos getLevel getOpposite getPlayer getValue isShiftKeyDown relative setValue",
    "setPlacedBy": "getBlock getBlockState getOpposite getValue isClientSide isShiftKeyDown relative setBlock setPlacedBy setValue updateNeighborsAt updateNeighbourShapes",
    "updateShape": "equals getBlock getBlockState getValue setValue updateShape"},
"dos": {"getStateForPlacement": "canBeReplaced canSurvive defaultBlockState getBlockState getClickedPos getHorizontalDirection getLevel relative setValue",
    "setPlacedBy": "getValue isClientSide relative setBlock setPlacedBy setValue updateNeighborsAt updateNeighbourShapes",
    "updateShape": "canSurvive defaultBlockState propio getValue is updateShape",
    "playerWillDestroy": "defaultBlockState getBlock getBlockState propio getId getValue isClientSide isCreative levelEvent playerWillDestroy relative setBlock",
    "canSurvive": "below isEmptyBlock"},
"cuerda": {"getStateForPlacement": "defaultBlockState getClickedFace getClickedPos getLevel propio",
    "propio:getStateWithConnections": "above east getAxis getBlock getBlockState getFluidState getType isFaceSturdy isHorizontal north setValue south propio west",
    "updateShape": "attachsTo get getAxis getBlock getBlockState getOpposite getTickDelay getValue isFaceSturdy isHorizontal scheduleTick setValue updateShape",
    "useWithoutItem": "<init> add asItem attemptToRing destroyBlock get getAbilities getBlock getBlockState getClockWise getInventory getMinY getValue getY is isClientSide isSecondaryUseActive move mutable"},
"alarga": {"updatePlacementContext": "at canBeReplaced getBlock getBlockState getClickedFace getClickedPos getFluidState getLevel getMinY getY is isEmpty isSecondaryUseActive move mutable"},
}
# La valla que solo se une a sí misma, a su propia puerta y a las caras firmes.
REJA = {"isSameFence": "get is", "connectsTo": "connectsToDirection get is isExceptionForConnection propio"}
CAIDA = {"causeFallDamage damageSources fall": None, "causeFallDamage damageSources fall fallOn isSuppressingBounce": None}

def llamadas(P, c, t):
    fuera = set()
    for q, m in re.findall(r'invoke\w+ .*// (?:Interface)?Method (?:(\S+)\.)?"?([\w<>$]+)"?:', t or ""):
        # las ayudas propias del mod pueden llamarse como quieran
        fuera.add("propio" if m in {n for n, _ in P[c]["metodos"]} and (not q or q == c) and m not in SUYOS else m)
    return fuera - {"valueOf", "booleanValue", "intValue"}
SUYOS = {"getStateForPlacement", "setPlacedBy", "updateShape", "playerWillDestroy", "canSurvive", "useWithoutItem", "updatePlacementContext", "fallOn", "defaultBlockState"}
def metodo(P, c, n): return next((t for (m, _), t in P[c]["metodos"].items() if m == n and t), None)
def forma(P, c, cual):
    for n, pide in FORMAS[cual].items():
        if n.startswith("propio:"):   # la ayuda, sea cual sea su nombre
            if not any(llamadas(P, c, t) == set(pide.split()) for t in P[c]["metodos"].values()): return False
        elif llamadas(P, c, metodo(P, c, n)) != set(pide.split()): return False
    return True
def madre(P, c):
    while c in P: c = P[c]["madre"]
    return c.rsplit("/", 1)[-1]
def decimal(t):
    """El único número con coma de una función, o None."""
    x = [float(a) if a else float(b) for a, b in re.findall(r"// float (-?[\d.]+)f|fconst_([012])", t or "")]
    return x[0] if len(x) == 1 else None

def constante(P, c, n):
    """El número que devuelve sin mirar nada una función suya o de sus madres del mod, o None."""
    while c in P and not (t := metodo(P, c, n)): c = P[c]["madre"]
    x = re.findall(r"^\s*\d+: (.*)$", t if c in P else "", re.M)
    if len(x) != 2 or not x[1].startswith("ireturn"): return None
    m = re.match(r"(?:bipush\s+|sipush\s+|iconst_)(\d+)", x[0])
    return int(m[1]) if m else None

def rebotes(P):
    """{bloque: factor} de cada `Properties.bounceRestitution(X)` del registro del mod."""
    par, fuera = plantas.pares(P), {}
    for c in P:
        t = metodo(P, c, "<clinit>") or ""; bloque, numero, rebote = None, None, None
        for l in t.split("\n"):
            if x := re.search(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):", l): bloque = par.get((x[1] or c, x[2]), (bloque,))[0]
            elif x := re.search(r"// float (-?[\d.]+)f", l): numero = float(x[1])
            elif "Properties.bounceRestitution:(F)" in l: rebote = numero
            elif re.search(r"putstatic\s", l):
                if bloque and rebote is not None: fuera[bloque] = rebote
                bloque, numero, rebote = None, None, None
    return fuera

def main():
    salida, jar, rec = map(pathlib.Path, sys.argv[1:4]); raiz = salida/"carry"; P = desmontar(jar)
    altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
    juego = [x.split(":")[1] for x in json.loads((rec/"registries.json").read_text())["minecraft:block"]["entries"]]
    par = plantas.pares(P)
    rebota = rebotes(P); partes, hechos = [], {}
    R = lambda x: json.dumps(x, ensure_ascii=False)
    fichero = lambda ns, n: raiz/f"data/{ns}/sunrise/block/{n}.json"
    trad = json.loads((salida/"traducido.json").read_text()).get("clases", {}) if (salida/"traducido.json").is_file() else {}
    altas = {**altas, **{k[6:]: {"clase": v} for k, v in trad.items() if k.startswith("block:") and not (altas.get(k[6:]) or {}).get("clase")}}
    bloques = {n: (next((p.parts[-4] for p in (raiz/"data").glob(f"*/sunrise/block/{n}.json")), None), a.get("clase")) for n, a in altas.items()}
    bloques = {n: (ns, c) for n, (ns, c) in bloques.items() if ns and c in P}
    rejas = [f"minecraft:{x}" for x in juego if re.search(r"(_pane|_bars|_wall)$", x)] + [f"{ns}:{n}" for n, (ns, c) in bloques.items() if madre(P, c) in ("IronBarsBlock", "WallBlock")]
    nunca = [f"minecraft:{x}" for x in juego if re.search(r"(_leaves|shulker_box)$", x) or x in ("barrier", "carved_pumpkin", "jack_o_lantern", "melon", "pumpkin")]
    alarga = any(forma(P, c, "alarga") for c in P if metodo(P, c, "updatePlacementContext"))
    def pon(i, texto, que="block"):
        partes.append(f"        let pieza = {texto};\n        let cual = r.{que}_key({R(i)});\n        r.{que}_part(cual, pieza);"); hechos.setdefault(i, []).append(texto.split(" ")[0].split("::")[1])
    k = lambda x: f"r.block_key({R(x)})"
    for n, (ns, c) in sorted(bloques.items()):
        i = f"{ns}:{n}"; d = json.loads(fichero(ns, n).read_text()); antes = json.dumps(d); props = d.get("state_properties", {})
        if "facing" in props and "paired" in props and forma(P, c, "pareja"): pon(i, f"suelo::Pareja {{ bloque: {k(i)} }}")
        if "part" in props and forma(P, c, "dos"): pon(i, f'suelo::DosPartes {{ bloque: {k(i)}, aire: {k("minecraft:air")} }}')
        if d["template"] == "minecraft:oak_fence" and "tied_to_bell" in props and madre(P, c) == "IronBarsBlock" and forma(P, c, "cuerda"):
            d["collision_shapes"] = {"default": []}   # getCollisionShape da vacío: se atraviesa y se trepa
            d.setdefault("components", {})["!minecraft:cooking_fuel"] = {}   # la valla de base arde; la cuerda no
            pon(i, "suelo::Arde { prende: 0, consume: 0 }")
            lista = lambda x: "vec![" + ", ".join(map(k, x)) + "]"
            pon(i, f'suelo::Cuerda {{ bloque: {k(i)}, objeto: r.item_key({R(i)}), campana: {k("minecraft:bell")}, rejas: {lista(rejas + [i])}, nunca: {lista(nunca)} }}')
            if alarga: pon(i, f"suelo::AlargaCuerda {{ bloque: {k(i)} }}", "item")
        if d["template"] == "minecraft:oak_fence" and madre(P, c) == "CrossCollisionBlock" and all(llamadas(P, c, metodo(P, c, m)) == set(q.split()) for m, q in REJA.items()):
            campo = lambda m: [(x[0] or c, x[1]) for x in re.findall(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):Ljava/util/function/Supplier;", metodo(P, c, m))]
            de = lambda m: [f"{bloques[b][0]}:{b}" for x in campo(m) if (b := par.get(x, (None,))[0]) in bloques]
            if de("isSameFence") == [i] and len(de("connectsTo")) == 1:
                pon(i, f'suelo::Reja {{ bloque: {k(i)}, puerta: {k(de("connectsTo")[0])}, nunca: {"vec![" + ", ".join(map(k, nunca)) + "]"} }}')
        if d["template"] == "minecraft:oak_fence_gate" and madre(P, c) == "FenceGateBlock" and llamadas(P, c, metodo(P, c, "isWall")) == {"is"} and "BlockTags.WALLS:" in metodo(P, c, "isWall"):
            hechos.setdefault(i, []).append("Porton")   # como el portón de Minecraft: la plantilla ya lo hace
        dano = None; q = llamadas(P, c, metodo(P, c, "fallOn"))
        if " ".join(sorted(q)) in CAIDA: dano = decimal(metodo(P, c, "fallOn"))
        if dano is not None or n in rebota:
            F = lambda x: "None" if x is None else f"Some({float(x)})"
            pon(i, f"suelo::Caida {{ dano: {F(dano)}, rebote: {F(rebota.get(n))} }}")
        arde = [constante(P, c, m) for m in ("getFireSpreadSpeed", "getFlammability")]
        if None not in arde: pon(i, f"suelo::Arde {{ prende: {arde[0]}, consume: {arde[1]} }}")
        # Lo heredado de `HayBlock` (cae blando) no lo da la plantilla de tronco.
        if d["template"] == "minecraft:oak_log" and madre(P, c) == "HayBlock" and not metodo(P, c, "fallOn"): d["template"] = "minecraft:hay_block"; hechos.setdefault(i, []).append("Paja")
        if json.dumps(d) != antes: fichero(ns, n).write_text(json.dumps(d, indent=1) + "\n")
    if partes or hechos:
        (salida/"suelo.json").write_text(json.dumps(hechos, indent=1) + "\n")
    if partes:
        (salida/"piezas").mkdir(exist_ok=True)
        (salida/"piezas/suelo.json").write_text(json.dumps({"modulo": "suelo", "partes": "\n".join(partes), "nombre": "Suelo", "cuenta": len(hechos)}, indent=1) + "\n")
    print("suelo:", hechos)
if __name__ == "__main__": main()
