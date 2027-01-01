import sys; sys.argv=[sys.argv[0],sys.argv[1]]
import j20, entry_examples as ex, w20, entry_waiting as W
top={}
class B(j20.J):
    def push(m,r):
        g=super().push(r)
        for a in range(m.A): top[name]=max(top.get(name,0),(m.block(m.auth(a))-1)%4+1 if m.block(m.auth(a)) else 0)
        return g
ex.COUNTS.clear()
for s in ex.sections():
    name=s.split('.')[0]
    if name in('E13','E34','E35'): continue
    ex.example(s,lambda p:B(**p))
print({k:v for k,v in top.items() if v})
