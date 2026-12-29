#!/bin/bash
# build.sh SRC_MOD NAME : copia el mod y lo compila solo (nunca en el original).
source /home/user/lab/env.sh
export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub)
rm -rf $LAB/build/$2; mkdir -p $LAB/build $LAB/logs; cp -r $1 $LAB/build/$2; cd $LAB/build/$2
export CARGO_TARGET_DIR=$LAB/build-target/$2
build() { $LAB/starling/target/debug/cargo-sunrise-mod sunrise-mod build --update-lock > $LAB/logs/b-$2.log 2>&1; }
build "$@" && { tail -3 $LAB/logs/b-$2.log; exit 0; }
# La primera vez pide el Cargo.lock del juego (da 404): se pone y se repite.
LOCK=$(grep -o '/root/[^ ]*/game-lock/[0-9a-f]*\.lock' $LAB/logs/b-$2.log | head -1)
[ -n "$LOCK" ] && mkdir -p $(dirname $LOCK) && cp $LAB/starling/Cargo.lock $LOCK && build "$@"
s=$?; [ $s = 0 ] && tail -3 $LAB/logs/b-$2.log || grep -E "^(error|warning)" -A14 $LAB/logs/b-$2.log | head -60
exit $s
