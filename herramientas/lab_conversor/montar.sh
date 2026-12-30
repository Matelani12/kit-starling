#!/bin/bash
# montar.sh : monta el laboratorio en /home/user/lab desde cero (Linux, ~1-1,5 h; sobre todo el SDK).
# Reúne órdenes que funcionaron por separado el 29-12-2026; el guion entero no se ha ejecutado de una vez.
# Lanzarlo en segundo plano y mirar lab/logs. Se puede repetir: salta lo que ya está.
set -e
LAB=/home/user/lab; KIT=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p $LAB/logs $LAB/scripts $LAB/jdk $LAB/ndk; cd $LAB
cp -r $KIT/herramientas/* scripts/; cp scripts/env.sh .; chmod +x scripts/*.sh scripts/*/*.sh
apt-get update > logs/apt.log 2>&1
apt-get install -y mesa-vulkan-drivers xvfb pkg-config libasound2-dev libudev-dev \
  libxkbcommon-x11-0 libxkbcommon0 libxcursor1 libxi6 libxrandr2 >> logs/apt.log 2>&1
[ -d starling ] || git clone -q --depth 1 --branch v0.9.3 https://github.com/starling-client/starling starling
[ -d mod-builds ] || git clone -q --depth 1 https://github.com/starling-client/mod-builds mod-builds
rustup toolchain install 1.99.1 --profile minimal -c clippy,rust-src > logs/rust.log 2>&1
[ -d jdk/jdk-25.0.5.1+2 ] || { curl -sSfL -o jdk.tgz 'https://api.adoptium.net/v3/binary/version/jdk-25.0.5.1%2B2/linux/x64/jdk/hotspot/normal/eclipse'; tar xzf jdk.tgz -C jdk; rm jdk.tgz; }
python3 -I scripts/minecraft.py $LAB/mc $LAB/starling/research-lock.json > logs/mc.log 2>&1
source env.sh; cd starling
[ -d $LAB/sdk ] || bash tools/developer_sdk.sh $LAB/sdk > ../logs/sdk.log 2>&1
CARGO_TARGET_DIR=$PWD/target cargo build -q -p cargo-sunrise-mod > ../logs/csm.log 2>&1
[ -d .local/sunrise-client/26.3 ] || CARGO_TARGET_DIR=$PWD/target cargo run --release -q -p sunrise-prepare -- \
  --prepare --server-jar $LAB/mc/server.jar --minecraft-dir $LAB/mc > ../logs/prepare.log 2>&1
cd $KIT
for m in puente puente_prueba puente_prueba_b; do $LAB/scripts/build.sh $PWD/$m $m; done
$LAB/scripts/preparar_apps.sh puente puente_prueba puente_prueba_b
pgrep -f 'Xvfb :77' > /dev/null || (nohup Xvfb :77 -screen 0 1280x720x24 > $LAB/logs/xvfb.log 2>&1 &)
MODS="puente puente_prueba puente_prueba_b" $LAB/scripts/partida.sh T1 W1 "command puente_prueba" "command puente"
grep 'Total' $LAB/logs/T1.puente.txt && touch $LAB/LISTO   # debe decir 17 OK, 0 FALLO
