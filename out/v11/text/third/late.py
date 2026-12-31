"""A withdrawal that reaches the stream long after the day it is stamped with."""
import sys; sys.dont_write_bytecode=True
import exact as X, disputes_check as C
from disputes_a import *
A=X.A; A.Model.open=X.old_open; A.takes_over=X.old_take; A.extent=X.old_extent
def run(stamp, days=50, twin=False):
    par=dict(R=11,A=1,START_DAY=21184,DAYS=days,N=4,I=1,D=8,RUN_TAG=1,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7); m=A.Model(**par); s=m.START_DAY; P,Q=m.P0,m.Q0
    at=lambda d: (s+d)*DAY_NS+43200*NS
    ev={0:[PART(1,P+1,50000,at(0),0,0)]+[PART(1,P,160000,at(0),0,0)]*(not twin)}
    if not twin: ev.update({4:[CLAIMED(1,Q,P,60000,s,at(4),3,0,0)],33:[FOUND(1,Q,3,60000,at(stamp))],40:[CLAIMED(1,Q+1,P,160000,s,at(40),3,0,0)],45:[FOUND(1,Q+1,1,160000,at(45))]})
    out=[OPENRATE(1,99999999,1,7300,m.START_NS)]
    for d in range(days): out+=ev.get(d,[])+[TICK((s+d+1)*DAY_NS),CHECKPOINT(d+1,(s+d+1)*DAY_NS)]
    out.append(END())
    b=C.new_b(par)
    for q in out: m.push(q); b.push(q)
    l=m.ledger(0); print(stamp,twin,l.posted_balance,l.interest_sum,[m.dispute(0,k).interest_credited for k in (0,1)],C.life.differ(C.new_a(par),C.new_b(par),out),C.judged(par,out))
run(33); run(5); run(20); run(0,twin=True)
run(33,80); run(5,80); run(0,80,True)
