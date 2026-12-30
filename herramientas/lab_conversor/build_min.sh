#!/bin/bash
set -e
LAB=/home/user/lab; SRC=/tmp/claude-0/s/232115658983/scratchpad/starling
export RUSTUP_HOME=$LAB/rustup CARGO_HOME=$LAB/cargo RUSTUP_TOOLCHAIN=1.99.1 CARGO_TARGET_DIR=$SRC/target
export JAVA_HOME=$LAB/jdk/jdk-25.0.5.1+2; export PATH=$JAVA_HOME/bin:$PATH
cd $SRC
cargo build --release -p sunrise-game -p sunrise-client-lib --bins -p sunrise-prepare > $LAB/logs/build.log 2>&1
echo BUILT
cargo run --release -q -p sunrise-prepare -- --prepare --server-jar $LAB/mc/server.jar --minecraft-dir $LAB/mc > $LAB/logs/prepare.log 2>&1
echo PREPARED
