#!/usr/bin/env python3
"""cubos.py SALIDA MOD.jar RECURSOS: los cubos hechos sobre `UniversalBucketItem` de BucketLib (cech12, licencia MIT).
Después de objetos.py y mundo.py y antes de codigo.py. Los declara, les pone dibujo, recupera sus recetas y etiquetas y
escribe `piezas/cubo.json`, que usa codigo.py con `comportamientos/cubo.rs`.

Lo que admite cada cubo se lee de las propiedades con las que el mod lo crea (con su configuración por defecto)."""
import base64, json, pathlib, shutil, sys, zipfile
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from registro import FALLOS, Registro, con_librerias

salida, jar = map(pathlib.Path, sys.argv[1:3]); carry = salida/"carry"; z = zipfile.ZipFile(jar)
BASE = "de/cech12/bucketlib/api/item/UniversalBucketItem"
if not any(BASE.encode() in z.read(n) for n in z.namelist() if n.endswith(".class")): sys.exit()

class Apunta(Registro):   # además, lo que se le pide a las propiedades del cubo
    def contesta(s, p, k, n, d, yo, a):
        if k == BASE + "$Properties":
            if n == "<init>": yo.campos["pasos"] = []; return None
            yo.campos.setdefault("pasos", []).append((n, a)); return yo
        return super().contesta(p, k, n, d, yo, a)
P, B, propias = con_librerias(jar); R = Apunta(P, B)
cubos = {i: o for i, o in R.todo(propias).items() if o.clase == BASE or R.es(o.clase, BASE)}
if not cubos: print("cubos: no se ha podido leer ninguno"); sys.exit()

def valor(x):   # un número, o lo que dé la configuración
    try: return R.lam(x) if getattr(x, "que", "") == "lambda" else x
    except FALLOS: return None
