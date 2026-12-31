"""plantas.py: lo que traduce.py necesita para las plantas (cultivos, matas, colonias) de cualquier mod:
- por dónde entra el juego (crecer, abono, dónde aguanta, cosechar) y qué hace cada función de Minecraft que el mod hereda;
- nombres `BlockItemId(bloque, objeto)`: qué bloque pone cada semilla;
- la forma de su bloque cuando la plantilla `wheat` (edad 0 a 7, con tierra de cultivo) no le vale."""
import json, re
from papel import Cosa, Obj

DIRECCION = ("UP", "DOWN", "NORTH", "SOUTH", "EAST", "WEST")
PASO = {"UP": (0, 1, 0), "DOWN": (0, -1, 0), "NORTH": (0, 0, -1), "SOUTH": (0, 0, 1), "EAST": (1, 0, 0), "WEST": (-1, 0, 0)}
PLANTA = ("CropBlock", "VegetationBlock", "BushBlock")
def es_planta(T, c): return any(T.es(c, b) for b in PLANTA)
def cultivo(T, c): return T.es(c, "CropBlock")

# --- nombres: `ldc "bloque"; [ldc "objeto";] invokestatic ...BlockItemId; putstatic`, y los campos que salen de ellos ---
def pares(P):
    fuera = {}
    for vuelta in (0, 1):
        for c in P:
            for t in P[c]["metodos"].values():
                textos, ref = [], None
                for l in (t or "").split("\n"):
                    if x := re.search(r"// String ([a-z0-9_/]+)$", l): textos.append(x[1])
                    elif x := re.search(r"getstatic\s.*// Field (?:(\S+)\.)?(\w+):", l): ref = ref or fuera.get((x[1] or c, x[2]))
                    elif re.search(r"invoke\w+ .*\)Lnet/minecraft/(?:references/BlockItemId|resources/ResourceKey);", l) and textos: ref = tuple(textos[-2:]) if "BlockItemId" in l and len(textos) > 1 else (textos[-1],) * 2
                    elif x := re.search(r"putstatic\s.*// Field (?:(\S+)\.)?(\w+):", l):
                        if ref: fuera[(x[1] or c, x[2])] = ref
                        textos, ref = [], None
    return fuera

def semillas(raiz, ns_de, par):
    """Los objetos que ponen un bloque de otro nombre (`cabbage_seeds` → `cabbages`)."""
    hechas = []
    for bloque, objeto in sorted(set(par.values())):
        ns = ns_de(objeto, "item")
        if bloque == objeto or not ns or ns_de(bloque, "block") != ns: continue
        f, g = raiz/f"data/{ns}/sunrise/item/{objeto}.json", raiz/f"data/{ns}/sunrise/block/{bloque}.json"
        d, b = json.loads(f.read_text()), json.loads(g.read_text())
        d["block"] = f"{ns}:{bloque}"; b["item"] = False; b["block_item"] = f"{ns}:{objeto}"
        f.write_text(json.dumps(d, indent=1) + "\n"); g.write_text(json.dumps(b, indent=1) + "\n"); hechas.append(f"{ns}:{objeto}")
    return hechas

# --- por dónde entra el juego ---
BLOQUE = ("useWithoutItem", "useItemOn", "canSurvive", "updateShape", "getAnalogOutputSignal")   # las de cualquier bloque
SITIO = "let p = [event.pos.x, event.pos.y, event.pos.z];\n"
USO = ("let HostSide::Server(host) = host else { return None };\nlet Some(yo) = host.player(event.click.player) else { return None };\n"
       "let Some(vivo) = host.living(yo.entity()) else { return None };\nlet Some(nivel) = yo.level(host) else { return None };\nlet p = event.click.pos;\n")
