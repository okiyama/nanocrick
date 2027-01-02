from h import *
def w(at,ms):
    m=ms['A']; l=m.ledger(0); print(at,'bal',l.posted_balance,'sum',l.interest_sum,'grace',l.grace,'fee',l.cycle_late_fee,[(z.new_balance,z.interest_sum,z.late_fee) for z in (m.statement(0,i) for i in range(min(l.cycles_closed,3)))],[(d.credited,d.fee_credited,d.interest_credited) for d in m.disputes(0)],[(y.fee_charged,y.interest_added) for _,y in m.places(0) if y.legs])
import h
h.show=lambda g,ms,when: w(when,ms)
base=[opened(100000),buy('1 Jan 10:10',0,30000),buy('10 Jan 10:10',1,10000),pay('25 Jan 10:10',0,2000),claim('26 Jan 10:10',0,0,28000,1,0),verdict('27 Jan 10:10',0,28000)]
B='25 Jan 10:10'
for ret,c2,v2 in (('28 Jan 10:10','29 Jan 10:10','30 Jan 10:10'),('5 Feb 10:10','6 Feb 10:10','7 Feb 10:10')):
    print('== returned',ret)
    go(base+[('27 Jan 12:00',),bounce(ret,0,2000,B),(ret[:-5]+'12:00',),claim(c2,1,0,1500,1,0,reason=1),verdict(v2,1,1500),(v2[:-5]+'12:00',),('25 Feb 12:00',),('3 Mar 12:00',)],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,DAYS=70,end='stop')
    print('without')
    go([x for x in base if x[0]!=B]+[('27 Jan 12:00',),(ret[:-5]+'12:00',),claim(c2,1,0,1500,1,0,reason=1),verdict(v2,1,1500),(v2[:-5]+'12:00',),('25 Feb 12:00',),('3 Mar 12:00',)],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,DAYS=70,end='stop')
