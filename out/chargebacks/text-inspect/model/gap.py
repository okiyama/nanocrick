"""More due tests for one exchange than it has places: a gap of TICKs around the order."""
import sys; from three import *
S0=21184
def rec(y,mo,d,h=12): return (epoch_day(y,mo,d)*24+h)*3600*10**9
def case(first, last, ad, days=130, od=None):
    p=Params(A=1,START_DAY=S0,DAYS=days,N=8,I=1,RUN_TAG=5,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7,D=8,H=8,ANSWER_DAYS=ad)
    ev=[(S0*DAY_NS,0,account_open(p,0,S0*DAY_NS,99999999,1))]
    t=rec(2028,1,1); ev.append((t,2,part(p,0,0,t,60000,0,0))); ev.append((t+1,2,auth_decide(p,0,1,t+1,40000))); ev.append((t+2,2,auth_record(p,0,1,t+2,40000))); ev.append((t+3,2,part(p,0,1,t+3,40000,0,0)))
    t=rec(*(od or first)); ev.append((t,2,order(p,0,0,t,60000,0,2)))
    a,b=epoch_day(*first),epoch_day(*last)
    for i in range(1,days+1):
        if not a<S0+i<b or od and S0+i==0: ev+=[((S0+i)*DAY_NS,1,tick((S0+i)*DAY_NS)),((S0+i)*DAY_NS,1.5,checkpoint((S0+i)*DAY_NS,i))]
    ev.sort(key=lambda e:e[:2]); recs=[e[2] for e in ev]; d=dic(p)
    print('no TICK after',first,'before',last,'ANSWER_DAYS',ad,'->',str(run(d,recs))[:400])
    for w in 'ab':
        x=(cc.new_a if w=='a' else cc.new_b)(d)
        try:
            for r in recs: x.push(r)
            t=cc.table(x); s=t[64*p.chargeback(0,0):][:64]; print('  ',w,'state',s[48],'credited',int.from_bytes(s[56:60],'little'),'left out',[int.from_bytes(s[32+4*j:36+4*j],'little') for j in range(3)],'of',list(s[44:47]),'past_due/fee', t[64*p.ledger(0)+56], [ (t[64*p.statement(0,c)+41], int.from_bytes(t[64*p.statement(0,c)+42:][:2],'little')) for c in range(5)])
        except Exception as e: print('  ',w,'fails:',repr(e))
case((2028,1,23),(2028,3,10),30)
case((2028,1,23),(2028,2,26),50)
case((2028,1,23),(2028,4,10),30)
case((2028,1,23),(2028,2,10),30)