LADOS = "let (LevelSide::Server(nivel) | LevelSide::Client(nivel)) = level;\n"
def entradas(V, yo_v):
    mano = lambda: V("mano", "event.click.hand")
    return {
        "randomTick": ("block", "random_tick(&self, nivel: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow", SITIO, {}, {"planta": "nivel", "nada": "Flow::Cancel"}),
        "performBonemeal": ("block", "perform_bonemeal(&self, nivel: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent)", SITIO, {}, {"planta": "nivel"}),
        "isValidBonemealTarget": ("block", "is_valid_bonemeal_target(&self, level: LevelSide<'_>, event: &mut IsValidBonemealTargetEvent) -> Option<bool>", LADOS + SITIO, {}, {"planta": "nivel", "devuelve": "bool"}),
        "isBonemealSuccess": ("block", "is_bonemeal_success(&self, nivel: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent)", SITIO, {}, {"planta": "nivel", "devuelve": "exito"}),
        "canSurvive": ("block", "can_survive(&self, level: LevelSide<'_>, event: &mut CanSurviveEvent) -> Option<bool>", LADOS + SITIO, {}, {"planta": "nivel", "devuelve": "bool"}),
        "updateShape": ("block", "update_shape(&self, nivel: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState>", SITIO, {}, {"planta": "nivel", "devuelve": "estado"}),
        "useWithoutItem": ("block", "use_without_item(&self, host: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult>", USO, {"Player": yo_v, "InteractionHand": mano}, {"planta": "host", "devuelve": "uso"}),
        "getAnalogOutputSignal": ("block", "analog_output(&self, level: &mut dyn LevelRandomHost, event: &mut AnalogOutputEvent)", "let nivel = level;\n" + SITIO, {}, {"planta": "nivel", "devuelve": "senal"}),
        "useItemOn": ("block", "use_item_on(&self, host: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult>", USO, {"Player": yo_v, "InteractionHand": mano}, {"planta": "host", "devuelve": "uso"}),
    }

# --- lo de Minecraft que la planta no cambia ---
def de_serie(T, V, o):
    """`defaultBlockState()` de un bloque del mod."""
    if T.ctx.get("planta") != "nivel" or "luego" in T.ctx: raise T.No("estado de serie")
    k = T.bloque_de(o)
    return V("estado", f"nivel.block_state_default({k}).unwrap_or(event.state)", de=o)

def es_super(c): return c.startswith("net/minecraft/world/level/block/")
def heredado(T, V, o, nombre, a, c):
    """Una función de Minecraft llamada sobre una planta del mod (`o`) que ni su clase ni sus madres cambian."""
    es = cultivo(T, o.clase)
    llama = lambda n, *x: T.llama(o.clase, n, None, o, x)
    if nombre == "getAgeProperty": return Cosa("net/minecraft/world/level/block/state/properties/BlockStateProperties.AGE_7")
    if nombre == "getMaxAge" and es: return 7
    if nombre == "getAge": return V("i32", f"propiedad(host, {T.opcion(a[0])}, \"age\").and_then(|x| x.parse().ok()).unwrap_or(0_i32)")
    if nombre == "isMaxAge": return int(T.decide(T.compara("ge", llama("getAge", a[0]), llama("getMaxAge"))))
    if nombre in ("getStateForAge", "withAge"):
        e = de_serie(T, V, o); n = T.como(a[0], "i32")
        return V("estado", f"con(host, {e.e}, \"age\", &{n}.to_string())", de=o)
    if nombre == "getBonemealAgeIncrease" and es: return T.deja("azar(host, nivel, 2_i32, 5_i32)", "i32")
    if nombre == "defaultBlockState": return de_serie(T, V, o)
    if nombre == "mayPlaceOn":
        return V("bool", f"en_etiqueta(nivel, {T.opcion(a[0])}, \"minecraft:{'supports_crops' if es else 'supports_vegetation'}\")")
    if nombre == "canSurvive":
        estado, mundo, pos = a[:3]
        if es and not T.decide(f"hay_luz(nivel, {pos.e})"): return 0
        abajo = V("pos", f"[{pos.e}[0], {pos.e}[1] + (-1), {pos.e}[2]]")
        return T.llama(o.clase, "mayPlaceOn", None, o, (V("estado", f"nivel.block_state(host, {abajo.e})", talvez=True), mundo, abajo))
    if nombre == "updateShape":
        estado, mundo, pos = a[0], a[1], a[3]
        vive = llama("canSurvive", estado, mundo, pos)
        vive = T.decide(vive.e) if isinstance(vive, V) else bool(vive)
        return estado if vive else V("estado", "nivel.block_state_id(\"minecraft:air\")", talvez=True)
    if nombre == "tick" and es_super(c): return None
    if nombre == "isValidBonemealTarget" and es: return int(not llama("isMaxAge", a[2]))
    if nombre == "performBonemeal" and es:
        tope = llama("getMaxAge"); n = V("i32", f"{T.como(llama('getAge', a[3]), 'i32')}.wrapping_add({T.como(llama('getBonemealAgeIncrease', T.mundo), 'i32')}).min({tope}_i32)")
        e = llama("getStateForAge", n); T.haz(f"let queda = {e.e}; let _ = nivel.set_block(host, {a[2].e}, queda, BlockUpdateFlags::CLIENTS);"); return None
    if nombre == "useItemOn": return Cosa("InteractionResult.TRY_WITH_EMPTY_HAND")
    if nombre == "useWithoutItem": return Cosa("InteractionResult.PASS")
    return NotImplemented

