"""One run of `joined_payouts.py without`: its records, and after the last return the steps at which it differs from the run without the returned payments (b)
and from the one with the value of PAY-219 (c). wo.py SEED R FEE"""
from h import *
import joined_payouts as jp
seed,R,fee=map(int,sys.argv[1:4]); par,recs=jp.drawn(seed,R,fee)
mk=lambda C:C(**par); a,b,c=mk(joined_a.Model),mk(joined_a.Model),mk(jp.ByDay); S0=a.START_NS
d=lambda x:(int.from_bytes(x[8:16],'little')-S0)/DAY+1
ra=[]; 
for x in recs:
    a.push(x); ra+= [(d(x),a.ledger(0).posted_balance,a.ledger(0).interest_sum,a.ledger(0).grace)] if x[22]==0xFC else []
gone={h:y for h,y in ((a.M0+k,y) for k,y in a.places(0)) if y.state==2}
c.span=[(y.credited_cycle,y.returned_cycle,y.returned_day) for y in gone.values()]
print({k:v for k,v in par.items() if k in('DAYS','LATE_FEE_FIRST')},'returned',[(y.amount,'credited',y.credited_day-a.START_DAY+1,'returned',y.returned_day-a.START_DAY+1,y.credited_cycle,y.returned_cycle) for y in gone.values()],'rate',a.auth(0).rate if hasattr(a.auth(0),'rate') else '')
i=0; was=None
for x in recs:
    if x[22]==1: print('   %.2f cat %d slot %d amount %d %s'%(d(x),x[20],int.from_bytes(x[16:20],'little'),int.from_bytes(x[24:32],'little'),x[64:80].hex() if x[20] in(3,4,5,9,10,11,15,20) else ''))
    if x[22]==1 and x[20] in (5,20) and int.from_bytes(x[16:20],'little') in gone: continue
    b.push(x); c.push(x)
    if x[22]==0xFC:
        g=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum,m.ledger(0).grace); t=(ra[i][1:]!=g(b),ra[i][1:]!=g(c))
        if t!=was or b.disputes and False: print('%.2f'%ra[i][0],'a',ra[i][1:],'b',g(b),'c',g(c)); was=t
        i+=1
for n,m in (('a',a),('b',b),('c',c)):
    l=m.ledger(0); print(n,[(z.new_balance,z.purchases,z.payments,z.interest_sum,z.flags,'due',z.due_day-a.START_DAY+1,'cl',z.closing_day-a.START_DAY+1) for z in (m.statement(0,k) for k in range(l.cycles_closed))],[(e.state,e.disputed,e.credited,e.refunded,e.marks,'sh',e.shown_on,'post',e.posted_on+1,'on',e.opened_on+1,'cr',e.credited_on+1,'int',e.interest_credited) for e in m.disputes(0) if e.legs],[(q.state,q.refund_amount,q.debit,q.stays,q.credited_day-a.START_DAY+1,q.taken_back_day-a.START_DAY+1) for q in m.refunds(0) if q.legs])
