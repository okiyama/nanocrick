"""Finding 1 with one step a day at its end, and the seeds of rlate.py that the time of the refunds puts right."""
from rlate import *
D=lambda d,h:24*(d-1)+h
def h2():
    c_=lambda j,x,re:(lambda k:k.claim(0,j,0,x,1,0,0,re)); v_=lambda j,x:(lambda k:k.verdict(0,j,x,1))
    return [(9,'ask',lambda k:k.ask(0,0,300000),None),(10,'part 200000',lambda k:k.clear(0,0,200000,0,1),None),(D(2,10),'claim 0 150000',c_(0,150000,3),None),(D(2,12),'claim 1 50000',c_(1,50000,1),None),
      (D(3,10),'refund 0 100000',lambda k:k.refund(0,0,0,100000),0),(D(5,10),'refund 1 200000',lambda k:k.refund(0,1,0,200000),1),(D(5,12),'verdict 0',v_(0,150000),None),(D(5,13),'verdict 1',v_(1,50000),None),
      (D(6,10),'part 100000',lambda k:k.clear(0,0,100000,1,0),None),(D(6,12),'back 1',lambda k:k.take_back(0,1,200000,2),1)]
for sp in (0,1):
    w,x,a,b=judge(h2(),sparse=sp); print('finding 1,','a step a day' if sp else 'a step after each record',w,x,'with',a.ledger(0).posted_balance,'without',b.ledger(0).posted_balance,'equal tables',bytes(run(h2(),joined_b.Model,sparse=sp).t)==bytes(a.t))
keep=joined_a.Model
for s in (520044,520058,520079,520356,520824,520852,521030,521152,521322,521335,521388,521772,521837):
    joined_a.Model=STAMP; w=judge(late(s))[0]; joined_a.Model=keep
    if w!='wrong': print('right by stamp',s); tell(small(late(s)))
