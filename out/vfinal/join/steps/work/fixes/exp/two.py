import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_cases as c, joined_a, joined_b
from joined_rows import DROPPED as D, EMITTED as E
def run(M,won,back,more=False):
    rows=[('31 Dec 23:00',lambda k:k.open(0,500_000,15),D),('1 Jan 10:10',lambda k:k.ask(0,0,300_000),E,D),('1 Jan 10:20',lambda k:k.clear(0,0,100_000,0,1),D),('3 Jan 10:10',lambda k:k.claim(0,0,0,50_000,1,0),D),
     ('5 Jan 10:10',lambda k:k.refund(0,0,0,100_000),D),('5 Jan 10:20',lambda k:k.clear(0,0,100_000,1,1),D),('5 Jan 11:10',lambda k:k.refund(0,1,0,100_000),D)]
    if won: rows+=[('5 Jan 12:10',lambda k:k.verdict(0,0,50_000),D)]
    for i,b in enumerate(back): rows+=[('6 Jan %d:10'%(10+i),lambda k,b=b:k.take_back(0,b,100_000,2),D)]
    w={('LEDGER',0,'posted_balance',0):-10**9,**{('DISPUTE',0,x,0):-1 for x in('credited','refunded')},**{('REFUND',0,x,i):-1 for x in('raised','stays') for i in(0,1)}}
    rows+=[('6 Jan 14:00',w)]
    return [(e[0][2][:3]+e[0][4]+str(e[0][5]),e[2]) for e in c.play(lambda p:M.Model(**p),(dict(R=14,D=1,F=2),None,rows))[1]]
for won in 0,1:
    for b in (0,),(1,),(0,1),(1,0):
        x,y=run(joined_a,won,b),run(joined_b,won,b); print(won,b,x==y,x)
