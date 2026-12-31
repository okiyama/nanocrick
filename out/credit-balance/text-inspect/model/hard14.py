"""Small accounts of INSPECT.md for version 14."""
import sys; sys.dont_write_bytecode=True
from cardrules import *
from cardrules.records import *
H=3600*10**9
def P(**k):
    d=dict(A=1,START_DAY=21184,DAYS=60,N=8,I=4,RUN_TAG=77,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7,F=4,PD=5,PC=6); d.update(k); return Params(**d)
class Run:
    """TICKs at the hours of `hours` each day; at(day, hour, minute, *records)."""
    def __init__(r,p,limit=100000,cyc=1,hours=(0,6,12,18),R=14):
        r.p=p; r.m=Model(R,p); r.hours=hours; r.T=[p.START_DAY*DAY_NS+d*DAY_NS+h*H for d in range(p.DAYS+1) for h in hours if d<p.DAYS or h==0]; r.i=0; r.log=[]; r.ck=Checker(); r.bad=set(); r.e=0
        r.m.apply(account_open(p,0,p.START_DAY*DAY_NS-H,limit,cyc))
    def to(r,t):
        while r.i<len(r.T) and r.T[r.i]<=t:
            r.m.apply(tick(r.T[r.i]))
            if r.T[r.i]%DAY_NS==0: r.e+=1; r.m.apply(checkpoint(r.T[r.i],r.e)); r.bad|=r.ck.check(r.m)
            r.i+=1
    def t(r,d,h,mi=0): return (r.p.START_DAY+d-1)*DAY_NS+h*H+mi*60*10**9
    def at(r,d,h,mi,f,*a,**k):
        t=r.t(d,h,mi); r.to(t); o=r.m.apply(f(r.p,0,*a[:1],t,*a[1:],**k)) if f not in (ask,) else r.m.apply(ask(r.p,0,t)); assert o=='accepted',o
    def buy(r,d,h,n,x,clear=True):
        t=r.t(d,h,1); r.to(t); e=len(r.m.egress); r.m.apply(auth_decide(r.p,0,n,t,x)); r.m.apply(auth_record(r.p,0,n,t,x))
        if clear: r.m.apply(part(r.p,0,n,t,x))
        return len(r.m.egress)>e
    def end(r): r.to(10**30); return r
    bal=property(lambda r:r.m.ledger(0).posted_balance)
    cash=property(lambda r:sum(r.m.pay(0,y).amount for y in range(1,r.p.Y)))
L,C=100000,5000000
def holes():
    print('--- the hole, holds that run out, cardholder alone, 366 days')
    for pay in (False,True):
        p=P(DAYS=366,N=60,F=2,PC=0); r=Run(p); r.at(1,1,0,payment,0,C) ; n=0; ok=0
        d=1
        used=[]
        while d<=361:
            x=r.m.room(0) if r.to(r.t(d,9)) is None else 0
            x=r.m.room(0)
            if pay and n==44:                                    # the request so that the payout falls in the step in which the 45th hold ends
                r.at(d,10,5,lambda p_,a,t:None) if False else None
            ok+=r.buy(d,9,n,x,False); used.append((n,x,d)); n+=1
            if pay and n==45: t=r.t(d+7-5,10); r.to(t); r.m.apply(ask(p,0,t))
            d+=8
        t=r.t(366,1); r.to(t)
        for k,x,_ in used: r.m.apply(part(p,0,k,t,x))
        r.end(); print('payout' if pay else 'none  ',n,'approvals',ok,'approved, first and last',used[0],used[-1],'cash',r.cash,'owed',r.bal,r.bad)
    print('--- the merchant reverses each hold at once: N approvals')
    for N in (4,64):
        for how in ('nothing','payout','take-back'):
            p=P(N=N,F=2,DAYS=60); r=Run(p,hours=range(24)); d,h=1,1
            if how=='take-back': pass
            t=r.t(1,1); r.to(t); r.m.apply(payment(p,0,0,t,C) if how!='take-back' else refund(p,0,0,t,C))
            t=r.t(1,3)
            if how=='take-back' and N>20: continue
            xs=[]
            for n in range(N):
                r.to(t); x=r.m.room(0); assert r.buy_at(t,n,x) if hasattr(r,'buy_at') else True
                r.m.apply(auth_decide(p,0,n,t,x)); r.m.apply(auth_record(p,0,n,t,x)); r.m.apply(reversal(p,0,n,t+1,x)); xs.append(x); t+=H
            r.to(t)
            if how=='payout': r.m.apply(ask(p,0,t))
            if how=='take-back': r.m.apply(take(p,0,0,t,C))
            t2=t+9*DAY_NS; r.to(t2)
            for n,x in enumerate(xs): assert r.m.apply(part(p,0,n,t2,x))=='accepted'
            r.end(); got=len(r.m.egress)
            fees=sum(r.m.statement(0,j).late_fee for j in range(r.m.C))+r.m.ledger(0).cycle_late_fee
            print(N,how,'approved',got,'charged',sum(xs),'cash',r.cash,'owed without fees',r.bal-fees,'N x 5,100,000 =',N*(L+C),'less 5,000,000 =',N*(L+C)-C,sorted(r.bad)[:2])
def payout_makes_it_worse():
    print('--- one stream with and without the request for a payout')
    for q in (False,True):
        r=Run(P()); r.at(1,1,0,payment,0,C); r.buy(1,7,0,C,False)
        if q: r.at(6,10,0,ask)
        r.at(15,10,0,part,0,C); r.end(); print('CB16','asked' if q else 'not asked','cash',r.cash,'owed',r.bal)
    for q in (False,True):                                      # an ordinary cardholder: a hotel charged on the 9th day, refund paid out before
        r=Run(P()); r.at(1,1,0,payment,0,150000); r.buy(1,7,0,150000,False)
        if q: r.at(6,10,0,ask)
        r.at(15,10,0,part,0,150000); r.end(); print('a stay of 150,000 paid in advance, charged on day 15','asked' if q else 'not asked','cash',r.cash,'owed',r.bal)
    for q in (False,True):                                      # refund paid out, purchase charged again as a second part
        r=Run(P()); r.at(1,1,0,payment,0,90000); r.buy(1,7,0,90000,True); r.at(3,10,0,refund,0,90000,r.p.approval(0,0))
        if q: r.at(4,10,0,ask)
        r.at(20,10,0,part,0,90000,1); r.end(); print('refund, then the purchase charged again','asked' if q else 'not asked','cash',r.cash,'owed',r.bal)
def departure_c():
    print('--- a credit that arises the hour after the payout')
    r=Run(P(DAYS=366)); r.at(3,10,0,payment,0,10000); r.at(3,12,20,ask); r.at(9,1,0,refund,0,5000,0); r.end()
    for y in range(1,r.p.Y):
        q=r.m.pay(0,y)
        if q.state: print('payout',iso(q.day),q.amount,'place',y)
def takeback_size():
    print('--- a refund larger than its purchase, taken back whole')
    r=Run(P()); r.at(2,1,0,payment,0,10000); r.buy(2,7,0,10000); r.at(10,10,0,refund,0,12000,r.p.approval(0,0)); r.at(11,10,0,take,0,12000)
    r.to(r.t(11,20)); print('purchase 10,000 paid, refund 12,000 taken back whole: owed',r.bal,'; with 10,000 back it would be',-2000)
from cardrules.model import iso
if __name__=='__main__': 
    for f in (payout_makes_it_worse,takeback_size,departure_c,holes): f()
