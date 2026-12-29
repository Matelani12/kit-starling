#!/bin/bash
# entra.sh DIR SEG PUERTO "MODS" orden... : servidor DIR y un jugador DIRc que entra; órdenes del jugador al final
cd /home/user/lab; export XDG_RUNTIME_DIR=$PWD/xdg; D=$1; S=$2; P=$3; M=$4; shift 4
(setsid scripts/serv.sh $D $S $P "$M" >/dev/null 2>&1 &)
rm -f xdg/${D}c.sock $D/sv.log
for i in $(seq 60); do grep -q "Done (" $D/sv.log 2>/dev/null && break; sleep .5; done
(SOCK=$PWD/xdg/${D}c.sock MODS="$M" setsid nohup timeout $((S-15)) scripts/juntos_tel.sh ${D}c --name Jugador --server 127.0.0.1:$P > logs/${D}c.log 2>&1 &)
timeout 80 python3 scripts/o.py ${D}c "wait-for loaded --timeout 40" "sleep 1"
echo "op Jugador" >> $D/consola; sleep 3
timeout 40 python3 scripts/o.py ${D}c "$@"
