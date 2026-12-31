"""Numbers the lines of pay-specs.tpl, writes payments-specs.md and the requirement table of payments-design.md."""
import re, os
H=os.path.dirname(os.path.abspath(__file__)); D='/home/julian/Projects/nanocrick-pay-text/docs/intent/gym/card-year/rules/'
s=open(H+'/pay-specs.tpl',encoding='utf-8').read()
keys=re.findall(r'^- \[ \] (\w+) — ',s,re.M); assert len(set(keys))==len(keys)
num={k:f'{i+1:03}' for i,k in enumerate(keys)}
s=re.sub(r'^- \[ \] (\w+) — ',lambda m:f'- [ ] **NC-GYM-CARD-RULES-PAY-{num[m[1]]}** — ',s,flags=re.M)
s=re.sub(r'\{(\w+)\}',lambda m:f'`PAY-{num[m[1]]}`',s)
from version import fifteen
open(D+'payments-specs.md','w',encoding='utf-8').write(fifteen(s))
if __name__=='__main__': print(len(keys)); print({k:num[k] for k in keys})
