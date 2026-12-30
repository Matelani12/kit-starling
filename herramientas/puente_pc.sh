#!/bin/bash
# puente_pc.sh DESTINO [BUILD] : copia Puente como «Puente PC» para una versión de Sunrise (BUILD, 40 letras;
# sin ella, la misma que Starling). El id sigue siendo `puente`: mundos, bloques y otros mods lo buscan así.
set -e
R=$(cd "$(dirname "$0")/.." && pwd); D=$1; B=$2
[ -n "$D" ] && [ ! -e "$D" ] || { echo "di una carpeta que no exista"; exit 1; }
[ -z "$B" ] || [[ $B =~ ^[0-9a-f]{40}$ ]] || { echo "la versión son 40 letras y números"; exit 1; }
cp -r "$R/puente" "$D"; rm -rf "${D:?}/target" "${D:?}/.sunrise" "${D:?}/graphify-out"
sed -i 's/^name = "Puente"$/name = "Puente PC"/' "$D/sunrise-mod.toml"
[ -z "$B" ] || sed -i "s/^sunrise = \".*\"/sunrise = \"$B\"/" "$D/sunrise-mod.toml"
grep -q '^name = "Puente PC"$' "$D/sunrise-mod.toml" && echo "listo: $(grep -E '^(name|sunrise) ' "$D/sunrise-mod.toml" | tr '\n' ' ')"
