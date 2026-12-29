#!/bin/bash
# MODS="a b c" partida.sh DIR MUNDO ORDEN_CTL... : arranca el juego, entra al mundo, hace las
# órdenes, sale y deja el registro en lab/logs/DIR.log (copia en DIR/home/logs/latest.log).
LAB=/home/user/lab; D=$1; W=$2; shift 2
export XDG_RUNTIME_DIR=$LAB/xdg SOCK=$LAB/xdg/$D.sock; S=$SOCK; rm -f $S
timeout 500 $LAB/scripts/juntos.sh $D --world $W --creative > $LAB/logs/$D.log 2>&1 &
PID=$!
ANCHO=${ANCHO:-200} timeout 450 python3 $LAB/scripts/ctl.py $S "wait-for loaded --timeout 300" "sleep 6" "$@" "quit"
wait $PID
grep -hE "\[Puente\]|\[puente\]|puente: |panicked|registrado|Missing mods|crash" $LAB/$D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' > $LAB/logs/$D.puente.txt
