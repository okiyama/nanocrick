import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
V=re.compile(r'\b17,? (or|and|nor) 20\b(?!,? (?:and|or) 21)(?! to| of version 8)')
tot=0
for f in ('world/world-design.md','world/world-specs.md','engine/engine-design.md','engine/engine-specs.md','proof/proof-design.md','proof/proof-specs.md'):
    t=open(subs.D+f).read(); L=t.split('\n')
    for i,l in enumerate(L):
        l2=re.sub(r'none of 12, 17 and 20\b','none of 12, 17, 20 and 21',l)
        l2=re.sub(r'neither 17 nor 20\b(?!,? (?:nor|and) 21)','none of 17, 20 and 21',l2)
        def r(m):
            pre=l2[:m.start()]
            return '17, 20 '+m[1]+' 21'
        l3=V.sub(r,l2)
        if l3!=l:
            for m in V.finditer(l2):
                c=l2[max(0,m.start()-45):m.end()+45]
                if not re.search(r'\d, 17,? (or|and) 20',l2[max(0,m.start()-6):m.end()]): print(f[6:],i+1,'|',c)
            tot+=1; L[i]=l3
    open(subs.D+f,'w').write('\n'.join(L))
print('lines',tot)
