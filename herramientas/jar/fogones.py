#!/usr/bin/env python3
"""fogones.py SALIDA MOD.jar RECURSOS: fogones (varios huecos encima, encendido) y sartenes (una pila sobre algo caliente,
y en la mano junto al fuego) que cocinan las recetas de hoguera. Después de traduce.py y antes de codigo.py. Escribe
`piezas/fogon.json` y `piezas/sarten.json` (con `comportamientos/fogon.rs` y `sarten.rs`) y lo leído en `fogones.json`.

Se reconoce por la forma del código, no por el nombre: la entidad del bloque busca recetas de `CAMPFIRE_COOKING`; el fogón
reparte varios huecos en posiciones (`(I)Vec2`), la sartén mira si lo de debajo está caliente (etiquetas y `lit`). Las
recetas no se copian: se preguntan al juego, así valen las de cualquier mod. Lo que falte por leer deja el bloque fuera."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import desmontar

salida, jar, rec = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]); raiz = salida/"carry"
altas = json.loads((salida/"altas.json").read_text()) if (salida/"altas.json").is_file() else {}
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
P = {}

def cadena(c):
    """`c`, sus madres e interfaces que sean del mod."""
    fuera, ver = [], [c]
    while ver:
        x = ver.pop(0)
        if x in P and x not in fuera: fuera.append(x); ver += [P[x]["madre"], *[t.strip().replace(".", "/") for t in P[x]["trae"]]]
    return fuera
texto = lambda cs, patron=".*": "\n".join(t for c in cs for (n, d), t in P[c]["metodos"].items() if t and re.fullmatch(patron, n + d))
def busca(patron, t, f=lambda m: m[1]):
    m = re.search(patron, t)
    if not m: raise Falta(patron)
    return f(m)
class Falta(ValueError): pass

def cadena_antes(c, campo):
    """El texto con el que el arranque de `c` crea su campo estático `campo`."""
    t = texto([c], r"<clinit>.*") if c in P else ""; m = re.search(rf"putstatic\s+#\d+\s+// Field (?:{re.escape(c)}\.)?{campo}:", t)
    s = m and re.findall(r"// String (\S+)", re.split(r"putstatic[^\n]*\n", t[:m.start()])[-1])
    return s[-1] if s else None
def del_juego(campo):   # ITEM_FLINTANDSTEEL_USE no existe: el nombre del campo parte en punto o raya baja
    sabidos = set(leer(rec/"registries.json")["minecraft:sound_event"]["entries"])
    hay = [s for s in sabidos if s.split(":")[1].replace(".", "_").upper() == campo]
    pref = [s for s in sabidos if s.split(":")[1].replace(".", "_").upper() in (f"ITEM_{campo}", f"BLOCK_{campo}", f"ENTITY_{campo}")]
    return (hay or pref or [None])[0]
def sonidos(t, ns):
    """{campo: id} de los sonidos (del juego o del mod) que nombra un código."""
    fuera = {}
    for c, f in re.findall(r"// Field ([\w/$]+)\.([A-Z0-9_]+):L(?:java/util/function/Supplier|net/minecraft/sounds/SoundEvent|net/minecraft/core/Holder\$Reference);", t):
        n = del_juego(f) if c.startswith("net/minecraft/") else cadena_antes(c, f)
        if n and (c.startswith("net/minecraft/") or re.search(r"sound", c, re.I)): fuera[f] = n if ":" in n else f"{ns}:{n}"
    return fuera
def etiqueta(c, campo, ns):
    n = cadena_antes(c, campo)
    for x in ([n] if n and ":" in n else [f"{ns}:{n}", f"c:{n}"] if n else []):
        a, b = x.split(":")
        if (raiz/f"data/{a}/tags/block/{b}.json").is_file(): return x
    raise Falta(f"etiqueta {campo}")
F = r"(?:ldc\w*\s+#\d+\s+// float (-?[\d.]+)f|(fconst_[012]))"
def numero(a, b): return float(a) if a else float(b[-1])
def fogon(i, b, e):
    ns = i.split(":")[0]; tb, te = texto(cadena(b)), texto(cadena(e))
    huecos = busca(r"(?s)^\s*0: bipush\s+(\d+)\s+2: ireturn", next((t for c in cadena(e) for (n, d), t in P[c]["metodos"].items() if d == "()I" and t and "bipush" in t), ""), lambda m: int(m[1]))
    nombre, t_sitios = next(((n, t) for c in cadena(e) for (n, d), t in P[c]["metodos"].items() if d == "(I)Lnet/minecraft/world/phys/Vec2;" and t), ("", ""))
    sitios = [(numero(a, b_), numero(c, d)) for a, b_, c, d in re.findall(rf"{F}\s*\n\s*\d+: {F}\s*\n\s*\d+: invokespecial\s+#\d+\s+// Method net/minecraft/world/phys/Vec2", t_sitios)]
    if len(sitios) != huecos: raise Falta("un sitio por hueco")
    dibuja = next((texto([k], r"submit.*") for k in P if f"{nombre}:(I)Lnet/minecraft/world/phys/Vec2;" in texto([k], r"submit.*")), "")
    alto = busca(r"double 0\.5d\s*\n\s*\d+: ldc2_w\s+#\d+\s+// double ([\d.]+)d", dibuja, lambda m: float(m[1]))
    escala = busca(rf"{F}\s*\n(?:.*\n){{2}}\s*\d+: invoke\w+\s+#\d+\s+// Method \S+\.scale:", dibuja, lambda m: numero(m[1], m[2]))
    caja = [float(x) for x in re.findall(r"// double ([\d.]+)d|dconst_([01])", texto(cadena(b), r"<clinit>.*")) for x in [x[0] or x[1]]]
    if len(caja) != 6: raise Falta("zona de la parrilla")
    pisa = next((t for c in cadena(b) for t in P[c]["metodos"].values() if t and "DamageSource;F)" in t), "")
    dano = busca(rf"{F}\s*\n\s*\d+: invokevirtual\s+#\d+\s+// Method \S+DamageSource;F\)", pisa, lambda m: numero(m[1], m[2]))
    tipo = busca(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/resources/ResourceKey;", pisa, lambda m: cadena_antes(m[1], m[2]))
    enfria = busca(r"iconst_(\d)\s*\n\s*\d+: isub", te, lambda m: int(m[1]))
    luz = 13
    for k in P:
        for trozo in re.split(r"putstatic[^\n]*\n", texto([k], r"<clinit>.*")):
            if re.search(rf"// String {re.escape(i.split(':')[1])}\s*$", trozo, re.M) and (m := re.search(r"bipush\s+(\d+)\s*\n\s*\d+: invokestatic\s+#\d+\s+// Method litBlockEmission", trozo)): luz = int(m[1])
    s = sonidos(tb, ns); con = lambda x, v: v if x in tb else ""
    pon = next((t for c in cadena(b) for (n, d), t in P[c]["metodos"].items() if t and "placeFood" in t), "")
    deja = next(((v, float(x)) for f, v in sonidos(pon, ns).items() for x in [busca(r"// float ([\d.]+)f", pon)]), ("", 1.0))
    ambiente = texto(cadena(b), r"animateTick.*"); crepita = next((v for f, v in sonidos(ambiente, ns).items()), "")
    return {"bloque": i, "huecos": huecos, "sitios": sitios, "alto": alto, "escala": escala, "parrilla": caja, "dano": dano, "tipo_dano": tipo if ":" in tipo else f"{ns}:{tipo}", "enfria": enfria, "luz": luz,
            "mechero": con("FlintAndSteelItem", s.get("FLINTANDSTEEL_USE", "")), "carga": con("FIRECHARGE_USE", s.get("FIRECHARGE_USE", "")),
            "pala": "SHOVEL_D" in tb, "cubo": "c:buckets/water" if "WATER_BUCKETS" in tb else "", "apaga": s.get("GENERIC_EXTINGUISH_FIRE", ""), "deja": deja, "crepita": crepita}

def calor(e, ns):
    """Las etiquetas de lo que da calor y de lo que lo pasa, del método que mira `lit` en las de debajo."""
    for c in cadena(e):
        for t in P[c]["metodos"].values():
            if t and "BlockStateProperties.LIT:" in t and ".below:" in t:
                campos = list(dict.fromkeys(re.findall(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", t)))
                if campos: return [etiqueta(*x, ns) for x in campos]
    return []

def sarten(i, b, e, idioma):
    ns, n = i.split(":"); tb, te = texto(cadena(b)), texto(cadena(e))
    tags = calor(e, ns)
    if not tags: raise Falta("qué da calor")
    formula = next((t for c in cadena(b) for (_, d), t in P[c]["metodos"].items() if d == "(II)I" and t and "Mth.clamp" in t), "")
    base, entre = busca(r"sipush\s+(\d+)[\s\S]*?bipush\s+(\d+)\s*\n\s*\d+: idiv", formula, lambda m: (int(m[1]), int(m[2])))
    parte = busca(r"// float ([\d.]+)f", formula, lambda m: float(m[1])); menos = busca(r"// double ([\d.]+)d", formula, lambda m: float(m[1]))
    por, minimo = busca(r"bipush\s+(\d+)\s*\n\s*\d+: imul[\s\S]*?bipush\s+(\d+)\s*\n\s*\d+: iload_0", formula, lambda m: (int(m[1]), int(m[2])))
    bandeja = next((etiqueta(c, f, ns) for c, f in re.findall(r"// Field ([\w/$]+)\.([A-Z0-9_]+):Lnet/minecraft/tags/TagKey;", tb)), "")
    meter = next((t for c in cadena(e) for (_, d), t in P[c]["metodos"].items() if t and "getMatchingRecipe" in t and ".matches:" in t), te)
    chisporrotea = next((v for v in sonidos(texto(cadena(b), r"animateTick.*"), ns).values()), "")
    enfria = busca(r"iconst_(\d)\s*\n\s*\d+: isub", te, lambda m: int(m[1]))
    # El objeto que va con el bloque: su clase es la de BlockItem que también mira las recetas de hoguera.
    clase = next((k for k in P if P[k]["madre"] == "net/minecraft/world/item/BlockItem" and "CAMPFIRE_COOKING" in texto([k]) and k.rsplit("/", 1)[-1].lower().startswith(n.replace("_", ""))), None)
    mano = None
    if clase:
        t = texto(cadena(clase)); todo_s = {}
        for k in P:
            if k.startswith(clase): todo_s |= sonidos(texto([k]), ns)
        golpe = [next((v for f, v in todo_s.items() if f.endswith(x)), "") for x in ("ATTACK_STRONG", "ATTACK_WEAK")]
        cerca = next((t_ for (_, d), t_ in P[clase]["metodos"].items() if t_ and "BlockPos.betweenClosed" in t_), "")
        mano = {"radio": 1 if "iconst_m1" in cerca else 0, "fuego": "isOnFire" in cerca, "agachado": "isShiftKeyDown" in texto([clase], r"place\(.*"), "golpe": golpe,
                "cocina": next((v for f, v in todo_s.items() if "SIZZLE" in f or "ADD_FOOD" in f), "")}
        if not cerca: mano = None
    piezas = atributos(clase, ns) if clase else None
    if piezas and mano:   # así el cliente se entera de que se usa y avisa al soltar; los tics los pone la pieza
        piezas["minecraft:consumable"] = {"consume_seconds": 3600.0, "animation": "none", "has_consume_particles": False, "sound": "minecraft:intentionally_empty"}
    return {"bloque": i, "calor": tags[0], "pasa": tags[1] if len(tags) > 1 else "", "bandeja": bandeja, "base": base, "entre": entre, "parte": parte, "menos": menos, "por": por, "minimo": minimo, "enfria": enfria,
            "anade": next((v for v in sonidos(meter, ns).values()), ""), "chisporrotea": chisporrotea, "mojada": idioma[0], "mano": mano, "aviso": idioma[1], "bajo_agua": idioma[2], "componentes": piezas}

def atributos(clase, ns):
    """Los números del objeto, a partir de su material de herramienta (el de la espada del juego) y `createAttributes`."""
    mat = re.search(r"// Field net/minecraft/world/item/ToolMaterial\.([A-Z]+):", texto([clase], r"<clinit>.*"))
    if not mat: return None
    nombre = {"WOOD": "wooden", "GOLD": "golden"}.get(mat[1], mat[1].lower())
    espada = leer(rec/"items.json").get(f"minecraft:{nombre}_sword")
    if not espada: return None
    para = next((m for k in P if k != clase for m in [re.search(rf"{F}\s*\n\s*\d+: {F}\s*\n\s*\d+: invokestatic\s+#\d+\s+// Method {re.escape(clase)}\.createAttributes:", texto([k]))] if m), None)
    if not para: return None
    dano, ritmo = numero(para[1], para[2]), numero(para[3], para[4]); extra = next(a["amount"] for a in espada["minecraft:attribute_modifiers"] if a["type"] == "minecraft:attack_damage") - 3
    crea = next((t for (n, _), t in P[clase]["metodos"].items() if n == "createAttributes"), "")
    mods = [dict(a, amount=round(v, 4)) for a, v in zip(espada["minecraft:attribute_modifiers"], (dano + extra, ritmo))]
    if m := re.search(r"Attributes\.ATTACK_KNOCKBACK[\s\S]*?dconst_(\d)", crea):
        mods.append({"type": "minecraft:attack_knockback", "amount": float(m[1]), "id": f"{ns}:base_attack_knockback", "operation": "add_value", "slot": "mainhand"})
    return {k: espada[k] for k in ("minecraft:max_damage", "minecraft:damage", "minecraft:enchantable", "minecraft:repairable") if k in espada} | {
        "minecraft:max_stack_size": 1, "minecraft:attribute_modifiers": mods,
        # si la clase ya gasta al pegar (`postHurtEnemy`, que pasa traduce.py), ponerlo aquí lo gastaría dos veces
        **({} if any(n == "postHurtEnemy" for n, _ in P[clase]["metodos"]) else {"minecraft:weapon": {"item_damage_per_attack": 1}}),
        "minecraft:tool": {"rules": [], "damage_per_block": 1, "can_destroy_blocks_in_creative": False}}

def de_entidad(c): return any(P[x]["madre"] == "net/minecraft/world/level/block/entity/BlockEntity" for x in cadena(c))

def estado(i, plantilla, mas, **propiedades):
    ns, n = i.split(":"); p = raiz/f"data/{ns}/sunrise/block/{n}.json"; d = leer(p)
    d["template"] = plantilla; d.setdefault("properties", {}).update(propiedades)
    for k, (tipo, defecto) in mas.items(): d.setdefault("state_properties", {})[k] = {"type": tipo}; d.setdefault("default_state", {})[k] = defecto
    p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")

def main():
    global P
    with zipfile.ZipFile(jar) as z:
        if not any(b"CAMPFIRE_COOKING" in z.read(n) for n in z.namelist() if n.endswith(".class")): return
    P = desmontar(jar); hay = {"fogon": [], "sarten": []}; fuera = {}
    for f in sorted(raiz.glob("data/*/sunrise/block/*.json")):
        b = altas.get(f.stem, {}).get("clase"); i = f"{f.parts[-4]}:{f.stem}"
        if b not in P: continue
        # La entidad del bloque: la que crea, o la que busca al tocarlo (hay quien la crea desde su registro).
        e = next((x for x in re.findall(r"(?:new|instanceof)\s+#\d+\s+// class ([\w/$]+)", texto(cadena(b), r"(newBlockEntity|useItemOn)\(.*")) if x in P and de_entidad(x)), None)
        if not e or "RecipeType.CAMPFIRE_COOKING:" not in texto(cadena(e)): continue
        sitios = any(d == "(I)Lnet/minecraft/world/phys/Vec2;" for c in cadena(e) for _, d in P[c]["metodos"])
        try:
            if sitios: hay["fogon"].append((b, e, fogon(i, b, e)))
            elif calor(e, i.split(":")[0]): hay["sarten"].append((b, e, sarten(i, b, e, idioma(*i.split(":")))))
        except Falta as x: fuera[i] = str(x)
    if not (hay["fogon"] or hay["sarten"]): return
    amb = salida/"ambientes.json"; hechos = leer(amb) if amb.is_file() else {}
    R = lambda x: json.dumps(x, ensure_ascii=False); L = lambda xs: "&[" + ", ".join(xs) + "]"
    (salida/"piezas").mkdir(exist_ok=True)
    def escribe(modulo, partes, cuantos, ganchos={}):
        (salida/f"piezas/{modulo}.json").write_text(json.dumps({"modulo": modulo, "nombre": modulo.title(), "cuenta": cuantos, "partes": "\n".join(partes), "ganchos": ganchos}, indent=1) + "\n", encoding="utf-8")
    partes = []
    for k, (b, e, x) in enumerate(hay["fogon"]):
        hechos.pop(b, None)   # el humo, la llama y el ruido los pone la pieza, solo encendido
        estado(x["bloque"], "minecraft:white_glazed_terracotta", {"lit": ("boolean", "false")}, push_reaction="IMMOVEABLE", dynamic_light=True, light=0)
        caja = x["parrilla"]
        partes += [f"        static FOGON{k}: fogon::Fogon = fogon::Fogon {{ bloque: {R(x['bloque'])}, sitios: {L(f'[{a}, {c}]' for a, c in x['sitios'])}, alto: {x['alto']}, escala: {x['escala']}, "
                   f"parrilla: [{', '.join(str(v / 16) for v in caja)}], dano: {x['dano']}, tipo_dano: {R(x['tipo_dano'])}, enfria: {x['enfria']}, luz: {x['luz']}, mechero: {R(x['mechero'])}, carga: {R(x['carga'])}, "
                   f"pala: {str(x['pala']).lower()}, cubo: {R(x['cubo'])}, apaga: {R(x['apaga'])}, deja: ({R(x['deja'][0])}, {x['deja'][1]}), crepita: {R(x['crepita'])} }};",
                   f"        fogon::registrar(r, &FOGON{k});"]
    if partes: escribe("fogon", partes, len(hay["fogon"]))
    partes, atrib = [], []
    for *_, x in hay["sarten"]: dibujo_llano(*x["bloque"].split(":"))
    for k, (b, e, x) in enumerate(hay["sarten"]):
        particulas = hechos.pop(b, [0, 0, []])[2]
        m = x["mano"]
        mano = f"Some(sarten::Mano {{ radio: {m['radio']}, fuego: {str(m['fuego']).lower()}, agachado: {str(m['agachado']).lower()}, golpe: [{R(m['golpe'][0])}, {R(m['golpe'][1])}], cocina: {R(m['cocina'])} }})" if m else "None"
        partes += [f"        static SARTEN{k}: sarten::Sarten = sarten::Sarten {{ bloque: {R(x['bloque'])}, calor: {R(x['calor'])}, pasa: {R(x['pasa'])}, bandeja: {R(x['bandeja'])}, tiempo: ({x['base']}, {x['entre']}, {x['parte']}, {x['menos']}, {x['por']}, {x['minimo']}), "
                   f"enfria: {x['enfria']}, anade: {R(x['anade'])}, chisporrotea: {R(x['chisporrotea'])}, particulas: {L(map(R, particulas))}, mojada: {R(x['mojada'])}, aviso: {R(x['aviso'])}, bajo_agua: {R(x['bajo_agua'])}, mano: {mano} }};",
                   f"        sarten::registrar(r, &SARTEN{k});"]
        if x["componentes"]: atrib.append(f"sarten::numeros(event, {R(x['bloque'])}, {R(json.dumps(x['componentes']))});")
    if partes:
        ganchos = {"living_entity_use_item_finish": "sarten::acaba(host, event);"} if any(x["mano"] for *_, x in hay["sarten"]) else {}
        if atrib: ganchos["modify_default_components"] = "\n        ".join(atrib)
        escribe("sarten", partes, len(hay["sarten"]), ganchos)
    if amb.is_file(): amb.write_text(json.dumps(hechos), encoding="utf-8")
    leido = {k: [x for *_, x in v] for k, v in hay.items()}
    (salida/"fogones.json").write_text(json.dumps(leido | {"fuera": fuera, "clases": {x["bloque"]: [b, e] for v in hay.values() for b, e, x in v}}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"fogones: {[x['bloque'] for x in leido['fogon']]}, sartenes: {[x['bloque'] for x in leido['sarten']]}" + (f"; fuera: {fuera}" if fuera else ""))

def dibujo_llano(ns, n):
    """El modelo del objeto con tipos propios del mod no carga: se queda el normal (sin la animación de cocinar)."""
    p = raiz/f"assets/{ns}/items/{n}.json"
    if not p.is_file(): return
    propio = lambda v: isinstance(v, str) and ":" in v and not v.startswith("minecraft:")
    def llano(m):
        if not isinstance(m, dict): return m
        if m.get("type", "").endswith("condition") and propio(m.get("property")): return llano(m["on_false"])
        if propio(m.get("type")) and isinstance(m.get("model"), str): return {"type": "minecraft:model", "model": m["model"]}
        return {k: llano(v) if isinstance(v, dict) else v for k, v in m.items()}
    d = leer(p)
    if (x := llano(d["model"])) != d["model"]: p.write_text(json.dumps(d | {"model": x}, indent=1) + "\n", encoding="utf-8")

def idioma(ns, n):
    p = raiz/f"assets/{ns}/lang/en_us.json"; k = leer(p) if p.is_file() else {}
    return [x if x in k else "" for x in (f"block.{ns}.{n}.underwater", f"item.{ns}.{n}.how_to_cook", f"item.{ns}.{n}.underwater")]

main()
