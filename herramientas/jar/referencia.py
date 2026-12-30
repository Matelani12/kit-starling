#!/usr/bin/env python3
"""referencia.py CARRY MOD.jar CARGO_SUNRISE_MOD: deja el mod sin ningún archivo del original y apunta a su .jar.
El juego lee `assets/` y `data/` del .jar exacto (entrada [[jar]] del manifiesto, `cargo sunrise-mod use-jar`).
Se quita todo lo que tenga la misma ruta que en el .jar, también lo retocado por el conversor: un archivo ajeno
corregido sigue siendo ajeno. Lo retocado se avisa, porque el juego usará el original sin corregir."""
import hashlib, json, pathlib, re, subprocess, sys, zipfile

carry, jar, orden = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
z = zipfile.ZipFile(jar); suyos = {n for n in z.namelist() if not n.endswith("/")}
huellas = {hashlib.sha256(z.read(n)).digest(): n for n in suyos if z.getinfo(n).file_size > 2}
def igual(a, b):
    if a == b: return True
    try: return json.loads(a) == json.loads(b)
    except ValueError: return False
quitados, retocados, nuestros = 0, [], []
for p in sorted(x for x in carry.rglob("*") if x.is_file() and x.relative_to(carry).parts[0] not in ("target", "src", ".sunrise")):
    r, d = p.relative_to(carry).as_posix(), p.read_bytes()
    if r in suyos or hashlib.sha256(d).digest() in huellas:   # misma ruta, o el mismo archivo con otro nombre (icon.png)
        if r in suyos and not igual(d, z.read(r)): retocados.append(r)
        p.unlink(); quitados += 1
    elif r.startswith(("assets/", "data/")): nuestros.append(r)
for d in sorted((x for x in carry.rglob("*") if x.is_dir()), reverse=True):
    if not any(d.iterdir()): d.rmdir()
r = subprocess.run([orden, "sunrise-mod", "use-jar", jar], cwd=carry, capture_output=True, text=True)
if r.returncode: sys.exit("use-jar: " + (r.stderr or r.stdout)[-300:])
clases = {}
for n in nuestros: k = re.sub(r"^(assets|data)/[^/]+/", "", n).rsplit("/", 1)[0]; clases[k] = clases.get(k, 0) + 1
print(f"referencia al .jar: {quitados} archivos del original fuera; quedan nuestros {clases}")
print("quien juegue necesita ese .jar en la carpeta del juego, con este nombre: jars/" + hashlib.sha512(pathlib.Path(jar).read_bytes()).hexdigest() + ".jar")
if retocados: print(f"AVISO: {len(retocados)} arreglos perdidos (eran archivos del original): {retocados[:4]}")
