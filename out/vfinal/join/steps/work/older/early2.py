import sys; sys.path.insert(0,'.')
import numbers_world as w
from numbers_a import u
for e in (300,400,500,600):
    p={**w.resolved,'early':e}; f=w.floor(p); recs,par,n=w.generate(p)
    made,tried,ep,kinds={}, {}, 0, set()
    for r in recs:
        if r[22]==0xFF: ep+=1
        if r[22]!=1: continue
        k,v=u(r,20,2),u(r,32,8)
        if k in(1,12) and v not in made:
            made[v]=ep
            if tried.get(v)==ep: kinds.add((w.cls(r),v))
        if k==2: tried[v]=ep
    print(e,f['records'],f['requests'],f['requests_early'],f['requests_unresolved'],f['tried before its creation, both behind one commit'],sorted(c for c,_ in kinds))
