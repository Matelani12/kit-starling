#!/bin/bash
# reales5.sh DIR "MODS" : compatibilidad con los mods de verdad y un tanque de Tinkers' que no sabe de reglas.
cd /home/user/lab; D=$1; rm -rf $D; mkdir -p $D/game/sunrise-mods; C=command
echo '[{"convierte":"fluido:minecraft:lava","en":"prueba_magia:mana","da":[100,5]},{"al_ocurrir":"puente:matar","si":{"criatura":"twilightforest:*"},"suma":{"prueba_magia:aura":-9}}]' > $D/game/sunrise-mods/puente-reglas.json
MODS="$2" scripts/partida.sh $D REAL5 "$C tp @s 1000.5 201 1008.5" "sleep 6" "$C fill 995 199 995 1012 199 1012 minecraft:stone" "$C tp @s 1003.5 200 1008.5" "$C puente_prueba" "sleep 2" "$C puente reglas" "$C puente" \
 "$C setblock 1000 200 1006 tconstruct:seared_ingot_tank" "$C setblock 1001 200 1006 puente:conversor[facing=east]" "$C setblock 1002 200 1006 prueba_magia:cristal" "$C item replace entity @s weapon.mainhand with minecraft:lava_bucket" "sleep 2" "interact 1000 200 1006" "sleep 4" "$C data get block 1000 200 1006" "$C magia cristal 1002 200 1006" "$C puente" > logs/$D.ctl.txt
grep -hE "\[(magia|puente)\]|panick|OK|FALLO|block data|puente: " $D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' | grep -v "^\[CHAT\] .*[Pp]uente" > logs/$D.formas.txt
