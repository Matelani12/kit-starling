# v8.py TOMA DESDE HASTA : planos de cámara, un fotograma cada vez
exec(open('/home/user/lab/scripts/v3.py').read())
s=lambda t: t*t*(3-2*t)
T={'a':((0.5,160,17,180,24),(0.5,153.2,5.5,180,18),75),'b':((-6.3,152.2,1.4,205,22),(2.6,152.4,1.6,170,24),90)}
A,B,N=T[sys.argv[1]]; t0=time.time(); i=int(sys.argv[2])
while i<min(N,int(sys.argv[3])) and time.time()-t0<95:
    p=[a+(b-a)*s(i/(N-1)) for a,b in zip(A,B)]
    g('command tp @s %.4f %.4f %.4f %.3f %.3f'%tuple(p)); g('wait 3'); g(f'screenshot {V}{sys.argv[1]}/{i:03d}.png'); i+=1
print(i,time.time()-t0)
