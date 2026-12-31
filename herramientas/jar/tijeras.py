#!/usr/bin/env python3
"""tijeras.py SALIDA MOD.jar RECURSOS: las tijeras del mod y los arcos que disparan flechas normales (`BowItem`).

Deja `piezas/tijeras.json` (con `comportamientos/tijeras.rs`) y `piezas/arco_normal.json` (con `arco_normal.rs`). De cada arco se
saca del código qué encantamientos se pone solo al disparar (nivel y probabilidad). Un arco que haga algo que no se sabe
traducir se deja fuera y se dice; no se convierte a medias."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from registro import Registro, con_librerias

ARCO, TIJERA = "net/minecraft/world/item/BowItem", "net/minecraft/world/item/ShearsItem"
# Lo que cambiaría cómo dispara el arco: si el mod lo pisa, no vale la pieza del arco normal.
PISA = {"use", "getUseDuration", "getUseAnimation", "createProjectile", "shoot", "shootProjectile", "draw", "getAllSupportedProjectiles", "getSupportedHeldProjectiles", "customArrow", "onUseTick", "useOn"}
# Llamadas que solo sirven para poner y quitar encantamientos o tirar el dado.
INOCUO = re.compile(r"enchantment/(EnchantmentHelper|ItemEnchantments)|core/(RegistryAccess|Registry|HolderLookup|HolderGetter|Holder)\b|Level\.(registryAccess|getRandom):|ItemStack\.(isEmpty|copy):|java/util/Random\.|util/RandomSource\.|java/lang/Object\.\"<init>\"")

class Raro(Exception): pass

def cadena(P, c):
    """La clase y sus madres dentro del jar, y la primera de fuera."""
    propias = []
    while c in P: propias.append(c); c = P[c]["madre"]
    return propias, c
def metodo(P, clases, nombre, desc=None):
    return next(((c, k) for c in clases for k in P[c]["metodos"] if k[0] == nombre and (desc is None or k[1] == desc)), None)

def disparo(P, clases, clase, clave, prob, grupos, visto):
    """Recorre un método de `releaseUsing` y apunta en `grupos` {(tirada): [(encantamiento, nivel, sube)]}."""
    ins = [(int(m[1]), m[2], m[3]) for l in P[clase]["metodos"][clave].split("\n") if (m := re.match(r"\s*(\d+): (\w+)\s*(.*)$", l))]
    tramos, ench, num, llama, puso, quito = [], None, None, False, False, False
    for i, (pos, op, resto) in enumerate(ins):
        aqui = tuple(t for t in tramos if t[0] < pos < t[1])
        if x := re.match(r"iconst_(\d)", op): num = int(x[1])
        elif op in ("bipush", "sipush"): num = int(resto.split()[0])
        elif x := re.search(r"Field net/minecraft/world/item/enchantment/Enchantments\.([A-Z_0-9]+):", resto): ench = "minecraft:" + x[1].lower()
        elif op.startswith("invoke"):
            if x := re.search(r"(ItemEnchantments\$Mutable\.(upgrade|set)|ItemStack\.enchant):", resto):
                if not ench or num is None: raise Raro("encantamiento que no es uno fijo del juego")
                grupos.setdefault(prob + aqui, []).append((ench, num, x[2] != "set")); ench, puso = None, True; continue
            x = re.search(r"// (?:Interface)?Method (?:([\w$/\[;\"]+)\.)?\"?([\w$<>]+)\"?:(\S+)", resto)
            if not x: raise Raro("llamada desconocida")
            de, nombre, desc = x[1] or clase, x[2], x[3]
            if op == "invokespecial" and nombre == "releaseUsing":
                llama = True; arriba = metodo(P, cadena(P, P[clase]["madre"])[0], nombre, desc)
                if arriba: disparo(P, clases, *arriba, prob + aqui, grupos, visto)
                if aqui: raise Raro("solo dispara a veces")
            elif "EnchantmentHelper.setEnchantments" in resto: quito = quito or llama
            elif (de in clases or de == ARCO) and (m := metodo(P, clases, nombre, desc)):
                if m not in visto: disparo(P, clases, *m, prob + aqui, grupos, visto | {m})
                puso = puso or bool(grupos)
            elif not INOCUO.search(f"{de}.{nombre}:") and not INOCUO.search(resto): raise Raro(f"llama a {de.rsplit('/', 1)[-1]}.{nombre}")
        elif op.startswith("if"):
            antes = ins[i - 4:i]; texto = " ".join(f"{o} {r}" for _, o, r in antes); hasta = int(resto.split()[0])
            if i and "ItemStack.isEmpty" in ins[i - 1][2] or i and "ItemEnchantments.isEmpty" in ins[i - 1][2]: continue
            p = None
            if x := re.search(r"(?:bipush|sipush) (\d+).*Random\w*\.nextInt:\(I\)I (?:bipush |sipush |iconst_)(\d+)\s*$", texto):
                n, k = int(x[1]), int(x[2]); p = {"if_icmpge": k / n, "if_icmpgt": (k + 1) / n, "if_icmplt": 1 - k / n, "if_icmple": 1 - (k + 1) / n}.get(op)
            elif x := re.search(r"(?:bipush |sipush |iconst_)(\d+) .*Random\w*\.nextInt:\(I\)I\s*$", texto): p = {"ifne": 1 / int(x[1]), "ifeq": 1 - 1 / int(x[1])}.get(op)
            elif x := re.search(r"Random\w*\.nextFloat:\(\)F .*?(?:// float ([\d.]+)f) fcmp[gl]\s*$", texto): p = {"ifge": float(x[1]), "ifgt": float(x[1])}.get(op)
            if p is None or hasta <= pos: raise Raro("una condición que no se entiende")
            tramos.append((pos, hasta, round(p, 6)))
        elif op in ("goto", "tableswitch", "lookupswitch", "putfield", "putstatic"): raise Raro(f"hace más cosas ({op})")
    if puso and llama and not quito: raise Raro("los encantamientos se quedan puestos en el arco")
    return llama

def extras(P, clases):
    m = metodo(P, clases, "releaseUsing")
    if not m: return []
    grupos = {}
    if not disparo(P, clases, *m, (), grupos, {m}): raise Raro("no dispara como el arco normal")
    fuera = []
    for tiradas, ench in grupos.items():
        p = 1.0
        for t in tiradas: p *= t[2]
        fuera.append((p, ench))
    return fuera

def main():
    out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); carry = out/"carry"
    fichas = {f"{p.parent.parent.parent.name}:{p.stem}": p for p in carry.glob("data/*/sunrise/item/*.json")}
    if not fichas: return
    P, B, propias = con_librerias(jar); objetos = Registro(P, B).todo(propias)
    def etiqueta(nombre, visto=()):
        ns, n = nombre.split(":"); f = carry/f"data/{ns}/tags/item/{n}.json"
        if nombre in visto or not f.is_file(): return set()
        ids = set()
        for v in json.loads(f.read_text(encoding="utf-8-sig"))["values"]:
            v = v["id"] if isinstance(v, dict) else v
            ids |= etiqueta(v[1:], (*visto, nombre)) if v.startswith("#") else {v}
        return ids
    tijeras = etiqueta("c:tools/shear") & fichas.keys(); arcos = []
    for i, o in objetos.items():
        if i not in fichas or not hasattr(o, "clase"): continue   # sin clase conocida: no se sabe qué es
        clases, base = cadena(P, o.clase)
        if base == TIJERA: tijeras.add(i)
        if base != ARCO: continue
        try:
            if pisa := sorted({k[0] for c in clases for k in P[c]["metodos"]} & PISA): raise Raro(f"cambia {', '.join(pisa)}")
            arcos.append((i, extras(P, clases)))
        except Raro as e: print(f"arcos: {i} se queda sin disparar: {e}")
    R = json.dumps
    def deja(n, nombre, cuenta, partes, **mas):
        (out/"piezas").mkdir(exist_ok=True)
        (out/f"piezas/{n}.json").write_text(json.dumps({"modulo": n, "nombre": nombre, "cuenta": cuenta, "partes": "\n".join(partes), **mas}, indent=1) + "\n", encoding="utf-8")
    if tijeras:
        normal = json.loads((rec/"items.json").read_text(encoding="utf-8-sig"))["minecraft:shears"]
        for i in tijeras:   # sin reglas de herramienta no cortan deprisa: las de las tijeras normales
            d = json.loads(fichas[i].read_text(encoding="utf-8"))
            if "minecraft:tool" not in d.get("components", {}):
                d.setdefault("components", {})["minecraft:tool"] = normal["minecraft:tool"]; fichas[i].write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
        ids = sorted(tijeras)
        # El botín de Minecraft (`minecraft:tool/can_shear`) no se puede pisar desde un mod: se cambia al cargar cada tabla.
        deja("tijeras", "Tijeras", len(ids), [f"        {{ let cual = r.item_key({R(i)}); r.item_part(cual, tijeras::Tijeras); }}" for i in ids],
             ganchos={"loot_table_load": f"tijeras::botin(event, &[{', '.join(map(R, ids))}]);"})
    if arcos:
        partes = []
        for i, x in sorted(arcos):
            grupos = ", ".join(f"({float(p)}, &[{', '.join(f'({R(e)}, {n}, {str(s).lower()})' for e, n, s in ench)}])" for p, ench in x)
            partes.append(f"        {{ let cual = r.item_key({R(i)}); let flecha = r.item_key(\"minecraft:arrow\"); r.item_part(cual, arco_normal::ArcoNormal {{ flecha, extras: &[{grupos}] }}); }}")
            d = json.loads(fichas[i].read_text(encoding="utf-8"))   # tensar es «usarlo» sin acabar nunca, y sin ruido (como arcos.py)
            d.setdefault("components", {})["minecraft:consumable"] = {"consume_seconds": 3600.0, "animation": "bow", "sound": "minecraft:intentionally_empty", "has_consume_particles": False}
            fichas[i].write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
        deja("arco_normal", "Arco normal", len(arcos), partes)
    print(f"tijeras: {len(tijeras)}; arcos normales: {len(arcos)}")

main()
