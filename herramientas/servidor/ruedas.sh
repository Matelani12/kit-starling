#!/bin/bash
# ruedas.sh DIR : en un servidor, dos ruedas trituradoras de Create con estaño ajeno y con zinc propio, y una prensa de comparación
cd /home/user/lab; D=$1; rm -rf $D
(timeout 110 scripts/serv.sh $D 90 25598 "puente_u create_u tconstruct_u thaumcraft_u prueba_veta_u" >/dev/null &)
for i in $(seq 90); do grep -qE "Done \(|refusing" $D/sv.log 2>/dev/null && break; sleep .5; done; sleep 2; C=$D/consola
o() { echo "$*" >> $C; sleep .15; }
o "forceload add 0 0 47 15"; sleep 2
for par in "4 prueba_veta:raw_tin" "20 create:raw_zinc" "36 minecraft:raw_iron"; do set -- $par; X=$1
 o "fill $((X-3)) 198 3 $((X+5)) 206 13 air"; o "fill $((X-3)) 197 3 $((X+5)) 197 13 stone"
 o "setblock $X 200 8 create:crushing_wheel[axis=z]"; o "setblock $((X+2)) 200 8 create:crushing_wheel[axis=z]"
 o "setblock $X 200 9 create:creative_motor[facing=north]{ScrollValue:256}"; o "setblock $((X+2)) 200 7 create:creative_motor[facing=south]{ScrollValue:256}"
done; sleep 2
for par in "4 prueba_veta:raw_tin" "20 create:raw_zinc" "36 minecraft:raw_iron"; do set -- $par
 o "summon item $(($1+1)).5 201.6 8.5 {Item:{id:\"$2\",count:8},PickupDelay:32767}"; o "execute if block $(($1+1)) 200 8 create:crushing_wheel_controller run say controlador en $(($1+1))"; done
sleep ${ESPERA:-28}
o "execute as @e[type=item] run data get entity @s Item"; o "execute as @e[type=item] run data get entity @s Pos"; sleep 1.5; o stop; sleep 1
grep -hE "entity data|controlador|rror|refusing|Unknown" $D/game/logs/latest.log | cut -d']' -f3- | cut -c1-170 | tail -40
