"""Cures for two refunds that only together return what was disputed (credit-balance-design.md §17 item 11).
Random runs on one purchase, one or two disputes: the run as it is against the run without the refunds that were taken back."""
from h import *
import random,collections
A=joined_a
class Now(A.Model): pass
class Base(A.Model):
    """PAYOUT-140/-146/-147 from `without(d, r)`: the value of refunded had refund r never come."""
    def without(s,a,d,r): raise NotImplementedError
    def take_back(s,a,r,led):
        ds=[d for d in s.disputes(a) if r.approval_slot and d.approval_slot==r.approval_slot and d.reason!=A.NOT_CREDITED and A.DISPUTED<=d.state<=A.WITHDRAWN]
        ws={d.o:s.without(a,d,r) for d in ds if d.refunded}
        keep=r.raised
        gone=sum(q.stays for q in s.refunds(a) if q.state==2 and q.approval_slot==r.approval_slot and q.o!=r.o)
        if ws: r.raised=max([0]+[d.refunded-ws[d.o]-gone for d in ds if d.refunded and ws[d.o] is not None]) if all(w is not None for w in ws.values()) else r.raised
        ok=super().take_back(a,r,led)
        if not ok: r.raised=keep
        return ok
class Parts(Base):
    """no new bytes: with one part posted, the refunds that stand are counted again against what was posted"""
    def without(s,a,d,r):
        q=s.at(d.approval_slot)
        if bin(q.parts).count('1')!=1: return None
        return replay(s,a,d,r,lambda e:q.posted)
class Posted(Base):
    """a u32 in the REFUND slot: what was posted to the purchase when the refund was credited"""
    def credit(s,a,r,led):
        s.__dict__.setdefault('then',{})[r.o]=s.at(r.approval_slot).posted if r.approval_slot else 0
        super().credit(a,r,led)
    def without(s,a,d,r): return replay(s,a,d,r,lambda e:s.then[e.r.o if isinstance(e,A.Piece) else e.o])
def replay(s,a,d,r,posted):
    es=[e for e in s.credited(a,None,d.approval_slot) if (e.r.o if isinstance(e,A.Piece) else e.o)!=r.o]
    off=lambda e:e.refund_amount-e.debit
    key=lambda e:(posted(e),e.credited_day)
    x=0
    for e in es:
        if e.credited_day<s.START_DAY+d.opened_on or d.state!=A.DISPUTED and e.credited_day>s.START_DAY+d.credited_on: continue
        won=sum(o.credited for o in s.disputes(a) if o.o!=d.o and o.approval_slot==d.approval_slot and o.credited and s.START_DAY+o.credited_on<=e.credited_day)
        x=max(x,d.disputed-max(0,posted(e)-sum(off(f) for f in es if key(f)<=key(e))-won))
    return x
def draw(r,two,multi):
    """rows: (time, record maker, refund number or None)"""
    rows=[]; n=r.randint(2,3) if multi else 1
    amts=[r.choice((100,200,200))*1000 for _ in range(n)]; total=sum(amts)
    rows.append((ns('31 Dec 23:00'),lambda k:k.open(0,2_000_000,15,3650),None)); rows.append((ns('1 Jan 10:10'),lambda k:k.ask(0,0,total),None))
    at=ns('1 Jan 10:20'); ev=[]
    rows.append((at,lambda k:k.clear(0,0,amts[0],0,int(n>1)),None))
    for i in range(1,n): ev.append((r.randint(2,9)*24+r.choice((2,6,10)),lambda k,i=i:k.clear(0,0,amts[i],i,int(i<n-1)),None))
    c=[r.choice((amts[0],amts[0]//2,amts[0]//4,amts[0]//4)) for _ in range(1+two)]
    for j,x in enumerate(c):
        h=r.randint(2,5)*24-20+j; ev.append((h,lambda k,j=j,x=x:k.claim(0,j,0,x,1,0,0,(3,1)[j]),None))
        ev.append((h+r.randint(1,9)*24+r.choice((0,5,12)),lambda k,j=j,x=x:k.verdict(0,j,x),None))
    h=r.randint(2,9)*24
    for j in range(r.randint(2,3)):
        h+=r.choice((1,3,5,7,9,11)); y=r.choice((50,60,100,150,200))*1000
        ev.append((h,lambda k,j=j,y=y:k.refund(0,j,0,y),j))
        if r.random()<.5: ev.append((h+r.choice((2,8,14,24)),lambda k,j=j,y=y:k.take_back(0,j,y,2),j))
    base=ns('1 Jan 00:00')
    return rows+[(base+h*HOUR+20*60*10**9+i,f,z) for i,(h,f,z) in enumerate(ev)]
def run(make,rows):
    """A step at every midnight and one at the full hour after each record."""
    p={**c.RUN,'R':14,'DAYS':31,'F':3,'D':3,'N':1}; k=c.Records(p); m=make(**p)
    rows=sorted(rows,key=lambda x:x[0]); ts=sorted({k.g.START_NS+i*DAY for i in range(29)}|{(t//HOUR+1)*HOUR for t,_,_ in rows}); n=0
    for t,f,_ in rows:
        while n<len(ts) and ts[n]<=t: m.push(tick(ts[n])); n+=1
        rs=f(k)
        for x in rs if isinstance(rs,list) else [rs]: m.push(seal(x[:8]+t.to_bytes(8,'little')+x[16:]))
    for t in ts[n:]: m.push(tick(t))
    return m
if __name__=='__main__':
    N=int(sys.argv[1]); 
    for two in (0,1):
      for multi in (0,1):
        res={m.__name__:collections.Counter() for m in (Now,Parts,Posted)}; ex={}
        for seed in range(N):
            rows=draw(random.Random(seed),two,multi)
            a=run(Now,[*rows]); gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]
            if not gone: continue
            b=run(Now,[x for x in rows if x[2] not in gone])
            look=lambda m:(m.ledger(0).posted_balance,sum(d.credited for d in m.disputes(0)))
            sb=[(d.state,d.disputed) for d in b.disputes(0)]
            for mk in (Now,Parts,Posted):
                m=a if mk is Now else run(mk,rows)
                if [(d.state,d.disputed) for d in m.disputes(0)]!=sb or [q.state for i,q in enumerate(m.refunds(0)) if i not in gone]!=[q.state for i,q in enumerate(b.refunds(0)) if i not in gone]:
                    res[mk.__name__]['another answer']+=1; continue
                x=m.ledger(0).posted_balance-b.ledger(0).posted_balance
                deb='with a debit: ' if any(q.debit for g_ in (a,b) for q in g_.refunds(0)) else ''
                res[mk.__name__][deb+('same' if not x else 'owes too much' if x>0 else 'owes too little')]+=1
                if x and not deb: ex.setdefault(mk.__name__,[]).append((seed,x))
        print('disputes',1+two,'several parts' if multi else 'one part',{k:dict(v) for k,v in res.items()}); print('   ',{k:v[:6] for k,v in ex.items()},flush=True)
