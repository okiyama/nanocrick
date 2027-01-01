import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_cases as c, joined_a, joined_b
from joined_rows import DROPPED as D, EMITTED as E
def run(M,ret):
    rows=[('31 Dec 23:00',lambda k:k.open(0,200_000,1,3650),D),('1 Jan 10:10',lambda k:k.ask(0,0,100_000),E,D),('1 Jan 10:20',lambda k:k.clear(0,0,100_000),D),
     ('5 Feb 10:10',lambda k:k.claim(0,0,0,60_000,1,0),D),('10 Feb 10:10',lambda k:k.pay(0,0,80_000),D)]
    if ret: rows+=[('11 Feb 10:10',lambda k:k.pay(0,1,1_000),D)]
    rows+=[('20 Feb 10:10',lambda k:k.verdict(0,0,60_000),D)]
    if ret: rows+=[('25 Feb 10:10',lambda k:k.bounce(0,1,1_000,'11 Feb 10:10'),D)]
    w={('LEDGER',0,x,0):-1 for x in('posted_balance','interest_sum')}; w[('DISPUTE',0,'interest_credited',0)]=-1
    rows+=[('20 Feb 12:00',dict(w)),('25 Feb 12:00',dict(w))]; rows.sort(key=lambda r:(c.ns(r[0])))
    return [(e[0][1],e[0][4],e[2]) for e in c.play(lambda p:M.Model(**p),(dict(R=15,D=1,DAYS=60,LATE_FEE_FIRST=0,LATE_FEE_REPEAT=0,F=0),None,rows))[1]]
for M in joined_a,joined_b:
    for r in 0,1: print(M.__name__,r,run(M,r))
