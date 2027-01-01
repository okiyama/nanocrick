# Third look: what the payout rule pays on the author's streams, on my model. price3.py N [cuts]
import sys,collections; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path[:0]=[T+'/model3']
from cardrules import *; import cardrules.model as MM
sys.path.append(T+'/c3/gym/card-year/third-model/account-changes'); import changes_streams as st
N=int(sys.argv[1]); mk=st.cuts if 'cuts' in sys.argv else st.make; c=collections.Counter(); S0={}
class W(Model):
    def _judge(m,a,S):
        b=m.asked(a); n=[x.raw() for x in (m.change(a,j) for j in range(m.Q))]; super()._judge(a,S); e=m.asked(a)
        new=[j for j in range(m.Q) if m.change(a,j).kind==1 and m.change(a,j).state==1 and n[j][48]!=1]
        for j in new:
            x=m.change(a,j); cut=x.value<x.old_value; c['changes applied beside a credit, '+('cut' if cut else 'raise or same')]+=b['credit']>0
            if e['paid']<b['paid']: c['a change lowered the payout']+=1
            if cut: m.marks.setdefault(a,{})[j]=m.stored(S)
for k in range(N):
    d,recs=mk(k)
    if d['R']!=24: continue
    p=Params(d['A'],d['START_DAY'],d['DAYS'],d['N'],d['I'],d['RUN_TAG'],d.get('LATE_FEE_FIRST',0),d.get('LATE_FEE_REPEAT',0),d.get('HOLD_DAYS',0),d.get('Q',0)); m=W(24,p); m.marks={}; c['streams']+=1
    for r in recs:
        w=m.world.windows_settled; m.apply(r)
        if r[22]!=0xFC or m.world.windows_settled==w: continue
        t=m.stored(int.from_bytes(r[8:16],'little'))
        for a in range(p.A):
            mk_={j:z for j,z in m.marks.get(a,{}).items() if t-z<=p.HOLD_DAYS*86400}; l=m.ledger(a); L=m.auth(a).credit_limit; H=l.confirmed_holds; cr=-l.posted_balance
            if not m.marks.get(a) or cr<=0 or not H: continue
            g=m.asked(a); v14=max(0,min(cr,L+cr-H)); al=max([0]+[min(H,m.change(a,j).held_before,m.change(a,j).old_value-L) for j in mk_]); old=max(0,min(cr,L+cr-H+al)); new=g['paid']
            c['questions']+=1; c['asked for']+=cr; c['paid, sums (before)']+=old; c['paid, taken']+=new; c['paid, version 14 alone']+=v14
            if new<old: c['less: questions']+=1; c['less: cents']+=old-new
            if new>old: c['more: questions']+=1; c['more: cents']+=new-old
            if new<v14: c['BELOW VERSION 14']+=1
            if new==0<old: c['nothing where the sums paid']+=1; c['and version 14 pays there']+=v14>0
            if new and new-cr+H>g['payout_limit']: c['BEYOND THE PAYOUT LIMIT']+=1
            if new-cr+H>L and new: c['leaves the account over the limit in force']+=1
for k,v in sorted(c.items()): print(f'{k:60}{v:>18,}')
