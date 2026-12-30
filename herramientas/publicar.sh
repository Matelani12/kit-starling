#!/bin/bash
# publicar.sh DESTINO : junta en una carpeta nueva solo lo que va en el repositorio público. No sube nada.
set -e
R=$(cd "$(dirname "$0")/.." && pwd); D=$1
[ -n "$D" ] && [ ! -e "$D" ] || { echo "di una carpeta que no exista"; exit 1; }
mkdir -p "$D"; cp -r "$R"/puente/. "$D"/; cp -r "$R"/guia "$R"/CONTRATO.md "$D"/
mkdir -p "$D"/pruebas; cp -r "$R"/pruebas/formas "$D"/pruebas/
rm -rf "$D"/graphify-out "$D"/target "$D"/.sunrise
printf 'target/\n.sunrise/\n' > "$D"/.gitignore
echo "listo: $(find "$D" -type f | wc -l) archivos"
