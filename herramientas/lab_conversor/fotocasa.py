exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
do('close'); cmd('gamemode spectator'); cmd('time set noon'); cmd('tp @s 6000 150 0'); time.sleep(5); cmd('fill 5985 149 -15 6015 149 15 minecraft:grass_block'); print(c('place template beautify:botanist_house_plains 5996 150 0')); time.sleep(1); cmd('tp @s 5991 156.5 -8 -35 24'); time.sleep(3)
do('screenshot /tmp/claude-0/s/232115658983/scratchpad/casa.png')
