#!/usr/bin/env python3
"""docs.py ROOT design|close [LINES]|readme : the word of the list in the design (before the tests), then the markers and the README (at the end)."""
import sys,re
R,what=sys.argv[1:3]
def sub(p,prs):
    s=open(R+p).read()
    for a,b in prs:
        assert s.count(a)==1,(p,a[:80],s.count(a)); s=s.replace(a,b)
    open(R+p,'w').write(s)
P='/docs/intent/gym/card-year/proof/'
if what=='design':
    sub(P+'proof-design.md',[("`report-late-fee` for that in a statement line.","`report-late-fee` for that in a statement line. `applied-version` stands for the version a life was told to apply, where the chain is built for it.")])
elif what=='close':
    s=open(R+P+'proof-specs.md').read()
    for n in sys.argv[3].split(',') if len(sys.argv)>3 else '1254 1255 1256 1257 1258 1267 1268 1269 1291 1292 1293 1295 1297 1312 1313 1315'.split():
        a=f'- [ ] **NC-GYM-CARD-PROOF-{n}**'; assert s.count(a)==1,n; s=s.replace(a,a.replace('[ ]','[x]'))
    open(R+P+'proof-specs.md','w').write(s)
else:
    sub('/gym/card-year/README.md',[("Of the attack suites `oracle` and `invariants` run them: the first two at every scale, the others from `release` on.","The attack suites `oracle` and `invariants` run them: the first two at every scale, the others from `release` on. `matrix` runs `limits` at every scale, in 25 cells at `fast` and 132 from `release` on, because this version has a fourth operator. `kills` runs one worked example at every scale, killed on both sides of a counted request and of the close that sets the count back, and from `release` on `limits` under seeded kills; `determinism` runs `limits` from `release` on. The list of `mutants` has 39 defects of the limit.")])
