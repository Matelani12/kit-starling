import sys,time; sys.path.insert(0,'/tmp/claude-0/s/300192018221/scratchpad')
from h import G
g=G(sys.argv[1]); g.raw('wait-for loaded --timeout 200'); time.sleep(6)
def P(*a): print(*a,flush=True)
def say(x): 
    print('   >',' | '.join(g.c('prueba_tubo '+x,.6)),flush=True)
for x in ['fill -2 199 -3 27 199 3 minecraft:stone','tp @s 8 204 -6 0 30','gamemode creative']: g.c(x,.6)
for name,p,b,f in [('fundidora',(0,200,0),'tconstruct:seared_melter','molten_iron'),('aleadora',(4,200,0),'tconstruct:scorched_alloyer','molten_iron'),('t.moldeo',(8,200,0),'tconstruct:seared_casting_tank','molten_iron')]:
    g.set(p,b); g.fill_tank(p,f,500); c=f'{p[0]} {p[1]} {p[2]}'; P('==',name,g.tank(p))
    say(f'mete {c} 300 tconstruct:{f}'); P(' ',g.tank(p)); say(f'mete {c} 300 minecraft:lava'); P(' ',g.tank(p)); say(f'saca {c} 200 minecraft:lava'); say(f'saca {c} 200 tconstruct:{f}'); P(' ',g.tank(p)); say(f'check {c} minecraft:water'); P(' ',g.tank(p))
for x in ['fill 20 199 -1 22 201 1 tconstruct:scorched_bricks','fill 21 200 0 21 202 0 minecraft:air']: g.c(x,.6)
g.set((20,200,0),'tconstruct:scorched_drain'); g.set((22,200,0),'tconstruct:scorched_drain'); g.set((21,200,1),'tconstruct:scorched_fuel_tank'); Q=(21,200,-1); g.set(Q,'tconstruct:foundry_controller[facing=north]'); time.sleep(3)
P('== horno chamuscado por desagues'); say('mete 20 200 0 500 tconstruct:molten_iron'); say('mete 22 200 0 300 tconstruct:molten_copper'); P(' ',g.tank(Q)); say('saca 22 200 0 100 tconstruct:molten_iron'); P(' ',g.tank(Q)); say('doble 20 200 0 22 200 0'); say('check 20 200 0 tconstruct:molten_iron'); P(' ',g.tank(Q))
g.raw('quit')
