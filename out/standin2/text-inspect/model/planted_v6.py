#!/usr/bin/env python3
"""The second table of planted images in proof-design.md 9.8, judged by my invariants and PROOF-1376.  planted_v6.py DIR"""
import sys; sys.path.insert(0,'.'); sys.path.insert(0,sys.argv[1])
import standin_world as w
from cardrules import *
recs,par,*_=w.generate(w.standin); p=Params(**{k:v for k,v in par.items() if k!='R'}); m=Model(6,p); c=0; tot=sum(r[22]==0xFF for r in recs)
for r in recs:
    if m.apply(r)=='checkpoint':
        c+=1
        if c==tot: break
def judge():
    ck=Checker(); ck.well_formed=True; got=sorted({x[0] for x in ck.check(m)})
    fl=[(a,n) for a in range(p.A) for n in range(p.N) for q in [m.approval(a,n)] if q.flags and (q.response!=6 or q.flags!=1)]
    return got+(['approval_flags (PROOF-1376)'] if fl else [])
print('clean image',judge()); old=bytes(m.table)
for name,pl in (('VS3',[(1,32,4,1),(1,38,1,1)]),('VS4',[(997,4,4,15001)]),('flags',[(83,50,1,1)])):
    for s,o,n,v in pl: print(name,'was',int.from_bytes(m.table[64*s+o:64*s+o+n],'little'),end='; '); m.table[64*s+o:64*s+o+n]=v.to_bytes(n,'little')
    print('reported',judge()); m.table[:]=old
