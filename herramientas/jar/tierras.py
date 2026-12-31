#!/usr/bin/env python3
"""tierras.py SALIDA MOD.jar RECURSOS: compost, tierra fértil, su tierra de labor y la azada que la hace
(comportamientos/tierra.rs). Antes de codigo.py. Escribe `piezas/tierra.json` y `tierras.json`.

Se reconocen por lo que llama cada función, no por el nombre del bloque; las etiquetas, bloques y números
se leen del código. Con una llamada de más o de menos el bloque se queda fuera entero."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import desmontar
import plantas
from suelo import llamadas, metodo, constante

F = lambda s: set(s.split())
COMPOST = F("above betweenClosed defaultBlockState get getBlockState getBrightness getFluidState getRandom getValue hasNext is isClientSide iterator next nextFloat offset propio setBlock setValue")
RICA = {"randomTick": F("above getBlockState propio"),
    "impulsa": F("above below doubleValue get getBlockState is nextFloat propio"),
    "planta": F("<init> getBlock getChunkAt getChunkSource getPlayers getPos getRandom hasNext is isValidBonemealTarget iterator next performBonemeal send"),
    "cambia": F("defaultBlockState get is setBlockAndUpdate")}
LABOR = {"randomTick": F("above doubleValue get getBlock getBlockState getRandom getValue is isRainingAt isValidBonemealTarget levelEvent nextFloat performBonemeal propio setBlock setValue"),
    "canSurvive": F("above canSurvive equals getBlock getBlockState"), "tick": F("canSurvive propio"),
    "getStateForPlacement": F("canSurvive defaultBlockState get getClickedPos getLevel getStateForPlacement"),
    "fallOn": F("causeFallDamage damageSources fall")}
ALTAS = ["sunflower", "lilac", "rose_bush", "peony"]   # los `TallFlowerBlock` de Minecraft

def etiquetas(P):
    """{(clase, campo): nombre} de las `TagKey` que el mod declara."""
    fuera = {}
    for c in P:
        for t in P[c]["metodos"].values():
            nombre = None
            for l in (t or "").split("\n"):
                if x := re.search(r"// String ([a-z0-9_/]+)$", l): nombre = x[1]
                elif x := re.search(r"putstatic\s.*// Field (?:(\S+)\.)?(\w+):Lnet/minecraft/tags/TagKey;", l):
                    if nombre: fuera[(x[1] or c, x[2])] = nombre
                    nombre = None
    return fuera
def ajuste(P, clase, campo):
    """El valor de fábrica de un número de la configuración (el primero que se le da a quien la define)."""
    for t in P.get(clase, {}).get("metodos", {}).values():
        valor = None
        for l in (t or "").split("\n"):
            if x := re.search(r"// double (-?[\d.E-]+)d", l): valor = float(x[1]) if valor is None else valor
            elif x := re.search(r"putstatic\s.*// Field (?:\S+\.)?(\w+):", l):
                if x[1] == campo: return valor
                valor = None
def campos(P, c, t, tipo=""):
    return [(x[0] or c, x[1]) for x in re.findall(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):" + tipo, t or "")]

def main():
    salida, jar = map(pathlib.Path, sys.argv[1:3]); raiz = salida/"carry"; P = desmontar(jar)
    tags, par = etiquetas(P), plantas.pares(P)
    ficheros = {p.stem: (p.parts[-4], p) for p in (raiz/"data").glob("*/sunrise/block/*.json")}
    altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
    trad = json.loads((salida/"traducido.json").read_text()).get("clases", {}) if (salida/"traducido.json").is_file() else {}
    altas = {**altas, **{k[6:]: {"clase": v} for k, v in trad.items() if k.startswith("block:") and not (altas.get(k[6:]) or {}).get("clase")}}
    mios = {}
    for n, a in sorted(altas.items()):
        if n in ficheros and a.get("clase") in P: mios.setdefault(a["clase"], []).append(n)
    def bloque(campo):
        n = par.get(campo, (None,))[0]
        return f"{ficheros[n][0]}:{n}" if n in ficheros else None
    def etiqueta(campo):
        n = tags.get(campo)
        x = sorted((raiz/"data").glob(f"*/tags/block/{n}.json")) if n else []
        return f"{x[0].parts[-4]}:{n}" if x else None
    K = lambda i: f"r.block_key({json.dumps(i)})"
    S = lambda x: json.dumps(x)
    V = lambda x: "vec![" + ", ".join(x) + "]"
    partes, hechos, cola = [], {}, False
    def pon(i, que, texto):
        partes.append(f"        let pieza = tierra::{que} {{ {texto} }};\n        let cual = {K(i)};\n        r.block_part(cual, pieza);")
        hechos.setdefault(i, []).append(que)
        n = i.split(":")[1]; f = ficheros[n][1]; d = json.loads(f.read_text())
        if que != "Azada": d.setdefault("properties", {})["random_ticks"] = True; f.write_text(json.dumps(d, indent=1) + "\n")

    for c, nombres in mios.items():
        for n in nombres:
            i = f"{ficheros[n][0]}:{n}"; t = metodo(P, c, "randomTick"); q = llamadas(P, c, t)
            if q == COMPOST:
                dec = [float(x) for x in re.findall(r"// float (-?[\d.]+)f", t)]
                ent = [int(x) for x in re.findall(r"bipush\s+(-?\d+)", t)]
                act = [e for x in campos(P, c, t, "Lnet/minecraft/tags/TagKey;") if (e := etiqueta(x))]
                sale = [b for x in campos(P, c, t) if (b := bloque(x))]
                tope = [v for m, _ in P[c]["metodos"] if f"Method {m}:()I" in t and (v := constante(P, c, m)) is not None]
                prop = re.findall(r"// String (\w+)\n(?:.*\n){0,3}.*IntegerProperty\.create", metodo(P, c, "<clinit>") or "")
                if len(dec) == 4 and len(ent) == 1 and len(act) == 1 and len(sale) == 1 and tope and len(prop) == 1 and t.count("iconst_m1") == 3 and "LightLayer.SKY" in t and "FluidTags.WATER" in t:
                    pon(i, "Composta", f"activadores: {S(act[0])}, cada: {dec[0]}, umbral: {ent[0]}, mucha: {dec[1]}, poca: {dec[2]}, agua: {dec[3]}, propiedad: {S(prop[0])}, tope: {tope[0]}, sale: {K(sale[0])}")
                continue
            ms = {m: x for (m, _), x in P[c]["metodos"].items() if x}
            def cual(pide): return next((x for x in ms.values() if llamadas(P, c, x) == pide), None)
            def prob(x): return next((v for f in campos(P, c, x, "Ljava/util/function/Supplier;") if (v := ajuste(P, *f)) is not None), None)
            if q == RICA["randomTick"] and all(cual(x) for x in RICA.values()):
                imp, pla, cam = cual(RICA["impulsa"]), cual(RICA["planta"]), cual(RICA["cambia"])
                pasos = re.findall(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):", cam); hongos = []
                for a, b in zip(pasos[::2], pasos[1::2]):
                    de = a[0] == "net/minecraft/world/level/block/Blocks" and a[1].lower(); a_ = bloque((b[0] or c, b[1]))
                    if de and a_: hongos.append((f"minecraft:{de}", a_))
                abajo = [e for x in campos(P, c, imp, "Lnet/minecraft/tags/TagKey;") if (e := etiqueta(x))]
                no = [e for x in campos(P, c, pla, "Lnet/minecraft/tags/TagKey;") if (e := etiqueta(x))]
                p = prob(imp)
                if len(hongos) * 2 == len(pasos) and len(set(abajo)) == 1 and len(no) == 1 and p is not None:
                    pon(i, "Rica", f"yo: {K(i)}, hongos: {V(f'({K(a)}, {K(b)})' for a, b in hongos)}, prob: {p}, desde_abajo: {S(abajo[0])}, quietas: {S(no[0])}"); cola = True
            if P[c]["madre"].endswith("/FarmlandBlock") and all(llamadas(P, c, metodo(P, c, m)) == x for m, x in LABOR.items()):
                base = [b for x in campos(P, c, metodo(P, c, "<init>")) if (b := bloque(x))]
                cerca = next((x for x in ms.values() if F("betweenClosed getFluidState") <= llamadas(P, c, x) and "FluidTags.WATER" in x), "")
                lado = re.findall(r"(?:bipush\s+|iconst_)(-?\d+|m1)\n", cerca)
                no = [e for x in campos(P, c, t, "Lnet/minecraft/tags/TagKey;") if (e := etiqueta(x))]
                libres = [f"minecraft:{x.lower()}" for x in re.findall(r"Blocks\.(\w+):Lnet/minecraft/world/level/block/Block;", metodo(P, c, "canSurvive"))]
                p = prob(t)
                # offset(-r, 0, -r) .. offset(r, alto, r)
                if len(base) == 1 and p is not None and len(no) == 1 and len(lado) >= 4 and re.search(r"bipush\s+-\d+", cerca):
                    n4 = [int(x) for x in re.findall(r"(?:bipush\s+|iconst_)(-?\d+)\b", cerca)][:6]
                    if len(n4) == 6 and n4[0] == -n4[3] and n4[2] == -n4[5]:
                        altas_ = ALTAS if "TallFlowerBlock" in t else []
                        pon(i, "Labor", f"yo: {K(i)}, base: {K(base[0])}, radio: {n4[3]}, alto: {n4[4]}, prob: {p}, quietas: {S(no[0])}, altas: {V(K('minecraft:' + x) for x in altas_)}, libres: {V(map(K, libres + ['minecraft:moving_piston']))}"); cola = True
    # `registerTilling(de, a)` de Fabric, lo llame quien lo llame.
    for c in P:
        for t in P[c]["metodos"].values():
            pila = []
            for l in (t or "").split("\n"):
                if x := re.search(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):", l): pila.append((x[1] or c, x[2]))
                elif re.search(r"invoke.*BlockTransformerHelper\.registerTilling:\(Lnet/minecraft/world/level/block/Block;Lnet/minecraft/world/level/block/Block;\)V", l):
                    a, b = (bloque(x) for x in pila[-2:]) if len(pila) >= 2 else (None, None)
                    if a and b: pon(a, "Azada", f"da: {K(b)}")
                    pila = []
    if partes:
        (salida/"tierras.json").write_text(json.dumps(hechos, indent=1) + "\n"); (salida/"piezas").mkdir(exist_ok=True)
        x = {"modulo": "tierra", "partes": "\n".join(partes), "nombre": "Tierra", "cuenta": len(hechos)}
        if cola: x["ganchos"] = {"server_tick": "tierra::tic(host);"}
        (salida/"piezas/tierra.json").write_text(json.dumps(x, indent=1) + "\n")
    print("tierras:", hechos)
if __name__ == "__main__": main()
