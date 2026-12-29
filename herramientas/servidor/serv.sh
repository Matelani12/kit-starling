#!/bin/bash
# serv.sh DIR SEGUNDOS PUERTO "MODS" : servidor dedicado con mods; órdenes por la entrada (DIR/consola)
cd /home/user/lab; source env.sh; D=$LAB/$1
apps=(); for m in $4; do apps+=($LAB/build/$m/target/sunrise-mod/run/app); done
rm -rf $D/app; mkdir -p $D/game $D/home; cp -r ${apps[0]} $D/app
ORDEN="$4" python3 -I scripts/juntar.py $D/app "${apps[@]:1}"
echo eula=true > $D/game/eula.txt; printf 'pause-when-empty-seconds=-1\nonline-mode=false\nwhite-list=false\nenforce-whitelist=false\nserver-ip=127.0.0.1\nserver-port=%s\n' $3 > $D/game/server.properties
export SUNRISE_HOME=$D/home LD_LIBRARY_PATH=$D/app SUNRISE_LOG_STDERR=mod_puente; unset DISPLAY JAVA_TOOL_OPTIONS
cd $D/game
rm -f $D/consola; : > $D/consola
exec timeout $2 $D/app/sunrise-client --game-dir $D/game --resources $LAB/starling/.local/sunrise-client/26.3 --dedicated --nogui --port $3 --world SERV < <(tail -n +1 -f $D/consola) > $D/sv.log 2>&1
