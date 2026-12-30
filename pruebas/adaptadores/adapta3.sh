#!/bin/bash
# adapta.sh DIR PUERTO : crisol de Thaumcraft -> conversor -> quemador de Create, solo con archivos de datos
cd /home/user/lab; D=$1; [ -n "$D" ] && rm -rf "./$D"; mkdir -p $D/game/SERV/datapacks $D/game/world
cp -r adapt $D/game/SERV/datapacks/adapta
printf '{"pack":{"description":"adapta","min_format":88,"max_format":9999,"pack_format":88}}' > $D/game/SERV/datapacks/adapta/pack.mcmeta
(timeout 75 scripts/serv.sh $D 70 $2 "${MODS:-puente_u create_u thaumcraft_u}" >/dev/null 2>&1 &)
for i in $(seq 70); do grep -qE "Done \(|refusing" $D/sv.log 2>/dev/null && break; sleep .5; done; sleep 1; C=$D/consola
o() { echo "$*" >> $C; sleep .15; }
o "datapack list"; o "forceload add 0 0 15 15"; sleep 1.5; o "fill 0 198 0 15 206 15 air"
# con conversor (z=8) y sin él, de control (z=12)
o "setblock 4 200 8 thaumcraft:crucible"; o "setblock 5 200 8 puente:conversor[facing=east]"; o "setblock 6 200 8 create:blaze_burner[blaze=smouldering]"
o "setblock 4 200 12 thaumcraft:crucible"; o "setblock 6 200 12 create:blaze_burner[blaze=smouldering]"
for z in 8 12; do o "data merge block 4 200 $z {Heat:150,Water:900}"; o "data merge block 6 200 $z ${N:-{BurnerState:{Fuel:1,Remaining:500\}\}}"; done
# al revés (z=4): sacar fuego del quemador y llenar de agua el crisol
o "setblock 4 200 4 create:blaze_burner[blaze=smouldering]"; o "setblock 5 200 4 puente:conversor[facing=east]"; o "setblock 6 200 4 thaumcraft:crucible"
o "data merge block 6 200 4 {Water:0}"; o "data merge block 4 200 4 {BurnerState:{Fuel:1,Remaining:3000}}"
for i in 1 2 3 4 5 6; do o "say t$i"; for z in 8 12; do o "data get block 4 200 $z Heat"; o "data get block 6 200 $z ${K:-BurnerState.Remaining}"; done; o "data get block 4 200 4 BurnerState.Remaining"; o "data get block 6 200 4 Water"; sleep 1.2; done
for p in "6 200 8" "6 200 12" "4 200 4"; do for h in none smouldering fading kindled seething; do o "execute if block $p create:blaze_burner[blaze=$h] run say $p es $h"; done; done; o "data get block 6 200 8"; o "data get block 6 200 12"; o "puente mecanicas"; o "puente reglas"; o puente; sleep 1.5; o stop; sleep 1
ls $D/game; grep -hE "datapack|block data|\] t[0-9]|adapt|Calor|Fuego|Fallos|Problems|rror|panick|WARN.*puente|Unknown|refusing" $D/sv.log | cut -d']' -f3- | cut -c1-230 | tail -70
