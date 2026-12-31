import re,sys
R=sys.argv[1]; p=R+'/docs/intent/gym/card-year/proof/proof-specs.md'; s=open(p).read()
for n in [1204,*range(1207,1216),1236]:
    a=f'- [ ] **NC-GYM-CARD-PROOF-{n}**'; assert s.count(a)==1,n; s=s.replace(a,a.replace('[ ]','[x]'))
open(p,'w').write(s)
p=R+'/gym/card-year/README.md'; s=open(p).read()
a='Of the attack suites only `attack oracle` runs them: the first two at every scale, the third from `release` on.'
assert s.count(a)==1
s=s.replace(a,a+' It also runs 33 worked examples of an approval that expires, is cleared around the end of its term, or does neither, at every scale; their results are stated on a page of the rules and required of both programs.')
open(p,'w').write(s)
