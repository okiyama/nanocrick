import os; os.environ.setdefault('JOINED','/home/julian/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined')
import sys,os
sys.dont_write_bytecode=True
J=os.environ['JOINED']  # the folder gym/card-year/third-model/joined
sys.path.insert(0,J)
import joined_a, joined_b, joined_cases as c
from joined_cases import ns,HOUR,NEVER
from joined_a import seal
DAY=24*HOUR
def tick(t): return seal(bytes(8)+t.to_bytes(8,'little')+bytes(6)+b'\xFC'+bytes(21)+b'\1'+bytes(83))
def T(x): return x if isinstance(x,int) else ns(x)
def go(rows,quiet=None,end=None,make=None,every=HOUR,**par):
    """rows (time, lambda k: rec or list) ; (time,) = snapshot. returns list of (time, model snapshots {A:..,B:..})"""
    p={**c.RUN,'DAYS':60,'F':3,'D':3,**par}
    k=c.Records(p); out=[]
    ms={'A':(make or joined_a.Model)(**p),'B':joined_b.Model(**p)}
    at=k.g.START_NS; END=k.g.END_NS
    alive=dict.fromkeys(ms,True)
    def push(r):
        for n,m in ms.items():
            if alive[n] is True:
                d=len(m.dlq)
                try: m.push(r)
                except Exception as e: alive[n]=type(e).__name__+str(e.args); print('  !!',n,alive[n])
                if len(m.dlq)>d: print('  dead letter',n,r[20],int.from_bytes(m.dlq[-1][46:48],'little'))
    def steps(u):
        nonlocal at
        while at<=min(u,END):
            if not (quiet and ns(quiet[0])<at<ns(quiet[1])): push(tick(at))
            at+=every
    for row in sorted(rows,key=lambda r:T(r[0])):
        t=T(row[0]); steps(t)
        if len(row)==1: show(k.g,ms,row[0]); continue
        rs=row[1](k); rs=rs if isinstance(rs,list) else [rs]
        for r in rs: push(seal(r[:8]+t.to_bytes(8,'little')+r[16:]))
    if end!='stop': steps(END)
    return k.g,ms
def show(g,ms,when):
    ra,rb=bytes(ms['A'].t),bytes(ms['B'].t)
    odd=[h//64 for h in range(0,len(ra),64) if ra[h:h+64]!=rb[h:h+64]]
    m=ms['A']
    print(when,'| same' if not odd else '| DIFFER %s'%odd)
    l=m.ledger(0); print('   LEDGER bal',l.posted_balance,'sum',l.interest_sum,'grace',l.grace,'pastdue',l.past_due,'fee',l.cycle_late_fee,'holds',l.confirmed_holds,'otb',m.auth(0).open_to_buy,'v',l.cycles_closed)
    for i in range(min(l.cycles_closed,g.C)):
        s=m.statement(0,i); print('   S%d'%i,'nb',s.new_balance,'min',s.minimum_due,'sum',s.interest_sum,'pur',s.purchases,'pay',s.payments,'fee',s.late_fee,'fl',s.flags)
    for i,d in enumerate(m.disputes(0)): print('   D%d'%i,'state',d.state,'disputed',d.disputed,'cred',d.credited,'refd',d.refunded,'int',d.interest_credited,'fee',d.fee_credited,'marks',d.marks)
    for i,q in enumerate(m.refunds(0)):
        if q.legs: print('   R%d'%i,'state',q.state,'amt',q.refund_amount,'debit',q.debit,'new',q.new_part,'marks',q.marks,*(('posted_then',q.posted_then,'stays',q.stays) if g.R>=14 else ()))
    if g.R>=15:
        for i,y in m.places(0):
            if y.legs: print('   P%d'%i,'state',y.state,'amt',y.amount,'marks',y.marks,'intadd',y.interest_added,'fee',y.fee_charged,'sums',y.sum0,y.sum1,y.sum2,'held',y.held)
    if g.OFFERS:
        o=m.offer(0); print('   OFFER',{f:getattr(o,f) for f in joined_a.F['OFFER']})
opened=lambda limit=1_000_000,day=1,rate=3650,at='31 Dec 23:00':(at,lambda k:k.open(0,limit,day,rate))
buy=lambda at,n,x:(at,lambda k:k.buy(0,n,x))
part=lambda at,n,x,p=0,more=0:(at,lambda k:k.clear(0,n,x,p,more))
ask=lambda at,n,x,**a:(at,lambda k:k.ask(0,n,x,**a))
refund=lambda at,j,n,x:(at,lambda k:k.refund(0,j,n,x))
back=lambda at,j,x:(at,lambda k:k.take_back(0,j,x,2))
claim=lambda at,j,n,x,day,shown,part=0,reason=3:(at,lambda k:k.claim(0,j,n,x,day,shown,part,reason))
verdict=lambda at,j,x,w=1:(at,lambda k:k.verdict(0,j,x,w))
pay=lambda at,n,x:(at,lambda k:k.pay(0,n,x))
bounce=lambda at,n,x,paid:(at,lambda k:k.bounce(0,n,x,paid))
offer=lambda at,kind,rate,least,window,further:(at,lambda k:k.offer(0,kind,rate,least,window,further))
payout=lambda at:(at,lambda k:k.ask_payout(0))
