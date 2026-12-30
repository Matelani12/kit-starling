#!/bin/bash
# Pruebas de la lógica pura del núcleo, sin el juego (crate temporal, sin red).
source /home/user/lab/env.sh
R=$(cd "$(dirname "$0")/.." && pwd); [ -f "$R/puente/src/nucleo/puro.rs" ] || R=/home/user/puente-starling
P=${1:-$R/puente/src/nucleo/puro.rs}; D=$LAB/unidad
mkdir -p $D/src; # datos.rs (complemento de JEI) usa el serde_json que reexporta mod_api: aquí se hace de mod_api.
printf 'extern crate self as mod_api;\npub use serde_json;\n#[path = "%s"]\nmod puro;\n#[path = "%s"]\nmod datos;\nmod auto {\n#[path = "%s"]\npub mod puro;\n}\nmod formas {\n#[path = "%s"]\npub mod puro;\n#[path = "%s"]\npub mod precio;\n}\n#[path = "%s"]\nmod textos;\n#[path = "%s"]\nmod idioma;\nmod propiedades {\n#[path = "%s"]\npub mod puro;\n#[path = "%s"]\npub mod color;\n}\nmod menu {\n#[path = "%s"]\npub mod puro;\n#[path = "%s"]\npub mod tactil_puro;\n}\n' "$P" "$R/puente/src/jei/datos.rs" "$R/puente/src/auto/puro.rs" "$R/puente/src/formas/puro.rs" "$R/puente/src/formas/precio.rs" "$R/puente/src/jei/textos.rs" "$R/puente/src/idioma.rs" "$R/puente/src/propiedades/puro.rs" "$R/puente/src/propiedades/color.rs" "$R/puente/src/menu/puro.rs" "$R/puente/src/menu/tactil_puro.rs" > $D/src/lib.rs
printf '[package]\nname="unidad"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nserde_json="1"\n[workspace]\n' > $D/Cargo.toml
[ -f $D/Cargo.lock ] || cp $LAB/starling/Cargo.lock $D/
cargo test -q --offline --manifest-path $D/Cargo.toml 2>&1 | grep -E "^test |test result|panicked|^error|warning:" 
