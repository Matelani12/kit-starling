#!/bin/bash
# adapta2.sh DIR PUERTO : exactitud y casos difíciles de los adaptadores (agua del crisol, 7 por 3)
cd /home/user/lab; D=$1; [ -n "$D" ] && rm -rf "./$D"; mkdir -p $D/game/SERV/datapacks
cp -r adapt2 $D/game/SERV/datapacks/adapta
printf '{"pack":{"description":"a","min_format":88,"max_format":9999,"pack_format":88}}' > $D/game/SERV/datapacks/adapta/pack.mcmeta
(timeout 60 scripts/serv.sh $D 55 $2 "puente thaumcraft2" >/dev/null 2>&1 &)
for i in $(seq 70); do grep -qE "Done \(|refusing" $D/sv.log 2>/dev/null && break; sleep .5; done; sleep 1; C=$D/consola
o() { echo "$*" >> $C; sleep .15; }
o "forceload add 0 0 15 15"; sleep 1.5; o "fill 0 198 0 15 206 15 air"
# z=2 normal, z=5 destino casi lleno, z=8 destino recién puesto (sin dato), z=11 origen sin dato, z=14 destino es piedra
for z in 2 5 8 11 14; do B=command_block; [ $z = 11 ] && B=jukebox; o "setblock 4 200 $z minecraft:$B"; o "setblock 5 200 $z puente:conversor[facing=east]"; done
for z in 2 5 8 11; do o "setblock 6 200 $z thaumcraft:crucible"; done; o "setblock 6 200 14 stone"
o "data get block 6 200 8"
o "data merge block 6 200 2 {Water:1}"; o "data merge block 6 200 5 {Water:995}"
for z in 2 5 8 14; do o "data merge block 4 200 $z {SuccessCount:500}"; done
o "setblock 10 200 2 thaumcraft:crucible"; o "setblock 11 200 2 puente:conversor[facing=east]"; o "setblock 12 200 2 thaumcraft:crucible"
N="execute in minecraft:the_nether run"; o "$N forceload add 0 0 15 15"; sleep 1.5; o "$N setblock 4 100 2 command_block"; o "$N setblock 6 100 2 thaumcraft:crucible"; o "$N setblock 5 100 2 puente:conversor[facing=east]"; o "$N data merge block 4 100 2 {SuccessCount:500}"
o "$N setblock 4 100 6 chest{Items:[{Slot:0b,id:\"minecraft:coal\",count:9}]}"; o "$N setblock 5 100 6 puente:conversor[facing=east]"; o "$N setblock 6 100 6 chest"
sleep 11; o "say zterca"; o "data get block 12 200 2 Water"; o "say znether"; o "$N data get block 4 100 2 SuccessCount"; o "$N data get block 6 100 2 Water"; o "$N data get block 4 100 6 Items"; o "$N data get block 6 100 6 Items";  for z in 2 5 8 11 14; do o "say z$z"; o "data get block 4 200 $z SuccessCount"; o "data get block 6 200 $z Water"; done
o "setblock 6 200 2 air"; o "puente rules"; o puente; sleep 1.5; o stop; sleep 1
grep -E "System chat|Server\] z|puente\]|rror|panick|refusing" $D/sv.log | cut -d']' -f3- | grep -E "block data|\] z|No |Yes:|Wrong|turned|apagado|Waiting|adapt|Problems|panick|refus" | cut -c1-200
