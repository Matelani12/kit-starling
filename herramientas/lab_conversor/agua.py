exec(open('/home/user/lab/scripts/aldea.py').read().split("if q=='casa'")[0])
time.sleep(1); do('screenshot /tmp/claude-0/s/232115658983/scratchpad/parti.png'); print('particulas',str(do('particles'))[:200])
cmd('fill 28 150 30 32 150 31 air'); cmd('setblock 30 150 31 minecraft:water')
for b in ('oak_blinds','oak_trellis'):
    cmd('setblock 30 150 31 minecraft:water'); cmd('item replace entity @s weapon.mainhand with beautify:'+b); time.sleep(.3); r=str(do('interact 30 149 31 up'))[:150]; time.sleep(.5); print(b,do('block 30 150 31').get('state'),r); cmd('setblock 30 150 31 air')
