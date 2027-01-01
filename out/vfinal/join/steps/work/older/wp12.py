import re,difflib
W={'world/world-specs.md','world/world-design.md'}
P={'proof/proof-specs.md':{'PROOF-1452','PROOF-1484','PROOF-1532','PROOF-1602','PROOF-1605'},
 'proof/proof-design.md':{110,120,163,391,2105,2482,2664,2884},
 'engine/engine-specs.md':{7,'ENGINE-RUN-271','ENGINE-RUN-272'},
 'rules/approval-parts-design.md':{248}}
def r(l):
    l=re.sub(r'\bneither 9 nor 10\b','none of 9, 10 and 12',l)
    l=re.sub(r'((?:\d, )*\b\d) (or|and) 10\b(?!,\d)(?! (?:or|and) 12)',r'\1, 10 \2 12',l)
    l=re.sub(r'\b(versions?|from) (\d) to 10\b(?! (?:or|and) 12)',r'\1 \2 to 10 and 12',l)
    return l
log=[]
for f in list(W)+list(P):
    o=[]
    for n,l in enumerate(open(f,encoding='utf-8').read().split('\n'),1):
        m=re.match(r'- \[.\] \*\*NC-GYM-CARD-(\S+?)\*\*',l); i=m[1] if m else ''; x=l
        if f in W:
            if not (f.endswith('design.md') and n in (1069,1076,1218,1395,922)) and i not in ('WORLD-983','WORLD-164','WORLD-109','WORLD-815'): x=r(l)
        elif n in P[f] or i in P[f]: x=r(l)
        if x!=l: log.append((f,i or n))
        o.append(x)
    open(f,'w',encoding='utf-8').write('\n'.join(o))
print(len(log))
