exec(open('/home/user/lab/scripts/conv2.py').read().split("print('en CV")[0])
ui=lambda n: g('screenshot '+L+n)
c('tp @s 1.5 200 3.5 180 30'); g('wait 10'); g('interact 1 200 1'); g('wait 10')
if sys.argv[2]=='1':
    toca((415,47)); time.sleep(1.2); con('item replace block 0 200 1 container.0 with coal 40'); time.sleep(2.5); print('apagado, con carbón:',hay()); ui('e0.png'); toca((355,215))
    c('tp @s 1.5 200 2.5 0 50'); g('wait 10'); g('interact 1 200 4'); g('wait 10'); toca((180,215)); g('wait 25'); toca((130,52),(320,52))
    for _ in range(9): toca((429,187))
    toca((180,215)); time.sleep(3); ui('e1.png')
else:
    print('tras reiniciar:',hay()); ui('e2.png'); toca((415,47)); time.sleep(3); print('encendido:',hay()); toca((365,47)); g('wait 5'); ui('e3.png'); toca((365,47)); g('wait 10'); ui('e4.png'); print(open('CV/game/sunrise-mods/puente-reglas.json').read())
