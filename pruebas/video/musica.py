# Música propia, hecha con ondas: 44 s, 120 pulsos por minuto
import numpy as np, wave
R=44100; D=44.0; n=int(R*D); out=np.zeros((n,2)); rng=np.random.default_rng(4)
f=lambda m: 440*2**((m-69)/12)
def pon(s,t,v,pan=0.):
    i=int(t*R); s=s[:max(0,n-i)]; out[i:i+len(s),0]+=s*v*(1-pan)/2*1.4; out[i:i+len(s),1]+=s*v*(1+pan)/2*1.4
def pluck(m,d=.7):
    t=np.arange(int(R*d))/R; return (np.sin(2*np.pi*f(m)*t)+.35*np.sin(4*np.pi*f(m)*t)*np.exp(-9*t)+.15*np.sin(6*np.pi*f(m)*t)*np.exp(-14*t))*np.exp(-5.5*t)*np.minimum(1,t*300)
def pad(ms,d):
    t=np.arange(int(R*d))/R; e=np.minimum(1,t/.5)*np.minimum(1,(d-t)/.5)
    return sum(np.sin(2*np.pi*f(m)*t*(1+k))*a for m in ms for k,a in((0,.5),(.003,.35),(-.003,.35)))*e/len(ms)
def bombo():
    t=np.arange(int(R*.35))/R; return np.sin(2*np.pi*(48*t+38*(1-np.exp(-28*t))/28*3))*np.exp(-9*t)
def ruido(d,c):
    t=np.arange(int(R*d))/R; x=rng.normal(size=len(t)); return np.diff(x,prepend=0)*np.exp(-c*t)
def bajo(m,d):
    t=np.arange(int(R*d))/R; return np.tanh(1.6*np.sin(2*np.pi*f(m)*t))*np.minimum(1,t*200)*np.minimum(1,(d-t)*30)
ac=[(57,60,64,69),(53,57,60,65),(48,52,55,64),(55,59,62,67)]   # Am F C G
b=.5
for c in range(22):
    a=ac[c%4]; t0=c*2.0
    if t0>=42: a=ac[2]
    pon(pad(a,2.4),t0-.0,.16)
    fuerte=4<=t0<38
    if t0<42:
        for i in range(8):
            m=a[[0,2,1,3,2,1,3,2][i]]+12; pon(pluck(m),t0+i*.25,.17 if fuerte else .11,(-.5,.5)[i%2]); pon(pluck(m),t0+i*.25+.375,.05,(.7,-.7)[i%2])
    if fuerte:
        for i in range(4): pon(bombo(),t0+i*b,.5); pon(ruido(.05,70),t0+i*b+.25,.05,.3)
        for i in(1,3): pon(ruido(.16,26),t0+i*b,.09)
        for i in range(4): pon(bajo(a[0]-24 if a[0]>50 else a[0]-12,.42),t0+i*b+.02,.17)
for m in (60,64,67,72): pon(pluck(m,2.),42,.2)
for t in (3.4,3.6,3.8): pon(ruido(.1,40),t,.05)
e=np.ones(n); k=int(R*2.2); e[-k:]=np.linspace(1,0,k)**1.5; out*=e[:,None]; out=np.tanh(out*1.1); out*=.85/abs(out).max()
w=wave.open('musica.wav','wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(R); w.writeframes((out*32767).astype('<i2').tobytes())
