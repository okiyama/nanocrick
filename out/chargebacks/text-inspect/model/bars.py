"""Point 5: 'an open chargeback bars a claim' on the smallest streams; right program and wrong one side by side, and the author's invariants on the wrong table."""
import re; from cases import *; import chargebacks_check as cc
pairs=[(cc.ROOM, cc.ROOM+' - b.open_all')]
wrong=cc.planted_card(cc.plant(pairs)); p=P0(DAYS=50)
def go2(name,ev,days):
    recs=[account_open(p,0,Y*DAY_NS,99999999,1,rate=0)]
    for d in range(days):
        recs+=[b for dd,_,b in sorted(ev,key=lambda e:e[:2]) if dd==d]+[tick((Y+d+1)*DAY_NS),checkpoint((Y+d+1)*DAY_NS,d+1)]
    a,b=cc.new_a(dic(p)),wrong(dic(p)); [ (a.push(r),b.push(r)) for r in recs]
    for x,n in((a,'right'),(b,'wrong')):
        t=cc.table(x); S=Model(23,p); S.table[:]=t; print(name,n,'claim',S.dispute(0,0).state,S.dispute(0,0).credited,'order',S.chargeback(0,0).state,S.chargeback(0,0).credited,'balance',S.ledger(0).posted_balance,'past_due',S.ledger(0).past_due,'interest_sum',S.ledger(0).interest_sum)
    print('  invariants on the wrong tables:',cc.judged(dic(p),recs,wrong) or 'none')
A=60000; base=[(0,43200,part(p,0,0,at(0),A,0,0)),(4,43200,order(p,0,0,at(4),A,0,2)),(7,43200,claim(p,0,0,at(7),A,1,0,0,0,Y))]
go2('three records, 9 Jan',base,8)
go2('answered in full, upheld',base+[(19,43200,answer(p,0,0,at(19),A,0)),(29,43200,verdict(p,0,0,at(29),A,1))],50)
go2('silence, upheld',base+[(40,43200,verdict(p,0,0,at(40),A,1))],50)
