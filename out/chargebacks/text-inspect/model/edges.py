"""Hard place 4: last days, missing TICKs, two chargebacks, parts, reversed, above what is left, late part after final."""
from cases import *
A=60000
def st(m,k=0): x=m.chargeback(0,k); return x.state
print('order for want of approval: posting day 0, SEND_DAYS 60; day of the order -> state')
p=P0()
for d in (58,59,60,61,62):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),A,0,0)),(d,86399,order(p,0,0,at(d,86399),A,0,2))],70,quiet=True); print(' ',d,st(m),z)
print('answer: order day 3, ANSWER_DAYS 30, last day 33; day of the answer -> state, credited')
for d in (32,33,34):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),A,0,0)),(3,1,order(p,0,0,at(3,1),A,0,2)),(d,86399,answer(p,0,0,at(d,86399),A,0))],70,quiet=True); x=m.chargeback(0,0); print(' ',d,x.state,x.credited,'marks',x.marks,z)
print('TICKs missing across the end of the term: none after day 31 until day 40; answer on day d (its last day is 33)')
sk=set(range(32,40))
for d in (32,33,34,38,39,40):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),A,0,0)),(3,1,order(p,0,0,at(3,1),A,0,2)),(d,1,answer(p,0,0,at(d,1),A,0))],70,skip=sk,quiet=True); x=m.chargeback(0,0); print(' ',d,x.state,x.credited,'ended_day',x.ended_day,z)
print('the same for an order whose last day is 60, no TICK from 59 to 67')
for d in (60,61,65,67):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),A,0,0)),(d,1,order(p,0,0,at(d,1),A,0,2))],80,skip=set(range(60,67)),quiet=True); print(' ',d,st(m),z)
print('two chargebacks for one purchase: 20,000 answered in full, then x more of 60,000')
for x in (40000,40001,60000):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),A,0,0)),(3,1,order(p,0,0,at(3,1),20000,0,2)),(5,1,answer(p,0,0,at(5,1),20000,0)),(7,1,order(p,0,1,at(7,1),x,0,2))],50,quiet=True); print(' ',x,st(m,0),st(m,1),'credited',m.chargeback(0,1).credited,'balance',m.ledger(0).posted_balance,z)
print('parts 25,000 (day 0) and 35,000 (day 20), order day 10 for 25,000 and day 21 for x')
for x in (35000,35001):
    m,z=go('',p,[(0,43200,part(p,0,0,at(0),25000,0,1)),(20,1,part(p,0,0,at(20,1),35000,1,0)),(10,1,order(p,0,0,at(10,1),25000,0,2)),(21,1,order(p,0,1,at(21,1),x,0,2))],60,quiet=True); print(' ',x,st(m,0),st(m,1),'balance',m.ledger(0).posted_balance,z)
print('approved 60,000, part 40,000 and a part of 10,000 four days later: (number, more) of each; order for x')
for pts,x in (((0,0,1,1),10000),((0,0,1,1),10001),((1,0,0,1),10000)):
    a,am,b,bm=pts
    ev=[(0,1,auth_decide(p,0,0,at(0,1),A)),(0,2,auth_record(p,0,0,at(0,2),A)),(0,3,part(p,0,0,at(0,3),40000,a,am)),(4,1,part(p,0,0,at(4,1),10000,b,bm)),(6,1,order(p,0,0,at(6,1),x,0,2))]
    m,z=go('',p,ev,50,quiet=True); q=m.approval(0,0); print(' ',pts,x,'state',st(m),'not_covered',q.not_covered,'balance',m.ledger(0).posted_balance,z)
