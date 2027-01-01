import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_cases as c, joined_a, joined_b
D=c.DROPPED if hasattr(c,'DROPPED') else None
from joined_rows import DROPPED, EMITTED
def run(refund):
    par=dict(R=14,F=1,D=2); 
    for M in (joined_a,joined_b):
        rows=[('31 Dec 23:00',lambda k:k.open(0,200_000,15),DROPPED),('1 Jan 10:10',lambda k:k.ask(0,0,100_000),EMITTED,DROPPED),('1 Jan 10:20',lambda k:k.clear(0,0,100_000),DROPPED),
         ('5 Jan 10:10',lambda k:k.claim(0,0,0,30_000,1,0,reason=1),DROPPED),('5 Jan 11:10',lambda k:k.claim(0,1,0,30_000,1,0,reason=3),DROPPED)]
        if refund: rows+=[('10 Jan 10:10',lambda k:k.refund(0,0,0,100_000),DROPPED)]
        rows+=[('11 Jan 10:10',lambda k:k.verdict(0,0,30_000),DROPPED),('11 Jan 10:20',lambda k:k.verdict(0,1,30_000),DROPPED)]
        if refund: rows+=[('11 Jan 11:10',lambda k:k.take_back(0,0,100_000,2),DROPPED)]
        want={('LEDGER',0,'posted_balance',0):-1,**{('DISPUTE',0,x,i):-1 for x in('state','credited','refunded') for i in (0,1)}}
        if refund: want[('REFUND',0,'stays',0)]=-1
        rows+=[('11 Jan 12:00',want)]
        print(M.__name__,refund,[(e[0][2:],e[2]) for e in c.play(lambda p:M.Model(**p),(par,None,rows))[1]])
run(0); run(1)
