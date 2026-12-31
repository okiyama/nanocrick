"""gencmp.py N FIRST: the same streams on the old base and on the fixed one: which tables differ, and do the sums and a restart hold on the fixed one."""
import sys; from gen import *; from cardrules import v11
N,F=int(sys.argv[1]),int(sys.argv[2]); S=[]
for seed in range(F,F+N):
    p,recs,C=build(seed); m=Model(23,p); at=[]
    for r in recs:
        m.apply(r)
        if r[22]==0xFC: at.append(bytes(m.table))
    S.append((seed,p,recs,at))
print('built',flush=True)
import fixbase
dif=[];bad=[];rs=0
for seed,p,recs,at in S:
    m=Model(23,p); n=Model(23,p); w=Shadow(); j=0; first=None
    for r in recs:
        m.apply(r); n.apply(r)
        if r[22]==0xFC:
            w.step(m,seed)
            if first is None and bytes(m.table)!=at[j]:
                k,b,x,y=__import__('three').diff(at[j],bytes(m.table),p); first=(j,k,b)
            j+=1
        if r[22]==0xFF: n=resume(n)
    if bytes(n.table)!=bytes(m.table): rs+=1; print('RESTART',seed)
    if first:
        ag=any(m.dispute(0,k).marks&4 for k in range(p.D)); dif.append(seed); print('differs',seed,'day',first[0],'slot',first[1],'bytes',first[2],'claimed again' if ag else 'NOT claimed again',flush=True)
    if w.bad: bad.append((seed,w.bad[0])); print('SUM',seed,w.bad[0])
print(N,'streams',len(dif),'differ',len(bad),'sums broken',rs,'restarts differ')
