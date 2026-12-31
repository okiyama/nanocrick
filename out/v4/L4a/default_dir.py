#!/usr/bin/env python3
"""default_dir.py REPO : the name of the default directory of `slice` at versions 1 to 4, from the text of world-design.md §6.1 alone."""
import hashlib,sys
t=open(sys.argv[1]+'/docs/intent/gym/card-year/world/world-design.md').read()
blocks=[b.split('\n```')[0].strip('\n') for b in t.split('\n```\n')]
def block(first): return next(b for b in blocks if b.lstrip().startswith(first) or ('\n'+first) in b and 'clearing_lag' in b)
one=block('seed = ').splitlines(); a=next(i for i,l in enumerate(one) if l.startswith('seed = ')); z=next(i for i,l in enumerate(one) if l.startswith('prompt_max_s'))
lines={1:one[a:z+1]}
lines[2]=lines[1]+block('payer_classes = ').splitlines()
lines[3]=lines[2]+block('late_fee_first = ').splitlines()
lines[4]=lines[3]+block('hold_days = ').splitlines()[:2]
for v,l in lines.items():
    text='\n'.join(l)+'\ngenerator_version = 1\n'+(f'rules_version = {v}\n' if v>1 else '')
    print(v,len(l),l[-1],'slice-'+hashlib.sha256(text.encode()).hexdigest()[:16])
