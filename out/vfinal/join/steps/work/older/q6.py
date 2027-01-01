import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/line15/gym/card-year/third-model/joined')
import joined_cases as c, joined_a, joined_b
from joined_cases import *
L=lambda f:('LEDGER',0,f)
def rows(pay):
    r=[('31 Dec 23:00', lambda k:k.open(0,100_000,1,3_650), DROPPED),('1 Jan 10:10',lambda k:k.ask(0,0,30_000),EMITTED),('1 Jan 10:20',lambda k:k.clear(0,0,30_000),DROPPED),
     ('3 Jan 10:10',lambda k:k.claim(0,0,0,28_000,1,0),DROPPED)]
    if pay: r+=[('20 Jan 10:10',lambda k:k.pay(0,0,2_000),DROPPED)]
    r+=[('28 Jan 11:30',{L('interest_sum'):0,L('grace'):0,L('past_due'):0,L('cycle_late_fee'):0,L('posted_balance'):0}),('28 Feb 00:30',{L('interest_sum'):0,L('cycle_late_fee'):0,L('posted_balance'):0,('STATEMENT',0,'new_balance',0):0})]
    return r
for pay in (0,1):
    for w,M in (('A',joined_a),('B',joined_b)):
        try: print(pay,w,[(x[0][1],x[0][-1],x[2]) for x in play(lambda p:M.Model(**p),(dict(R=15,D=1,DAYS=60,LATE_FEE_FIRST=0),None,rows(pay)))[1]])
        except Exception as e: print(pay,w,type(e).__name__,e)
