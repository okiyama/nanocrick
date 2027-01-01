import re
D='docs/intent/gym/card-year/'
def mv(f,num,before,h='## '):
    s=open(D+f,encoding='utf-8').read()
    parts=re.split(r'(?m)^(?='+h+r'\d+\. )',s)
    i=[k for k,p in enumerate(parts) if p.startswith('%s%d. '%(h,num))]; j=[k for k,p in enumerate(parts) if p.startswith('%s%d. '%(h,before))]
    assert len(i)==1 and len(j)==1,(f,i,j)
    p=parts.pop(i[0]); j=j[0]-(i[0]<j[0])
    if not p.endswith('\n\n'): p=p.rstrip('\n')+'\n\n'
    parts.insert(j,p); t=''.join(parts).rstrip('\n')+'\n'
    open(D+f,'w',encoding='utf-8').write(t); print(f,[re.match(h+r'(\d+)',x)[1] for x in parts[1:]])
mv('engine/engine-design.md',15,16); mv('proof/proof-design.md',21,22); mv('world/world-design.md',19,20)
def mvh(f,head,before):
    s=open(D+f,encoding='utf-8').read(); parts=re.split(r'(?m)^(?=## )',s)
    i=[k for k,p in enumerate(parts) if p.startswith(head)]; j=[k for k,p in enumerate(parts) if p.startswith(before)]
    assert len(i)==1 and len(j)==1,(f,i,j)
    p=parts.pop(i[0]); j=j[0]-(i[0]<j[0]); parts.insert(j,p.rstrip('\n')+'\n\n')
    open(D+f,'w',encoding='utf-8').write(''.join(parts).rstrip('\n')+'\n')
mvh('proof/proof-specs.md','## 16. Disputes','## Rules version 12:'); 
s=open(D+'proof/proof-specs.md').read(); s=s.replace('## 16. Disputes (rules version 11)','## Rules version 11: disputes'); open(D+'proof/proof-specs.md','w').write(s)
mvh('engine/engine-specs.md','## Rules version 11:','## Rules version 12:'); mvh('world/world-specs.md','## Rules version 11:','## Rules version 12:')
