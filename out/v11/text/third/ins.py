"""ins.py DIR N FIRST LO HI [full]: a model of the inspector's (DIR/cardrules) beside mine on N streams of each kind LO..HI-1; without `full` only the ledger, the credits and the statements are compared."""
import sys, os; sys.dont_write_bytecode=True
R='/tmp/claude-1000/s/932045526554/scratchpad/v11text/'; D='/home/julian/Projects/nanocrick-v11-text/gym/card-year/third-model/disputes'
sys.path[:0]=[R+sys.argv[1],D]
from cardrules import Model, Params
import disputes_check as C, disputes_streams as S
N,first,lo,hi=map(int,sys.argv[2:6]); full='full' in sys.argv; W=len(S.KINDS)
def streams():
    if lo<0:
        for s in range(first,first+N): yield 0,s,S.again(s)
        return
    for k in range(lo,hi):
        for s in range(first*W+k,(first+N)*W+k,W): yield k,s,S.overlap(s)
import collections; n=collections.Counter(); bad=collections.defaultdict(list)
for k,s,(par,recs) in streams():
    i=Model(par['R'],Params(**{x:y for x,y in par.items() if x!='R'})); a=C.new_a(par); at=None
    for q in recs:
        i.apply(q); a.push(q)
        if full and at is None and q[22]!=1 and bytes(i.table)!=C.table(a): at='slots'
    f=lambda t:t[64*(1+1):64*(a.Q0-par['N'])]+b''.join(t[64*h+40:64*h+48]+t[64*h+56:64*h+64] for h in range(a.Q0,a.slot_count))
    if full and at is None and ([bytes(x) for x in i.egress]!=[bytes(x) for x in a.egress] or [bytes(x) for x in i.dead]!=[bytes(x) for x in a.dlq]): at='outputs'
    if not full and f(bytes(i.table))!=f(C.table(a)): at='money'
    n[k]+=1
    if at: bad[k].append((s,at,i.ledger(0).posted_balance-a.ledger(0).posted_balance))
for k in n: print(k,S.KINDS[k] if lo>=0 else 'again',n[k],'differ',len(bad[k]),bad[k][:5])
