#!/bin/bash
# juego.sh DIR WORLD [extra args] : starts the game in the foreground (run it in background)
LAB=/home/user/lab; SRC=/tmp/claude-0/s/232115658983/scratchpad/starling; D=$LAB/$1; W=$2; shift 2
mkdir -p $D/{game,home,data,config} $LAB/xdg; chmod 700 $LAB/xdg
pgrep -f 'Xvfb :77' >/dev/null || { Xvfb :77 -screen 0 1280x720x24 >$LAB/logs/xvfb.log 2>&1 & }
export DISPLAY=:77 VK_ICD_FILENAMES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -1)
export XDG_RUNTIME_DIR=$LAB/xdg XDG_DATA_HOME=$D/data XDG_CONFIG_HOME=$D/config SUNRISE_CONTROL=$LAB/xdg/p.sock SUNRISE_HOME=$D/home SUNRISE_NO_AUDIO=1
unset JAVA_TOOL_OPTIONS; rm -f $SUNRISE_CONTROL; cd $D
exec $SRC/target/release/sunrise-client --game-dir $D/game --resources $SRC/.local/sunrise-client/26.3 --control --offscreen --width 1280 --height 720 --world $W --creative "$@"
