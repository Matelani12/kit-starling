#!/usr/bin/env python3
"""inventar.py SALIDA MOD.jar RECURSOS (con `INVENTA=1`): dibujos, modelos y nombres propios para un mod que los tiene cerrados.

Quita del .smod todo `assets/` del original y lo hace nuevo a partir de dos cosas: el nombre de cada bloque u objeto y el
bloque de Minecraft al que se parece. Del nombre sale el material (`andesite`, que da el color) y el patrón
(`bricks`, `tiles`, `pillar`...), y se pinta aquí. **Nunca abre un dibujo del original.** De Minecraft se usa el color medio;
los modelos solo dicen «como el de Minecraft, con esta textura», sin copiar ningún archivo suyo."""
import colorsys, hashlib, json, pathlib, random, re, shutil, sys, zipfile
from PIL import Image
out, jar, rec = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]); carry, mc = out/"carry", rec/"assets/minecraft"
leer = lambda p: json.loads(p.read_text(encoding="utf-8-sig"))
def escribir(p, d): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")

# --- Fuera lo cerrado: assets/ entero y toda imagen o sonido del original, aunque esté en otro sitio ---------------------
with zipfile.ZipFile(jar) as z: huellas = {hashlib.sha256(z.read(n)).digest() for n in z.namelist() if n.startswith("assets/") or n.endswith((".png", ".ogg"))}
shutil.rmtree(carry/"assets", ignore_errors=True); fuera = 0
for p in [x for x in carry.rglob("*") if x.is_file() and x.relative_to(carry).parts[0] not in ("src", "target", "data", ".sunrise")]:
    if p.suffix in (".png", ".ogg") or hashlib.sha256(p.read_bytes()).digest() in huellas and p.name != "sunrise-mod.toml": p.unlink(); fuera += 1

# --- Color: el material que diga el nombre --------------------------------------------------------------------------------
uno = lambda n: "_".join(re.sub(r"(?<=[a-z]{3})(?<!s)(?<!as)s$", "", t) if t not in ("glass", "moss", "brass", "grass") else t for t in n.split("_"))
MATERIAL = {}
for forma in ("{}_planks", "{}_block", "{}_wool", "{}", "{}_top"):
    for p in sorted((mc/"textures/block").glob("*.png")):
        if m := re.fullmatch(forma.format("([a-z_]+?)"), p.stem): MATERIAL.setdefault(uno(m[1]), p)
for p in sorted((mc/"textures/item").glob("*.png")): MATERIAL.setdefault(uno(p.stem.removesuffix("_ingot")), p)
TINTE = {"white": (233, 236, 236), "orange": (240, 118, 19), "magenta": (189, 68, 179), "light_blue": (58, 175, 217), "yellow": (248, 197, 39), "lime": (112, 185, 25),
         "pink": (237, 141, 172), "gray": (90, 96, 100), "light_gray": (142, 142, 134), "cyan": (21, 137, 145), "purple": (121, 42, 172), "blue": (53, 57, 157),
         "brown": (114, 71, 40), "green": (84, 109, 27), "red": (160, 39, 34), "black": (40, 42, 48)}
FORMAS = ("stairs", "stair", "slab", "wall", "fence_gate", "fence", "trapdoor", "door", "button", "pressure_plate")
PATRON = ("brick", "tile", "shingle", "plate", "paver", "pillar", "chiseled", "polished", "cobbled", "cobblestone", "mossy", "cracked", "raw", "cut", "smooth", "ore", "plank", "log", "block")
def medio(p):
    im = Image.open(p).convert("RGBA").crop((0, 0, 16, 16)); c = [q for q in (im.getpixel((x, y)) for x in range(16) for y in range(16)) if q[3] > 40] or [(128,)*4]
    m = [sum(q[i] for q in c)/len(c) for i in range(3)]; l = [sum(q[:3])/3 for q in c]; g = sum(l)/len(l)
    return m, (sum((v - g)**2 for v in l)/len(l))**.5
def color(n, copia):
    """(color medio, contraste): el trozo más largo del nombre que sea un material; el color que sobre lo tiñe."""
    t = uno(n).split("_"); hallado = None
    for largo in range(len(t), 0, -1):
        for i in range(len(t) - largo + 1):
            k = "_".join(t[i:i + largo])
            if k in MATERIAL and k not in PATRON and k not in TINTE: hallado = (k, i, largo); break
        if hallado: break
    resto = t if not hallado else t[:hallado[1]] + t[hallado[1] + hallado[2]:]
    tinte = next((TINTE[c] for c in ("_".join(resto[i:i + 2]) for i in range(len(resto))) if c in TINTE), None) or next((TINTE[c] for c in resto if c in TINTE), None)
    if hallado: c, s = medio(MATERIAL[hallado[0]])
    elif copia: c, s = medio(copia)
    else: h = int(hashlib.md5(t[0].encode()).hexdigest(), 16) % 360/360; c, s = [v*255 for v in colorsys.hsv_to_rgb(h, .45, .7)], 12
    if tinte: c = [.35*a + .65*b for a, b in zip(c, tinte)]
    return c, min(24, max(7, s))

