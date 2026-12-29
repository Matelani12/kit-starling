#!/bin/bash
# Prepara la comprobación de Android (una vez, ~10 min). Usa LAB/starling y el NDK de LAB/ndk.
set -e
LAB=/home/user/lab; STARLING=$LAB/starling
export RUSTUP_TOOLCHAIN=$(cat $STARLING/tools/ci/rust-version) PATH=$HOME/.cargo/bin:$PATH RUSTFLAGS= RUSTC_WRAPPER=
export JAVA_HOME=$LAB/jdk/jdk-25.0.5.1+2; export PATH=$JAVA_HOME/bin:$PATH
rustup component add rust-src; rustup target add aarch64-linux-android
command -v cargo-ndk >/dev/null || cargo install cargo-ndk --version 3.5.4 --locked
A=$LAB/andr; mkdir -p $A
if [ ! -f "$A/src/functions.json" ]; then
  git clone -q -s "$STARLING" "$A/src"
  cd "$A/src"
  python3 tools/prebuilt_game.py stage "$A/staging" --widen > "$A/stage.log" 2>&1
  cp -a "$(tail -1 "$A/stage.log")/." ./
  python3 tools/android_native_sdk.py prepare
fi
cd "$A/src"
cargo fetch -q || true
RUSTC_BOOTSTRAP=1 cargo fetch -q --manifest-path "$(rustc --print sysroot)/lib/rustlib/src/rust/library/Cargo.toml" || true
[ -x target/host-tools/release/sunrise-android-patch ] || \
  CARGO_TARGET_DIR=$PWD/target/host-tools cargo build --release -q -p sunrise-native-build --bin sunrise-android-patch
echo READY
