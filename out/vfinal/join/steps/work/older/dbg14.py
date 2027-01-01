import sys; sys.path.insert(0,'.')
import joined_payouts as P, joined_a
seed=int(sys.argv[1]); par,recs=P.drawn(seed); a=joined_a.Model(**par); print(par, a.Y)
names={1:'open',2:'ask',3:'rec',4:'clear',5:'pay',8:'rev',9:'claim',10:'verdict',11:'refund',14:'ASK',15:'BACK'}
for x in recs:
    d=(int.from_bytes(x[8:16],'little')-a.START_NS)/86400e9+1
    if x[22]==0xFC:
        a.push(x); led=a.ledger(0)
        bad=P.broken(a,None)
        ds=[(d_.approval_slot,d_.reason,d_.state,d_.disputed,d_.refunded,d_.credited) for d_ in a.disputes(0)]
        rs=[(r.approval_slot,r.state,r.marks,r.refund_amount,r.debit,r.new_part,r.credited_cycle,r.credited_day-a.START_DAY+1,(r.taken_back_day-a.START_DAY+1) if r.state==2 else 0) for r in a.refunds(0) if r.legs]
        now=(led.posted_balance,led.confirmed_holds,led.interest_sum,led.grace,str(ds),str(rs))
        if bad or now[4:]!=getattr(a,'was',(0,)*6)[4:] : print('  t%.1f'%(d-1),now,bad)
        a.was=now
        if bad: break
    else:
        k=x[20]; a.push(x)
        if k!=3: print('%.1f'%d,names[k],int.from_bytes(x[24:32],'little'),'slot',int.from_bytes(x[16:20],'little'),x[72:82].hex() if k in(4,9,10) else '', int.from_bytes(x[68:72],'little') if k in (4,9,11) else '')
