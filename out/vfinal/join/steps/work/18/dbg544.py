import sys; sys.dont_write_bytecode=True
sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_payouts as p, joined_a, joined_b
from joined_a import DAY_NS
s=int(sys.argv[2]); par,recs=p.drawn(s,15,0)
A=joined_a.Model(**par)
for x in recs: A.push(x)
gone={A.M0+k:y for k,y in A.places(0) if y.state==2}; later=max(y.returned_day for y in gone.values())
day=lambda d: d-A.START_DAY
print('gone',[(h,day(y.credited_day),day(y.returned_day),y.amount,y.interest_added) for h,y in gone.items()])
print('disputes',[(d.state,d.reason,d.disputed,d.credited,d.opened_on,d.credited_on,d.closed_cycle,d.interest_credited,d.fee_credited) for d in A.disputes(0)])
print('refunds',[(q.state,day(q.credited_day),q.stays) for q in A.refunds(0)])
print('statements',[(day(A.statement(0,c).closing_day),day(A.statement(0,c).due_day)) for c in range(A.ledger(0).cycles_closed)])
a,b,c=joined_a.Model(**par),joined_a.Model(**par),p.ByDay(**par)
look=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum,m.ledger(0).grace)
last=None
for x in recs:
    a.push(x)
    if not(x[22]==1 and x[20] in(5,20) and int.from_bytes(x[16:20],'little') in gone): b.push(x); c.push(x)
    if x[22]==0xFC:
        t=int.from_bytes(x[8:16],'little'); q=(look(a),look(b),look(c)); d=t/DAY_NS-A.START_DAY
        if d>=day(later)-3 or t%DAY_NS==0 and d%5==0:
            if q!=last and d<day(later)+8: print('%.2f'%d,*q,c.changed)
        last=q
