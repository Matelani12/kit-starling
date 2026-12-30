#!/bin/bash
# montar.sh : monta en /home/user/lab lo que necesita el conversor (Linux). Lanzarlo en segundo plano y mirar lab/logs.
# Se puede repetir: salta lo que ya está. Al acabar bien deja lab/LISTO. Los mods de prueba se bajan aparte (MODS.md).
set -e
LAB=/home/user/lab; KIT=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p $LAB/{logs,scripts,jdk,ndk,tmp}; cd $LAB
cp -r $KIT/herramientas/* scripts/; cp -r $KIT/herramientas/lab_conversor/* scripts/; cp scripts/env.sh .; chmod +x scripts/*.sh
export RUSTUP_HOME=$LAB/rustup CARGO_HOME=$LAB/cargo; mkdir -p $CARGO_HOME
(apt-get update; apt-get install -y mesa-vulkan-drivers xvfb pkg-config libasound2-dev libudev-dev libxkbcommon-x11-0 libxkbcommon0 libxcursor1 libxi6 libxrandr2) > logs/apt.log 2>&1 &
A=$!
[ -d starling ] || git clone -q --depth 1 --branch v0.9.3 https://github.com/starling-client/starling starling
[ -d mod-builds ] || git clone -q --depth 1 https://github.com/starling-client/mod-builds mod-builds
[ -e tmp/starling ] || ln -s ../starling tmp/starling
rustup toolchain install 1.99.1 --profile minimal -c clippy,rust-src > logs/rust.log 2>&1 || [ -x $RUSTUP_HOME/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo ]
[ -d jdk/jdk-25.0.5.1+2 ] || { curl -sSfL -o jdk.tgz 'https://api.adoptium.net/v3/binary/version/jdk-25.0.5.1%2B2/linux/x64/jdk/hotspot/normal/eclipse'; tar xzf jdk.tgz -C jdk; rm jdk.tgz; }
python3 -I scripts/minecraft.py $LAB/mc $LAB/starling/research-lock.json > logs/mc.log 2>&1
wait $A || true
export CARGO_BUILD_JOBS=2   # con 4 a la vez se acaban los 15 GB de memoria
source env.sh; cd starling
[ -d $LAB/sdk ] || bash tools/developer_sdk.sh $LAB/sdk > ../logs/sdk.log 2>&1
CARGO_TARGET_DIR=$PWD/target cargo build -q -p cargo-sunrise-mod > ../logs/csm.log 2>&1
CARGO_TARGET_DIR=$PWD/target cargo build --release -p sunrise-game -p sunrise-client-lib --bins -p sunrise-prepare -p sunrise-port-pack -p cargo-sunrise-mod > ../logs/build.log 2>&1
[ -d .local/sunrise-client/26.3 ] || CARGO_TARGET_DIR=$PWD/target cargo run --release -q -p sunrise-prepare -- --prepare --server-jar $LAB/mc/server.jar --minecraft-dir $LAB/mc > ../logs/prepare.log 2>&1
touch $LAB/LISTO
