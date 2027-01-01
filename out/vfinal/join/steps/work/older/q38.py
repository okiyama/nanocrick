import sys; sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_cases as c, joined_a, joined_b
from joined_cases import *
L=lambda f:('LEDGER',0,f)
def rows(ref,claim_day,part,other):
    r=[('31 Dec 23:00', lambda k:k.open(0,100_000,1,3_650), DROPPED),('5 Jan 10:10',lambda k:k.ask(0,0,5_000),EMITTED),('5 Jan 10:20',lambda k:k.clear(0,0,5_000),DROPPED)]
    if other: r+=[('5 Jan 10:30',lambda k:k.ask(0,1,10_000),EMITTED),('5 Jan 10:40',lambda k:k.clear(0,1,10_000),DROPPED)]
    if ref: r+=[('13 Jan 10:10',lambda k:k.refund(0,0,0,5_000),DROPPED),('14 Jan 10:10',lambda k:k.take_back(0,0,5_000,1),DROPPED)]
    r+=[('%d Jan 10:10'%claim_day,lambda k:k.claim(0,0,0,5_000,5,1),DROPPED),('%d Jan 00:30'%(claim_day+2),{L('interest_sum'):0}),('24 Jan 10:10',lambda k:k.verdict(0,0,part),DROPPED),('25 Jan 00:30',{L('interest_sum'):0,L('posted_balance'):0})]
    return r
for R in (14,15):
  for other in (0,1):
    for ref in (0,1):
      for day,part in ((22,2_500),(22,5_000)):
        out=[]
        for M in (joined_a,joined_b):
            try: out.append([x[2] for x in play(lambda p:M.Model(**p),(dict(R=R,F=1,D=1,DAYS=60),None,rows(ref,day,part,other)))[1]])
            except Exception as e: out.append(type(e).__name__+str(e)[:80])
        print('R',R,'other',other,'refund',ref,'claim',day,'won',part,out, '' if out[0]==out[1] else '<<<')
