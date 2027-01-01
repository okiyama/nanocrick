import sys; sys.path.insert(0,'.')
import joined_cases as c, joined_a, joined_b
par=dict(R=14,DAYS=92,PAYOUT_CYCLES=2)
for M in (joined_a.Model,joined_b.Model):
    k=c.Records({**c.RUN,**par}); g=k.g
    rows=[('31 Dec 23:00',k.open(0,100_000,1,2_400),'dropped')]
    for t,n,x in (('10 Jan',0,50_000),('5 Mar',1,90_000)):
        rows+= [(t+' 10:10',k.ask(0,n,x),'emitted','dropped'),(t+' 10:20',k.clear(0,n,x),'dropped')]
    rows+=[('1 Mar 10:10',k.pay(0,0,60_000),'dropped'),('15 Mar 10:10',k.pay(0,1,90_000),'dropped')]
    rows=[(r[0],(lambda k,x=r[1]:x),*r[2:]) for r in rows]; rows.sort(key=lambda r:c.ns(r[0]))
    q={('LEDGER',0,f):-1 for f in ('posted_balance','grace','interest_sum')}
    rows=[*rows,('2 Apr 00:00',{**q,**{('STATEMENT',0,'new_balance',i):-1 for i in range(4)},**{('STATEMENT',0,'interest_sum',i):-1 for i in range(4)},**{('PAYOUT',0,f,g.asked+1+j):-1 for f in('state','amount','day','cycle') for j in range(g.Y-g.asked-1)}})]
    for e in c.play(lambda p:M(**p),(par,None,rows))[1]: print(e[0][2:],e[2])
