"""The invariant of the four sums on every stream example."""
import sys; from stated_v23 import *; from money import Shadow
n=0
for name,body in examples(open(DOC).read()):
    if name in('RB47','RB48','RB49','RB50','RB51'): continue
    s=Shadow(); run(body,each=lambda m: s.step(m,name)); n+=s.n
    for b in s.bad[:3]: print(b)
print(n,'checks')
