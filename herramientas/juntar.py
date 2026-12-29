# juntar.py APP_DESTINO APP_OTRO : añade al juego de APP_DESTINO la biblioteca del mod de APP_OTRO.
import json, shutil, sys, hashlib
from pathlib import Path
dst, src = Path(sys.argv[1]), Path(sys.argv[2])
a = json.loads((dst/'native-mods.json').read_text()); b = json.loads((src/'native-mods.json').read_text())
have = {l['file']: l for l in a['libraries']}
for l in b['libraries']:
    if l['file'] in have:
        print('compartida', l['file'], 'igual' if have[l['file']]['sha256']==l['sha256'] else 'DISTINTA'); continue
    shutil.copy(src/l['file'], dst/l['file']); a['libraries'].insert(0, l)
    shutil.copytree(src/'sunrise-native-mods'/l['mod'], dst/'sunrise-native-mods'/l['mod']); print('añadida', l['file'], l['mod'])
for f in sorted(src.glob('*.so')):
    g = dst/f.name
    if g.exists() and f.read_bytes()!=g.read_bytes(): print('difiere', f.name)
(dst/'native-mods.json').write_text(json.dumps(a))
