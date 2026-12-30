exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
cmd('gamemode creative'); cmd('tp @s 30.5 150 27.6 0 10'); time.sleep(4); time.sleep(1); cmd('data merge entity @e[type=villager,limit=1,sort=nearest] {NoAI:1b}'); cmd('tp @e[type=villager,limit=1,sort=nearest] 30.5 150 29.5'); cmd('gamemode creative'); cmd('tp @s 30.5 150 27.6 0 10'); time.sleep(3); time.sleep(1.5)
do('look-at 30.5 151.3 29.5'); s=do('state'); i=s['looking_at']['entity']['id']; print(str(do('mouse right click'))[:200])
time.sleep(1.5); m=do('state').get('menu') or {}
print(str(do('screen'))[:300]); print(str(do('inventory'))[:900]); print(c('data get entity @e[type=villager,limit=1,sort=nearest] Offers.Recipes')); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/trato.png'); do('close')
