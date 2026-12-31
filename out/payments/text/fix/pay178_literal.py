import sys
sys.path.insert(0,'/home/julian/Projects/nanocrick-pay-text/gym/card-year/third-model/payments')
import pay_check as c, pay_examples as ex, pay_invariants as inv, collections
real=inv.judge_shares
def literal(kind):
    def f(m,a,h,cuts,need):
        rows=[]
        for (b,n),w in h.at.items():
            if b!=a: continue
            y=m.place(a,n)
            if y.state==2: rows.append((n,y,w['returned'][0]))
        for n,y,i in rows:
            closed=sum(k<i for k in cuts) if kind!='old, last barrier' else len(cuts)
            both=[h.recount(a,k)['cycles'][:closed] for k in (i-1,i)] if closed else [[],[]]
            diff=sum(q['interest'] for q in both[1])-sum(p['interest'] for p in both[0])
            lower=any(k<n and j==i and z.credited_cycle<z.returned_cycle for k,z,j in rows)
            ok=not lower and (kind!='new' or y.credited_cycle<y.returned_cycle)
            need(y.interest_added==(diff if ok else 0),'P178',a,n)
    return f
for kind in ('new','old, before the step','old, last barrier'):
    inv.judge_shares=literal(kind)
    for name,make in (('A',c.new_a),('B',c.new_b)):
        bad=[];n=0
        for s in ex.sections():
            if 'Run: ' not in s: continue
            par,recs,_=ex.records(s); n+=1
            try: w=c.judged(par,recs,onto=make,each=1)
            except Exception as e: w=repr(e)
            if w: bad.append((s.split(':')[0],w if isinstance(w,str) else sorted(w)))
        print(kind,'| model',name,n,'streams; named:',len(bad),bad[:4],flush=True)
    if kind=='new':
        ps=[(d,r) for _,d,r in c.pool(20) if d['R']==c.R_PAYMENTS][:30]
        print('  drawn streams',len(ps),'named',sum(bool(c.judged(d,r)) for d,r in ps))
        for what,*pairs in c.W:
            if what.startswith('the interest'):
                mod=c.plant(pairs); got=[]
                for s in ex.sections():
                    if 'Run: ' in s and s.split(':')[0] in ('P55','P56','P62','P3'):
                        par,recs,_=ex.records(s); got.append((s.split(':')[0],sorted(c.judged(par,recs,onto=lambda d:c.new_b(d,mod),each=1))))
                print('  planted:',what,got)
