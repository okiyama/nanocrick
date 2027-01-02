"""Runs drawn so that a late fee which a dispute had given back is charged again at the return of a payment (the kind that joined_payouts.py does not
reach): model A against model B, equal tables after every step, and the invariants of joined_payouts.py (broken) on model A.  again.py FIRST N R"""
from h import *
import random, collections, joined_payouts as jp
first,N,R=map(int,sys.argv[1:4]); seen=collections.Counter(); wrong=[]
at=lambda d,h:c.ns('1 Jan 00:00')+(d-1)*DAY+h*HOUR+600*10**9
for seed in range(first,first+N):
    r=random.Random(seed); par={**c.RUN,'R':R,'DAYS':100,'F':3,'D':3,'N':3,'LATE_FEE_FIRST':3000,'LATE_FEE_REPEAT':4100}; k=c.Records(par)
    x,left=r.choice((20,30,50))*1000,r.choice((1,2,3,10))*1000; payday=r.choice((12,23,25,25,26,28)); paid=left+r.choice((0,0,0,500,-500))
    opens=payday+r.choice((0,1,2)); ends=opens+r.choice((1,2,5,8)); back=ends+r.choice((0,1,2,9,20,35)); other=r.choice((0,5,10,40))*1000; odd=r.random()
    rows=[(c.ns('31 Dec 23:00'),k.open(0,r.choice((100000,300000)),1,r.choice((0,2400,3650)))),(at(1,10),k.buy(0,0,x)),(at(payday,10),k.pay(0,0,paid)),
          (at(opens,12),k.claim(0,0,0,x-left,1,0)),(at(ends,12),k.verdict(0,0,r.choice((x-left,x-left,x-left-1000)))),(at(back,14),k.bounce(0,0,paid,at(payday,10)))]
    if other: rows.append((at(r.choice((2,10,20,28,35)),9),k.buy(0,1,other)))
    if r.random()<.6: rows.append((at(back+r.choice((1,5,15,25)),10),k.pay(0,1,r.choice((1000,5000,12292,12291,30000,90000)))))
    if r.random()<.3: rows+=[(at(back+1,10),k.pay(0,2,1000)),(at(back+8,10),k.bounce(0,2,1000,at(back+1,10)))]
    if r.random()<.4: rows+=[(at(back+r.choice((1,2,10)),16),k.claim(0,1,0,r.choice((1000,2000)),1,0,reason=1)),(at(back+14,16),k.verdict(0,1,1000))]
    if r.random()<.3: rows+=[(at(r.choice((15,30,40)),9),k.refund(0,0,0,r.choice((1000,x))))]
    if r.random()<.15: rows+=[(at(41,9),k.take_back(0,0,1000,2))]
    flat=[(t,y) for t,q in rows for y in (q if isinstance(q,list) else [q])]; flat=sorted(enumerate(flat),key=lambda q:(q[1][0],q[0])); flat=[q for _,q in flat]
    a,b=joined_a.Model(**par),joined_b.Model(**par); gap=r.random()<.3 and r.randint(20,60); n=0; bad=None
    steps=[c.ns('1 Jan 00:00')+j*DAY//2 for j in range(0,200) if not (gap and gap<=j//2<gap+3)]
    for t in steps:
        while n<len(flat) and flat[n][0]<t:
            z=flat[n][1]; z=seal(z[:8]+flat[n][0].to_bytes(8,'little')+z[16:]); a.push(z); b.push(z); n+=1
        a.push(tick(t)); b.push(tick(t))
        if bytes(a.t)!=bytes(b.t):
            bad=(seed,(t-c.ns('1 Jan 00:00'))/DAY+1,[(a.kind(h//64),h//64) for h in range(0,len(a.t),64) if a.t[h:h+64]!=b.t[h:h+64]][:4]); break
    if not bad:
        odd=jp.broken(a,None); bad=(seed,'end',odd) if odd else None
    ys=[y for _,y in a.places(0) if y.state==2]; seen['runs']+=1; seen['returned']+=len(ys); seen['a fee again']+=sum(y.marks>>2&1 for y in ys); seen['interest added']+=sum(y.interest_added>0 for y in ys)
    seen['dead letters']+=len(a.dlq); wrong+=[bad] if bad else []
print('fee charged again, version %d, seeds %d to %d: %d differ'%(R,first,first+N-1,len(wrong)),wrong[:5],dict(seen))
