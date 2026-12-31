"""datos_antiguos.py: los datos de un mod de 1.20.x pasan al formato de 26.3 (lo usa antiguo.py).

`al_dia({ruta: bytes})` devuelve los ficheros ya cambiados y las notas de lo que se quedó fuera. Lo que no se sabe decir en
26.3 se quita entero (la receta o la tabla), nunca a medias."""
import json, re, struct, zlib

CARPETAS = {"loot_tables": "loot_table", "recipes": "recipe", "advancements": "advancement", "structures": "structure", "predicates": "predicate",
            "item_modifiers": "item_modifier", "functions": "function"}
ETIQUETAS = {"items": "item", "blocks": "block", "entity_types": "entity_type", "fluids": "fluid", "game_events": "game_event", "functions": "function"}
ENCANTOS = {"minecraft:sweeping": "minecraft:sweeping_edge"}

# Etiquetas «c:» que en 1.20 solían poner otros mods y que el juego de ahora puede llenar solo.
COMUNES = {"eggs": ["#minecraft:eggs"], "milk": ["minecraft:milk_bucket"]}
class Fuera(Exception): pass
def ruta(n):
    p = n.split("/")
    if p[0] != "data" or len(p) < 4: return n
    if p[2] == "tags" and p[3] in ETIQUETAS: p[3] = ETIQUETAS[p[3]]
    elif p[2] in CARPETAS: p[2] = CARPETAS[p[2]]
    elif p[2] == "worldgen" and p[3] == "configured_feature": p[3] = "feature"
    return "/".join(p)

def ingrediente(x):
    if isinstance(x, list): return [ingrediente(y) for y in x]
    if isinstance(x, str): return x
    if set(x) == {"item"}: return x["item"]
    if set(x) == {"tag"}: return "#" + x["tag"]
    raise Fuera(f"un ingrediente «{', '.join(x)}»")
def receta(d):
    t = d.get("type", "").removeprefix("minecraft:")
    if ":" in t: return d   # la receta de otro mod: la lee quien la entienda
    if t not in ("crafting_shaped", "crafting_shapeless", "smelting", "smoking", "blasting", "campfire_cooking", "stonecutting", "smithing_transform", "smithing_trim"):
        raise Fuera(f"receta {t}")
    if "key" in d: d["key"] = {k: ingrediente(v) for k, v in d["key"].items()}
    if "ingredients" in d: d["ingredients"] = [ingrediente(v) for v in d["ingredients"]]
    for k in ("ingredient", "base", "addition", "template"):
        if k in d: d[k] = ingrediente(d[k])
    if (r := d.get("result")) is not None:
        if isinstance(r, str): r = {"id": r}
        if "item" in r: r = {"id": r.pop("item"), **r}
        if set(r) - {"id", "count"}: raise Fuera("un resultado con datos")
        if "count" in d: r["count"] = d.pop("count")
        d["result"] = r
    return d

def objeto(p):
    """Un predicado de objeto de 1.20 (`match_tool`, equipo)."""
    if set(p) - {"items", "tag", "enchantments", "count", "durability"}: raise Fuera(f"un predicado de objeto «{', '.join(p)}»")
    r = {k: p[k] for k in ("items", "count", "durability") if k in p}
    if "tag" in p: r["items"] = "#" + p["tag"]
    if "durability" in r: raise Fuera("un predicado de desgaste")
    if "enchantments" in p:
        r["predicates"] = {"minecraft:enchantments": [({"enchantments": ENCANTOS.get(e["enchantment"], e["enchantment"])} if "enchantment" in e else {})
                                                      | ({"levels": e["levels"]} if "levels" in e else {}) for e in p["enchantments"]]}
    return r
def entidad(p):
    r = {}
    for k, v in p.items():
        if k == "type": r["minecraft:entity_type"] = v
        elif k == "flags": r["minecraft:flags"] = v
        elif k == "equipment": r["minecraft:equipment"] = {s: objeto(o) for s, o in v.items()}
        elif k == "type_specific" and v.get("type", "").endswith("fishing_hook"): r["minecraft:type_specific/fishing_hook"] = {a: b for a, b in v.items() if a != "type"}
        else: raise Fuera(f"un predicado de criatura «{k}»")
    return r
def condicion(c):
    t = c["condition"].removeprefix("minecraft:"); r = {k: v for k, v in c.items() if k != "condition"}
    if t in ("alternative", "any_of", "all_of"): t = "any_of" if t == "alternative" else t; r["terms"] = [condicion(x) for x in r["terms"]]
    elif t == "inverted": r["term"] = condicion(r["term"])
    elif t == "match_tool": r["predicate"] = objeto(r["predicate"])
    elif t == "entity_properties": r["predicate"] = entidad(r["predicate"])
    elif t == "random_chance_with_looting":
        t = "random_chance_with_enchanted_bonus"
        r = {"enchantment": "minecraft:looting", "unenchanted_chance": r["chance"],
             "enchanted_chance": {"type": "minecraft:linear", "base": round(r["chance"] + r["looting_multiplier"], 6), "per_level_above_first": r["looting_multiplier"]}}
    elif t not in ("random_chance", "survives_explosion", "killed_by_player", "block_state_property", "table_bonus", "weather_check", "location_check", "damage_source_properties"):
        raise Fuera(f"la condición {t}")
    return {"type": "minecraft:" + t, **r}
