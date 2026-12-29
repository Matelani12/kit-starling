#!/bin/bash
# Pruebas de la lógica pura del núcleo, sin el juego (crate temporal, sin red).
source /home/user/lab/env.sh
R=$(cd "$(dirname "$0")/.." && pwd); [ -f "$R/puente/src/nucleo/puro.rs" ] || R=/home/user/puente-starling
P=${1:-$R/puente/src/nucleo/puro.rs}; D=$LAB/unidad
mkdir -p $D/src; printf '#[path = "%s"]\nmod puro;\n' "$P" > $D/src/lib.rs
printf '[package]\nname="unidad"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nserde_json="1"\n[workspace]\n' > $D/Cargo.toml
[ -f $D/Cargo.lock ] || cp $LAB/starling/Cargo.lock $D/
cargo test -q --offline --manifest-path $D/Cargo.toml 2>&1 | grep -E "^test |test result|panicked|^error|warning:" 