# --- de la expresión corriente a la de cada gancho ---
def acaba(x, ctx):
    if ctx.get("planta") == "nivel" and "luego" not in ctx:
        if "destroy_block(" in x or "spawn_item(" in x: return None
        x = re.sub(r"nivel\.play_sound\(host, (.*), None\);", r"nivel.play_sound(\1);", x)
        for a, b in (("nivel.block_state(host, ", "nivel.block_state("), ("nivel.set_block(host, ", "nivel.set_block("), ("con(host, ", "con_n(nivel, "),
                     ("propiedad(host, ", "propiedad_n(nivel, "), ("azar(host, nivel, ", "azar_n(nivel, "), ("azar_f(host, nivel)", "azar_fn(nivel)"),
                     ("nivel.block_face_sturdy(host, ", "nivel.block_face_sturdy(")): x = x.replace(a, b)
        return None if re.search(r"\bhost\b", x) else x
    return None if re.search(r"en_etiqueta\(nivel|hay_luz\(nivel|ritmo\(nivel", x) else x

def vanilla(T, V, m, o):
    """Lo que un `CropBlock` hace él solo (random tick y abono), para uno que ya no usa la plantilla `wheat`."""
    tope = T.llama(o.clase, "getMaxAge", "()I", o, ())
    if not isinstance(tope, int): raise T.No("edad máxima que no se sabe")
    k = T.clave("block", T.nombre_de_bloque(o))
    edad = "propiedad_n(nivel, Some(event.state), \"age\").and_then(|x| x.parse().ok()).unwrap_or(0_i32)"
    pone = lambda n: f"        if let Some(s) = nivel.block_state_default({k}) {{\n            let s = con_n(nivel, s, \"age\", &{n}.to_string());\n            nivel.set_block(p, s, BlockUpdateFlags::CLIENTS);\n        }}\n"
    pos = "        let p = [event.pos.x, event.pos.y, event.pos.z];\n"
    if m == "randomTick":
        x = (f"{pos}        let edad = {edad};\n        if nivel.raw_brightness(p, 0) >= 9 && edad < {tope}_i32 {{\n            let v = ritmo(nivel, p, Some(\"minecraft:grows_crops\"), 1.0, 3.0, {k});\n"
             f"            if azar_n(nivel, 0, (25.0_f32 / v) as i32) == 0 {{\n{pone('(edad + 1)')}            }}\n        }}\n        Flow::Cancel\n")
    elif m == "isValidBonemealTarget":
        x = f"        {LADOS}        Some({edad} < {tope}_i32)\n"
    elif m == "isBonemealSuccess": x = "        event.success = true;\n"
    else:
        sube = T.llama(o.clase, "getBonemealAgeIncrease", None, o, (T.mundo,))
        x = "".join(f"        {l}\n" for l in T.tramo) + f"{pos}        let n = ({edad} + {T.como(sube, 'i32')}).min({tope}_i32);\n{pone('n')}"
        x = x.replace("azar(host, nivel, ", "azar_n(nivel, ")
    return x

