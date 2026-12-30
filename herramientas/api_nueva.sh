#!/bin/bash
# api_nueva.sh MOD CARPETA : ¿compila ese mod con el Sunrise más nuevo (su `main`)? Solo mira el API, sin el juego.
# CARPETA es de trabajo (unos 700 MB); si ya existe se usa tal cual. La primera vez tarda un par de minutos.
source /home/user/lab/env.sh 2>/dev/null; unset RUSTC_WRAPPER
M=$(realpath "$1"); D=${2:?di una carpeta}
if [ ! -d "$D" ]; then
  git clone -q --depth 1 --filter=blob:none --sparse https://github.com/sunrise-org/sunrise "$D" && cd "$D" || exit 1
  git sparse-checkout set crates tools native-mods data || exit 1
  python3 - <<'P'
import re, os, tomllib
need, q = [], ['crates/sunrise-mod-api']
while q:
    c = q.pop()
    if c in need: continue
    need.append(c); m = tomllib.load(open(c + '/Cargo.toml', 'rb'))
    for k in ('dependencies', 'build-dependencies'):
        q += [os.path.normpath(c + '/' + d['path']) for d in m.get(k, {}).values() if isinstance(d, dict) and 'path' in d]
for c in need:
    x = open(c + '/Cargo.toml').read()
    open(c + '/Cargo.toml', 'w').write(re.sub(r'(?ms)^\[dev-dependencies\].*?(?=^\[|\Z)', '', x))
s = open('Cargo.toml').read()
keep = ''.join(p for p in re.split(r'(?m)^(?=\[)', s) if re.match(r'\[workspace\.(package|dependencies|lints)', p))
open('Cargo.toml', 'w').write('[workspace]\nresolver="2"\nmembers=' + repr(need + ['mod']).replace("'", '"') + '\n' + keep
    + '\n[profile.dev]\ndebug=0\nincremental=false\n[profile.dev.build-override]\nopt-level=1\n')
P
fi
cd "$D" || exit 1; rm -rf ./mod; cp -r "$M" mod; rm -rf mod/.sunrise mod/target mod/Cargo.lock
sed -i 's#path = ".sunrise/sdk/api/crates/sunrise-mod-api"#path = "../crates/sunrise-mod-api"#' mod/Cargo.toml
echo "Sunrise $(git log -1 --format='%h %cs')"
cargo check -p "$(sed -n 's/^name = "\(.*\)"/\1/p' mod/Cargo.toml | head -1)" > check.log 2>&1; r=$?
grep -E "^error" -A1 check.log | grep -v "^--" | paste - - | cut -c1-200; [ $r = 0 ] && echo "COMPILA" || echo "NO COMPILA (ver $D/check.log)"
