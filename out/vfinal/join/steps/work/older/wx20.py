import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
X,W='rules/entry-limits-examples.md','rules/entry-limits-waiting-examples.md'
t=open(subs.D+X).read()
for a,b in (("a token that is not good, a chip without its value, a request that the network answers and a proven one leave it.","a token that is not good, a chip without its value, which is a dead letter, a request that the network answers and a proven one leave it."),
 ('| 1 Jan 09:33 | request: account 0, request 3, 100, chip without a value | dropped |','| 1 Jan 09:33 | request: account 0, request 3, 100, chip without a value | refused |'),
 ('`0x16894b`','`0x16094b`'),('`0xb116894b`','`0xb116094b`'),
 ('| 1 Jan 09:34 | request: account 0, request 34, 100, chip without a value | dropped |','| 1 Jan 09:34 | request: account 0, request 34, 100, chip without a value | refused |'),
 ('A late request and a chip without its value are bound in the same way.','A late request is bound in the same way. A chip without its value is a dead letter, and its number counts for nothing.'),
 ('*Presentation* is a value where none belongs, so that the request is refused and not claimed;','*Presentation* is a value where none belongs: the request is a dead letter then, whatever else applies to it, and gets no code and uses no point: *dead*;'),
 ('presentations, numbers and rows marked **state** are used as in `tokens-examples.md`','"refused", presentations, numbers and rows marked **state** are used as in `tokens-examples.md`'),
 ('### E40. A refused request raises the number','### E40. A declined request raises the number'),
 ('Examples with a reversal or with a charge in parts are in','`STANDIN_DAY2_SUM` to `STANDIN_DAY4_SUM` are 75,000 and `STANDIN_DAY2_COUNT` to `STANDIN_DAY4_COUNT` 8 in every example; none reaches the second day of a block. Examples with a reversal or with a charge in parts are in')):
    if t.count(a)!=1: subs.bad+=1; print('!!',t.count(a),a[:80])
    t=t.replace(a,b)
k=t.index('### E13.'); e=t.index('### E14.'); s=t[k:e].split('\n'); g=0; out=[]
for l in s:
    if l.startswith('| | route'): g+=1; col=[c.strip() for c in l.strip('|').split('|')].index('presentation')
    elif l.startswith('| ') and g==1:
        c=[c.strip() for c in l.strip('|').split('|')]
        if c[0]=='presentation': c=[c[0]]+['dead']*(len(c)-1)
        else: c[col]='dead'
        l='| '+' | '.join(c)+' |'
    out.append(l)
t=t[:k]+'\n'.join(out)+t[e:]
open(subs.D+X,'w').write(t)
p='gym/card-year/third-model/entry-limits/entry_examples.py'; s=open(p).read()
for a,b in (("None if v == '—' else int(v)) for line","None if v == '—' else v if v == 'dead' else int(v)) for line"),
 ("""    return u(old.raw(m, 1), 16, 8) >> 4 & 15, old.raw(m, 1)[39] - before""","""    return 'dead' if m.dlq else u(old.raw(m, 1), 16, 8) >> 4 & 15, old.raw(m, 1)[39] - before"""),
 ('''"""The code of one request to which all the reasons in `why` apply, and the points it uses."""''','''"""The code of one request to which all the reasons in `why` apply, or "dead" when it does not arrive, and the points it uses."""'''),
 ("r'\\d+') if name == 'E13'","r'\\d+|dead') if name == 'E13'"),
 ("{'accepted': 'refused', 'refused': 'accepted'}[v]","{'accepted': 'refused', 'refused': 'accepted', 'dead': '4'}[v]")):
    if s.count(a)!=1: subs.bad+=1; print('!!',s.count(a),a[:80])
    s=s.replace(a,b)
open(p,'w').write(s); print('bad',subs.bad)
