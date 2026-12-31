"""Is VQ9 true of a right program when the first request with a number lies beyond the decision log?  vq9far.py AUTHORDIR"""
import sys; sys.dont_write_bytecode = True
import orders19 as O, random_v19 as V
from cardrules import *; from cardrules.records import *
from cardrules.invariants import Checker
D=O.D0; T=O.T; p=Params(2,D,45,40,2,7,2500,3500,7,2,3)
def dec(n,t,bank=None): return through(p, auth_decide(p,0,n,t,1000,merchant=77),bank)
def go(evs):
    recs=[account_open(p,0,T(1,0)-3600*10**9,1000000,5),tick(T(1,0))]; e=0
    for x in evs:
        if x[0]=='t': recs.append(tick(x[1])); e+=1; recs.append(checkpoint(x[1],e))
        else: recs.append(dec(*x[1:]))
    m,ctl,*_=V.play(19,p,recs); mm=Model(19,p); ck=Checker(); bad=set()
    for r in recs:
        mm.apply(r)
        if r[22]==0xFF: bad|={y[0] for y in ck.check(mm)}
    s=mm.auth(0); print('window',s.window_base,s.window_next,'log',hex(s.decision_log),'emitted',len(mm.egress),'mine',sorted(bad) or 'hold','author',[v[3] for v in V.theirs(p,recs,sys.argv[1])])
for first in (16,20,39):
    print('number',first,'first through bank 1 beyond the log, then bank 3 in the same window and in the next two')
    go([('d',first,T(1,9),1),('d',first,T(1,9,5)),('t',T(1,10)),('d',first,T(1,10,5)),('t',T(1,11)),('d',first,T(1,11,5)),('t',T(1,12))])
print('number 20 first through bank 1, then 5 in window, then tick, then 20 by bank 3')
go([('d',20,T(1,9),1),('d',5,T(1,9,5)),('t',T(1,10)),('d',20,T(1,10,5)),('d',21,T(1,10,6)),('t',T(1,11))])
