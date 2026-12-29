#!/bin/bash
# varias.sh DIR "MODS" : recetas de varios ingredientes, vistas por las propias máquinas.
cd /home/user/lab; D=$1; rm -rf $D; mkdir -p $D/game
MODS="$2" scripts/partida.sh $D FORMAS "sleep 2" "command fundicion" "command mezcladora" "command puente porque calculada" "command reload" "sleep 3" "command mezcladora" "command puente" > logs/$D.ctl.txt
grep -E "\[(fundicion|mezcladora)\]|Fallos|panick|recetas calculadas,|ERROR|WARN.*recipe" $D/home/logs/latest.log | cut -d']' -f3- > logs/$D.varias.txt
