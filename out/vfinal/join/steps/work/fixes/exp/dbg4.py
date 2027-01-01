import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_payouts as jp, joined_a
from joined_a import DAY_NS
seed,R,fee=map(int,sys.argv[1:4])
par,recs=jp.drawn(seed,R,fee); a=joined_a.Model(**par); then=[]
look=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum,m.ledger(0).grace,m.ledger(0).cycles_closed)
d0=21184
D=lambda x:int.from_bytes(x[8:16],'little')//DAY_NS-d0+1
for x in recs:
    a.push(x)
    if x[22]==0xFC: then.append(look(a))
    else: print(D(x),{1:'AUTH',2:'REC',3:'OPEN',4:'CLEAR',5:'PAY',9:'CLAIM',10:'VERDICT',11:'REFUND',15:'TAKEBACK',20:'RETURN'}.get(x[20],x[20]),int.from_bytes(x[24:28],'little'),'slot',int.from_bytes(x[16:20],'little'),x[32:48].hex()) if x[20]>2 else None
gone=[a.M0+k for k,y in a.places(0) if y.state==2]; print('gone',gone,[(y.credited_day-d0+1,y.returned_day-d0+1,y.amount) for k,y in a.places(0) if y.state==2],{k:v for k,v in par.items() if k in('DAYS',)})
b=joined_a.Model(**par);i=0
for x in recs:
    if x[22]==1 and x[20] in(5,20) and int.from_bytes(x[16:20],'little') in gone: continue
    b.push(x)
    if x[22]==0xFC:
        print(D(x),then[i],look(b),'' if then[i]==look(b) else '*'); i+=1
for m in (a,b):
    print([(d.state,d.disputed,d.credited,d.refunded,d.opened_on+1,d.credited_on+1 if d.credited else 0,d.marks,d.closed_cycle,d.shown_on,d.interest_credited) for d in m.disputes(0) if d.state], [(r.state,r.refund_amount,r.raised,r.stays,r.credited_day-d0+1,r.taken_back_day and r.taken_back_day-d0+1) for r in m.refunds(0) if r.state])
if len(sys.argv)>4:
    print('rate',a.auth(0).rate,[a.statement(0,c).interest_sum for c in range(4)],[b.statement(0,c).interest_sum for c in range(4)],[ (y.sum0,y.sum1,y.sum2,y.credited_cycle,y.returned_cycle) for k,y in a.places(0) if y.state==2])
    for z in (a,b):
        f=lambda d,n:(lambda s,k:getattr(s,n+str(k)))(*z.figure(0,d))
        print([f(d,'balance') for d in range(d0+61,d0+93)])
