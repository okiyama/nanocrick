"""One drawn run with a fee on both models, with the slots that differ. two.py SEED R FEE"""
from h import *
import joined_payouts as jp
seed,R,fee=map(int,sys.argv[1:4]); par,recs=jp.drawn(seed,R,fee); a,b=joined_a.Model(**par),joined_b.Model(**par); d=lambda x:(int.from_bytes(x[8:16],'little')-a.START_NS)/DAY+1
for x in recs:
    if x[22]==1: print('   %.2f cat %d slot %d amount %d %s'%(d(x),x[20],int.from_bytes(x[16:20],'little'),int.from_bytes(x[24:32],'little'),x[64:80].hex() if x[20] in(3,4,9,10,11,15,20) else ''))
    a.push(x); b.push(x)
    if x[22]==0xFC and bytes(a.t)!=bytes(b.t):
        print('step %.2f'%d(x)); T={'A':bytes(a.t),'B':bytes(b.t)}
        for h in range(0,len(a.t),64):
            if T['A'][h:h+64]!=T['B'][h:h+64]: print(a.kind(h//64),h//64,[(i,T['A'][h+i],T['B'][h+i]) for i in range(64) if T['A'][h+i]!=T['B'][h+i]])
        for n in T:
            a.t[:]=T[n]; l=a.ledger(0); print(n,l.posted_balance,'sum',l.interest_sum,'gr',l.grace,'fee',l.cycle_late_fee,[(z.new_balance,z.purchases,z.payments,z.interest_sum,z.late_fee,z.minimum_due,z.flags,'due',z.due_day-a.START_DAY+1,'cl',z.closing_day-a.START_DAY+1) for z in (a.statement(0,k) for k in range(l.cycles_closed))],[(e.state,e.disputed,e.credited,e.refunded,e.marks,'sh',e.shown_on,'post',e.posted_on+1,'on',e.opened_on+1,'cr',e.credited_on+1,'int',e.interest_credited,'fee',e.fee_credited) for e in a.disputes(0) if e.legs],[(q.state,q.refund_amount,q.debit,q.stays,q.new_part,q.credited_day-a.START_DAY+1,q.taken_back_day-a.START_DAY+1,q.approval_slot) for q in a.refunds(0) if q.legs],[(y.state,y.amount,y.credited_day-a.START_DAY+1,y.returned_day-a.START_DAY+1,y.credited_cycle,y.returned_cycle,y.marks,y.fee_charged) for _,y in a.places(0) if y.state])
            days=range(a.START_DAY+30,a.START_DAY+56); print('   ',[(q-a.START_DAY+1,getattr(s,'balance%d'%k),getattr(s,'purchases%d'%k)) for q in days for s,k in [a.figure(0,q)]])
        break
