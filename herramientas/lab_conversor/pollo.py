exec(open('/home/user/lab/scripts/tartas.py').read().split("def plato(")[0])
sala(); cmd('gamemode creative'); cmd('tp @s 28.5 150 47.5')
def hay(): return re.findall(r'id: "(\w+:\w+)"',c('execute as @e[type=item] run data get entity @s Item'))
for s in (4,3,2,0):
    for modo in ('apoyo','destroy'):
        cmd('kill @e[type=item]'); cmd('setblock 28 149 41 stone'); cmd(f'setblock 28 150 41 {M}roast_chicken_block[servings={s}]'); time.sleep(.2)
        cmd('setblock 28 149 41 air' if modo=='apoyo' else 'setblock 28 150 41 air destroy'); time.sleep(.5); print(s,modo,hay())
