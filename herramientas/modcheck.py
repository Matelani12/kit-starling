# modcheck.py LAB MOD.smod... : la comprobación de paquete de mod-builds (sin compilar).
import sys, tempfile, tomllib
from pathlib import Path
lab = Path(sys.argv[1]); sys.path.insert(0, str(lab/'mod-builds/scripts'))
import mod_lib
known = mod_lib.lock_crates(lab/'starling')
for smod in sys.argv[2:]:
    folder = Path(tempfile.mkdtemp(dir=lab))
    mod_lib.unpack(Path(smod), folder)
    names = [n for n in ('sunrise-mod.toml', 'starling-mod.toml', 'hearth-mod.toml') if (folder/n).is_file()]
    manifest = tomllib.loads((folder/names[0]).read_text())
    try:
        mod_lib.check(manifest, mod_lib.native_of(folder, manifest), folder, known, True)
        print(Path(smod).name, 'ACEPTADO')
    except mod_lib.Refused as e:
        print(Path(smod).name, 'RECHAZADO:', e)
