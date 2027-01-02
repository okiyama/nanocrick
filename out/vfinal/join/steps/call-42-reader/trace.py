import os; os.environ.setdefault('JOINED','/home/julian/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined')
"""trace.py SEED [R] [FEE]: a run of joined_payouts.drawn with and without the payments that came back: the records, and every step at which the two differ."""
import sys,os
sys.path.insert(0,os.environ['JOINED'])
import joined_payouts as jp, joined_a, joined_b, io, contextlib
from joined_payouts import ByDay, DAY_NS
seed=int(sys.argv[1]); R=int(sys.argv[2]) if len(sys.argv)>2 else 15; fee=int(sys.argv[3]) if len(sys.argv)>3 else 0
par,recs=jp.drawn(seed,R,fee); print(par)
draw0=jp.drawn
def bad(rs):
    jp.drawn=lambda *a:(par,rs)
    try:
        with contextlib.redirect_stdout(io.StringIO()): return not jp.without(1,seed,R,fee)
    except Exception: return False
print('wrong as drawn',bad(recs))
n=32
while n:                                                        # drop data records while the run stays wrong
    i=0; cut=False
    while True:
        at=[j for j,x in enumerate(recs) if x[22]!=0xFC]
        if i>=len(at): break
        go=set(at[i:i+n]); t=[x for j,x in enumerate(recs) if j not in go]
        if bad(t): recs,cut=t,True
        else: i+=n
    if not cut or n>1: n//=2

g=joined_a.Model(**par); START=None
a,a2=joined_a.Model(**par),joined_b.Model(**par)
for x in recs: a.push(x); a2.push(x)
print('A and B equal',bytes(a.t)==bytes(a2.t),'dead',len(a.dlq))
gone={h:y for h,y in ((a.M0+k,y) for k,y in a.places(0)) if y.state==2}
day=lambda t:(t//DAY_NS)-a.START_DAY
try: print('gone',{h:(y.credited_cycle,y.returned_cycle,y.returned_day-a.START_DAY,y.fee_charged,y.interest_added) for h,y in gone.items()})
except Exception as e: print(type(e).__name__,e)
try: print('disputes',[(d.o,d.state,d.disputed,d.credited,d.refunded,d.opened_on,d.credited_on,d.marks,d.interest_credited,d.fee_credited) for d in a.disputes(0) if d.state])
except Exception as e: print(type(e).__name__,e)
try: print('refunds',[(q.o,q.state,q.refund_amount,q.debit,q.stays,q.credited_day-a.START_DAY,q.taken_back_day-a.START_DAY) for q in a.refunds(0) if q.state])
except Exception as e: print(type(e).__name__,e)
m,n,c=(k(**par) for k in (joined_a.Model,joined_a.Model,ByDay)); last=None
c.span=[(y.credited_cycle,y.returned_cycle,y.returned_day) for y in gone.values()]
L=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum,m.ledger(0).grace,m.ledger(0).cycles_closed)
buf=[]
for x in recs:
    m.push(x)
    skip=x[22]==1 and x[20] in (5,20) and int.from_bytes(x[16:20],'little') in gone
    if not skip: n.push(x); c.push(x)
    t=int.from_bytes(x[8:16],'little')
    if x[22]!=0xFC:
        buf.append((('GONE ' if skip else '')+'type %d slot %d'%(x[20],int.from_bytes(x[16:20],'little')),[int.from_bytes(x[64+i:68+i],'little') for i in range(0,20,4)]))
    else:
        d=(L(m),L(n),L(c)); new=tuple(tuple(p-q for p,q in zip(d[0],e)) for e in d[1:])
        if buf or new!=last: print('day %d %02d'%(day(t),t//(DAY_NS//24)%24),*buf,'| with',d[0],'| minus without',new[0],'| minus by days',new[1])
        buf=[]; last=new
for k in range(a.ledger(0).cycles_closed):
    for nme,mm in (('with',m),('wout',n)):
        s=mm.statement(0,k); print(k,nme,'due',s.due_day-a.START_DAY,'close',s.closing_day-a.START_DAY,'nb',s.new_balance,'sum',s.interest_sum,'pur',s.purchases,'pay',s.payments,'flags',s.flags)
try: print('marks',[d.marks for d in m.disputes(0)],[d.marks for d in n.disputes(0)])
except Exception as e: print(type(e).__name__,e)
