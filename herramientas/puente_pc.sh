#!/bin/bash
# puente_pc.sh DESTINO [BUILD] : copia Puente como «Puente PC» para una versión de Sunrise (BUILD, 40 letras;
# sin ella, la misma que Starling). Con BUILD se pone también el cambio del Sunrise nuevo (su PR 8317). El id sigue siendo `puente`: mundos, bloques y otros mods lo buscan así.
# Con SIN8317=1 no pone ese cambio (para versiones de Sunrise anteriores al PR, como la dev-2026-12-02).
set -e
R=$(cd "$(dirname "$0")/.." && pwd); D=$1; B=$2
[ -n "$D" ] && [ ! -e "$D" ] || { echo "di una carpeta que no exista"; exit 1; }
[ -z "$B" ] || [[ $B =~ ^[0-9a-f]{40}$ ]] || { echo "la versión son 40 letras y números"; exit 1; }
cp -r "$R/puente" "$D"; rm -rf "${D:?}/target" "${D:?}/.sunrise" "${D:?}/graphify-out"
sed -i 's/^name = "Puente"$/name = "Puente PC"/' "$D/sunrise-mod.toml"
[ -z "$B" ] || [ -n "$SIN8317" ] || sed -i -e 's/fn cuerpo(_host:/fn cuerpo(host:/' -e 's/^    Some(jugador.entity())$/    jugador.body(host).map(|c| c.entity())/' "$D/src/formas/juego.rs"
[ -z "$B" ] || [ -n "$SIN8317" ] || grep -q 'jugador.body(host)' "$D/src/formas/juego.rs"
[ -z "$B" ] || sed -i "s/^sunrise = \".*\"/sunrise = \"$B\"/" "$D/sunrise-mod.toml"
grep -q '^name = "Puente PC"$' "$D/sunrise-mod.toml" && echo "listo: $(grep -E '^(name|sunrise) ' "$D/sunrise-mod.toml" | tr '\n' ' ')"
