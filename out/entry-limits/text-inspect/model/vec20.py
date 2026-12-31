"""vec20.py FILE: the author's vectors of version 20 against this model, invariants included."""
import sys,json
from vectors_v4 import diff
from cardrules import *
V=json.load(open(sys.argv[1]))['vectors']; same=rec=0; viol=set(); import collections; c=collections.Counter()
for v in V:
    q=dict(v['params']); R=q.pop('R')
    DEF=dict(LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7,STANDIN_TIMER_MS=2000,STANDIN_MAX_AMOUNT=20000,STANDIN_DAY_SUM=50000,STANDIN_DAY_COUNT=5)
    c['vectors that leave out an older parameter']+=any(k not in q for k in DEF)
    a=[q.pop(k,DEF.get(k)) for k in ('A','START_DAY','DAYS','N','I','RUN_TAG','LATE_FEE_FIRST','LATE_FEE_REPEAT','HOLD_DAYS','STANDIN_TIMER_MS','STANDIN_MAX_AMOUNT','STANDIN_DAY_SUM','STANDIN_DAY_COUNT')]
    if R>=20:
        for k,z in dict(ENTRY_MAX_SWIPED=50000,ENTRY_MAX_KEYED=20000,ENTRY_MAX_ON_FILE=100000,ENTRY_MAX_ONLINE=50000).items():
            if k not in q: q[k]=z; c['vectors without the ceilings, taken as the defaults']+=k.endswith('SWIPED')
    else: q={}
    p=Params(*a,**q); m=Model(R,p); ck=Checker(); c[R]+=1
    for h in v['records']:
        if m.apply(bytes.fromhex(h).ljust(128,b'\0'))=='checkpoint': viol|={x[0] for x in ck.check(m)}
    d=diff(v,m); same+=not d; rec+=len(v['records'])
    if d: print(v['name'],d[:6],flush=True)
print(same,'of',len(V),'vectors,',rec,'records, violated',viol,'versions',dict(c))
