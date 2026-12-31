#!/usr/bin/env python3
"""encantos.py SALIDA MOD.jar: los efectos de encantamiento que un mod escribe en su código (`EnchantmentEntityEffect`) y que
hacen aparecer cosas: rayos, dinamita… Se ejecuta en papel `apply` con cada nivel, se apunta qué sale, dónde y con qué mecha, y
eso va a `comportamientos/encanto.rs`. Si hace cualquier otra cosa, se queda fuera entero y lo dice informe.py.
Antes de codigo.py y de materiales.py, que quita de los archivos los efectos que nadie sabe hacer."""
import json, pathlib, re, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from papel import Cosa, Obj
from registro import FALLOS, Registro, con_librerias

out, jar = pathlib.Path(sys.argv[1]), sys.argv[2]; carry = out/"carry"
INTERFAZ, TIPO = "net/minecraft/world/item/enchantment/effects/EnchantmentEntityEffect", "ENCHANTMENT_ENTITY_EFFECT_TYPE"
with zipfile.ZipFile(jar) as z: registran = [n[:-6] for n in z.namelist() if n.endswith(".class") and TIPO.encode() in z.read(n)]
if not registran: sys.exit()
NIVELES, LEJOS = 10, 50_000_000
X, Y, Z, SUELO = 100_000_000, 200_000_000, 300_000_000, 400_000_000   # números que se reconocen al volver: la casilla de quien lo sufre
class Raro(ValueError): pass

class Efecto(Registro):
    sale = None   # la lista de lo que aparece, mientras se ejecuta un efecto
    def cmp(s, k, a, b):
        if s.sale is not None and max(abs(a), abs(b)) > LEJOS: raise Raro("depende de dónde está")
        return Registro.cmp(k, a, b)
    def contesta(s, p, k, n, d, yo, a):
        if s.sale is None or not d.startswith("("): return super().contesta(p, k, n, d, yo, a)
        u = k.rsplit("/", 1)[-1]
        if yo is QUIEN:
            if n in ("blockPosition", "getOnPos") and not a: return casilla(X, Y if n[0] == "b" else SUELO, Z)
            if n in ("getBlockX", "getBlockY", "getBlockZ"): return {"X": X, "Y": Y, "Z": Z}[n[-1]]
        if u in ("BlockPos", "Vec3i"):
            if n == "<init>" and len(a) == 3 and all(isinstance(v, int) for v in a): yo.args = a; return None
            if isinstance(yo, Obj) and len(yo.args) == 3:
                v = yo.args
                if n in ("getX", "getY", "getZ"): return v["XYZ".index(n[-1])]
                if n == "offset" and len(a) == 3: return casilla(*(i + j for i, j in zip(v, a)))
                ejes = {"above": (0, 1, 0), "below": (0, -1, 0), "north": (0, 0, -1), "south": (0, 0, 1), "west": (-1, 0, 0), "east": (1, 0, 0)}
                if n in ejes and len(a) < 2: return casilla(*(i + j * (a[0] if a else 1) for i, j in zip(v, ejes[n])))
        if u == "EntityType" and n == "spawn" and len(a) == 3 and isinstance(yo, Cosa) and (m := re.fullmatch(r"net/minecraft/world/entity/EntityTypes?\.(\w+)", yo.que)) and isinstance(a[1], Obj):
            o = Obj("sale"); x, y, z = a[1].args; suelo = abs(y - SUELO) < LEJOS
            o.campos.update(que="minecraft:" + m[1].lower(), suelo=suelo, lejos=[x - X, y - (SUELO if suelo else Y), z - Z], mecha=None)
            if max(map(abs, o.campos["lejos"])) > 64: raise Raro("sitio que no se entiende")
            s.sale.append(o); return o
        if isinstance(yo, Obj) and yo.clase == "sale" and n == "setFuse" and yo.campos["que"] == "minecraft:tnt" and isinstance(a[0], int): yo.campos["mecha"] = a[0]; return None
        r = super().contesta(p, k, n, d, yo, a)
        if r is NotImplemented and k not in s.clases and not (n == "<init>" and u in ("Object", "Record")): raise Raro(f"{u}.{n}")
        return r
def casilla(*v): o = Obj("net/minecraft/core/BlockPos"); o.args = v; return o
QUIEN = Cosa("quien")

P, B, propias = con_librerias(jar); L = Efecto(P, B)
for c in registran:
    if c not in P: continue
    for f in P[c]["campos"]: L.prueba(L.fijo, c, f, P[c]["campos"][f])
    for (n, d), t in P[c]["metodos"].items():
        if d == "()V" and n not in ("<clinit>", "<init>") and (n, d) in P[c]["fijos"]: L.prueba(L.llama, c, n, d, None, ())
suyos, hechos, raros = {}, {}, {}
for c in propias:   # de quién es cada codificador dado de alta: el campo CODEC de su clase
    if INTERFAZ not in P[c]["trae"]: continue
    for f, t in P[c]["campos"].items():
        if "MapCodec;" not in t: continue
        v = L.prueba(L.fijo, c, f, t)
        for i, o in L.altas.items():
            if o is v and v is not None: suyos[i] = c, v
for i, (c, codec) in suyos.items():
    m = next(((n, d) for n, d in P[c]["metodos"] if n == "apply" and "ServerLevel;I" in d), None)
    try:
        if not m: raise Raro("no se encuentra lo que hace")
        if "MapCodec.unit" not in repr(codec): raise Raro("lee números del archivo")
        niveles = []
        for n in range(1, NIVELES + 1):
            L.sale, L.pasos = [], 0; L.llama(c, *m, Obj(c), (Cosa("nivel"), n, Cosa("objeto"), QUIEN, Cosa("sitio"))); niveles.append([o.campos for o in L.sale])
        hechos[i] = niveles
    except FALLOS as e: raros[i] = str(e)
    finally: L.sale = None
if raros: print("efectos de encantamiento que no se saben hacer:", raros)
if not hechos: sys.exit()
def rs(x): return f"encanto::Sale {{ que: {json.dumps(x['que'])}, suelo: {str(x['suelo']).lower()}, lejos: {x['lejos']}, mecha: {'None' if x['mecha'] is None else 'Some(%d)' % x['mecha']} }}"
altas = [f"encanto::alta(event.effects, {json.dumps(i)}, encanto::Encanto(&[{', '.join('&[' + ', '.join(map(rs, n)) + ']' for n in v)}]));" for i, v in hechos.items()]
(out/"piezas").mkdir(exist_ok=True)
(out/"piezas/encanto.json").write_text(json.dumps({"modulo": "encanto", "nombre": "Encanto", "cuenta": len(hechos), "partes": "", "efectos": sorted(hechos),
    "ganchos": {"register_enchantment_effects": "\n        ".join(altas)}}, indent=1) + "\n", encoding="utf-8")
print("Encanto:", {i: [len(n) for n in v] for i, v in hechos.items()})
