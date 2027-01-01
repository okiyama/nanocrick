import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_payouts as jp, joined_a
par,recs=jp.drawn(165,14); a=joined_a.Model(**par)
for x in recs:
    a.push(x)
    t=int.from_bytes(x[8:16],'little')//jp.DAY_NS-21183
    if x[22]==1 and x[20]>=9 and x[20]!=14 and t<71: print(t,x[20],int.from_bytes(x[16:20],'little'),int.from_bytes(x[24:28],'little'))
    if x[22]==0xFC and 'VR1' in jp.broken(a,None):
        print([(d.o//64,d.state,d.approval_slot,d.disputed,d.credited,d.refunded,d.reason,d.credited_on+1) for d in a.disputes(0) if d.state]); print([(r.o//64,r.state,r.approval_slot,r.refund_amount,r.debit,r.raised,r.stays,r.credited_day-21183,r.taken_back_day and r.taken_back_day-21183) for r in a.refunds(0) if r.state]); break
