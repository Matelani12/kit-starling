#!/bin/bash
# red.sh DIR "MODS" [PUERTO] ["MODS del invitado"] : dos juegos en red local, uno anfitrión y otro invitado.
cd /home/user/lab; export XDG_RUNTIME_DIR=/home/user/lab/xdg; rm -rf $1 $1b; mkdir -p $1/game $1b/game
rm -f xdg/$1.sock xdg/$1b.sock
SOCK=$XDG_RUNTIME_DIR/$1.sock MODS="$2" setsid timeout 170 scripts/juntos.sh $1 --world FORMAS --creative --name Anfitrion > logs/$1.log 2>&1 &
SOCK=$XDG_RUNTIME_DIR/$1b.sock MODS="${4:-$2}" setsid timeout 170 scripts/juntos.sh $1b --name Invitado > logs/$1b.log 2>&1 &
timeout 100 python3 scripts/auto/red.py $1 ${3:-25571}
