#!/bin/bash
# start.sh DIR "mods" WORLD : deja el juego abierto en segundo plano.
export XDG_RUNTIME_DIR=/home/user/lab/xdg SOCK=/home/user/lab/xdg/$1.sock; rm -f $SOCK
MODS="$2" nohup setsid timeout 1800 /home/user/lab/scripts/juntos.sh $1 --world $3 --creative > /home/user/lab/logs/$1.log 2>&1 &
echo $! > /home/user/lab/auto/$1.pid
