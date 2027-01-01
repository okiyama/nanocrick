import sys; sys.path.insert(0,'.')
import numbers_streams as st, numbers_a as A
from numbers_a import u
out={}; n=0
for seed in range(60):
    d,recs=st.make(seed)
    if d['R']<21: continue
    n+=1; m=A.Model(**d)
    for r in recs:
        q=m.resolve(r) if not m.ended else r
        ok=r[22]==1 and u(r,20,2)==2 and not m.ended
        if ok and u(q,16,4):
            s=m.auth(u(q,64,4)-1); gap=u(r,68,4)-s.network_next
        k=len(m.dlq); m.push(r)
        if ok and u(q,16,4) and len(m.dlq)==k and gap>=16 and A.front_a.result(q)==A.front_a.CLAIMED: out[seed]=out.get(seed,0)+1
print(n,'streams of version 21 in 60 seeds; with a claimed request out of reach:',out)
