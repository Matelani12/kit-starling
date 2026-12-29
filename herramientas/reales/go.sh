#!/bin/bash
# go.sh DIR "mods" órdenes... : partida limpia (partida.sh) y muestra las órdenes y los fallos de arranque.
cd /home/user/lab; D=$1; M=$2; shift 2; rm -rf $D logs/$D.log
MODS="$M" timeout 560 scripts/partida.sh $D W$D "$@" > logs/$D.ctl 2>&1
grep -E '^(wait-for|command|screenshot)' logs/$D.ctl | cut -c1-150
grep -hE 'refusing|undefined symbol|panicked|crash report|^Sunrise: [a-z_ ]+type .*(not|no )' logs/$D.log | head -4 | cut -c1-250
