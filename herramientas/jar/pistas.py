#!/usr/bin/env python3
"""pistas.py: para lo que NO se ha convertido (mixins, eventos y métodos del juego que el mod cambia) dice con qué hook o
tipo de Starling se haría, o que no lo hay. Lo llama informe.py; escribe SALIDA/pistas.json y da las líneas del informe.
La tabla es `tablas/hopper.json` (ver tablas/hace_hopper.py): es orientativa, ayuda a portar a mano, no convierte nada."""
import collections, json, os, pathlib, re, subprocess, tempfile

TABLA = json.loads(pathlib.Path(__file__).resolve().with_name("tablas").joinpath("hopper.json").read_text(encoding="utf-8"))
LARGO = {b: a for b, a in TABLA["cortos"].items()}
PIEZAS = {(LARGO.get(c[0], c[0]) + c[1:], m): int(n) for c, ds in TABLA["clases"].items() for n, ms in ds.items() for m in ms.split()}
NEO = {e: hs for e, hs in TABLA["neoforge"].items() if not e.startswith("none")}
MOJ = "net.minecraft.world."
# De qué clases hereda, a grandes rasgos, una clase del juego: para buscar lo que la tabla apunta en la clase madre.
FAMILIA = ((MOJ + "level.block.entity.", ("level.block.entity.BlockEntity",)), (MOJ + "level.block.", ("level.block.Block", "level.block.state.BlockBehaviour", "level.block.state.BlockBehaviour$BlockStateBase")),
           (MOJ + "item.", ("item.Item", "item.ItemStack")), (MOJ + "entity.", ("entity.Mob", "entity.LivingEntity", "entity.Entity")))
INYECTA = ("Inject", "Redirect", "ModifyArg", "ModifyArgs", "ModifyVariable", "ModifyConstant", "Overwrite", "ModifyExpressionValue", "ModifyReturnValue",
           "ModifyReceiver", "WrapOperation", "WrapWithCondition", "WrapMethod")
# Eventos que no son una función del mod, o que ya hace el conversor (si ha dejado su archivo).
YA = ((r"RegisterEvent$|FML\w*Event$|GatherDataEvent|NewRegistryEvent", None), (r"BuildCreativeModeTabContentsEvent|ItemGroupEvents|CreativeModeTabEvents", "pestanas.json"),
      (r"EntityAttributeCreationEvent|SpawnPlacement", "criaturas.json"), (r"EntityRenderersEvent", "modelos.json"), (r"LootTableEvents|LootTableLoadEvent", "leido.json:cofres"),
      (r"VillagerTradesEvent|TradeOfferHelper", "aldeas.json:oficios"), (r"BiomeModif", "mundo.json"), (r"ItemTooltipCallback|ItemTooltipEvent", "leido.json:pistas"))

