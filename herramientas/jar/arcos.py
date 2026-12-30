"""arcos.py: arcos y flechas propios de un mod. Lo llama traduce.py, que ya tiene las clases leídas; el resultado (`arcos.json`)
lo usa codigo.py con `comportamientos/flecha.rs`.

Una flecha es una clase que sale de `AbstractArrow` y se da de alta como entidad; un arco, un objeto de `ProjectileWeaponItem` que
dispara al soltar. Si falta algún dato (qué dispara, la textura, cómo se tensa) no se inventa: queda fuera y lo dice informe.py."""
import json, re

def arcos(T, cosas, campos, nss, raiz):
    P = T.clases; flechas, tiran = [], []
    metodos = lambda c: ((k, t) for k, t in P[c]["metodos"].items() if t)
    def alta(c):   # («nombre», ancho, alto) de la entidad de esa clase
        for q in P:
            for _, t in metodos(q):
                nombre = None
                for i, l in enumerate(ls := t.split("\n")):
                    if m := re.search(r"// String ([a-z0-9_]+)$", l): nombre = m[1]
                    m = nombre and re.search(r"InvokeDynamic #(\d+):create:", l)
                    if m and any(c + '.' in x and "<init>" in x for x in T.boots.get(q, {}).get(int(m[1]), [])):
                        r = "\n".join(ls[i:i + 14]); f = [float(x) for x in re.findall(r"// float ([\d.]+)f", r.split(".sized:")[0])]; return nombre, *(f[-2:] if len(f) > 1 else (0.5, 0.5))
    def textura(c):   # la clase que la dibuja la nombra en sus firmas
        for q in P:
            if P[q]["madre"].endswith("Renderer") and any(f"L{c};" in d for _, d in P[q]["metodos"]):
                for _, t in metodos(q):
                    if m := re.search(r"// String (?:(\w+):)?textures/(\S+)\.png", t): return f"{m[1] or nss[0]}:{m[2]}"
    def objeto(c, m):   # el objeto que nombra ese método
        q = T.busca(c, m); x = q and re.search(r"// Field (?:([\w$/]+)\.)?([A-Z][A-Z0-9_]*):Lnet/minecraft/world/item/Item;", P[q[0]]["metodos"][q[1:]]); n = x and campos.get((x[1] or q[0], x[2])); return n and f"{nss[0]}:{n}"
    if not nss: return {"flechas": [], "arcos": []}
    for c in P:
        if T.es(c, "AbstractArrow") and not T.es(c, "ThrownTrident") and (a := alta(c)) and (o := objeto(c, "getDefaultPickupItem")) and (x := textura(c)) and (raiz/f"assets/{x.split(':')[0]}/textures/{x.split(':')[1]}.png").is_file():
            flechas.append({"id": f"{nss[0]}:{a[0]}", "clase": c, "objeto": o, "textura": x, "ancho": a[1], "alto": a[2], "al_dar": None})
    for (que, n), o in cosas.items():
        c = o.clase; f = next((raiz/f"data/{x}/sunrise/item/{n}.json" for x in nss if (raiz/f"data/{x}/sunrise/item/{n}.json").is_file()), None)
        if que != "item" or c not in P or not f or not T.es(c, "ProjectileWeaponItem") or T.es(c, "CrossbowItem"): continue
        suelta = T.busca(c, "releaseUsing"); todo = "\n".join(t for k in P if k == c for _, t in metodos(k))
        balas = {f"{nss[0]}:{campos[k]}" for x, y in re.findall(r"// Field (?:([\w$/]+)\.)?([A-Z][A-Z0-9_]*):Lnet/minecraft/world/item/Item;", todo) if (k := (x or c, y)) in campos}
        sale = next((g for g in flechas if g["objeto"] in balas), None); t = suelta and P[suelta[0]]["metodos"][suelta[1:]]
        # Se tensa como el normal: la misma cuenta de 20 tics.
        m = t and re.search(r"// float ([\d.]+)f|fconst_(\d)", t.split("getUsedItemHand")[-1])
        fuerza = t and re.search(r"(?:ldc\s.*// float ([\d.]+)f|fconst_(\d))\n\s+\d+: fmul", t.split("getUsedItemHand")[-1]) or t and re.search(r"(?:ldc\s.*// float ([\d.]+)f|fconst_(\d))\n\s+\d+: fmul\n(?:.*\n){0,3}?.*(?:fconst_1|float 1)", t)
        if not (sale and fuerza and "// float 20.0f" in todo): continue
        tiran.append({"objeto": f"{f.parts[-4]}:{n}", "clase": c, "balas": sorted(balas), "flecha": sale["id"], "fuerza": float(fuerza[1] or fuerza[2]), "desvio": 1.0})
        d = json.loads(f.read_text())   # tensar es «usarlo» sin acabar nunca, y sin ruido
        d.setdefault("components", {})["minecraft:consumable"] = {"consume_seconds": 3600.0, "animation": "bow", "sound": "minecraft:intentionally_empty", "has_consume_particles": False}; f.write_text(json.dumps(d, indent=1) + "\n")
    return {"flechas": flechas, "arcos": tiran}
