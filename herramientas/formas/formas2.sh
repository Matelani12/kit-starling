#!/bin/bash
# formas2.sh DIR "MODS" : conversor, energía, cofre, sucesos del juego y reglas escritas desde el chat.
cd /home/user/lab; D=$1; rm -rf $D; C="command"; M=prueba_maquinas; F="puente:conversor[facing=east]"
q(){ echo "$C maquinas ver 1000 200 $1"; }
MODS="$2" scripts/partida.sh $D FORMAS "$C tp @s 1000.5 201 1008.5" "sleep 3" "$C fill 995 199 995 1012 199 1012 minecraft:stone" "$C tp @s 1003.5 200 1008.5" \
 "$C puente convierte $M:presion puente:energia 1 5" "$C puente convierte puente:energia prueba_magia:mana 100 2" "$C puente convierte puente:energia prueba_magia:mana 1 1" "$C puente convierte objeto:minecraft:coal prueba_magia:mana 1 8" \
 "$C puente une puente:matar puente:niveles 3" "$C puente une puente:romper prueba_clima:sed 4" "$C puente une puente:consumir prueba_magia:aura -7" "$C puente une basura 3" \
 "$C setblock 1000 200 1000 $M:compresor" "$C setblock 1001 200 1000 $F" "$C setblock 1002 200 1000 prueba_magia:cristal" \
 "$C setblock 1000 200 1002 $M:compresor" "$C setblock 1001 200 1002 $F" "$C setblock 1002 200 1002 $M:bateria" "$C setblock 1003 200 1002 $F" "$C setblock 1004 200 1002 prueba_magia:cristal" \
 "$C setblock 1000 200 1004 minecraft:chest" "$C item replace block 1000 200 1004 container.0 with minecraft:coal 15" "$C setblock 1001 200 1004 $F" "$C setblock 1002 200 1004 prueba_magia:cristal" \
 "$C maquinas pon 1000 200 1000 1015" "$C maquinas pon 1000 200 1002 100" "sleep 3" "$C data get block 1002 200 1002" "sleep 24" \
 "$C maquinas ver 1000 200 1000" "$C magia cristal 1002 200 1000" "$C maquinas ver 1000 200 1002" "$C magia cristal 1004 200 1002" "$C magia cristal 1002 200 1004" "$C data get block 1000 200 1004" "$C data get block 1002 200 1002" \
 "$C gamemode survival" "$C setblock 1003 201 1006 minecraft:dirt" "break 1003 201 1006" "$C clima ver" \
 "$C give @s minecraft:golden_apple" "$C magia ver" "use-item --hold 3" "sleep 1" "$C magia ver" \
 "$C summon minecraft:chicken 1003.5 200 1006.8 {NoAI:1b,Health:1f}" "sleep 1" "attack" "sleep 1" "state" "$C gamemode creative" "$C puente quita 1" "$C puente reglas" "$C puente" "interact 1001 200 1002" "sleep 1" "screenshot /home/user/lab/$D.png" > logs/$D.ctl.txt
grep -hE "\[(magia|clima|maquinas|puente)\]|puente: |panick|Unknown|Incorrect|has the following" $D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' > logs/$D.formas.txt
