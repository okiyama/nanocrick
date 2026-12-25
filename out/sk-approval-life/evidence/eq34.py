import random
from model import *
H=3600*10**9; same=ex=0
for it in range(4000):
    seed=random.random(); T=[]; expired=False
    for R in (3,4):
        r=random.Random(seed); m=M(R=R,HOLD=7); m.open(m.OPEN,0,50000,1); t=m.STARTN; m.tick(t)
        while t<m.END:
            for _ in range(r.choice([0,0,1,2])):
                n=r.randrange(4); x=r.choice([100,5000,30000]); k=r.randrange(4)
                if k==0: m.request(t,0,n,x)
                elif k==1: m.record(t,0,n,x)
                else: m.clearing(t,0,n,x)
            t=min(m.END,t+r.choice([1,5,24])*H); m.tick(t); expired|=any(p['state']==4 for p in m.ap[0])
        T.append((m.w,m.au,m.le,m.st,m.ap,m.eg))
    if expired: ex+=1
    else: assert T[0]==T[1]; same+=1
print('no expiry, equal:',same,' with expiry:',ex)
