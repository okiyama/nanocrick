"""Second look, point 2: a withdrawn claim made again. RB57 and what follows it; the hand values stand beside each."""
from cases import *; from money import Shadow; import stated_v23 as sv
def show(name,p,evs,days,skip=()):
    m,z=go(name,p,evs,days,skip=skip)
    s=Shadow(); recs=[account_open(p,0,Y*DAY_NS,99999999,1,rate=0)]
    for d in range(days):
        recs+=[b for dd,_,b in sorted(evs,key=lambda e:e[:2]) if dd==d]
        if d+1 not in skip: recs+=[tick((Y+d+1)*DAY_NS),checkpoint((Y+d+1)*DAY_NS,d+1)]
    n=Model(23,p)
    for r in recs:
        n.apply(r)
        if r[22]==0xFC: s.step(n,name)
    for c in range(n.ledger(0).cycles_closed):
        t=n.statement(0,c); print('  S%d'%c,{f:getattr(t,f) for f in('new_balance','minimum_due','flags','interest_sum','payments')})
    l=n.ledger(0); print('  LEDGER',l.posted_balance,'past_due',l.past_due,'grace',l.grace,'interest_sum',l.interest_sum); print('  sums',s.n,'broken',len(s.bad),s.bad[:2])
    return n
if __name__=='__main__':
    p=P0(DAYS=60); A=60000
    base=[(0,43200,part(p,0,0,at(0),A,0,0)),(0,43201,part(p,0,1,at(0,43201),40000,0,0)),(4,43200,order(p,0,0,at(4),A,0,2)),(7,43200,claim(p,0,0,at(7),A,1,0,0,0,Y)),
          (9,43200,payment(p,0,0,at(9),10000)),(11,43200,answer(p,0,0,at(11),25000,0)),(15,43200,verdict(p,0,0,at(15),A,3)),(40,43200,claim(p,0,1,at(40),25000,1,0,0,0,Y))]
    show('RB57',p._replace(DAYS=45) if hasattr(p,'_replace') else P0(DAYS=45),base,45)
    show('RB57, upheld 20 Feb: hand 25,000 more, 60,000 in all, balance 30,000',p,base+[(50,43200,verdict(p,0,1,at(50),25000,1))],60)
    show('RB57, denied 20 Feb: hand 0 more, 55,000',p,base+[(50,43200,verdict(p,0,1,at(50),25000,2))],60)
    show('RB57, withdrawn again 20 Feb and made a third time 22 Feb: hand 0 more, claim 2 open for 25,000',p,base+[(50,43200,verdict(p,0,1,at(50),25000,3)),(52,43200,claim(p,0,2,at(52),25000,1,0,0,0,Y))],60)
    D=[(0,43200,part(p,0,0,at(0),A,0,0)),(0,43201,part(p,0,1,at(0,43201),40000,0,0)),(4,43200,order(p,0,0,at(4),30000,0,2)),(7,43200,claim(p,0,0,at(7),A,1,0,0,0,Y)),
       (9,43200,payment(p,0,0,at(9),40000)),(11,43200,answer(p,0,0,at(11),10000,0)),(15,43200,verdict(p,0,0,at(15),A,3)),(17,43200,claim(p,0,1,at(17),A,1,0,0,0,Y)),
       (19,43200,order(p,0,1,at(19),30000,0,2)),(21,43200,answer(p,0,1,at(21),5000,0)),(40,43200,verdict(p,0,1,at(40),A,3)),(42,43200,claim(p,0,2,at(42),A,1,0,0,0,Y)),(58,43200,verdict(p,0,2,at(58),A,1))]
    show('Two part credits by withdrawal, then won: hand 20,000 + 25,000 + 15,000; balance 0',p,D,60)
    show('Silence, then withdrawn: hand credited 60,000 in state 2; again: state 11',P0(DAYS=60),[e for e in base if e[0]not in(11,15)]+[(36,1,verdict(p,0,0,at(36,1),A,3))],60)
    # the moved base: withdrawn behind a missing TICK, no chargeback at all
    w=[(0,43200,part(p,0,0,at(0),A,0,0)),(7,43200,claim(p,0,0,at(7),A,1,0,0,0,Y)),(25,43200,verdict(p,0,0,at(25),A,3))]
    show('withdrawn 26 Jan, no TICK from 21 to 28 Jan, no order',p,w,45,skip=range(20,28))
    show('the same with every TICK',p,w,45)
