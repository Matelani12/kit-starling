#!/usr/bin/env python3
# convert.py ID : lab/reales/ID.hmod -> lab/conv/src/ID con lo oficial (mod_lib.adopted de mod-builds:
# parche del port o cambio de nombre; si no hay, la capa Horizon de Starling). Después, union.py.
import sys, zipfile, pathlib, shutil
LAB = pathlib.Path("/home/user/lab")
sys.path[:0] = [str(LAB/"mod-builds/scripts"), str(LAB/"starling/tools")]
import mod_lib, android_native_sdk as sdk
mod = sys.argv[1]
hmod = LAB/f"reales/{mod}.hmod"
base = LAB/"conv/src"; raw = base/f".raw-{mod}"; out = base/mod
for d in (raw, out): shutil.rmtree(d, ignore_errors=True)
zipfile.ZipFile(hmod).extractall(raw)
into = base/f"{mod}.smod"
got = mod_lib.adopted(hmod, raw, into, mod, layer=True)
zipfile.ZipFile(got).extractall(out)
if (out/".starling-horizon").is_file():
    sdk.compat(out)
shutil.rmtree(raw)
