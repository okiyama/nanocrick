import re,sys,glob
for f in ['rules/entry-limits-design.md','rules/entry-limits-specs.md','rules/entry-limits-examples.md','rules/card-numbers-design.md','rules/card-numbers-specs.md','decisions/entry-limits.md','decisions/card-numbers.md']:
    try: t=open(f,encoding='utf-8').read()
    except FileNotFoundError: print('no',f); continue
    for i,l in enumerate(t.split('\n'),1):
        for m in re.finditer(r'\b(version|versions|R`? (=|is)|R = |at|for|between|number|numbers|is) ?`?17\b(?!, 18, 20| or higher)',l): print(f.split('/')[-1],i,l[max(0,m.start()-70):m.end()+75])
secs={'world/world-design.md':('## 28. ','## 29. '),'proof/proof-design.md':('## 30. ','## 31. '),'engine/engine-design.md':('## 23','## 24','## 25'),'engine/engine-specs.md':('## Rules version 20','## Rules version 21'),'proof/proof-specs.md':('## Rules version 20','## Rules version 21'),'world/world-specs.md':('## Rules version 20','## Rules version 21')}
for f,hs in secs.items():
    t=open(f,encoding='utf-8').read(); 
    for s in re.split(r'(?m)^(?=## )',t):
        if s.startswith(hs):
            for m in re.finditer(r'\b17\b(?!, 18, 20|\.\d| or higher)(?<!§17)',s):
                print(f.split('/')[-1],s[:22].strip(),'|',s[max(0,m.start()-75):m.end()+65].replace('\n','/'))
