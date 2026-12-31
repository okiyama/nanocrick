"""Small streams for candidate findings; every one also through the author's two models."""
import sys; from three import *; from cardrules.v23 import Purchase
Y=21184
def at(d,s=43200): return ((Y+d)*86400+s)*10**9
def P0(**k): return Params(**{**dict(A=1,START_DAY=Y,DAYS=120,N=5,I=2,RUN_TAG=5,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7,D=6,H=8,SEND_DAYS=60,ANSWER_DAYS=30,TIP_PERCENT=30),**k})
def go(name,p,evs,days,skip=(),rate=0,cyc=1,show=(),lim=99999999,quiet=False):
    """evs: (day, sec, bytes)."""
    recs=[account_open(p,0,Y*DAY_NS,lim,cyc,rate=rate)]
    for d in range(days):
        recs+=[b for dd,s,b in sorted(evs,key=lambda e:e[:2]) if dd==d]
        if d+1 not in skip: recs+=[tick((Y+d+1)*DAY_NS),checkpoint((Y+d+1)*DAY_NS,d+1)]
    z=run(dic(p),recs); m=Model(23,p)
    for r in recs: m.apply(r)
    if not quiet:
        print('==',name,'| three models:', 'agree' if z is None else z,'| dead',len(m.dead))
        for k in range(p.D):
            s=m.dispute(0,k)
            if s.legs: print('  D%d'%k,{f:getattr(s,f) for f in('state','verdict','disputed','credited','fee_credited','interest_credited','marks')})
        for k in range(p.H):
            s=m.chargeback(0,k)
            if s.legs: print('  X%d'%k,{f:getattr(s,f) for f in('state','reason','amount','answer_by','ended_day','ended_cycle','credited','answer_amount','marks')})
        l=m.ledger(0); print('  posted_balance',l.posted_balance,'past_due',l.past_due, 'fees',[m.statement(0,c).late_fee for c in range(l.cycles_closed)])
    return m,z
