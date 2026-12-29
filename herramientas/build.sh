#!/bin/bash
# build.sh SRC_MOD NAME : copia el mod y lo compila solo (nunca en el original).
source /home/user/lab/env.sh
export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub)
rm -rf $LAB/build/$2; mkdir -p $LAB/build; cp -r $1 $LAB/build/$2; cd $LAB/build/$2
export CARGO_TARGET_DIR=$LAB/build-target/$2
$LAB/starling/target/debug/cargo-sunrise-mod sunrise-mod build
