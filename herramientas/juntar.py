# juntar.py APP_DESTINO APP_OTRO... : añade al juego de APP_DESTINO las bibliotecas de los otros mods.
# Con ORDEN="a b c" deja las bibliotecas de esos mods en ese orden de carga.
import json, os, shutil, sys
from pathlib import Path
dst = Path(sys.argv[1])
a = json.loads((dst/'native-mods.json').read_text())
for src in map(Path, sys.argv[2:]):
    b = json.loads((src/'native-mods.json').read_text())
    have = {l['file']: l for l in a['libraries']}
    for l in b['libraries']:
        if l['file'] in have:
            continue
        shutil.copy(src/l['file'], dst/l['file']); a['libraries'].insert(0, l)
        shutil.copytree(src/'sunrise-native-mods'/l['mod'], dst/'sunrise-native-mods'/l['mod']); print('añadida', l['file'])
orden = os.environ.get('ORDEN', '').split()
if orden:
    mios = sorted((l for l in a['libraries'] if l['mod'] in orden), key=lambda l: orden.index(l['mod']))
    a['libraries'] = mios + [l for l in a['libraries'] if l['mod'] not in orden]
    print('orden', [l['mod'] for l in a['libraries']])
(dst/'native-mods.json').write_text(json.dumps(a))
