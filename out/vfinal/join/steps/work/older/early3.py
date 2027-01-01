import sys; sys.path.insert(0,'.')
import numbers_world as w, numbers_a as A
from numbers_a import u
f=w.floor({**w.resolved,'early':0}); print('early 0:',{k:v for k,v in f.items() if 'tried' in k},f['requests_unresolved'],f['records'])
p=w.resolved; recs,par,n=w.generate(p); print({k:v for k,v in w.floor(p).items()})
m=A.Model(**par); far=[]
import collections
clm=collections.Counter()
for r in recs:
    q=m.resolve(r)
    if r[22]==1 and u(r,20,2)==2 and u(q,16,4):
        s=m.auth(u(q,64,4)-1); d=u(r,68,4)-s.network_next; res=A.front_a.result(q)
        far.append((d,res)); 
    m.push(r)
print('furthest above network_next',sorted(far)[-4:], 'claimed',max(d for d,r in far if r==A.front_a.CLAIMED), 'any non-refused', max(d for d,r in far if r!=A.front_a.REFUSED))
