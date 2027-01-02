"""Model A against model B on the runs of `joined_payouts.py without` (disputes and payments that come back in every run): equal tables after every step.
feeab.py FIRST N R FEE"""
from h import *
import joined_payouts as jp, collections
first,N,R,fee=map(int,sys.argv[1:5]); seen=collections.Counter(); wrong=[]
for seed in range(first,first+N):
    par,recs=jp.drawn(seed,R,fee); a,b=joined_a.Model(**par),joined_b.Model(**par); odd=None
    for x in recs:
        a.push(x); b.push(x)
        if x[22]==0xFC and bytes(a.t)!=bytes(b.t):
            odd=(seed,(int.from_bytes(x[8:16],'little')-a.START_NS)/DAY+1,[(a.kind(h//64),h//64) for h in range(0,len(a.t),64) if a.t[h:h+64]!=b.t[h:h+64]][:4]); break
    wrong+=[odd] if odd else []; ys=[y for _,y in a.places(0) if y.state==2]
    seen['runs']+=1; seen['came back']+=len(ys); seen['to a disputed account']+=len(ys)*bool(a.disputed(0)); seen['a fee again']+=sum(y.marks>>2&1 for y in ys); seen['taken back']+=sum(q.state==2 for q in a.refunds(0)); seen['stays not 0']+=sum(q.stays!=0 for q in a.refunds(0)); seen['dead letters']+=len(a.dlq)
print('A against B, version %d, fee %d, seeds %d to %d: %d differ'%(R,fee,first,first+N-1,len(wrong)),wrong[:5],dict(seen))
