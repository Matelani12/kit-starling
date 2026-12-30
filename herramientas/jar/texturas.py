#!/usr/bin/env python3
"""texturas.py SALIDA RECURSOS: inventa, según la lógica del nombre, las texturas que un modelo pide y el mod no trae.

`cherry_barn_door` sin dibujo: se busca una hermana del mod (`oak_barn_door`) y se cambia la paleta del roble por la del
cerezo, tomadas de los tablones de Minecraft. Sin hermana, la de Minecraft con el nombre más parecido. Nunca pisa una que
exista, y con `REFERENCIA=1` o `INVENTA=1` no hace nada (saldría un derivado de dibujos cerrados)."""
import json, os, pathlib, re, sys
out, rec = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]); carry = out/"carry"; hechas = []
def fin(): (out/"texturas.json").write_text(json.dumps(hechas, indent=1)); print(f"texturas inventadas: {len(hechas)} {[(a, b) for a, b in hechas[:4]]}"); sys.exit()
if os.environ.get("REFERENCIA") or os.environ.get("INVENTA"): fin()
def indice(raiz):
    d = {}
    for p in raiz.glob("**/textures/**/*.png"):
        q = p.as_posix().rsplit("/textures/", 1); d[f"{q[0].rsplit('/', 1)[-1]}:{q[1][:-4]}"] = p
    return d
suyas, mc = indice(carry), {k: v for k, v in indice(rec).items() if k.startswith("minecraft:")}
falta = {}   # textura que no existe -> modelos que la piden
for p in carry.glob("assets/*/models/**/*.json"):
    for v in (json.loads(p.read_text(encoding="utf-8-sig")).get("textures") or {}).values():
        v = v if isinstance(v, str) else v.get("sprite", "")
        if v and v[0] != "#":
            v = v if ":" in v else "minecraft:" + v
            if v not in suyas and v not in mc and not v.startswith("minecraft:trims/"): falta.setdefault(v, set()).add(p)   # los adornos los pinta el juego
def apuntar(v, nueva):
    """Los modelos que pedían `v` pasan a pedir `nueva`."""
    for p in falta[v]:
        d = json.loads(p.read_text(encoding="utf-8-sig"))
        for k, x in d["textures"].items():
            s = x if isinstance(x, str) else x.get("sprite", "")
            if (s if ":" in s else "minecraft:" + s) == v: d["textures"][k] = nueva if isinstance(x, str) else x | {"sprite": nueva}
        p.write_text(json.dumps(d, indent=1) + "\n", encoding="utf-8")
if not falta: fin()
try: from PIL import Image
except ImportError: print(f"AVISO: faltan {len(falta)} texturas y no está Pillow (pip install pillow): {sorted(falta)[:4]}"); sys.exit()

MATERIAL = {}   # `cherry` -> la textura de Minecraft que da su paleta
for forma in ("{}_planks", "{}_block", "{}_wool", "{}"):
    for k in mc:
        if (m := re.fullmatch("minecraft:block/" + forma.format("([a-z_]+?)"), k)): MATERIAL.setdefault(m[1], mc[k])
def tiene(n, m): return f"_{m}_" in f"_{n}_"
def paleta(p):
    """Los colores de una textura, de oscuro a claro."""
    im = Image.open(p).convert("RGBA"); return sorted((c[:3] for c in im.get_flattened_data() if c[3] > 0) if hasattr(im, "get_flattened_data") else (c[:3] for c in im.getdata() if c[3] > 0), key=lambda c: 299*c[0] + 587*c[1] + 114*c[2])
def pintar(hermana, de, a):
    """La hermana con los colores del material `de` cambiados por los de `a`; lo que no es de ese material (bisagras) queda."""
    im = Image.open(hermana).convert("RGBA"); A, B = paleta(MATERIAL[de]), paleta(MATERIAL[a]); luz = lambda c: 299*c[0] + 587*c[1] + 114*c[2]
    media = lambda P: [sum(c[i] for c in P)/len(P) for i in range(3)]; ma, mb = media(A), media(B); s = max(1, sum(ma)); px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, al = px[x, y]
            if not al: continue
            t = max(1, r + g + b); lejos = sum(abs(v/t - w/s) for v, w in zip((r, g, b), ma))   # distinto tono: otro material
            if lejos > .22: continue
            k = luz((r, g, b))/max(1, luz(ma)); px[x, y] = tuple(min(255, round(w*k)) for w in mb) + (al,)
    return im
DE = {k: [m for m in MATERIAL if tiene(k.rpartition("/")[2].rpartition(":")[2], m)] for k in suyas}   # de qué materiales habla cada nombre
for v in sorted(falta):
    ns, ruta = v.split(":"); base, _, n = ruta.rpartition("/"); mejor = None
    for a in sorted((m for m in MATERIAL if tiene(n, m)), key=len, reverse=True):
        for k, p in suyas.items():
            q, _, h = k.split(":")[1].rpartition("/")
            for de in (m for m in DE[k] if m != a):
                if re.sub(rf"(^|_){de}(?=_|$)", rf"\g<1>{a}", h, count=1) == n:
                    madera = lambda m: "planks" in MATERIAL[m].name; pr = (madera(de) == madera(a), q == base, k.split(":")[0] == ns, de == "oak", len(de), k)
                    if not mejor or pr > mejor[0]: mejor = (pr, p, de, a, k)
        if mejor: break
    if not mejor:   # la más parecida, sin copiarla: el modelo apunta a ella
        T = set(n.split("_")); puntos = lambda k: (len(T & set(re.split(r"[_/]", k.split(":")[1]))), k.split(":")[1].split("/")[0] == ruta.split("/")[0], -len(k))
        k = max({**mc, **suyas}, key=puntos); apuntar(v, k); hechas.append((v, f"se usa {k}")); continue
    # Un mod solo puede traer texturas en su propia carpeta: si la pedía en la de Minecraft, va a la del modelo.
    mia = v if ns != "minecraft" else f"{sorted(falta[v])[0].relative_to(carry/'assets').parts[0]}:{ruta}"
    d = carry/f"assets/{mia.split(':')[0]}/textures/{ruta}.png"; d.parent.mkdir(parents=True, exist_ok=True); pintar(*mejor[1:4]).save(d)
    if mia != v: apuntar(v, mia)
    hechas.append((v, f"{mejor[4]} de {mejor[2]} a {mejor[3]}"))
fin()
