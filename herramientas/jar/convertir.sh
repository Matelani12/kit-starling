#!/bin/bash
# convertir.sh MOD.jar SALIDA STARLING : de .jar a .smod, sin tocar nada a mano. STARLING es el código de
# Starling con sunrise-port-pack y cargo-sunrise-mod compilados y los recursos preparados (CONVERTIDOR.md).
set -eo pipefail
JAR=$(realpath "$1"); OUT=$(realpath -m "$2"); ST=$(realpath "$3"); H=$(dirname "$(realpath "$0")"); R=$ST/.local/sunrise-client/26.3
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
# Sin un SDK propio (SUNRISE_SDK_BASE) se usa el que publica Sunrise: `cargo sunrise-mod` lo baja solo y comprueba su firma.
[ -n "$SUNRISE_SDK_BASE" ] || export SDK_PUBLICADO=${SDK_PUBLICADO:-814d486a73389a36d02a4e5b1e04e43edd13a439}
[ -e "$OUT" ] && { echo "ya existe: $OUT"; exit 2; }
JAR=$(python3 -I "$H/antiguo.py" "$JAR" "$ST")   # un mod de 1.x: nombres y datos de ahora (uno de 26.3 pasa igual)
[ -n "$LICENCIA_OK" ] || python3 -I "$H/licencia.py" "$JAR"
"$ST/target/release/sunrise-port-pack" check "$JAR" "$OUT" | sed -n 1p | cut -c1-250
python3 -I "$H/propios.py" "$OUT" "$JAR" "$R"
python3 -I "$H/limpiar.py" "$OUT/carry" | tail -9
python3 -I "$H/texturas.py" "$OUT" "$R"
python3 -I "$H/aldeas.py" "$OUT" "$JAR" "$R"
python3 -I "$H/maquinas.py" "$OUT" "$JAR"
python3 -I "$H/macetas.py" "$OUT" "$JAR"
python3 -I "$H/tablas.py" "$OUT" "$JAR" "$R"
python3 -I "$H/traduce.py" "$OUT" "$JAR" "$R" | cut -c1-1200
python3 -I "$H/criaturas.py" "$OUT" "$JAR" objetos
python3 -I "$H/objetos.py" "$OUT" "$JAR" "$R"
python3 -I "$H/mundo.py" "$OUT" "$JAR" "$R"
python3 -I "$H/criaturas.py" "$OUT" "$JAR" "$R" | cut -c1-600
[ ! -f "$H/ollas.py" ] || python3 -I "$H/ollas.py" "$OUT" "$JAR" "$R"
for p in cubos tijeras placas encantos efectos fogones suelo tierras; do [ ! -f "$H/$p.py" ] || python3 -I "$H/$p.py" "$OUT" "$JAR" "$R"; done   # escriben «piezas/*.json»
python3 -I "$H/modelos.py" "$OUT" "$JAR" "$R" | cut -c1-600
python3 -I "$H/gecko.py" "$OUT" "$JAR" "$R" | cut -c1-600
[ ! -f "$H/cesta.py" ] || python3 -I "$H/cesta.py" "$OUT" "$JAR"
python3 -I "$H/codigo.py" "$OUT/carry" "$ST"
python3 -I "$H/condiciones.py" "$OUT" "$JAR" "$R" | cut -c1-600
python3 -I "$H/materiales.py" "$OUT/carry" "$JAR" "$R" | cut -c1-300
python3 -I "$H/pestanas.py" "$OUT" "$JAR" "$R" | cut -c1-600
python3 -I - "$OUT" <<'P'
import json, re, sys
o = sys.argv[1]; c = json.load(open(o + "/check.json")); p = o + "/carry/sunrise-mod.toml"; t = open(p).read()
if c.get("license") and not re.search(r"^license\s*=", t, re.M): open(p, "w").write(re.sub(r"^(version\s*=.*\n)", lambda m: m[1] + f"license = {json.dumps(c['license'])}\n", t, count=1, flags=re.M))
P
python3 -I "$H/informe.py" "$OUT" "$JAR" > "$OUT/informe.txt"
[ -z "$INVENTA" ] || python3 -I "$H/inventar.py" "$OUT" "$JAR" "$R"
[ -z "$REFERENCIA" ] || python3 -I "$H/referencia.py" "$OUT/carry" "$JAR" "$ST/target/release/cargo-sunrise-mod"
cd "$OUT/carry"; M="$ST/target/release/cargo-sunrise-mod"
hacer() { "$M" sunrise-mod "$1" > "$OUT/examen.txt" 2>&1; }
# Un mod con código pide la primera vez el Cargo.lock del juego y no lo encuentra: se copia y se repite.
paso() {
  hacer "$1" && return
  L=$(grep -o '/[^ ]*/game-lock/[0-9a-f]*\.lock' "$OUT/examen.txt" | head -1)
  [ -n "$L" ] && mkdir -p "$(dirname "$L")" && cp "$ST/Cargo.lock" "$L" && hacer "$1"
}
if [ -d src ] && [ -n "$SUNRISE_SDK_BASE" ]; then
  M="$ST/target/debug/cargo-sunrise-mod"  # solo la versión debug acepta un SDK local
  export SUNRISE_SDK_TRUSTED_KEY=$(cat "$SUNRISE_SDK_BASE/developer-key.pub")
else paso check || { grep '^error' "$OUT/examen.txt" | cut -c1-230 | head -8; echo "EXAMEN: rechazado"; exit 1; }; fi
paso build || { grep -E '^error' -A8 "$OUT/examen.txt" | cut -c1-230 | head -40; echo "COMPILAR: falló"; exit 1; }
tail -1 "$OUT/examen.txt"; ls -la "$OUT"/carry/target/sunrise-mod/*.smod
cat "$OUT/informe.txt"
