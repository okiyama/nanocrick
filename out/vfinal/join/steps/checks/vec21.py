"""The vectors of version 21 played on the joined model of j21.py: which of them come out otherwise than vectors.json says."""
import sys, os, json, hashlib, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import j21
import numbers_check as c
import numbers_a as A
u=A.u
W=json.load(open(os.path.join(c.HERE,'vectors.json')))
print(sorted(W['vectors'][0]['params'])); E=json.load(open(os.path.join(c.HERE,'../entry-limits/vectors.json'))); print(sorted(E['vectors'][0]['params']))
bad={}
for v in W['vectors']:
    if v['params']['R']<21: continue
    recs=[bytes.fromhex(h).ljust(128,b'\0') for h in v['records']]
    p=v['params']; more={**{'STANDIN_DAY%d_SUM'%k:p['STANDIN_DAY_SUM'] for k in (2,3,4)},**{'STANDIN_DAY%d_COUNT'%k:p['STANDIN_DAY_COUNT'] for k in (2,3,4)}}
    try: a,b=A.Model(**p),j21.N(**p,**more)
    except Exception as z: bad[v['name']]=('refused',repr(z)[:80]); continue
    first=None
    for i,r in enumerate(recs):
        b.push(r); a.push(r)
        ta,tb=a.table(),b.table()
        if ta!=tb or [x for x in a.egress]!=[x for x in b.egress] or a.dlq!=b.dlq:
            z=[(k//64,k%64,ta[k],tb[k]) for k in range(len(ta)) if ta[k]!=tb[k]][:4]
            if first is None: first=(i,r[22],u(r,20,2) if r[22]==1 else 0,z,len(a.egress)-len(b.egress),len(a.dlq)-len(b.dlq))
    if first: bad[v['name']]=first
print(len(W['vectors']),'vectors,',len(bad),'otherwise on the joined model')
for k,x in bad.items(): print(k,x)
