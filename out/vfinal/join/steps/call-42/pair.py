"""A drawn run of joined_payouts.py on both models: its records and the first table that differs. pair.py SEED R [from-day]"""
from h import *
import joined_payouts as jp
seed,R=int(sys.argv[1]),int(sys.argv[2]); par,recs=jp.drawn(seed,R); a,b=joined_a.Model(**par),joined_b.Model(**par)
print({k:v for k,v in par.items() if k in('DAYS','LATE_FEE_FIRST','PAYOUT_CYCLES')})
def nm(x):
    t=int.from_bytes(x[8:16],'little'); d=(t-a.START_NS)/DAY+1; cat=x[20]; am=int.from_bytes(x[24:32],'little'); slot=int.from_bytes(x[16:20],'little')
    return '%.2f cat %d slot %d %s amount %d tail %s'%(d,cat,slot,a.kind(slot),am,x[64:80].hex())
for x in recs:
    a.push(x); b.push(x)
    if x[22]==1: print(nm(x))
    elif bytes(a.t)!=bytes(b.t):
        t=int.from_bytes(x[8:16],'little'); print('step %.2f'%((t-a.START_NS)/DAY+1))
        for n,m in (('A',a),):
            pass
        for h in range(0,len(a.t),64):
            if a.t[h:h+64]!=b.t[h:h+64]: print(a.kind(h//64),h//64)
        t2=bytes(b.t); keep=bytes(a.t)
        for n,tab in (('A',keep),('B',t2)):
            a.t[:]=tab; l=a.ledger(0); print(n,'bal',l.posted_balance,'sum',l.interest_sum,'gr',l.grace,[(z.new_balance,z.purchases,z.payments,z.interest_sum,z.flags,z.due_day-a.START_DAY+1,z.closing_day-a.START_DAY+1) for z in (a.statement(0,i) for i in range(l.cycles_closed))],[(d.state,d.disputed,d.credited,d.refunded,d.interest_credited,d.fee_credited,d.marks,'sh',d.shown_on,'on',d.opened_on+1,d.credited_on+1,d.closed_cycle) for d in a.disputes(0) if d.legs],[(q.state,q.refund_amount,q.debit,q.stays,q.new_part,q.credited_day-a.START_DAY+1,q.taken_back_day-a.START_DAY+1) for q in a.refunds(0) if q.legs],[(y.state,y.amount,y.credited_day-a.START_DAY+1,y.returned_day-a.START_DAY+1,y.credited_cycle,y.returned_cycle,y.sum0,y.sum1,y.sum2,y.interest_added) for _,y in a.places(0) if y.legs])
        break
