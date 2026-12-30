# limpia.sh MUNDO : juego como lo tendría un jugador, sin herramientas de crear mods
cd /home/user/lab; source env.sh; D=$LAB/limpia; R=/tmp/claude-0/s/232115658983/scratchpad/starling
export DISPLAY=:77 VK_ICD_FILENAMES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -1) XDG_RUNTIME_DIR=$LAB/xdg SUNRISE_CONTROL=$LAB/xdg/p.sock SUNRISE_NO_AUDIO=1 XDG_DATA_HOME=$D/data XDG_CONFIG_HOME=$D/config SUNRISE_HOME=$D/home; unset JAVA_TOOL_OPTIONS
for i in $(seq 15); do [ -S xdg/p.sock ] || break; sleep 1; done
(timeout 40 $R/target/release/sunrise-client --resources $LAB/starling/.local/sunrise-client/26.3 --control --offscreen --width 320 --height 180 --game-dir $D/game --world $1 --creative > logs/limpia_$1.log 2>&1 &) ; for i in $(seq 30); do [ -S xdg/p.sock ] && break; sleep 1; done; for i in $(seq 12); do sleep 2; timeout 4 python3 -I scripts/c.py "state" 2>/dev/null | cut -c1-20000 > logs/estado.txt; grep -q '"screen":"playing"' logs/estado.txt && grep -q 'started again' logs/limpia_$1.log && break; done
grep -o '"screen":"[a-z_]*"' logs/estado.txt | head -1
timeout 8 python3 -I -c "
exec(open('/home/user/lab/scripts/prueba.py').read().split('blocks=')[0])
print(cmd('setblock 0 200 0 stoneworks:andesite_bricks'))" 2>&1 | tail -1 | cut -c1-300
timeout 5 python3 -I scripts/c.py "screenshot /home/user/lab/limpia_$1.png" | cut -c1-60
timeout 5 python3 -I scripts/c.py quit | cut -c1-30
