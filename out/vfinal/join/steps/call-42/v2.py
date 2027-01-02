"""The records of a run of joined_payouts.py until an invariant breaks, with the table of model A there. v2.py SEED R"""
from h import *
import joined_payouts as jp
seed,R=map(int,sys.argv[1:3]); par,recs=jp.drawn(seed,R); a=joined_a.Model(**par); DN=86400*10**9
for x in recs:
    t=int.from_bytes(x[8:16],'little'); d=(t-a.START_NS)/DAY+1; n=len(a.dlq)
    if x[22]==1: print('   %.2f cat %d slot %d %s amount %d %s'%(d,x[20],int.from_bytes(x[16:20],'little'),a.kind(int.from_bytes(x[16:20],'little')),int.from_bytes(x[24:32],'little'),x[64:84].hex()))
    a.push(x)
    if x[22]==0xFC:
        bad=jp.broken(a,t//DN-1 if t%DN==0 else None); l=a.ledger(0)
        if bad or d>50: print('step %.2f'%d,bad,l.posted_balance,'pur',l.cycle_purchases,'pay',l.cycle_payments,'fee',l.cycle_late_fee,'v',l.cycles_closed)
        if bad:
            print([(z.new_balance,z.purchases,z.payments,z.interest_sum,z.late_fee) for z in (a.statement(0,k) for k in range(l.cycles_closed))],[(q.state,q.refund_amount,q.debit,q.stays,q.credited_cycle,q.taken_back_cycle,q.marks,q.approval_slot,q.credited_day-a.START_DAY+1,q.taken_back_day-a.START_DAY+1) for q in a.refunds(0) if q.legs],[(e.state,e.disputed,e.credited,e.refunded,e.closed_cycle,e.fee_credited,e.interest_credited,e.approval_slot,e.opened_on+1,e.credited_on+1) for e in a.disputes(0) if e.legs],[(y.state,y.amount,y.credited_cycle,y.returned_cycle,y.interest_added,y.fee_charged,y.marks) for _,y in a.places(0) if y.state],[(a.payout(0,y).state,a.payout(0,y).amount,a.payout(0,y).cycle) for y in range(a.Y)]); break
