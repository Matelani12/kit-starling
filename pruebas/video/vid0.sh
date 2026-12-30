#!/bin/bash
# vid0.sh : servidor VI y jugador VIc en español, 1600x900, con un decorado
cd /home/user/lab; export XDG_RUNTIME_DIR=$PWD/xdg; rm -rf VI VIc; mkdir -p VIc/game VI/game; echo 'lang:es_es
tutorialStep:none
guiScale:3' > VIc/game/options.txt
sed 's/--height 720/--height 900/' scripts/juntos_tel.sh > scripts/juntos_vid.sh; sed 's/juntos_tel/juntos_vid/' scripts/entra.sh > scripts/entra_vid.sh; chmod +x scripts/juntos_vid.sh
mkdir -p VI/game/sunrise-mods
timeout 90 bash scripts/entra_vid.sh VI 3000 25962 "puente prueba_magia prueba_clima prueba_maquinas tconstruct" "wait 3" 2>&1 | tail -1 | cut -c1-80
C=VI/consola
while read -r l; do echo "$l" >> $C; done <<'F'
gamerule advance_time false
gamerule advance_weather false
gamerule spawn_mobs false
gamerule send_command_feedback false
time set 1500
weather clear
gamemode creative Jugador
forceload add -32 -32 31 31
F
sleep 3
while read -r l; do echo "$l" >> $C; done <<'F'
fill -14 150 -14 14 150 14 grass_block
fill -14 151 -14 14 165 14 air
fill -6 150 -6 6 150 6 smooth_quartz
fill -6 150 -6 6 150 6 polished_deepslate outline
fill -6 151 -6 6 154 -6 dark_oak_planks
fill -5 152 -6 5 153 -6 light_blue_stained_glass
setblock -6 151 6 lantern
setblock 6 151 6 lantern
setblock -5 151 -5 potted_azalea_bush
setblock 5 151 -5 potted_azalea_bush
setblock 2 151 -2 furnace[facing=south]
setblock -4 151 -2 chest[facing=south]
setblock -3 151 -2 puente:conversor[facing=east]
setblock -2 151 -2 prueba_magia:cristal
tp Jugador 0.5 151 1.5 180 25
F
sleep 3; tail -5 VI/sv.log | cut -c1-200
