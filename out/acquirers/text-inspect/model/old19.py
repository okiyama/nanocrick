"""The seven lines of the worked example of rules-design §10.1 that name no version (SETTLE-051 to 055, STMT-033, 034), run at version 19: the request legs through each bank, the clearing through the right one."""
import sys; sys.dont_write_bytecode=True
from cardrules import *; from cardrules.records import *
D=21184; H=3600*10**9
def T(d,h,mi=0): return (D+d-1)*DAY_NS+(h*60+mi)*60*10**9
def go(bank,R=19):
    p=Params(2,D,31,4,4,7,2500,3500,7,2,3); thr=(lambda b,k: through(p,b,k)) if R>=19 else (lambda b,k:b)
    ev=[(T(1,0)-H,account_open(p,0,T(1,0)-H,50000,1))]+[(T(1,0)+k*H,tick(T(1,0)+k*H)) for k in range(25)]+[(T(1,0)+1,checkpoint(T(1,0),1))]
    for n,x,mi in ((0,30000,30),(1,25000,40)): ev+=[(T(1,9,mi),thr(auth_decide(p,0,n,T(1,9,mi),x,merchant=77),bank)),(T(1,9,mi)+1,thr(auth_record(p,0,n,T(1,9,mi),x,merchant=77),bank))]
    ev.append((T(1,15,15),thr(part(p,0,0,T(1,15,15),30000,0,0,merchant=77),None))); ev.sort(key=lambda e:e[0]); m=Model(R,p); out=[]
    for t,b in ev:
        o=m.apply(b); assert not str(o).startswith('dead'),o
        q=m.approval(0,0); l=m.ledger(0); a=m.auth(0)
        if b[22]==0xFD or t in (T(1,10),T(1,16),T(2,0)): out.append((t//H%24,q.state,q.response,q.flags,q.hold,q.posted,l.posted_balance,l.confirmed_holds,l.cycle_purchase_count,a.open_to_buy))
        if t==T(1,9,40)+1: out.append(('before 10:00 log',hex(a.decision_log),'holds',a.holds_window))
    return out
for bank in (3,1,0): print('request through bank',bank,*go(bank),sep='\n   ')
