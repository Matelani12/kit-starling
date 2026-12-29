#!/usr/bin/env python3
# union.py SRC ID : copia de laboratorio en lab/conv/u/ID que se puede juntar en Linux, e imprime su ruta:
# mismas líneas log/serde_json/flate2 en todos (choque de serde), `sunrise =` de v0.9.3 y
# data/<mod>/horizon/ -> sunrise/ (el guion oficial no lo hace y no se registra nada).
import sys, shutil, re, pathlib
src, mod = pathlib.Path(sys.argv[1]), sys.argv[2]
dst = pathlib.Path('/home/user/lab/conv/u')/mod
shutil.rmtree(dst, ignore_errors=True); shutil.copytree(src, dst)
p = dst/'Cargo.toml'; t = p.read_text()
for name, line in [('log','log = "0.4"'), ('serde_json','serde_json = "1"'),
                   ('flate2','flate2 = { version = "=1.1.10", default-features = false, features = ["zlib-rs"] }')]:
    t = re.sub(rf'(?m)^{name}\s*=.*\n', '', t)
    t = t.replace('[dependencies]\n', f'[dependencies]\n{line}\n', 1)
p.write_text(t)
m = dst/'sunrise-mod.toml'
m.write_text(re.sub(r'(?m)^sunrise = "[0-9a-f]{40}"', 'sunrise = "e8f7d1528fd3384287110e52b62f770e0bae0df6"', m.read_text()))
for h in list(dst.glob('data/*/horizon')):
    h.rename(h.with_name('sunrise'))
print(dst)
