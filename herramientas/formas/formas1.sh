#!/bin/bash
# formas1.sh DIR "MODS" : los mods inventados unidos por reglas; todo queda en el registro.
cd /home/user/lab; D=$1; rm -rf $D
P="1000 200 1000"; C="command"
MODS="$2" scripts/partida.sh $D FORMAS "$C tp @s 1000.5 201 1008.5" "sleep 3" "$C fill 995 199 995 1012 199 1012 minecraft:stone" "$C tp @s 1000.5 200 1008.5" \
 "$C puente" "$C puente mecanicas" "$C puente reglas" "$C magia ver" "$C clima ver" \
 "$C magia lanza agua nada" "$C clima ver" "$C magia lanza fuego minecraft:iron_block" "$C clima ver" "$C magia ver" \
 "$C setblock 1000 200 1000 prueba_maquinas:compresor" "$C setblock 1001 200 1000 puente:conversor[facing=east]" "$C setblock 1002 200 1000 prueba_magia:cristal" \
 "$C maquinas pon 1000 200 1000 1015" "sleep 2" "$C maquinas ver 1000 200 1000" "$C magia cristal 1002 200 1000" "sleep 21" "$C maquinas ver 1000 200 1000" "$C magia cristal 1002 200 1000" \
 "$C maquinas pon 1000 200 1008 400" "$C maquinas escape 1000 200 1008" "$C clima ver" "sleep 4" "$C magia ver" "$C clima ver" "$C clima pon 20" "$C puente" > /dev/null
grep -hE "\[(magia|clima|maquinas|puente)\]|puente: |panick|Unknown|Incorrect" $D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' > logs/$D.formas.txt
