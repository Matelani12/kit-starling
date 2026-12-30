#!/bin/bash
# convertir.sh MOD.jar SALIDA STARLING : de .jar a .smod, sin tocar nada a mano. STARLING es el código de
# Starling con sunrise-port-pack y cargo-sunrise-mod compilados y los recursos preparados (CONVERTIDOR.md).
set -e
JAR=$(realpath "$1"); OUT=$(realpath -m "$2"); ST=$(realpath "$3"); H=$(dirname "$(realpath "$0")"); R=$ST/.local/sunrise-client/26.3
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
[ -e "$OUT" ] && { echo "ya existe: $OUT"; exit 2; }
"$ST/target/release/sunrise-port-pack" check "$JAR" "$OUT" | head -1 | cut -c1-250
python3 -I "$H/propios.py" "$OUT" "$JAR" "$R"
python3 -I "$H/limpiar.py" "$OUT/carry" | tail -1
python3 -I "$H/materiales.py" "$OUT/carry" "$JAR" "$R" | cut -c1-300
python3 -I - "$OUT" <<'P'
import json, re, sys
o = sys.argv[1]; c = json.load(open(o + "/check.json")); p = o + "/carry/sunrise-mod.toml"; t = open(p).read()
if c.get("license") and not re.search(r"^license\s*=", t, re.M): open(p, "a").write(f"license = {json.dumps(c['license'])}\n")
P
cd "$OUT/carry"; "$ST/target/release/cargo-sunrise-mod" sunrise-mod check > "$OUT/examen.txt" 2>&1 || { grep '^error' "$OUT/examen.txt" | cut -c1-230 | head -8; echo "EXAMEN: rechazado"; exit 1; }
"$ST/target/release/cargo-sunrise-mod" sunrise-mod build 2>&1 | tail -1; ls -la "$OUT"/carry/target/sunrise-mod/*.smod
