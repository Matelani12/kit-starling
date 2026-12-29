# simbolos.py APK_LIB_DIR MOD.so... : todo símbolo de Rust/juego que el mod pide debe existir en el APK oficial.
import subprocess, sys, re
from pathlib import Path
nm = str(next(Path('/home/user/lab/ndk').glob('android-ndk-*/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-nm')))
def syms(f, what):
    out = subprocess.check_output([nm, '-D', what, str(f)], text=True)
    return {l.split()[-1].split('@')[0]: l.split()[-2] for l in out.splitlines() if l.strip()}
have = set()
for f in Path(sys.argv[1]).glob('*.so'): have |= set(syms(f, '--defined-only'))
for mod in sys.argv[2:]:
    und = syms(mod, '--undefined-only')
    rust = [s for s in und if s.startswith('_R')]
    missing = [s for s in rust if s not in have]
    crates = sorted({m for s in rust for m in re.findall(r'Cs[0-9A-Za-z]+_\d+[a-z_0-9]+', s) if True})
    print(Path(mod).name, 'rust sin definir:', len(rust), 'faltan en el APK:', len(missing))
    for s in missing[:8]: print('   ', s[:200])
