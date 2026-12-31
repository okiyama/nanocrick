"""The ten rows of the credit floor (world design 17.1, WORLD-646 to -655) counted with my model on the author's generated stream of `credits`, for the seeds given.
PYTHONPATH=<third-model/credit-balance> python3 floor14.py SEED ..."""
import sys,collections,struct; sys.dont_write_bytecode=True
import credit_world as W
from cardrules import *
from cardrules.records import *
for seed in map(int,sys.argv[1:]):
    recs,d,cnt=W.generate({**W.credit_set,'seed':seed})
    p=Params(d['A'],d['START_DAY'],d['DAYS'],d['N'],d['I'],d['RUN_TAG'],d['LATE_FEE_FIRST'],d['LATE_FEE_REPEAT'],d['HOLD_DAYS'],d['F'],d['PAYOUT_DAYS'],d['PAYOUT_CYCLES']); m=Model(d['R'],p); ck=Checker(); bad=set()
    f=collections.Counter(); at={}; dead=0; who=collections.defaultdict(set)
    paid=lambda a:[(q.day,q.amount,q.cycle) for q in (m.pay(a,y) for y in range(1,p.Y)) if q.state]
    for r in recs:
        if r[22]==0xFC: was=[(m.place(a).state,m.place(a).ended,len(paid(a))) for a in range(p.A)]
        o=m.apply(bytes(r)); dead+=isinstance(o,tuple) and o[0]=='dead'
        if r[22]==0xFC:
            day=(struct.unpack_from('<Q',r,8)[0]-1)//DAY_NS
            for a in range(p.A):
                q=m.place(a)
                if q.state and not was[a][0]: at[a]=max(0,-m.ledger(a).posted_balance)
                if q.ended>was[a][1]:
                    x=sum(m.pay(a,y).amount for y in range(1,1+p.Ya) if m.pay(a,y).state and m.pay(a,y).day==day)
                    for k,v in (('646 asked and paid',x>0),('648 in vain',x==0),('649 less than on the day',0<x<at[a]),('650 more than on the day',x>at[a]>0)):
                        f[k]+=v
                        if v: who[k].add(a)
        elif r[22]==0xFF:
            f['651 images with a WAITING request']+=any(m.place(a).state for a in range(p.A)); bad|=ck.check(m)
    for a in range(p.A):
        f['647 without a request']+=sum(1 for y in range(1+p.Ya,p.Y) if m.pay(a,y).state)
        for k in range(p.F):
            q=m.refund(a,k)
            f['652 back on the day']+=q.state==2 and q.taken_back_day==q.credited_day; f['653 back a day later']+=q.state==2 and q.taken_back_day==q.credited_day+1
            f['654 back over a cut']+=q.state==2 and q.taken_back_cycle==q.credited_cycle+1; f['655 PAID_SINCE']+=q.state==1 and q.marks>>4&1
    print('seed',seed,len(recs),'records',dead,'dead, invariants broken',sorted(bad)); [print('   ',k,f[k],'on %d accounts'%len(who[k]) if k in who else '') for k in sorted(f)]
    print('    smallest row',min(f.values()),flush=True)