def condiciones(l):
    l = [condicion(c) for c in l]
    return l[0] if len(l) == 1 else {"type": "minecraft:all_of", "terms": l}
def funcion(f):
    t = f["function"].removeprefix("minecraft:"); r = {k: v for k, v in f.items() if k not in ("function", "conditions")}
    if t == "looting_enchant": t = "enchanted_count_increase"; r["enchantment"] = "minecraft:looting"
    elif t == "enchant_with_levels": r = {"levels": r["levels"], "options": "#minecraft:on_random_loot"} if r.pop("treasure", False) else {"levels": r["levels"], "options": "#minecraft:in_enchanting_table"}
    elif t not in ("set_count", "furnace_smelt", "set_damage", "set_stew_effect", "apply_bonus", "explosion_decay", "enchant_randomly", "limit_count", "set_potion", "copy_state"):
        raise Fuera(f"la función de botín {t}")
    if "conditions" in f: r["condition"] = condiciones(f["conditions"])
    return {"type": "minecraft:" + t, **r}
def trozo(x):
    """Un reparto o una entrada de botín: `conditions`→`condition`, `functions`→`modifier`."""
    r = {k: v for k, v in x.items() if k not in ("conditions", "functions")}
    if x.get("conditions"): r["condition"] = condiciones(x["conditions"])
    if x.get("functions"): r["modifier"] = [funcion(f) for f in x["functions"]]
    for k in ("entries", "children", "pools"):
        if k in r: r[k] = [trozo(y) for y in r[k]]
    if r.get("type") == "minecraft:loot_table" and "name" in r: r["value"] = r.pop("name")
    return r

def estado(e):
    if "Name" not in e: return e
    return {"id": e["Name"], "properties": e["Properties"]} if e.get("Properties") else e["Name"]
def colocacion(p):
    if p["type"].removeprefix("minecraft:") in ("block_predicate_filter", "rarity_filter", "in_square", "heightmap", "biome", "count", "height_range", "surface_water_depth_filter"): return p
    raise Fuera(f"la colocación {p['type']}")
def rasgo(d):
    """Un `configured_feature` de 1.20 → un `feature` de 26.3."""
    t = d["type"].removeprefix("minecraft:"); c = d.get("config", {})
    if t == "simple_block" and c["to_place"]["type"].removeprefix("minecraft:") == "simple_state_provider":
        return {"type": "minecraft:simple_block", "to_place": estado(c["to_place"]["state"])}
    if t in ("random_patch", "flower"):
        dentro = c["feature"]; lado = lambda n: {"type": "minecraft:trapezoid", "min": -n, "max": n, "plateau": 0}
        if isinstance(dentro, str): raise Fuera("un parche que nombra otro rasgo")
        pasos = [{"type": "minecraft:count", "count": c.get("tries", 128)},
                 {"type": "minecraft:offset", "x": lado(c.get("xz_spread", 7)), "y": lado(c.get("y_spread", 3)), "z": lado(c.get("xz_spread", 7))}]
        return {"type": "minecraft:simple_random_selector",
                "features": [{"feature": rasgo(dentro["feature"]), "placement": pasos + [colocacion(p) for p in dentro["placement"]]}]}
    raise Fuera(f"el rasgo {t}")

