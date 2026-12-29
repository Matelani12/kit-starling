#!/bin/bash
# El núcleo no menciona ninguna mecánica ni ningún mod. Falla si encuentra algo.
R=${1:-$(cd "$(dirname "$0")/.." && pwd)}; [ -d "$R/puente" ] || R=/home/user/puente-starling
PALABRAS='metal|material|aspect|temperatur|calent|grados|lingot|ingot|esta[ñn]o|\btin\b|c:ing|prueba|tinker|thaum|twilight|creature|telekin|sonoro'
# `#[cfg(test)]` no cuenta como mención; las pruebas tampoco pueden nombrar mecánicas.
if grep -rniE "$PALABRAS" "$R"/puente/src/nucleo | grep -v 'mod pruebas\|cfg(test)'; then
  echo "NUCLEO SUCIO"; exit 1
fi
echo "NUCLEO LIMPIO ($(ls "$R"/puente/src/nucleo | tr '\n' ' '))"
