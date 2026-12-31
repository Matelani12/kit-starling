#!/bin/bash
# conrust.sh CARPETA_DEL_MOD DIR MUNDO : juego con un mod nativo compilado aquí
source /home/user/lab/env.sh; D=$LAB/$2; mkdir -p $LAB/xdg $D/{data,config,home}; chmod 700 $LAB/xdg
export SUNRISE_SDK_BASE=$LAB/sdk SUNRISE_SDK_TRUSTED_KEY=$(cat $LAB/sdk/developer-key.pub)
pgrep -f 'Xvfb :77' >/dev/null || { Xvfb :77 -screen 0 1280x720x24 3>&- 9>&- >$LAB/logs/xvfb.log 2>&1 & }
export DISPLAY=:77 VK_ICD_FILENAMES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -1) XDG_RUNTIME_DIR=$LAB/xdg SUNRISE_CONTROL=$LAB/xdg/p.sock SUNRISE_NO_AUDIO=1
export XDG_DATA_HOME=$D/data XDG_CONFIG_HOME=$D/config SUNRISE_HOME=$D/home; unset JAVA_TOOL_OPTIONS; rm -f $SUNRISE_CONTROL; cd $1
export SUNRISE_CLIENT=/home/user/lab/tmp/starling/target/release/sunrise-client
exec $LAB/starling/target/debug/cargo-sunrise-mod sunrise-mod run $([ -d src ] && echo --resources $LAB/starling/.local/sunrise-client/26.3 --) $([ -d src ] || echo -- --resources $LAB/starling/.local/sunrise-client/26.3) --control --offscreen --width ${ANCHO:-1280} --height ${ALTO:-720} --game-dir $D/game --world $3 --creative
