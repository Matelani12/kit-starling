#!/bin/bash
set -e
LAB=/home/user/lab; SRC=/tmp/claude-0/s/232115658983/scratchpad/starling
export RUSTUP_HOME=$LAB/rustup CARGO_HOME=$LAB/cargo
cd $LAB
apt-get update > logs/apt.log 2>&1 || true
apt-get install -y mesa-vulkan-drivers xvfb pkg-config libasound2-dev libudev-dev libxkbcommon-x11-0 libxkbcommon0 libxcursor1 libxi6 libxrandr2 >> logs/apt.log 2>&1
echo APT
rustup toolchain install 1.99.1 --profile minimal > logs/rust.log 2>&1 || [ -x rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/cargo ]
echo RUST
[ -d jdk/jdk-25.0.5.1+2 ] || { curl -sSfL -o jdk.tgz 'https://api.adoptium.net/v3/binary/version/jdk-25.0.5.1%2B2/linux/x64/jdk/hotspot/normal/eclipse'; tar xzf jdk.tgz -C jdk; rm jdk.tgz; }
echo JDK
python3 -I scripts/minecraft.py $LAB/mc $SRC/research-lock.json > logs/mc.log 2>&1
echo MC
