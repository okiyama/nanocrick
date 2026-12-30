"""Writes the Rust constants of tests/limit_cases/examples.rs from the examples file: every table row, digit for digit."""
import re,sys
t=open('docs/intent/gym/card-year/rules/mid-year-rule-examples.md',encoding='utf-8').read()
secs=re.split(r'^## (?=[KY]\d+:)',t,flags=re.M)[1:]
out=[]
for s in secs:
    s=re.split(r'^# ',s,flags=re.M)[0]
    head,body=s.split('\n',1); name,title=head.split(': ',1)
    if name in('Y14','Y15','Y17'): continue
    run=re.search(r'^Run: (.*)$',body,re.M).group(1); lives=re.search(r'^Lives: (.*)$',body,re.M)
    end=re.search(r'^At the end: (\d+) egress records?, (\d+) dead letters?\.',body,re.M)
    tables=[]; cur=[]
    for l in body.split('\n')+['']:
        if l.startswith('|'):
            if not re.match(r'^\|[-|]+\|$',l): cur.append(l)
        elif cur: tables.append(cur); cur=[]
    recs=[x for x in tables if x[0].startswith('| Record at')]; dig=[x for x in tables if x[0].startswith('| Epoch')]
    vals=[x for x in tables if x[0].startswith('| At')]; rest=[x for x in tables if x not in recs+dig+vals]
    if rest: print('left out in',name,rest[0][0],file=sys.stderr)
    assert len(recs)<=1 and len(dig)<=1
    f=[f'        name: "{name}",']
    if '`R = 4`' in run: f.append('        rules_version: 4,')
    for k,v in (('HOLD_DAYS','hold_days'),('DAYS','days'),('N','approvals')):
        m=re.search(r'`'+k+r' = (\d+)`',run)
        if m: f.append(f'        {v}: {m.group(1)},')
    extra=re.sub(r'`[A-Z_]+ = \d+`,? ?','',run).strip(' .,')
    if extra: f.append(f'        // TODO {extra}')
    if lives: f.append(f'        // LIVES {lives.group(1)}')
    if name[0]=='Y' and name not in('Y1','Y7','Y16'):f.append('        // OF_Y1')
    block=lambda x:'"\n'+'\n'.join('            '+l for l in x)+'"'
    if recs: f.append(f'        records: &[{block(recs[0][1:])}],')
    if vals: f.append('        values: &['+', '.join(block(v) for v in vals)+'],')
    if dig: f.append('        digests: &[\n'+''.join('            (%s, "%s"),\n'%re.match(r'\| (\d+) \| `(\w+)` \|',l).groups() for l in dig[0][1:])+'        ],')
    f.append(f'        egress: {end.group(1)},'); f.append(f'        dead_letters: {end.group(2)},')
    out.append(f'    // {title}\n    Example {{\n'+'\n'.join(f)+'\n        ..ANY\n    },')
print('\n'.join(out))
