#!/bin/bash
# su.sh : servidor SU con el crisol delante del jugador, un marcador y el mod suelto
cd /home/user/lab; rm -rf SU SUc
timeout 75 bash scripts/entra.sh SU 1500 25961 "puente thaumcraft2 prueba_suelta" "wait 3" 2>&1| tail -1 | cut -c1-100
for x in "gamemode creative Jugador" "time set day" "scoreboard objectives add mana dummy" "scoreboard objectives add vidas health" "scoreboard players set Jugador mana 7" "execute at Jugador run fill ~ ~-1 ~ ~ ~-1 ~2 stone" "execute at Jugador run fill ~ ~ ~ ~ ~2 ~2 air" "execute at Jugador run setblock ~ ~ ~2 thaumcraft:crucible" "execute at Jugador run tp Jugador ~ ~ ~ facing ~ ~0.6 ~2"; do echo "$x" >> SU/consola; done; sleep 1
