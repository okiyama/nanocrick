"""The 13 new misreadings of the author, over the examples: which example shows each, and which invariants its table breaks there."""
import sys; D=sys.argv[1]; sys.path[:0]=[D,D+'/../approval-parts',D+'/../mid-year-rule',D+'/..']
import refunds_judge as j
secs=j.ex.sections()
i=[w[0] for w in j.W].index('an unnamed refund also uses up what a purchase has left')
for what,*pairs in j.W[i:i+13]:
    mod=j.plant(pairs); make=lambda d: j.new_b(d,mod); out=[]
    for s in secs:
        if not j.ex.example(s,make)[1]: continue
        g=j.ex.records(s); out.append(j.name_of(s)+' '+('silent' if not g else ' '.join(sorted(j.judged(g[0],[e[0] for e in g[1]],onto=make))) or 'silent'))
    print(what,'|',len(j.W),'|',', '.join(out),flush=True)
