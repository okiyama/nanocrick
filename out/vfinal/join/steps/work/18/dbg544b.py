import sys; sys.dont_write_bytecode=True
sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_payouts as p, joined_a
from joined_a import DAY_NS
par,recs=p.drawn(544,15,0)
n=lambda x:int.from_bytes(x[16:20],'little')
def run(skip,until=10**9,keep=True):
    m=joined_a.Model(**par); out={}
    for x in recs:
        if x[22]==1 and x[20] in(5,20) and n(x) in skip: continue
        m.push(x)
        if x[22]==0xFC:
            t=int.from_bytes(x[8:16],'little')/DAY_NS-m.START_DAY; l=m.ledger(0); out[round(t,2)]=(l.posted_balance,l.interest_sum,l.grace)
            if t>=until: break
    return m,out
def show(m,tag):
    l=m.ledger(0); B=m.book(0); v=l.cycles_closed
    print(tag,'led',l.posted_balance,l.interest_sum,l.grace,'D',[(d.state,d.credited,d.interest_credited,d.fee_credited,d.marks) for d in m.disputes(0)])
    print('  st',[(s.new_balance,s.purchases,s.payments,s.interest_sum,s.late_fee,s.flags) for s in (m.statement(0,c) for c in range(v))])
    print('  J',[[B.J(h,c) for h in range(min(c+1,v))] for c in range(v+1)],'K',[[B.K(h,c) for h in range(min(c,v))] for c in range(v+1)])
    print('  known',[[m.known(0,c,k) for k in ('missing','charged','next_charged')] for c in range(v)])
    print('  added',[(y.credited_cycle,y.returned_cycle,y.interest_added,y.sum0,y.sum1,y.sum2) for _,y in m.places(0) if y.state==2])
for label,skip,at in (('after 1st return',{57},66.9),('after 2nd',{57,55},97),('after 3rd',{57,55,56},120.6)):
    _,x=run(set()); _,y=run(skip)
    print('==',label)
    a,_=run(set(),at); b,_=run(skip,at); show(a,'a'); show(b,'b')
