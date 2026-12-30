import sys, json; sys.path.insert(0,'/home/user/lab/scripts/auto')
from g import G
g=G(sys.argv[1]); L='/home/user/lab/logs/'
g('options mods'); g('click-at 100 16')
for l in 'puente': g('type '+l)
g('click-at 100 47'); g('click-at 430 192'); g('wait 8'); g(f'screenshot {L}t1.png')
