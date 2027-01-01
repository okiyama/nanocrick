import re
D='docs/intent/gym/card-year/proof/'
p=D+'proof-specs.md'; s=open(p).read()
for n in [1223,1235,1224,1225,1226,1227,1228,1229,1230,1231,1232]:
    a=f'- [ ] **NC-GYM-CARD-PROOF-{n}**'; assert s.count(a)==1,n; s=s.replace(a,a.replace('[ ]','[x]'))
open(p,'w').write(s)
p=D+'proof-design.md'; s=open(p).read()
a='**What only `attack barriers` is certain to hit.**'; assert s.count(a)==1
s=s.replace(a,'''**Streams of rules version 4.** The suite runs the stream of the expiry case L26 at every scale, with the run of the explicit plans below and with the aimed kills of `L26-aimed` (§9.5). From `release` on it also runs `expiry`, under those explicit plans and under seeded schedules. The report has the same lines for the streams of version 4, marked `rules version 4:`, and they inform and are no check.

'''+a)
open(p,'w').write(s)
