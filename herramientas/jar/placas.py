#!/usr/bin/env python3
"""placas.py SALIDA MOD.jar RECURSOS: lo que se sabe de un mod leyendo en papel (registro.py) cómo da de alta sus cosas:
- placas de presión que eligen a quién hacen caso → `comportamientos/placa.rs`;
- hornos con su propia velocidad → `comportamientos/horno.rs`;
- líneas de ayuda fijas de los objetos, si el mod las pone con su propia interfaz → `comportamientos/pista.rs`;
- botín de Minecraft al que el mod añade cosas (Fabric `LootTableEvents.MODIFY`), sea una tabla suya o montado por
  código (`botin.py`) → `data/*/loot_modifiers`.
Después de objetos.py y antes de codigo.py. Lo que no se entiende entero se queda fuera, y lo dice informe.py."""
import json, pathlib, re, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from botin import NoSe, es_botin, grupo, monta
from papel import Cosa, Obj, tipos
from registro import FALLOS, Registro, con_librerias

out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); carry = out/"carry"
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig")); R_ = lambda x: json.dumps(x, ensure_ascii=False)
def fichero(que, i): ns, n = i.split(":"); return carry/f"data/{ns}/sunrise/{que}/{n}.json"
def pon(modulo, nombre, partes, cuenta=None, **ganchos):
    (out/"piezas").mkdir(exist_ok=True)
    (out/f"piezas/{modulo}.json").write_text(json.dumps({"modulo": modulo, "nombre": nombre, "cuenta": cuenta or len(partes), "partes": "\n".join(partes), "ganchos": ganchos}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{nombre}:", cuenta or len(partes))

class Lee(Registro):   # además, apunta lo que se le da a quien escucha
    oye = None; claves = {}   # las claves de las tablas de botín: como en el juego, una sola por id (se comparan con `==`)
    def llama(s, c, nombre, desc, yo, args, hondo=0):   # `config.define("x", valor)`: lo que trae de serie
        if nombre in ("define", "defineInRange") and desc.startswith("(Ljava/lang/String;") and len(args) >= 2: return Cosa("de_serie", (args[1],))
        return super().llama(c, nombre, desc, yo, args, hondo)
    def clave(s, i): return s.claves.setdefault(i, Cosa("clave", (Cosa("id", (i,)),)))
    def contesta(s, p, k, n, d, yo, a):
        if yo is ESCUCHA:
            if n in ("accept", "add", "pool", "withPool"): s.oye.append(a[-1])
            elif "LootTable" in k: s.oye.append(Cosa("botin.no se sabe: " + n))
            return ESCUCHA if d.endswith(";") else None
        if isinstance(yo, Cosa) and yo.que == "de_serie" and n in ("get", "getAsBoolean", "getAsInt", "getAsDouble"): return yo.args[0]
        if k.endswith("/ResourceKey") and n == "create" and len(a) == 2 and isinstance(a[0], Cosa) and a[0].que.endswith(".LOOT_TABLE") and (i := s.nombre(a[1])): return s.clave(i)
        if n in ("withStyle", "formatted") and a and isinstance(a[0], Cosa): return Cosa("estilo", (yo, a[0].que.rsplit(".", 1)[-1]))
        if n == "format" and k == "java/lang/String" and isinstance(a[0], str) and isinstance(a[1], list):
            try: return a[0] % tuple(a[1])
            except (TypeError, ValueError): return NotImplemented
        if n in ("getNamespace", "getPath") and (i := s.nombre(yo)): return i.partition(":")[2 * (n == "getPath")]
        if yo is None and k.endswith("LootTableSource") or n == "isBuiltin": return 1   # las tablas del juego, sin cambiar por nadie
        if n == "getOrThrow" and a and s.nombre(a[-1]): return a[-1]   # buscar una clave en un registro: vale la clave
        if es_botin(k): return monta(k, n, d, yo, a)
        return super().contesta(p, k, n, d, yo, a)
ESCUCHA = Cosa("escucha")
P, B, propias = con_librerias(jar); L = Lee(P, B); altas = L.todo(propias)
mios = {i: o for i, o in altas.items() if isinstance(o, Obj) and o.clase in P}
def oido(f, *x):
    L.oye, L.pasos = [], 0
    try: f(*x)
    except FALLOS: return None   # no se ha podido leer: lo dirá informe.py
    return L.oye

# --- Placas de presión ---
placas, ruido = [], {b["fields"]["type"]["name"]: b["fields"]["type"] for b in leer(rec/"block-behaviours.json")["blocks"] if "PressurePlateBlock" in " ".join(b["class"])}
for i, o in mios.items():
    f = fichero("block", i)
    if not L.es(o.clase, "BasePressurePlateBlock") and not L.es(o.clase, "WeightedPressurePlateBlock") and not L.es(o.clase, "PressurePlateBlock") or not f.is_file(): continue
    d = leer(f); p = d.get("state_properties", {}).get("power")
    quien = next((x.args[0] for x in o.campos.values() if isinstance(x, Obj) and x.args and re.fullmatch(r"(EVERYTHING|LIVING|MOBS|PLAYERS)(_WEIGHTED)?", str(x.args[0]))), None)
    tipo = next((x.que.rsplit(".", 1)[-1].lower() for x in o.args if isinstance(x, Cosa) and "BlockSetType." in x.que), None)
    enteros = [x for x in o.args if isinstance(x, int)]; tics = next((x for k, x in o.campos.items() if isinstance(x, int) and re.search("time|tick|press", k, re.I)), 10 if quien and "WEIGHTED" in quien else 20)
    if not (p and quien and tipo in ruido and (enteros or "WEIGHTED" not in quien)): continue
    d["collision_shapes"] = {"default": []}; f.write_text(json.dumps(d, indent=1) + "\n")
    q = {"EVERYTHING": "Todo", "LIVING": "Vivos", "MOBS": "Criaturas", "PLAYERS": "Jugadores"}[quien.split("_")[0]]
    placas.append(f"        let bloque = r.block_key({R_(i)});\n        r.block_part(bloque, placa::Pieza(std::sync::Arc::new(placa::Placa {{ bloque, quien: placa::Quien::{q}, tope: {f'Some({enteros[0]})' if 'WEIGHTED' in quien else 'None'}, tics: {tics}, "
                  f"pisada: {R_(ruido[tipo]['pressurePlateClickOn'])}, suelta: {R_(ruido[tipo]['pressurePlateClickOff'])} }})));")
if placas: pon("placa", "Placa", placas, server_tick="placa::tic(host);")

# --- Hornos con velocidad propia: un número en el bloque, y algo del mod que divide el tiempo por él ---
hornos = []
for i, o in mios.items():
    if not L.es(o.clase, "AbstractFurnaceBlock") or not (f := fichero("block", i)).is_file() or leer(f).get("template") != "minecraft:furnace": continue
    veces = [(k, x) for k, x in o.campos.items() if isinstance(x, float) and x > 0]
    divide = len(veces) == 1 and any(re.search(r"\n\s+\d+: [df]div", t) and re.search(re.escape(veces[0][0]), t, re.I) for c in propias for t in P[c]["metodos"].values() if t)
    hornos.append(f"(r.block_key({R_(i)}), {round(veces[0][1], 4) if divide else 1.0!r})")
if hornos:
    llama = "if let Some(h) = HORNOS.get() {{ horno::ajusta(host, h, event.pos); }}".replace("{{", "{").replace("}}", "}").replace("HORNOS", "horno::HORNOS")
    pon("horno", "Horno", [f"        let _ = horno::TIPO.set(r.block_entity_type_key(\"minecraft:furnace\"));\n        let _ = horno::HORNOS.set(vec![{', '.join(hornos)}]);"], len(hornos), furnace_start_smelt=llama, furnace_burn=llama, block_entity_type_add_blocks="horno::son_hornos(event);")

# --- Ayuda fija al señalar el objeto, con una interfaz propia del mod que recibe cada línea ---
textos = {k for p in carry.glob("assets/*/lang/en_us.json") for k in leer(p)}; COLOR = ("BLACK DARK_BLUE DARK_GREEN DARK_AQUA DARK_RED DARK_PURPLE GOLD GRAY DARK_GRAY BLUE GREEN AQUA RED LIGHT_PURPLE YELLOW WHITE").split()
def linea(x):
    color = None
    while isinstance(x, Cosa) and x.que == "estilo": color, x = color or (x.args[1] if x.args[1] in COLOR else None), x.args[0]
    if not isinstance(x, Cosa) or not x.que.endswith((".translatable", ".literal")) or not isinstance(x.args[0], str): return None
    if x.que.endswith(".literal"): t = f"mod_api::Text::literal({R_(x.args[0])})"
    else:
        a = x.args[1] if len(x.args) > 1 else []
        if x.args[0] not in textos or not all(isinstance(y, (str, int)) for y in a): return None   # sin traducción saldría la clave en crudo
        t = f"mod_api::Text::translate({R_(x.args[0])}, vec![{', '.join(f'mod_api::Text::literal({R_(str(y))})' for y in a)}])"
    return f"pista::de_color({t}, {R_(color.lower())})" if color else t
pistas, mudas = [], []
for i, o in mios.items():
    c, m = o.clase, None
    while c in P and not m:
        m = next(((n, d) for (n, d), t in P[c]["metodos"].items() if t and (x := re.fullmatch(r"\(Lnet/minecraft/world/item/ItemStack;L([\w/$]+);\)V", d)) and x[1] in P and ("accept", "(Lnet/minecraft/network/chat/Component;)V") in P[x[1]]["metodos"]), None)
        c = P[c]["madre"]
    if not m or not (fichero("item", i).is_file() or fichero("block", i).is_file()): continue
    oidas = oido(L.llama, o.clase, *m, o, (Cosa("pila"), ESCUCHA))
    ls = [linea(x) for x in oidas or []]
    if oidas is None or None in ls: mudas.append(i)
    if ls := [x for x in ls if x]: pistas.append(f"        let cual = r.item_key({R_(i)});\n        r.item_part(cual, pista::Pista(vec![{', '.join(ls)}]));")
if pistas: pon("pista", "Pista", pistas)

# --- Cofres: se le enseña cada tabla de Minecraft a la función del mod, y se mira qué le añade ---
def id_objeto(x):
    if isinstance(x, Cosa) and (m := re.fullmatch(r"net/minecraft/world/(?:item/Items|level/block/Blocks)\.(\w+)", x.que)): return "minecraft:" + m[1].lower()
    return next((i for i, o in altas.items() if o is x and x is not None), None)
c_mod, hechas = json.loads((out/"check.json").read_text()).get("id") if (out/"check.json").is_file() else None, set()
cofres, raros = 0, []
juego = rec/"data/minecraft/loot_table"; tablas = {"minecraft:" + p.relative_to(juego).with_suffix("").as_posix(): p for p in sorted(juego.rglob("*.json"))}
for p in sorted(carry.glob("data/*/loot_table/**/*.json")):   # y las del mod, a las que también añade cosas
    q = p.relative_to(carry/"data"); i = f"{q.parts[0]}:{pathlib.Path(*q.parts[2:]).with_suffix('').as_posix()}"
    if q.parts[0] != "minecraft" and "/anadido/" not in i: tablas[i] = p
for i in tablas:   # `BuiltInLootTables.X` es la misma clave que la de la tabla
    if i.startswith("minecraft:chests/"): L.fijos[("net/minecraft/world/level/storage/loot/BuiltInLootTables", i.rsplit("/", 1)[1].upper())] = L.clave(i)
escuchan = [(c, n, d, t) for c in propias for (n, d), t in P[c]["metodos"].items() if t and d.endswith(")V") and "LootTable$Builder;" in d and "ResourceKey;" in d]
for c, n, d, _ in escuchan:
    # Las que otra de ellas llama ya se recorren desde ella.
    if any(re.search(rf"// Method (?:{re.escape(c) + '.' if c2 != c else ''}){re.escape(n)}:{re.escape(d)}", t) for c2, n2, d2, t in escuchan if (c2, n2, d2) != (c, n, d)): continue
    for i, p in tablas.items():
            a = [L.clave(i) if "ResourceKey" in x else ESCUCHA if "LootTable$Builder" in x else Cosa(x) for x in tipos(d)]
            oidas = oido(L.llama, c, n, d, None, tuple(a))
            if oidas is None: raros.append(i)
            suyas, nuevos = [], []
            for g in oidas or []:
                try: x = grupo(g, id_objeto, L.nombre)
                except NoSe as e: raros.append(i); print(f"botín de {i}: no se sabe leer {e}"); continue
                e = x["entries"][0]   # si solo manda a una tabla del mod, vale esa
                if x == {"rolls": 1, "entries": [{"type": "minecraft:loot_table", "value": e.get("value")}]}: suyas.append(e["value"])
                else: nuevos.append(x)
            ns = c_mod or next(iter(mios), "mod:").split(":")[0]; corto = i.split(":")[1] if i.startswith("minecraft:") else i.replace(":", "_", 1)
            if nuevos:   # lo que monta por código pasa a una tabla propia, con el mismo contenido
                k = f"{ns}:anadido/{corto}"; q = carry/f"data/{k.replace(':', '/loot_table/', 1)}.json"; q.parent.mkdir(parents=True, exist_ok=True)
                antes = leer(q)["pools"] if k in hechas else []; hechas.add(k); suyas.append(k)
                q.write_text(json.dumps({"type": leer(p).get("type", "minecraft:chest"), "pools": antes + nuevos}, indent=1) + "\n")
            for v, k in enumerate(dict.fromkeys(suyas)):
                if not (carry/f"data/{k.replace(':', '/loot_table/', 1)}.json").is_file() and not k.startswith("minecraft:"): raros.append(i); continue
                q = carry/f"data/{ns}/loot_modifiers/{corto}{f'_{v + 1}' if v else ''}.json"; q.parent.mkdir(parents=True, exist_ok=True); cofres += 1
                q.write_text(json.dumps({"type": "neoforge:add_table", "table": k, "condition": {"type": "neoforge:loot_table_id", "loot_table_id": i}}, indent=1) + "\n")
raros = sorted(set(raros))
if cofres or raros: print("cofres con cosas del mod:", cofres, *(["sin saber:", raros] if raros else []))
(out/"leido.json").write_text(json.dumps({"placas": len(placas), "hornos": len(hornos), "pistas": len(pistas), "pistas_sin_texto": mudas, "cofres": cofres, "cofres_raros": raros, "clases": {i: o.clase for i, o in mios.items()}}) + "\n")
