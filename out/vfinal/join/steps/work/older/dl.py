import sys,collections
sys.path.insert(0,'.')
import joined_check as c, joined_a
for name in ('approval-parts','interest','refunds','front-of-path'):
    gen,lane,lacks=c.FOLDERS[name]; K=collections.Counter()
    for seed in range(100):
        par,recs=gen(seed); a=joined_a.Model(**c.parameters(par)); l=lane.Model(**par)
        for r in recs:
            r=bytes(r); x,y=len(a.dlq),len(l.dlq); a.push(r); l.push(r)
            dx,dy=len(a.dlq)-x,len(l.dlq)-y
            if dx!=dy or dx and a.dlq[-1]!=bytes(l.dlq[-1]):
                K[(par['R'],int.from_bytes(r[20:22],'little'),'joined accepts' if not dx else 'joined refuses' if not dy else 'other', tuple(i for i in range(80,128) if r[i]))]+=1
    print(name,len(K),dict(K))
