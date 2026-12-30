#!/usr/bin/env python3
"""licencia.py MOD.jar: para la conversión si el mod, o solo sus dibujos, no son libres.
Mira los datos del mod y los archivos de licencia: muchos mods tienen el código abierto y los dibujos no."""
import os, re, sys, zipfile

z = zipfile.ZipFile(sys.argv[1]); malo, codigo = [], []
CERRADA = r"all[ -]rights[ -]reserved|\bARR\b"
for n in z.namelist():
    datos = re.fullmatch(r"META-INF/(neoforge\.)?mods\.toml|fabric\.mod\.json", n)
    # Las de otros programas que lleva dentro (META-INF/licenses) no cuentan.
    if not datos and not (re.search(r"(licen[sc]e|copying)[^/]*$", n, re.I) and not n.endswith((".class", "/")) and not n.startswith("META-INF/licenses/")): continue
    t = z.read(n).decode("utf-8", "ignore")
    if datos:
        l = re.search(r'"?license"?\s*[=:]\s*"([^"]*)', t); print(f"licencia en {n}: {l[1] if l else 'no la dice'}")
        t = l[1] if l else ""
    # La MIT antigua y la BSD dicen «All rights reserved» y luego dan permiso: esas valen.
    if re.search(CERRADA, t, re.I) and not re.search(r"Permission is hereby granted|Redistribution and use in source", t) or re.search(r"\b(CC-)?BY-(NC|ND)\b", t): (codigo if datos else malo).append(n)
if codigo:
    print(f"PARADO: el mod entero tiene derechos reservados o uso limitado, según {codigo}. Hace falta permiso del autor: LICENCIA_OK=1"); sys.exit(4)
if malo and os.environ.get("REFERENCIA"): print(f"solo por referencia: partes cerradas según {malo}; conviene preguntar al autor antes de publicarlo")
elif malo and os.environ.get("INVENTA"): print(f"dibujos cerrados según {malo}: el .smod lleva otros inventados y ninguno del original; conviene preguntar al autor antes de publicarlo")
elif malo:
    print(f"PARADO: hay partes con derechos reservados o uso limitado, según {malo}. Con INVENTA=1 se hacen dibujos nuevos; con REFERENCIA=1 el .smod no las lleva (apunta al .jar); con permiso del autor, LICENCIA_OK=1"); sys.exit(4)
