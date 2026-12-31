"""kinds.py N: for each kind the N first streams: the new models against each other and the invariants, and the old model A (before/) on the same records."""
import sys, collections, importlib.util, os; sys.dont_write_bytecode=True
D='/home/julian/Projects/nanocrick-v11-text/gym/card-year/third-model/disputes'; sys.path.insert(0,D)
import disputes_check as C, disputes_streams as S
import disputes_a; KEEP=disputes_a.F['DISPUTE']
src=open(os.path.dirname(os.path.abspath(__file__))+'/before/disputes_a.py').read(); old=type(sys)('old'); old.__file__=D+'/disputes_a.py'; exec(compile(src,'old','exec'),old.__dict__)
disputes_a.F['DISPUTE']=KEEP
N=int(sys.argv[1]); first=int(sys.argv[2]) if len(sys.argv)>2 else 0; W=len(S.KINDS); lo=int(sys.argv[3]) if len(sys.argv)>3 else 0
hi=int(sys.argv[4]) if len(sys.argv)>4 else W
for k in range(lo,hi):
    dif=bad=par2=0; states=collections.Counter(); ex=[]
    for s in range(first*W+k,(first+N)*W+k,W):
        par,recs=S.overlap(s); j=C.judged(par,recs); at=C.life.differ(C.new_a(par),C.new_b(par),recs); bad+=bool(j); dif+=at is not None
        a=C.new_a(par); o=old.Model(**{x:y for x,y in par.items()})
        for q in recs: a.push(q); o.push(q)
        f=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum,[(m.dispute(0,i).fee_credited,m.dispute(0,i).interest_credited) for i in range(8)])
        if f(a)!=f(o): par2+=1; ex.append(s)
        states.update(d.state for d in a.disputes(0))
        if j or at is not None: print('   ',s,j,at)
    print(k,S.KINDS[k],'| A/B',dif,'| invariants',bad,'| old text differs',par2,'of',N,ex[:4],dict(states),flush=True)