def leer(p): return json.loads(p.read_text(encoding="utf-8-sig"))
def escribir(p, d): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(json.dumps(d, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
def rs(b): return str(bool(b)).lower()

# Dibujos de BucketLib (MIT): lo que asoma por el cubo y la máscara del líquido.
DIBUJOS = {
    "milk": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAPUExURQAAAKzM1d3z9f///wAAAHI2LqYAAAAFdFJOU/////8A+7YOUwAAAAlwSFlzAAAOwwAADsMBx2+oZAAAAC5JREFUKFNjYEEDRAowMjEzMzMxMcIEGIFcMACJQLQwMgHVgBUQaygyGBABFhYAAasD2GGDk9YAAAAASUVORK5CYII=",
    "powder_snow": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAASUExURXHD0v///9z19b7w8PD9/QAAAOK+wZAAAAAGdFJOU///////ALO/pL8AAAAJcEhZcwAADsMAAA7DAcdvqGQAAABHSURBVChTtYs5EsAwCAOFBP//cgyWx5MmXbbgWARqwMLTrhGUR+8pmy5QUgxCFkJkv0xkYgWuSN+PaPb+Eux2hfl4MT+IqgcjlgRiGpLtgwAAAABJRU5ErkJggg==",
    "cod": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAeUExURQAAAGtEK5htTrGJU8aicdbFrSNPzERv6TRf2gAAAB4eRk4AAAAKdFJOU////////////wCyzCzPAAAACXBIWXMAAA7BAAAOwQG4kWvtAAAATklEQVQoU5XKWwrAMAwDwURWHrr/hRsHO4VCKd0fo8FFjzZUAHutHKqxMCmABNEOgAbS6OLQl7AZrQdIY44xfSZIMW/QjPsO2Y+P7AukC/xDCAEgvVY4AAAAAElFTkSuQmCC",
    "salmon": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAwUExURQAAAD5OQ0xgURcXF113ZJlzbXh4eGY2HVhAPKs1MyNPzGWUc5ApKERv6TRf2gAAAGNyKRUAAAAQdFJOU////////////////////wDgI10ZAAAACXBIWXMAAA7BAAAOwQG4kWvtAAAAVElEQVQoU5XK0QqAMAiF4VyudLWd93/b5tKCIKL/Rs6HEx4NoN5YvfMjzRxkkLEkJl7lgiyJmDWbGBTpc9tViwNQW63NZgDg8wY0v+8Q/fiIvgA4ALnEDXVgoXc/AAAAAElFTkSuQmCC",
    "pufferfish": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAA5UExURQAAAH6ovbZ4JqNxF/unDL+EG0Kbuv/JCNiVGjWKqB0sJvr6+vzlvO7Pm0Rv6TRf2tKkTSNPzAAAANilqaEAAAATdFJOU////////////////////////wCyfdwIAAAACXBIWXMAAA7BAAAOwQG4kWvtAAAAaElEQVQoU5XL0Q6AIAiF4RBJNMs87/+wEa7aumn940K+4YRXE4gCOLINxGEmYkkpqYRxgcxliSnGIDyAta6yFFUhmk9ALaWq7dl2B2xtF+kdfXwxAFpveMDezdBzODP0brj6cXH1BcABLFsPEixCTFkAAAAASUVORK5CYII=",
    "tropical_fish": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAnUExURQAAAGkuCbtQLN9ZCvRvIPvYwuuwj++9oSNPzPWKSERv6TRf2gAAAFZOsbEAAAANdFJOU////////////////wA96CKGAAAACXBIWXMAAA7BAAAOwQG4kWvtAAAAUUlEQVQoU5XKQQqAMAxE0TZOmtrO/c+rqQmCIOLfhHmk8NGCKiJrnTnUDUWTAqCCixZIMwNMXRx6bcAORQ8gxxxj+kwgY97AGfcdsh8f2ReQB0YHCqLAcemCAAAAAElFTkSuQmCC",
    "axolotl": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAnUExUReBglPJwk9ZOifzI5//i8zoAbCNPzOmO1TRf2rFXnkRv6dE2dAAAACIiX9QAAAANdFJOU////////////////wA96CKGAAAACXBIWXMAAA7DAAAOwwHHb6hkAAAAWklEQVQoU6WLUQLAIAhCs5bZ4v7nHZptBxgfiE8soMJy0ARSPVaGAEXaFWrim586F8LuRX/5GvsFOlK6GzBMM9PJuAEwoDfNFWC1BXM7ABHDElCW8wVH/wHwAL1tCfVv2RCVAAAAAElFTkSuQmCC",
    "tadpole": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAhUExURTdyZzl2az6Cdjt6bxYKAKZ/XgBKPhRXTJNpRn9NIwAAAOc5HpoAAAALdFJOU/////////////8ASk8B8gAAAAlwSFlzAAAOwwAADsMBx2+oZAAAADRJREFUKFNj4EID5AowMDIxMzMxQ9ggzMTMwsrCxs4E5oBEuRg5ODnYmcFMiAASGBwCXFwA4PUJZIy+ZDUAAAAASUVORK5CYII=",
    "sulfur_cube": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAMAAAAoLQ9TAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAhUExURaF5X49lT///+u36v+3/6uzzkNTUkNGvimROPujikgAAALQL/+EAAAALdFJOU/////////////8ASk8B8gAAAAlwSFlzAAAOwwAADsMBx2+oZAAAABl0RVh0U29mdHdhcmUAUGFpbnQuTkVUIDUuMS4xMhMBR3QAAAC4ZVhJZklJKgAIAAAABQAaAQUAAQAAAEoAAAAbAQUAAQAAAFIAAAAoAQMAAQAAAAIAAAAxAQIAEQAAAFoAAABphwQAAQAAAGwAAAAAAAAAYAAAAAEAAABgAAAAAQAAAFBhaW50Lk5FVCA1LjEuMTIAAAMAAJAHAAQAAAAwMjMwAaADAAEAAAABAAAABaAEAAEAAACWAAAAAAAAAAIAAQACAAQAAABSOTgAAgAHAAQAAAAwMTAwAAAAANmnmpXJtwtfAAAAU0lEQVQoU5XNSw6AQAgD0PkVau9/YMOMOMaVdkGaBwlFkRKpq87RIn1KQGkDA8CUgNoAwHxDJ2EkbgDpTh4JEszptr9IMr9Kgtb+AXhD5sfFdzgBEp8Ih+0dKPgAAAAASUVORK5CYII=",
    "mascara": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAJcEhZcwAADsMAAA7DAcdvqGQAAAAzSURBVDhPYxj6gBFKw8F/IIAysQJGIIAywQCFQ0gzDCAbguECEMBlELrto2AUDBbAwAAAv8EMBLZhZFsAAAAASUVORK5CYII=",
}
AVISO = """Textures in this folder come from BucketLib (https://github.com/cech12/BucketLib).

MIT License

Copyright (c) 2021 cech12

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""
BICHOS = ("cod", "salmon", "pufferfish", "tropical_fish", "axolotl", "tadpole", "sulfur_cube")
IDIOMAS = {"en_us": "Milk", "es_es": "Leche", "es_ar": "Leche", "es_mx": "Leche"}

partes = []
for i, o in sorted(cubos.items()):
    ns, n = i.split(":"); pasos = dict(o.args[1].campos.get("pasos", []))
    num = {k: valor(a[0]) for k, a in pasos.items() if len(a) == 1}
    def cabe(t): return num.get("maxTemperature") is None and num.get("minTemperature") is None or (num.get("maxTemperature") is None or t <= num["maxTemperature"]) and (num.get("minTemperature") is None or t >= num["minTemperature"])
    def rompe(t): a, b = num.get("upperCrackingTemperature"), num.get("lowerCrackingTemperature"); return a is not None and t >= a or b is not None and t <= b
    def quema(t): a = num.get("burningTemperature"); return a is not None and t >= a
    sobra = sorted(set(pasos) - {"upperCrackingTemperature", "lowerCrackingTemperature", "burningTemperature", "maxTemperature", "minTemperature", "milking", "disableMilking", "entityObtaining", "disableEntityObtaining", "blockObtaining", "disableBlockObtaining", "stacksTo"})
    if sobra: print(f"cubos: {i} tiene propiedades sin reproducir: {', '.join(sobra)}")
    ordena = "disableMilking" not in pasos and ("milking" not in num or bool(num["milking"]))
    bichos = "disableEntityObtaining" not in pasos and ("entityObtaining" not in num or bool(num["entityObtaining"]))
    bloques = "disableBlockObtaining" not in pasos and ("blockObtaining" not in num or bool(num["blockObtaining"]))

    escribir(carry/f"data/{ns}/sunrise/item/{n}.json", {"template": "minecraft:paper", "max_stack_size": num.get("stacksTo") or 16})

    # Dibujos: el vacío, y según lo que lleve.
    f = f"assets/{ns}/items/{n}.json"
    try: tex = json.loads(z.read(f))["model"]["textures"]
    except (KeyError, ValueError): tex = {}
    if "base" not in tex: print(f"cubos: {i} sin dibujo base: se queda sin declarar el dibujo"); continue
    propia = f"assets/{ns}/textures/item/cubo"; (carry/propia).mkdir(parents=True, exist_ok=True)
    for k, v in DIBUJOS.items(): (carry/propia/f"{k}.png").write_bytes(base64.b64decode(v))
    (carry/propia/"license_bucketlib.txt").write_text(AVISO, encoding="utf-8")
    def plano(nombre, capas):
        escribir(carry/f"assets/{ns}/models/item/cubo/{n}_{nombre}.json", {"parent": "minecraft:item/generated", "textures": {f"layer{k}": t for k, t in enumerate(capas)}})
        return {"type": "minecraft:model", "model": f"{ns}:item/cubo/{n}_{nombre}"}
    casos = []
    for que, t, fluido in (("agua", 300, "minecraft:water"), ("lava", 1300, "minecraft:lava")):
        base = tex.get("crackedBase", tex["base"]) if rompe(t) else tex["base"]
        casos.append({"when": que, "model": {"type": "neoforge:fluid_container", "fluid": "minecraft:empty", "textures": {"base": base, "fluid": f"{ns}:item/cubo/mascara"}}})
    casos.append({"when": "leche", "model": plano("leche", [tex["base"], f"{ns}:item/cubo/milk"])})
    casos.append({"when": "nieve", "model": plano("nieve", [tex["base"], f"{ns}:item/cubo/powder_snow"])})
    casos += [{"when": b, "model": plano(b, [tex["base"], f"{ns}:item/cubo/{b}"])} for b in BICHOS]
    escribir(carry/f, {"model": {"type": "minecraft:select", "property": "minecraft:custom_model_data", "cases": casos, "fallback": plano("vacio", [tex["base"]])}})

    # La leche no es un líquido del juego: su nombre lo ponía la librería.
    for idioma, leche in IDIOMAS.items():
        l = carry/f"assets/{ns}/lang/{idioma}.json"
        if l.is_file() or idioma == "en_us":
            d = leer(l) if l.is_file() else {}; d.setdefault("tag.fluid.c.milk", leche); escribir(l, d)
    en = carry/f"assets/{ns}/lang/en_us.json"; titulo = f"item.{ns}.{n}.entity" in (leer(en) if en.is_file() else {})

    # Lo que se apartó o se vació porque faltaba el objeto: sus recetas y sus etiquetas.
    for p in (salida/"outside/data").glob("*/recipe/**/*.json"):
        r = leer(p).get("result")
        if (r.get("id") if isinstance(r, dict) else r) == i:
            q = carry/p.relative_to(salida/"outside"); q.parent.mkdir(parents=True, exist_ok=True); shutil.copy(p, q)
    for e in z.namelist():
        x = e.split("/")
        if len(x) > 4 and x[0] == "data" and x[2] == "tags" and x[3] == "item" and e.endswith(".json") and i in json.loads(z.read(e)).get("values", []):
            d = leer(carry/e) if (carry/e).is_file() else {"values": []}
            if i not in d["values"]: d["values"].append(i); escribir(carry/e, d)
    # La tarta de BucketLib admite la leche de sus cubos.
    if ordena:
        leche = {"type": "neoforge:components", "items": i, "components": {"minecraft:custom_data": {"cubo": "leche"}}, "strict": False}
        escribir(carry/f"data/{ns}/recipe/cake_from_{n}.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["FFF", "BEB", "CCC"],
                 "key": {"F": leche, "B": "minecraft:sugar", "C": "minecraft:wheat", "E": "#minecraft:eggs"}, "result": {"count": 1, "id": "minecraft:cake"}})

    liquido = lambda t: f"cubo::Liquido {{ cabe: {rs(cabe(t))}, rompe: {rs(rompe(t))}, quema: {rs(quema(t))} }}"
    partes.append(f"""        let clave = r.item_key("{i}");
        let (agua_clave, lava_clave) = (r.fluid_key("minecraft:water"), r.fluid_key("minecraft:lava"));
        r.item_part(clave, cubo::Cubo {{ id: "{i}", agua: {liquido(300)}, lava: {liquido(1300)}, agua_clave, lava_clave, ordena: {rs(ordena)}, bichos: {rs(bichos)}, bloques: {rs(bloques)}, titulo_bicho: {rs(titulo)} }});""")

if partes:
    escribir(salida/"piezas/cubo.json", {"modulo": "cubo", "nombre": "Cubo", "cuenta": len(partes), "partes": "\n".join(partes)})
    print("cubos:", sorted(cubos))
