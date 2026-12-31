#!/usr/bin/env python3
"""gen_expiries.py REPO : writes src/proof/compare/payments/expiries.rs from approval-life-examples.md. Nothing of either program is read."""
import re,sys
R=sys.argv[1]; page=open(R+'/docs/intent/gym/card-year/rules/approval-life-examples.md').read()
num=lambda s:int(re.match(r'[−\d,]+',s.strip()).group(0).replace(',','').replace('−','-'))
u=lambda n:f'{n:_}'
STATE=['PENDING','OPEN','CLEARED','DECLINED','EXPIRED']
def at(s,id):
    m=re.match(r'(\d+) (\w{3})(?: (\d{4}))? (\d\d):(\d\d)',s.strip()); d,mo,y,h,mi=m.groups()
    base={'Jan':'JAN','Feb':'FEB','Mar':'MAR','Dec':'DEC'}[mo]
    if id=='L19' and mo=='Jan': base='JAN_2029'
    if y=='2038': base='JAN_2038'
    if y=='2027': return f'(JAN, {int(h)}, {int(mi)})'
    return f'({base} + {int(d)}, {int(h)}, {int(mi)})'
out=[]
for id,title,body in re.findall(r'^## ((?:L|X)\d+): (.*?)\n(.*?)(?=^## |\Z)',page,re.M|re.S):
    if id=='X2': continue
    run=re.search(r'^Run: (.*)$',body,re.M).group(1); f=[]
    g=lambda n:(lambda m:num(m.group(1)) if m else None)(re.search(rf'`{n} = ([\d,]+)`',run))
    if g('R')!=4: f.append(f'rules_version: {g("R")}, hold_days: 0')
    if g('HOLD_DAYS'): f.append(f'hold_days: {u(g("HOLD_DAYS"))}')
    if g('START_DAY'): f.append(f'start_day: {u(g("START_DAY"))}')
    if g('DAYS'): f.append(f'days: {u(g("DAYS"))},\n        cycles: {121 if g("DAYS")==3660 else 2}')
    c=re.search(r'cycle day (\d+)',run)
    if c: f.append(f'cycle_day: {c.group(1)}')
    m=re.search(r'No TICK after (.*?) and before (.*?)\.',run)
    if m: f.append(f'ticks: Ticks::Without({at(m.group(1),id)}, {at(m.group(2),id)})')
    m=re.search(r'The TICK of (.*?) is stamped 0\.9 seconds later',run)
    if m: f.append(f'ticks: Ticks::Late({at(m.group(1),id)}, 900_000_000)')
    if 'The only TICKs' in run: f.append('ticks: Ticks::Only(&[(JAN + 1, 0, 0), (JAN_2038 + 7, 0, 0), (JAN_2038 + 8, 0, 0)])')
    m=re.search(r'The TICK of (\S+ \S+ \S+) has a CHECKPOINT after it',run)
    if m: f.append(f'barrier_at: Some({at(m.group(1),id)})')
    a,_,b=body.partition('| After the TICK')
    recs=[]
    for r in [x for x in a.split('\n') if x.startswith('|')][2:]:
        t,what,_=[x.strip() for x in r.strip('|').split('|')]
        k={'`AUTH_DECIDE`, then `AUTH_RECORD`':'REQUEST','`AUTH_DECIDE` alone':'DECIDE','`AUTH_RECORD` alone':'RECORD','`CLEARING`':'CLEARING','`CLEARING` with `category_code` 6':'CLEARING_OF_KIND_6','`CLEARING` with payload byte 16 set to 1':'CLEARING_WITH_BYTE_16'}[what.split(': ')[0]]
        s=re.search(r'slot (\d+), ([\d,]+)$',what)
        recs.append(f'({at(t,id)}, {k}, {s.group(1)}, {u(num(s.group(2)))})')
    f.append('records: &['+', '.join(recs)+']')
    rows=[]
    for r in [x for x in b.split('\n') if x.startswith('|')][1:]:
        c=[x.strip() for x in r.strip('|').split('|')]; v=[num(x) for x in c[2:]]
        assert STATE[v[0]] in c[2] and len(v)==11
        rows.append(f'            ({at(c[0],id)}, {c[1]}, [{STATE[v[0]]}, '+', '.join(map(u,v[1:6]))+'], ['+', '.join(map(u,v[6:10]))+f'], {u(v[10])}),')
    f.append('rows: &[\n'+'\n'.join(rows)+'\n        ]')
    st=[]
    for c,slot,v in re.findall(r'^`statement\(0, (\d)\)`, slot (\d+): (.*?)\.$',body,re.M):
        names,vals=zip(*re.findall(r'`(\w+)` ([\d,]+)',v))
        assert list(names)=='previous_balance purchases purchase_count payments new_balance minimum_due late_fee closing_day cut_day due_day flags'.split()
        st.append(f'({slot}, ['+', '.join(u(num(x)) for x in vals)+'])')
    if st: f.append('statements: &['+', '.join(st)+']')
    if id=='L21': f.append('// "The hold is kept to the end of the run."\n        sentences: &[(JAN + 2, FEB + 1, 7, "state", OPEN), (JAN + 2, FEB + 1, 7, "hold", 30_000)]')
    if id=='L28': f.append('''// The fee of 28 January, "3,000 capped at 2,500", and that of 28 February, "4,100, is capped at" 2,825; each minimum was missed.
        sentences: &[
            (JAN + 29, JAN + 29, 3, "past_due", 1),
            (JAN + 29, JAN + 29, 3, "cycle_late_fee", 2_500),
            (FEB + 29, FEB + 29, 3, "past_due", 1),
            (FEB + 29, FEB + 29, 3, "cycle_late_fee", 2_825),
        ]''')
    m=re.search(r'`WORLD.recon_breaks` is (\d+) at the end',body)
    if m: f.append(f'recon_breaks: {m.group(1)}')
    body_=''.join('        '+x+',\n' for x in f)
    out.append(f'    // {title[0].upper()+title[1:]}.\n    Expiry {{\n        id: "{id}",\n{body_}        ..USUAL\n    }},')
head=open(__file__.replace('.py','.head.rs')).read()
open(R+'/gym/card-year/src/proof/compare/payments/expiries.rs','w').write(head+'/// The 33 streams, in the order of the page.\npub const EXAMPLES: [Expiry; 33] = [\n'+'\n'.join(out)+'\n];\n')
