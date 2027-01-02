"""One purchase, one or two claims, two or three refunds of which half are taken back: model A against model B after every step, and both against the same
records without the refunds that were taken back.  dense.py FIRST N [charged] [daily]   (charged: on an account with an old unpaid purchase, version 15)"""
from cure import draw
from h import *
import random, collections
import days
charged='charged' in sys.argv; daily='daily' in sys.argv                # daily: one step a day, at its end
def play(rows,make):
    p={**c.RUN,'R':15 if charged else 14,'DAYS':90 if charged else 31,'F':3,'D':3,'N':2 if charged else 1}; k=c.Records(p); ms=[m(**p) for m in make]; odd=None
    rows=sorted(rows,key=lambda x:x[0]); ts=sorted({k.g.START_NS+i*DAY for i in range(88 if charged else 29)}|(set() if daily else {(t//HOUR+1)*HOUR for t,_,_ in rows})); n=0
    def push(r,t,step=0):
        nonlocal odd
        for m in ms: m.push(r)
        if step and len(ms)>1 and odd is None and bytes(ms[0].t)!=bytes(ms[1].t):
            odd=((t-k.g.START_NS)/DAY+1,[(ms[0].kind(h//64),h//64) for h in range(0,len(ms[0].t),64) if ms[0].t[h:h+64]!=ms[1].t[h:h+64]][:4])
    for t,f,_ in rows:
        while n<len(ts) and ts[n]<=t: push(tick(ts[n]),ts[n],1); n+=1
        rs=f(k)
        for x in rs if isinstance(rs,list) else [rs]: push(seal(x[:8]+t.to_bytes(8,'little')+x[16:]),t)
    for t in ts[n:]: push(tick(t),t,1)
    return ms[0],odd
if __name__=='__main__':
    first,N=map(int,sys.argv[1:3]); AB=(joined_a.Model,joined_b.Model)
    for two in (0,1):
      for multi in (0,1):
        res=collections.Counter(); ex=[]; un=[]
        for seed in range(first,first+N):
            rows=draw(random.Random(seed),two,multi); rows=days.shifted(rows) if charged else rows
            a,odd=play(rows,AB)
            if odd: un.append((seed,)+odd)
            gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]; res['runs']+=1
            if not gone: res['none taken back']+=1; continue
            b,_=play([x for x in rows if x[2] not in gone],AB[:1])
            st=lambda m:([(d.state,d.disputed) for d in m.disputes(0)],[q.state for i,q in enumerate(m.refunds(0)) if i not in gone])
            if st(a)!=st(b): res['not judged: another answer']+=1; continue
            s=sum(q.stays for q in a.refunds(0)); res['stays above 0']+=any(q.stays>0 for q in a.refunds(0)); res['stays below 0']+=any(q.stays<0 for q in a.refunds(0))
            net=lambda m:m.ledger(0).posted_balance
            x=net(a)-net(b)
            if charged: x=(a.at(a.P0).posted-a.takes_off(0,a.P0)-sum(d.credited for d in a.disputes(0)))-(b.at(b.P0).posted-b.takes_off(0,b.P0)-sum(d.credited for d in b.disputes(0)))
            res['same' if not x else 'wrong']+=1
            if x: ex.append((seed,x))
        print('charged' if charged else 'free',two+1,'claims','several parts' if multi else 'one part',dict(res),'| A and B differ:',len(un),un[:4],'| wrong:',ex[:12],flush=True)
