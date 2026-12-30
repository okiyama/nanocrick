# Two worlds: W0 the payment for statement j enters on its due day, W1 it enters later in the same cycle. No correction is made in W1.
# Can every cycle's right sum be had from W1's table plus two sums per cycle?  free = purchases only, lost = as if grace had ended at the due day
import sys,random,collections; sys.path.insert(0,'/home/julian/Projects/nanocrick-statement-text/gym/card-year/third-model/statement')
from statement_a import *
H=3600*NS
class M(Model):
    def __init__(s,**k): super().__init__(**k); s.free=collections.Counter(); s.lost=collections.Counter(); s.floor=False
    def day(s,a,d):
        led=s.ledger(a); super().day(a,d); n=led.cycles_closed
        late=0 if s.S==(d+1)*DAY_NS else s.fresh.get(id(led),0)
        f=max(0,led.cycle_purchases-late); b=max(0,led.posted_balance-late)
        if led.posted_balance-late<0: s.floor=True
        after=n and d>s.statement(a,n-1).due_day
        s.free[n]+=f; s.lost[n]+=b if after else f
def play(seed,late,rate=None):
    rng=random.Random(seed); days=rng.choice((130,190,250)); par=dict(A=1,START_DAY=21184,DAYS=days,N=12,I=1)
    m=M(**par); r=rng.choice((999,2400,2999)); cd=rng.choice((1,5,15,28)); base=rng.choice((60000,500000))
    ev=[]; k=0
    for n in range(12):
        d=21184+(rng.randrange(20) if n==0 else rng.randrange(days)); ev.append((d*DAY_NS+H,n,'buy',rng.randrange(base//10,base)))
    share=[rng.choice((1,1,.02,.3,0)) for _ in range(12)]; j=rng.randrange(1,3); lag=rng.randrange(1,5)
    m.push(OPENRATE(1,99_999_999,cd,r,m.START_NS-H)); num=0; plan=[]; info=None
    for d in range(21184,21184+days):
        m.push(TICK(d*DAY_NS))
        for t,n,_,x in ev:
            if t//DAY_NS==d: m.push(DECIDE(1,m.P0+n,x,t,issuer=1)); m.push(RECORD(1,m.P0+n,x,t,issuer=1)); m.push(PART(1,m.P0+n,x,t))
        n=m.ledger(0).cycles_closed
        if n and m.statement(0,n-1).due_day-3==d and m.statement(0,n-1).new_balance>0:
            z=m.statement(0,n-1); c=n-1
            key=(c); 
            if late is None or c not in late[0]:
                x=max(z.minimum_due if c!=j else 1,int(z.new_balance*share[c])); 
            if late is not None: x=late[0].get(c,0)
            else: pays[c]=x
            if x: plan.append((z.due_day+(lag if late is not None and c==j else 0) if c==j else d,x))
            if c==j: info=(j,x,z.due_day,z.due_day+lag)
        for q,x in list(plan):
            if q==d: m.push(PAY(1,1,num,x,q*DAY_NS+12*H)); num+=1; plan.remove((q,x))
    m.push(TICK((21184+days)*DAY_NS)); return m,info
got=collections.Counter(); worst=0
for seed in range(int(sys.argv[1])):
    pays={}; w0,i0=play(seed,None)
    if i0 is None: continue
    w1,i1=play(seed,(dict(pays),))
    if i1 is None or w1.floor or w0.floor or i1[3]>w1.statement(0,i1[0]+1).closing_day>0 : got['left out (below 0, or paid after the cut)']+=1; continue
    j,p,due_j,e=i1; n=w1.ledger(0).cycles_closed; rate=w1.auth(0).rate; assert n==w0.ledger(0).cycles_closed
    st=[w1.statement(0,c) for c in range(n)]; led=w1.ledger(0)
    T0=[w0.statement(0,c) for c in range(n)]
    wf={}; wi={}; g0=False; ok=True; used2=False
    end=21184+190 if False else w1.START_DAY+w1.DAYS-1
    judged=None
    # kept fees of W1 come from the judgement: correct statement j on the table of a copy
    copy=Model(A=1,START_DAY=21184,DAYS=w1.DAYS,N=12,I=1).load(w1.table(),0)
    copy.page(0,j).corrected_day=1
    if n>j: kept=copy.judge(0)
    first_wrong=j
    bal=0
    for c in range(n+1):
        s=st[c-1].closing_day+1 if c else 21184; last=st[c].closing_day if c<n else end
        due=st[c-1].due_day if c else None
        def w(d): return (p if due_j<=d<e else 0)+sum(x for k,x in wf.items() if d>st[k-1].due_day)+sum(x for k,x in wi.items() if d>st[k].closing_day)
        # right balance and what counted at the test of c-1
        lost=False; unpaid=0
        if c and due<=last:
            right=st[c-1].new_balance-sum(wi.values())-sum(x for k,x in wf.items() if k<=c-1)
            paid=(w1.page(0,c-1).counted)+(p if c-1==j else 0)
            unpaid=right-paid; lost=unpaid>0
        Q=st[c].interest_sum if c<n else led.interest_sum
        if c and g0: q=Q-sum(w(d) for d in range(s,last+1)) if True else 0
        elif lost: q=w1.lost[c]+unpaid*(due-s+1)-sum(w(d) for d in range(due+1,last+1) )
        else: q=0 if c<n else w1.free[c]
        # a fee charged at this due day
        if c:
            f=(st[c].late_fee if c<n else led.cycle_late_fee); 
            # the right fee: required from the right balance
            f0=(T0[c].late_fee if c<n else w0.ledger(0).cycle_late_fee)
            if f!=f0:
                wf[c]=f-f0
                if g0: q-=sum(f-f0 for d in range(due+1,last+1))
                elif lost: q-=sum(f-f0 for d in range(due+1,last+1))
        q0=T0[c].interest_sum if c<n else w0.ledger(0).interest_sum
        got['cycles']+=1; got['cycles equal']+=q==q0
        changed=q0!=Q
        got['cycles whose sum was wrong']+=changed; got['... made right']+=changed and q==q0
        got['... of these with the free sum alone']+=changed and q==q0 and not g0 and not lost
        if q!=q0: 
            got['off']+=1; worst=max(worst,abs(q-q0)); 
            if got['off']<4: print(seed,'cycle',c,'of',n,'j',j,'g0',g0,'lost',lost,q,q0,Q)
        if c<n and interest(Q,rate)!=interest(q,rate): wi[c]=interest(Q,rate)-interest(q,rate)
        g0=lost
print(dict(got),'worst',worst)