def al_dia(ficheros):
    sale, notas = {}, []
    for n, d in ficheros.items():
        nuevo = ruta(n)
        m = re.match(r"data/[^/]+/(recipe|loot_table|worldgen/feature|worldgen/placed_feature|tags)/.*\.json$", nuevo)
        if m and nuevo != n:
            try:
                j = json.loads(d.decode("utf-8-sig"), strict=False)
                if m[1] == "recipe": j = receta(j)
                elif m[1] == "loot_table": j = trozo(j)
                elif m[1] == "worldgen/feature": j = rasgo(j)
                d = json.dumps(j, ensure_ascii=False, indent=1).encode()
            except Fuera as e: notas.append(f"{n}: fuera, {e}"); continue
            except (KeyError, TypeError, ValueError, AttributeError) as e: notas.append(f"{n}: fuera, no se entiende ({type(e).__name__} {e})"); continue
        sale[nuevo] = d
    # 26.3 quiere la definición de cada objeto en `assets/NS/items`; en 1.20 bastaba su modelo. Las variantes (`overrides`) no son objetos.
    modelos = {}
    for n, d in ficheros.items():
        if m := re.match(r"assets/([^/]+)/models/item/([^/]+)\.json$", n):
            try: modelos[(m[1], m[2])] = json.loads(d.decode("utf-8-sig"), strict=False)
            except ValueError: pass
    variantes = {o.get("model") for j in modelos.values() for o in j.get("overrides", [])}
    for (ns, x), j in modelos.items():
        p = f"assets/{ns}/items/{x}.json"
        if p in sale or f"{ns}:item/{x}" in variantes or j.get("parent", "").endswith("builtin/entity"): continue
        sale[p] = json.dumps({"model": {"type": "minecraft:model", "model": f"{ns}:item/{x}"}}).encode()
    usadas = {m for n, d in sale.items() if "/recipe/" in n for m in re.findall(rb'"#c:([a-z_/]+)"', d)}
    for t in sorted(u.decode() for u in usadas):
        p = f"data/c/tags/item/{t}.json"
        if t in COMUNES and p not in sale: sale[p] = json.dumps({"replace": False, "values": COMUNES[t]}).encode()
    # Una etiqueta que nadie llena (la ponía otro mod) cierra el juego al cargar la receta: esa receta se quita entera.
    hay = {f"{m[1]}:{m[2]}" for n in sale if (m := re.match(r"data/([^/]+)/tags/item/(.+)\.json$", n))}
    for n in [n for n in sale if re.match(r"data/[^/]+/recipe/.*\.json$", n)]:
        try: j = json.loads(sale[n].decode("utf-8-sig"), strict=False)
        except ValueError: continue
        if ":" in j.get("type", "").removeprefix("minecraft:"): continue   # la de otro mod no la lee el juego
        sin = sorted(t for t in set(re.findall(r'"#([a-z0-9_.-]+:[a-z0-9_./-]+)"', json.dumps(j))) if not t.startswith("minecraft:") and t not in hay)
        if sin: del sale[n]; notas.append(f"receta {n.rsplit('/', 1)[-1][:-5]}: fuera, usa etiquetas que no trae ({', '.join(sin)})")
    return sale, notas

def png(filas):
    """Un PNG RGBA de filas de píxeles (r, g, b, a)."""
    crudo = b"".join(b"\0" + bytes(c for p in f for c in p) for f in filas)
    trozo = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    return b"\x89PNG\r\n\x1a\n" + trozo(b"IHDR", struct.pack(">IIBBBBB", len(filas[0]), len(filas), 8, 6, 0, 0, 0)) + trozo(b"IDAT", zlib.compress(crudo)) + trozo(b"IEND", b"")

MEDIOS = (2, 3, 4, 5, 5, 6, 6, 6, 6, 5, 4, 2)   # medio ancho de cada fila del huevo
def huevo(fondo, manchas):
    """Un huevo generador dibujado aquí con los dos colores que da el código (26.3 ya no tiñe uno común)."""
    def punto(x, y):
        m = MEDIOS[y - 2] if 2 <= y < 14 else 0
        if not 8 - m <= x < 8 + m: return (0, 0, 0, 0)
        c = manchas if (x * 7 + y * 3) % 11 < 3 or (x * 3 + y * 5) % 13 == 0 else fondo
        luz = 0.65 if x in (8 - m, 7 + m) or y in (2, 13) else 1.15 if x < 7 and y < 7 else 1.0
        return (*(min(255, int((c >> s & 255) * luz)) for s in (16, 8, 0)), 255)
    return png([[punto(x, y) for x in range(16)] for y in range(16)])

def huevos(ficheros, codigo):
    """Los modelos `template_spawn_egg` de 1.20: su dibujo sale de los colores de `new SpawnEggItem(tipo, color, color, …)`.
    `codigo`: lo que dice `javap -c` de las clases que crean huevos."""
    colores, nombre, numeros = {}, None, []
    for l in codigo.splitlines():
        if m := re.search(r"// String ([a-z0-9_]+_spawn_egg)$", l): nombre, numeros = m[1], []
        elif m := re.search(r"// int (-?\d+)$|[sb]ipush\s+(-?\d+)$|iconst_(\d)$", l): numeros.append(int(next(g for g in m.groups() if g)))
        elif nombre and 'SpawnEggItem."<init>"' in l and len(numeros) >= 2: colores[nombre] = numeros[-2:]; nombre = None
    for n in [n for n in ficheros if re.match(r"assets/[^/]+/models/item/[^/]+_spawn_egg\.json$", n)]:
        ns, x = n.split("/")[1], n.rsplit("/", 1)[-1][:-5]
        if x not in colores or b"template_spawn_egg" not in ficheros[n]: continue
        ficheros[f"assets/{ns}/textures/item/{x}.png"] = huevo(*colores[x])
        ficheros[n] = json.dumps({"parent": "minecraft:item/generated", "textures": {"layer0": f"{ns}:item/{x}"}}).encode()
