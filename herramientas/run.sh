#!/bin/bash
# run.sh NAME [args] : arranca el juego con la copia compilada de lab/build/NAME.
source /home/user/lab/env.sh
export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub)
export CARGO_TARGET_DIR=$LAB/build-target/$1
export DISPLAY=:77 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json XDG_RUNTIME_DIR=$LAB/xdg SUNRISE_CONTROL=$LAB/xdg/ctl.sock
mkdir -p $XDG_RUNTIME_DIR; chmod 700 $XDG_RUNTIME_DIR; unset JAVA_TOOL_OPTIONS
cd $LAB/build/$1; shift
exec $LAB/starling/target/debug/cargo-sunrise-mod sunrise-mod run --resources $LAB/starling/.local/sunrise-client/26.3 -- --control --offscreen --width 854 --height 480 "$@"
