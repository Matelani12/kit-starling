#!/bin/bash
# juntos.sh DIR [args] : arranca puente_prueba + puente, cada uno compilado por separado
# (requiere haber arrancado antes cada uno con run.sh; junta sus carpetas app).
set -e
source /home/user/lab/env.sh
A=$LAB/build/${BASE:-puente_prueba}/target/sunrise-mod/run/app; B=$LAB/build/${OTRO:-puente}/target/sunrise-mod/run/app
D=$LAB/$1; shift
rm -rf $D; mkdir -p $D/game $D/home; cp -r $A $D/app
python3 -I $LAB/scripts/juntar.py $D/app $B
export DISPLAY=:77 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json XDG_RUNTIME_DIR=$LAB/xdg SUNRISE_CONTROL=$LAB/xdg/ctl.sock
export SUNRISE_HOME=$D/home LD_LIBRARY_PATH=$D/app SUNRISE_LOG_STDERR=mod_puente
unset JAVA_TOOL_OPTIONS
exec $D/app/sunrise-client --game-dir $D/game --resources $LAB/starling/.local/sunrise-client/26.3 --control --offscreen --width 854 --height 480 "$@"