# --- Patrón: cada uno devuelve la luz de un punto, de -3 (junta) a 3 (brillo) -----------------------------------------------
def losa(x, y, an, al, corre=0):
    """Una pieza de `an` x `al` con junta abajo y a la derecha, luz arriba y a la izquierda."""
    f = y//al; X = (x + (corre if f % 2 else 0)) % 16; u, v = X % an, y % al; tono = random.Random(f"{X//an},{f},{an}").choice((-.5, 0, .5))
    return -2.6 if u == an - 1 or v == al - 1 else (1.4 if u == 0 or v == 0 else 0) + tono
def marco(x, y, d=0): m = min(x, y, 15 - x, 15 - y) - d; return None if m < 0 else m
def patron(n, papel, azar):
    r = lambda k=.6: azar.uniform(-k, k); P = [[0.]*16 for _ in range(16)]; tiene = lambda *w: any(k in uno(n).split("_") for k in w)
    for y in range(16):
        for x in range(16):
            m = marco(x, y)
            if tiene("pillar", "log", "column"):
                if papel == "punta": v = -2.4 if m == 0 else 1.5 if m == 1 else -1.6 if m == 4 else .8 if m > 5 else 0
                else: v = -2.4 if y in (0, 15) else 1.6 if y in (1, 14) else -2 if x % 4 == 3 else 1.2 if x % 4 == 0 else 0
            elif tiene("chiseled"): v = -2.4 if m == 0 else 1.5 if m == 1 else -2 if m == 3 else (1.2 if abs(x - 7.5) + abs(y - 7.5) < 4 else -.8) if m > 3 else 0
            elif tiene("shingle"): f = y//4; u = (x + 4*(f % 2)) % 8; v = -2.6 if y % 4 == 3 and u not in (0, 7) or u == 0 and y % 4 != 3 else 1.3 if y % 4 == 0 else .2*(f % 2)
            elif tiene("paver"): a, b = x//8, y//8; v = losa(x, y, 8, 4) if (a + b) % 2 else losa(x, y, 4, 8)
            elif tiene("brick"): v = losa(x, y, 8, 4, 4)
            elif tiene("tile"): v = losa(x, y, 8, 8)
            elif tiene("plate", "cut"): v = losa(x, y, 16, 8)
            elif tiene("plank"): v = -2.4 if y % 4 == 3 else -1.6 if x == (3 + 6*(y//4)) % 16 else .7 if y % 4 == 0 else 0
            elif tiene("polished", "smooth"): v = 1.4 if x == 0 or y == 0 else -1.8 if x == 15 or y == 15 else 0
            else: v = 0
            P[y][x] = v + r()
    if tiene("cobbled", "cobblestone"):   # piedras: cada punto es del centro más cercano; en el borde, junta
        C = [(azar.uniform(0, 16), azar.uniform(0, 16), azar.uniform(-.8, .8)) for _ in range(11)]; da = lambda a, b: min(abs(a - b), 16 - abs(a - b))
        for y in range(16):
            for x in range(16): d = sorted((da(x, a)**2 + da(y, b)**2, t) for a, b, t in C); P[y][x] = -2.4 if d[1][0]**.5 - d[0][0]**.5 < .9 else d[0][1] + (.9 if d[0][0] < 3 else 0) + r()
    elif not any(tiene(k) for k in PATRON):   # piedra lisa: manchas suaves
        for _ in range(26):
            a, b, t = azar.randrange(16), azar.randrange(16), azar.choice((-1.5, 1.3))
            for k in range(azar.randint(1, 4)): P[b][(a + k) % 16] += t
    if tiene("cracked"):
        x, y = azar.randrange(16), 0
        while y < 16: P[y][x % 16] = -3; x += azar.choice((-1, 0, 1)); y += azar.choice((0, 1, 1))
    return P
def pintar(n, papel, copia, objeto=False):
    azar = random.Random(n + papel); c, s = color(n, copia); P = patron(n, papel, azar); im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            k = P[y][x]*s*.62; im.putpixel((x, y), tuple(max(0, min(255, round(v + k*(.6 + v/300)))) for v in c) + (255,))
    puntos = lambda tono, veces: [im.putpixel(((a + dx) % 16, (b + dy) % 16), tuple(max(0, min(255, round(v*azar.uniform(.8, 1.2)))) for v in tono) + (255,))
                                  for a, b in ((azar.randrange(16), azar.randrange(16)) for _ in range(veces)) for dx, dy in ((0, 0), (1, 0), (0, 1)) if azar.random() < .8]
    if "mossy" in n: puntos((96, 124, 52), 17)
    if n.endswith("_ore"):   # la roca con las pepitas del color del mineral
        roca = medio(mc/f"textures/block/{'deepslate' if n.startswith('deepslate') else 'netherrack' if 'nether' in n else 'end_stone' if 'end_' in n else 'stone'}.png")[0]; mio = c
        for y in range(16):
            for x in range(16): im.putpixel((x, y), tuple(round(v + azar.uniform(-7, 7)) for v in roca) + (255,))
        puntos(mio, 9)
    if objeto:   # un objeto suelto: una pieza redondeada con luz arriba a la izquierda y borde oscuro
        for y in range(16):
            for x in range(16):
                d = (abs(x - 7.5)/6.2)**2.4 + (abs(y - 8)/5.6)**2.4
                if d > 1: im.putpixel((x, y), (0, 0, 0, 0))
                else: k = .5 if d > .72 else 1.25 - (x + y)/45; im.putpixel((x, y), tuple(max(0, min(255, round(v*k + 10))) for v in c) + (255,))
    return im

# --- Archivos nuevos --------------------------------------------------------------------------------------------------------
hechas, modelos, nombres = {}, set(), {}
def textura(ns, n, papel, copia, sitio="block"):
    k = f"{ns}:{sitio}/{n}{'_' + papel if papel else ''}"
    if k not in hechas:
        p = carry/f"assets/{ns}/textures/{k.split(':')[1]}.png"; p.parent.mkdir(parents=True, exist_ok=True); pintar(n, papel, copia, sitio == "item").save(p); hechas[k] = 1
    return k
def familia(n):
    """`andesite_brick_stairs` se viste como `andesite_bricks`."""
    for f in FORMAS:
        if n.endswith("_" + f): n = n[:-len(f) - 1]; break
    return uno(n)
def claves(m):
    """Las texturas que un modelo de Minecraft pone, con las que hereda."""
    d, t = leer(mc/f"models/{m}.json"), {}
    if (p := d.get("parent")) and (mc/f"models/{p.split(':')[-1]}.json").is_file(): t = claves(p.split(":")[-1])
    return t | {k: v if isinstance(v, str) else v.get("sprite", "") for k, v in (d.get("textures") or {}).items()}
def modelo(ns, n, m):
    """Un modelo nuestro: «como `m` de Minecraft, con estas texturas»."""
    if m.startswith("builtin/") or not (mc/f"models/{m}.json").is_file(): return "minecraft:" + m
    nuestro = f"{ns}:{m.split('/')[0]}/{n}/{m.split('/', 1)[1]}"
    if nuestro not in modelos:
        modelos.add(nuestro); t = {}
        for k, v in claves(m).items():
            if not v or v[0] == "#": continue
            v = v.split(":")[-1]; objeto = v.startswith("item/"); papel = "punta" if re.search(r"_(top|end|bottom)$", v) and not re.search("door", v) else ""
            t[k] = textura(ns, familia(n), papel, mc/f"textures/{v}.png", "item" if objeto else "block")
        escribir(carry/f"assets/{ns}/models/{nuestro.split(':')[1]}.json", {"parent": "minecraft:" + m, "textures": t})
    return nuestro
def vestir(d, ns, n):
    if isinstance(d, dict): return {k: modelo(ns, n, v.split(":")[-1]) if k == "model" and isinstance(v, str) else vestir(v, ns, n) for k, v in d.items()}
    return [vestir(x, ns, n) for x in d] if isinstance(d, list) else d
sin = []
for clase, sitio in (("block", "blockstates"), ("item", None)):
    for p in sorted(carry.glob(f"data/*/sunrise/{clase}/*.json")):
        ns, n = p.parent.parent.parent.name, p.stem; t = leer(p)["template"].split(":")[-1]
        nombres.setdefault(ns, {}).setdefault(f"block.{ns}.{n}" if clase == "block" else f"item.{ns}.{n}", n.replace("_", " ").title())
        if sitio:
            if not (mc/f"{sitio}/{t}.json").is_file(): sin.append(f"{ns}:{n}"); continue
            escribir(carry/f"assets/{ns}/{sitio}/{n}.json", vestir(leer(mc/f"{sitio}/{t}.json"), ns, n))
        if (mc/f"items/{t}.json").is_file() and (clase == "item" or not (carry/f"data/{ns}/sunrise/item/{n}.json").is_file()): escribir(carry/f"assets/{ns}/items/{n}.json", vestir(leer(mc/f"items/{t}.json"), ns, n))
for ns, d in nombres.items(): escribir(carry/f"assets/{ns}/lang/en_us.json", d)
(out/"inventado.json").write_text(json.dumps({"texturas": len(hechas), "modelos": len(modelos), "sin": sin}))
suyos = [p for p in carry.rglob("*") if p.is_file() and "assets" in p.relative_to(carry).parts[:1] and hashlib.sha256(p.read_bytes()).digest() in huellas]
if suyos: sys.exit(f"PARADO: quedan {len(suyos)} archivos iguales a los del original: {suyos[:3]}")
print(f"inventado: {len(hechas)} texturas, {len(modelos)} modelos, {sum(map(len, nombres.values()))} nombres; 0 archivos cerrados; sin dibujo {len(sin)} {sin[:4]}")
