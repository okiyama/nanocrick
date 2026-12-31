import sys; from gen import *; import three
from cardrules import v11
seed=int(sys.argv[1]); p,recs,C=build(seed); m=Model(23,p); at=[]
for r in recs:
    m.apply(r)
    if r[22]==0xFC: at.append(bytes(m.table))
import fixbase
n=Model(23,p); j=0
for r in recs:
    n.apply(r)
    if r[22]==0xFC:
        if bytes(n.table)!=at[j]:
            m.table=bytearray(at[j]); print('day',j,three.diff(at[j],bytes(n.table),p))
            for M in (m,n): print([(d.k,d.state,d.reason,d.disputed,d.credited,d.opened_on,d.closed_cycle,d.marks) if hasattr(d,'k') else d.fields() for d in (M.dispute(0,k) for k in range(p.D)) if d.legs]); print(M.ledger(0).fields())
            break
        j+=1
