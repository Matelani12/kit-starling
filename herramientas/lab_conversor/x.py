exec(open('/home/user/lab/scripts/beau.py').read().split("if q=='prep'")[0])
print(cmd('item replace entity @s weapon.mainhand with minecraft:peony 3')); print(str(cmd('data get entity @s SelectedItem'))[:300]); print(str(do('state'))[:700])
pon('lamp_bamboo'); print(str(do('interact 30 150 30'))[:500]); time.sleep(.5); print(st())
