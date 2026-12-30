import socket,sys,os
s=socket.socket(socket.AF_UNIX); s.connect(os.environ.get('SOCK','/home/user/lab/xdg/p.sock')); f=s.makefile('rw')
W=int(os.environ.get('W','300'))
for line in sys.argv[1:]:
    f.write(line+'\n'); f.flush(); print(line,'->',f.readline().strip()[:W])
