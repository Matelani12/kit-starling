#!/bin/bash
# formas5.sh DIR : un mod que ensaya y no cumple; nada debe salir gratis ni perderse.
cd /home/user/lab; D=$1; rm -rf $D; mkdir -p $D/game/sunrise-mods; C=command
cat > $D/game/sunrise-mods/puente-reglas.json <<'J'
{"reglas":[
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"media"},"paga":{"prueba_magia:aura":5},"suma":{"puente:niveles":2,"prueba_tramposa:suerte":3}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"efecto"},"paga":{"prueba_magia:aura":5},"efectos":{"nadie:efecto":{"segundos":3}}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"hambre"},"suma":{"puente:comida":-1}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"casi"},"paga":{"prueba_magia:aura":5},"suma":{"puente:comida":3}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"justo"},"paga":{"prueba_magia:aura":5},"suma":{"puente:comida":1}},
 {"convierte":"prueba_maquinas:presion","en":"prueba_tramposa:saco","da":[10,3]}
]}
J
v="command magia ver"; x="command xp query @s levels"; L="command magia lanza"; f="command data get entity @s foodLevel"
MODS="puente prueba_magia prueba_maquinas prueba_tramposa" scripts/partida.sh $D FORMAS "$C tp @s 1000.5 201 1008.5" "sleep 2" "$C fill 995 199 995 1012 199 1012 minecraft:stone" "$C fill 995 200 1000 1012 203 1007 minecraft:air" "$C tp @s 1003.5 200 1008.5" "$C xp set @s 0 levels" "$C puente reglas" "$L casi nada" "sleep 21" "$C puente reglas" "$v" \
 "$L media nada" "$v" "$x" "$L efecto nada" "$v" "$L hambre nada" "$f" "$v" "$L casi nada" "$f" "$v" "$L justo nada" "$f" "$v" \
 "$C setblock 1003 200 1006 prueba_maquinas:compresor" "$C maquinas pon 1003 200 1006 100" "$C setblock 1004 200 1006 puente:conversor[facing=east]" "$C setblock 1005 200 1006 minecraft:gold_block" "sleep 6" "$C maquinas ver 1003 200 1006" "$L media nada" "$v" "$x" "$C puente" > logs/$D.ctl.txt
grep -hE "\[(magia|maquinas|puente|tramposa)\]|panick|experience levels|entity data|Unknown|Incorrect" $D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' | grep -v "^\[CHAT\] *\[\?puente\|  \(puente\|prueba\)\|Tipos\|Funciones\|Detalle\|: gasta\|lanzado\|Conexi\|Recetas" > logs/$D.formas.txt