def javap(datos, *op):
    """El `javap` de unas clases, partido por clase: {nombre: texto}."""
    if not datos: return {}
    env = {k: v for k, v in os.environ.items() if k not in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")}
    with tempfile.TemporaryDirectory() as tmp:
        fs = []
        for i, d in enumerate(datos.values()): f = pathlib.Path(tmp)/f"{i}.class"; f.write_bytes(d); fs.append(f"{i}.class")
        t = subprocess.run(["javap", "-p", *op, *fs], capture_output=True, text=True, errors="replace", env=env, cwd=tmp).stdout
    trozos = re.split(r"(?m)^Classfile .*\n" if "-v" in op else r"(?m)^Compiled from .*\n", t)
    return dict(zip(datos, (x for x in trozos if x.strip())))

def busca(clase, miembro):
    """(destino, por la clase madre) de una pieza del juego, o (None, False)."""
    if (clase, miembro) in PIEZAS: return TABLA["destinos"][PIEZAS[clase, miembro]], False
    for raiz, madres in FAMILIA:
        if clase.startswith(raiz) and miembro not in ("-", "<init>", "<clinit>"):
            for m in madres:
                if (MOJ + m, miembro) in PIEZAS: return TABLA["destinos"][PIEZAS[MOJ + m, miembro]], True
            break
    return None, False

def de_parte(clase, funcion):
    """El hook de la parte (de bloque, de objeto…) que se llama como la función de Java: `randomTick` -> `random_tick`."""
    n = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", funcion).lower()
    for raiz, parte in ((MOJ + "level.block.entity.", "block_entity"), (MOJ + "level.block.", "block"), (MOJ + "item.", "item"), (MOJ + "entity.", "entity")):
        if clase.startswith(raiz): return ["hook", n] if n in TABLA["partes"].get(parte, []) else None

def mixins(datos):
    ms = {n: d for n, d in datos.items() if b"org/spongepowered/asm/mixin/Mixin;" in d}
    for n, t in javap(ms, "-v").items():
        m = re.search(r"(?m)^( *)org\.spongepowered\.asm\.mixin\.Mixin\(\n((?:\1 .*\n)*)", t)
        if not m: continue
        dianas = [x.replace("/", ".") for x in re.findall(r"class L([^;]+);", m[2])] + [x.replace("/", ".") for y in re.findall(r"targets=\[(.*?)\]", m[2]) for x in re.findall(r'"([^"]+)"', y)]
        funcion = ""
        for x in re.finditer(r"(?m)^  (?!\s)[^\n]*?([\w$<>]+)\(.*\);$|^( +)(?:org\.spongepowered|com\.llamalad7)[\w.]*\.(\w+)(\(\n((?:\2 .*\n)*))?", t):
            if x[1]: funcion = x[1]; continue
            if x[3] not in INYECTA: continue
            a = re.search(r"\bmethod=\[(.*?)\]\n", x[5] or "")
            nombres = re.findall(r'"([^"]+)"', a[1]) if a else [funcion]
            for f in nombres:
                f = re.sub(r"^L[\w/$]+;", "", f).split("(")[0].rsplit(".", 1)[-1].rstrip("*")
                for d in dianas: yield n, d, f, x[3]

def eventos(datos):
    fab = {n: d for n, d in datos.items() if b"net/fabricmc/fabric/api/" in d or b"dev/architectury/event/" in d}
    for n, t in javap(fab, "-c").items():
        for c, f, tipo in re.findall(r"getstatic .*// Field ([\w/$]+)\.(\w+):L([\w/$]+);", t):
            if tipo.endswith(("/fabric/api/event/Event", "/architectury/event/Event")): yield n, c.replace("/", "."), f
    neo = {n: d for n, d in datos.items() if b"net/neoforged/" in d or b"net/minecraftforge/" in d}
    for n, t in javap(neo).items():   # una función cuyo único parámetro es un evento: un oyente
        for e in re.findall(r"\(((?:net\.neoforged|net\.minecraftforge)\.[\w.$]*Event(?:\$\w+)?)(?:<[^()]*>)?\);", t): yield n, e, "-"

def ya_hecho(out, clase):
    for patron, archivo in YA:
        if re.search(patron, clase):
            if not archivo: return True
            f, _, campo = archivo.partition(":")
            return (out/f).is_file() and (not campo or bool(json.loads((out/f).read_text()).get(campo)))
    return False

def escribe(out, datos, metodos):
    """`datos`: las clases del mod; `metodos`: (clase del mod, clase madre del juego, función) que informe.py da por no hechas."""
    puntos = {}
    def pon(que, clase, miembro, mod, destino, madre=False, tipo=""):
        x = puntos.setdefault((que, clase, miembro), {"que": que, "pieza": clase + ("" if miembro == "-" else "#" + miembro), "tipo": tipo, "destino": destino, "por_la_madre": madre, "clases": []})
        c = mod.removesuffix(".class").rsplit("/", 1)[-1]
        if c not in x["clases"]: x["clases"].append(c)
    for n, clase, f, tipo in mixins(datos): pon("mixin", clase, f, n, *busca(clase, f), tipo=tipo)
    for n, clase, campo in eventos(datos):
        if ya_hecho(out, clase): continue
        d, _ = busca(clase, campo)
        if not d:
            p = clase.rsplit(".", 1)[-1].split("$")   # el nombre que el SDK de Starling da a cada hook
            hs = NEO.get(".".join(p)) or NEO.get(p[-1] if len(p) == 1 else "")
            if hs: d = ["hook", hs[0]]
        pon("evento", clase, campo, n, d)
    for c, base, f in metodos:
        if base and base.startswith("net.minecraft."):
            d, madre = busca(base, f)
            if (p := de_parte(base, f)) and (not d or d[0] != "hook"): d, madre = p, False
            pon("método", base, f, c.replace(".", "/"), d, madre)
    lista = sorted(puntos.values(), key=lambda x: (x["que"], x["pieza"]))
    (out/"pistas.json").write_text(json.dumps(lista, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return lineas(lista)

def corta(x):
    c, _, m = x["pieza"].partition("#"); return c.rsplit(".", 1)[-1].replace("$", ".") + (f".{m}" if m else "")

def lineas(lista, tope=12):
    """Agrupado por destino, lo más útil primero: hooks (los que hacen más cosas), lo del anfitrión, tipos, y lo que no hay."""
    if not lista: return []
    grupos = collections.defaultdict(list)
    for x in lista: grupos[tuple(x["destino"][:2]) if x["destino"] else ("sin", "")].append(x)
    con = [(k, v) for k, v in grupos.items() if k[0] in ("hook", "host", "api")]
    con.sort(key=lambda g: (("hook", "host", "api").index(g[0][0]), -len(g[1]), g[0][1]))
    def nombres(v): return ", ".join(f"{x['que']} {corta(x)}" for x in v[:3]) + (f" y {len(v) - 3} más" if len(v) > 3 else "")
    r = [f"{ {'hook': 'hook', 'host': 'función', 'api': 'tipo'}[k[0]]} `{k[1]}`: {nombres(v)}" for k, v in con[:tope]]
    if len(con) > tope: r.append(f"… y otros {len(con) - tope} destinos (todos en pistas.json)")
    if no := [x for k, v in grupos.items() if k[0] == "no" for x in v]: r.append(f"sin forma de hacerlo en Starling: {nombres(no)}")
    if sin := grupos.get(("sin", "")): r.append(f"sin pista: {nombres(sin)}")
    n = sum(len(v) for _, v in con)
    return [f"Lo que falta y con qué se haría ({len(lista)} puntos, {n} con pista; orientativo, tabla de Hopper):"] + r