AYUDAS = {
"con_n": """fn con_n(nivel: &(impl LevelHost + ?Sized), s: BlockState, p: &str, v: &str) -> BlockState {
    nivel.block_states().with(s, p, v).unwrap_or(s)
}""", "propiedad_n": """fn propiedad_n(nivel: &(impl LevelHost + ?Sized), s: Option<BlockState>, p: &str) -> Option<String> {
    Some(nivel.block_states().property(s?, p).ok()??.to_owned())
}""", "azar_n": """/// El dado del mundo, entre `de` y `a` incluidos.
fn azar_n(nivel: &mut dyn LevelRandomHost, de: i32, a: i32) -> i32 {
    nivel.with_random(|r| r.next_int_between_inclusive(de, a)).unwrap_or(de)
}""", "azar_fn": """fn azar_fn(nivel: &mut dyn LevelRandomHost) -> f32 {
    nivel.with_random(|r| r.next_float()).unwrap_or(1.0)
}""", "azar_f": """fn azar_f(host: &mut dyn ServerHost, nivel: LevelRef) -> f32 {
    nivel.with_random(host, |r| r.next_float()).unwrap_or(1.0)
}""", "en_fluido": """fn en_fluido(nivel: &(impl LevelHost + ?Sized), p: [i32; 3], que: &str) -> bool {
    let t = nivel.tags();
    let clave = Identifier::parse(que).ok().and_then(|i| t.key(&i));
    nivel.fluid_state(p).zip(clave).is_some_and(|(f, k)| t.fluid_in_tag(f.fluid, k.typed()) == Some(true))
}""", "en_etiqueta": """fn en_etiqueta(nivel: &(impl LevelHost + ?Sized), s: Option<BlockState>, que: &str) -> bool {
    let t = nivel.tags();
    let clave = Identifier::parse(que).ok().and_then(|i| t.key(&i));
    s.zip(clave).is_some_and(|(s, k)| t.block_in_tag(s.block(), k.typed()) == Some(true))
}""", "hay_luz": """fn hay_luz(nivel: &(impl LevelHost + ?Sized), p: [i32; 3]) -> bool {
    nivel.raw_brightness(p, 0) >= 8 || nivel.can_see_sky(p) == Some(true)
}""", "seguidos": """/// Cuántos bloques seguidos de esos hay a partir del de al lado.
fn seguidos(nivel: &(impl LevelHost + ?Sized), mut p: [i32; 3], paso: [i32; 3], de: &[BlockKey]) -> i32 {
    let mut n = 0;
    while n < nivel.height() {
        p = [p[0] + paso[0], p[1] + paso[1], p[2] + paso[2]];
        if !nivel.block_state(p).is_some_and(|s| de.contains(&s.block())) {
            break;
        }
        n += 1;
    }
    n
}""", "ritmo": """/// `CropBlock.getGrowthSpeed`: la tierra de las nueve casillas de abajo (más si está mojada, un cuarto las de
/// alrededor) y la mitad si sus vecinas de la misma planta no están en filas.
fn ritmo(nivel: &(impl LevelHost + ?Sized), p: [i32; 3], tierra: Option<&str>, seca: f32, mojada: f32, yo: BlockKey) -> f32 {
    let mut total = 1.0;
    for x in -1..=1 {
        for z in -1..=1 {
            let s = nivel.block_state([p[0] + x, p[1] - 1, p[2] + z]);
            let mut v = 0.0;
            if tierra.is_none_or(|t| en_etiqueta(nivel, s, t)) {
                v = if propiedad_n(nivel, s, "moisture").and_then(|m| m.parse::<i32>().ok()).unwrap_or(0) > 0 { mojada } else { seca };
            }
            total += if x != 0 || z != 0 { v / 4.0 } else { v };
        }
    }
    let es = |x: i32, z: i32| nivel.block_state([p[0] + x, p[1], p[2] + z]).is_some_and(|s| s.block() == yo);
    let en_x = es(-1, 0) || es(1, 0);
    let en_z = es(0, -1) || es(0, 1);
    if en_x && en_z || es(-1, -1) || es(1, -1) || es(1, 1) || es(-1, 1) {
        total /= 2.0;
    }
    total
}"""}
LLAMAN = {"ritmo": ("en_etiqueta", "propiedad_n")}
TRAE = """CanSurviveEvent Identifier IsBonemealSuccessEvent IsValidBonemealTargetEvent LevelSide LevelTicksHost PerformBonemealEvent RandomSource RandomTickEvent UpdateShapeEvent UseItemOnEvent UseWithoutItemEvent Direction""".split()

def forma(raiz, ns, n, madre_de, cambia):
    """Si la plantilla no le vale (edad que no llega a 7, o no es de planta), la de una seta: sin choque, se la puede
    poner a crecer y todo lo suyo lo contesta la pieza."""
    f = raiz/f"data/{ns}/sunrise/block/{n}.json"; d = json.loads(f.read_text())
    if d["template"] == "minecraft:wheat":
        g = raiz/f"assets/{ns}/blockstates/{n}.json"
        claves = list(json.loads(g.read_text()).get("variants", {})) if g.is_file() else []
        edades = sorted({int(x) for k in claves for x in re.findall(r"(?:^|,)age=(\d+)", k)})
        if not cambia or not edades or edades == list(range(8)): return False
        d["state_properties"] = {"age": {"type": "enum", "values": [str(x) for x in edades]}}
        d["default_state"] = {"age": "0"}
        d.setdefault("properties", {}).update(sounds="minecraft:wheat")
    elif d["template"] == "minecraft:stone":
        d.setdefault("properties", {}).update(hardness=0.0, explosion_resistance=0.0, sounds="minecraft:wheat", occludes=False)
        d["collision_shapes"] = {"default": []}
    else: return False
    d["template"] = "minecraft:red_mushroom"; d.setdefault("properties", {})["random_ticks"] = True
    if madre_de:   # vive siempre con agua dentro
        d.setdefault("state_properties", {})["waterlogged"] = {"type": "boolean"}; d.setdefault("default_state", {})["waterlogged"] = "true"
    f.write_text(json.dumps(d, indent=1) + "\n")
    return True
