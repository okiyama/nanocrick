"""Third look, point 5: DV11 of the disputes text at d7646ce1 and an account or a part that comes between the TICK and the CHECKPOINT; the same for VB14 at 23."""
import sys; which=sys.argv[1]; B='/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/'
import types
if which=='11':
    sys.path.insert(0,B+'tmd3/gym/card-year/third-model/disputes'); import disputes_check as cc
    sys.modules['chargebacks_check']=types.ModuleType('chargebacks_check')
else:
    sys.path.insert(0,B+'tm3/gym/card-year/third-model/chargebacks'); import chargebacks_check as cc
from cardrules import *; from cardrules.records import *
Y=21184
def at(d,s=43200): return ((Y+d)*86400+s)*10**9
p=Params(A=1,START_DAY=Y,DAYS=31,N=5,I=2,RUN_TAG=5,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7,D=4,H=4,SEND_DAYS=60,ANSWER_DAYS=30,TIP_PERCENT=30)
d=dict(R=int(which),A=1,START_DAY=Y,DAYS=31,N=5,I=2,D=4,RUN_TAG=5,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=7)
if which=='23': d.update(H=4,SEND_DAYS=60,ANSWER_DAYS=30,TIP_PERCENT=30)
op=lambda t: account_open(p,0,t,99999999,1,rate=0); T=lambda n: tick((Y+n)*DAY_NS); K=lambda n: checkpoint((Y+n)*DAY_NS,n); S=(Y*DAY_NS)
c0=lambda part_: claim(p,0,0,at(1),20000,1,0,part_,0,Y)
acc=[T(1),K(1),c0(0),T(2),op(at(2,1)),K(2)]
prt=[op(S),part(p,0,0,at(0),30000,0,1),T(1),K(1),c0(1),T(2),part(p,0,0,at(2,1),30000,1,0),K(2)]
new=[op(S),T(1),K(1),c0(0),T(2),part(p,0,0,at(2,1),30000,0,0),K(2)]
ctl1=[T(1),K(1),c0(0),T(2),K(2),op(at(2,1))]; ctl2=prt[:-2]+[K(2)]
bef=[T(1),K(1),c0(0),op(at(1,50000)),T(2),K(2)]
for n,recs in (('account after the TICK',acc),('part 1 after the TICK',prt),('the only part after the TICK',new),('account after the CHECKPOINT',ctl1),('no part 1',ctl2),('account before the TICK',bef)):
    m=cc.new_a(d); 
    for r in recs: m.push(r)
    b=cc.new_b(d); [b.push(r) for r in recs]
    print(which,n,'| state',m.dispute(0,0).state if hasattr(m,'dispute') else [x.state for x in m.disputes(0)],'| dead',len(m.dlq),'| models equal',cc.table(m)==cc.table(b),'| violations',cc.judged(d,recs) or 'none')
