#!/bin/bash
# MODS="a b c" juntos.sh DIR [args] : arranca juntos mods compilados por separado, en ese orden
# (cada uno preparado antes con `run.sh NOMBRE --help`, que monta su carpeta app).
set -e
source /home/user/lab/env.sh
D=$LAB/$1; shift
apps=(); for m in $MODS; do apps+=($LAB/build/$m/target/sunrise-mod/run/app); done
rm -rf $D/app; mkdir -p $D/game $D/home; cp -r ${apps[0]} $D/app
ORDEN="${ORDEN:-$MODS}" python3 -I $LAB/scripts/juntar.py $D/app "${apps[@]:1}"
export DISPLAY=:77 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json XDG_RUNTIME_DIR=$LAB/xdg SUNRISE_CONTROL=${SOCK:-$LAB/xdg/ctl.sock}
export SUNRISE_HOME=$D/home LD_LIBRARY_PATH=$D/app SUNRISE_LOG_STDERR=mod_puente
unset JAVA_TOOL_OPTIONS
exec $D/app/sunrise-client --game-dir $D/game --resources $LAB/starling/.local/sunrise-client/26.3 --control --offscreen --width 854 --height 480 "$@"
