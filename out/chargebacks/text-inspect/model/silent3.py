"""Third look, point 2: four wrong programs: which examples they break, which invariants see their tables there, and on my own streams."""
from gen import *; import re, chargebacks_examples as ex
src=open(cc.__file__).read()
P={'bars':[(cc.ROOM,cc.ROOM+' - b.open_all')],'cut to no exchange':[(cc.ROOM,cc.ROOM+"\n        room -= b.open_all if b.open_all < room else 0")],'not added again':[(cc.AGAIN_,')')],'end of range':[('< self.end_ns:','<= self.end_ns:')]}
assert open(cc.chargebacks_b.__file__).read().count('< self.end_ns:')==1
mine=[build(s) for s in [*range(3000,3015),*range(6000,6015)]]
for n,pairs in P.items():
    make=cc.planted_card(cc.plant(pairs)); br=[];inv={}
    for s in ex.sections():
        name=s.split(':')[0]; ex.RUNS.clear()
        try: e=ex.example(s,make)[1]
        except Exception as x: e=[repr(x)[:60]]
        if e:
            br.append(name)
            if re.search(r'^Run: ',s,re.M) and '| Time | Record' in s:
                par,recs,_=ex.records(s)
                if par['R']==23 and all(isinstance(r,bytes) for r in recs): inv[name]=sorted(cc.judged(par,recs,make))
    d=0; v=collections.Counter()
    for p,recs,_ in mine:
        a,b=cc.new_a(dic(p)),make(dic(p)); [(a.push(r),b.push(r)) for r in recs]
        if cc.table(a)!=cc.table(b): d+=1
        v.update(cc.judged(dic(p),recs,make))
    print(n,'| breaks',br,'| invariants there',inv,'| of 30 own streams differ',d,'| invariants',dict(v),flush=True)
