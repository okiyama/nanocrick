# Plants of my own, one at a time, in the clone $T/plant.  Each: name, [(file, old, new)], checks run: examples, compare 24+6 streams, prose, lines, sections, my own reader of the examples.
import subprocess, sys, os, re, time
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; P=T+'/plant2'; M='gym/card-year/third-model/account-changes/'; R='docs/intent/gym/card-year/'
A,B,X,I=M+'changes_a.py',M+'changes_b.py',R+'rules/account-changes-examples.md',M+'changes_invariants.py'
DS,SP,DC=R+'rules/account-changes-design.md',R+'rules/account-changes-specs.md',R+'decisions/account-changes.md'
PR,WO,EN=R+'proof/proof-design.md',R+'world/world-design.md',R+'engine/engine-design.md'
W=[
('m01 B: a contradiction of a refused change leaves no mark',[(B,"            self.s(h, 0, 1, 3)\n","            self.s(h, 0, 1, 1 if self.g(h, 48, 1) == 3 else 3)\n")]),
('m02 B: the stored second is rounded up',[(B,"- self.open_ns) // NS)\n        elif","- self.open_ns + NS - 1) // NS)\n        elif")]),
('m03 B: the reach is counted from the last change of the same kind',[(B,"                    empty = 0\n","                    empty = 0 if len(best) == 0 or self.g(h, 1, 1) in best else empty\n")]),
('m04 B: old_value is the limit of the opening',[(B,"            self.s(h, 56, 4, old)\n","            self.s(h, 56, 4, old if kind == 2 or not holder.get(1) else self.g(holder[1], 56, 4))\n")]),
('m05 B: open-to-buy never goes below 0 at a change',[(B,"                self.add(au, 8, 8, new - old)\n","                self.add(au, 8, 8, max(new - old, -max(0, self.g(au, 8, 8, True))))\n")]),
('m06 B: a refused change has no day',[(B,'3 if late else 2, day)','3 if late else 2, 0 if late else day)')]),
('m07 B: a new request limit clears the highest number',[(B,"            self.s(au, at, width, new)\n","            self.s(au, at, width, new)\n            if kind == 2:\n                self.s(au, 44, 2, 0)\n")]),
('m08 B: 65,534 is no limit too',[(B,"if limit in (0, 65_535):","if limit in (0, 65_534, 65_535):")]),
('m09 B: places above 8 are never judged',[(B,"        for h in range(first, first + self.p.q):\n            if not self.g(h, 0, 1):","        for h in range(first, first + min(8, self.p.q)):\n            if not self.g(h, 0, 1):")]),
('m10 B: the last step of the range judges nothing',[(B,"        if self.R >= 24 and self.g(0, 16, 4) != settled:\n","        if self.R >= 24 and self.g(0, 16, 4) != settled and S < self.end_ns:\n")]),
('m11 B: a change at the last instant is accepted',[(B,"self.open_ns <= ts < self.end_ns or second","self.open_ns <= ts <= self.end_ns or second")]),
('m12 B: a change at the first instant is refused',[(B,"not self.open_ns <= ts <","not self.open_ns < ts <")]),
('m13 B: a value in force already is overtaken',[(B,"            old, new = self.g(au, at, width), self.g(h, 4, 4)\n","            old, new = self.g(au, at, width), self.g(h, 4, 4)\n            if old == new:\n                continue\n")]),
('m14 B: a request above the lowered limit does not move the highest number',[(B,"        if n >= seen:\n            self.s(h, 44, 2, n + 1)\n","        if n >= seen:\n            self.s(h, 44, 2, n + 1 if count <= limit else seen)\n")]),
('m15 B: a dead letter keeps bytes of the message',[(B,"        self.dlq.pop()\n","        self.dlq.pop(0)\n")]),
('m16 A: top counts applied changes only',[(A,"if p.state in (APPLIED, OVERTAKEN)), default=-1)","if p.state in (APPLIED,)), default=-1)")]),
('m17 both: three empty places are allowed',[(A,"GAP, NO_LIMIT = 2,","GAP, NO_LIMIT = 3,"),(B,"late = empty > 2","late = empty > 3")]),
('m18 both: held_before is debt and holds',[(A,"p.held_before = led.confirmed_holds","p.held_before = led.confirmed_holds + max(0, led.posted_balance)"),(B,"= self.t[64 * led + 8:64 * led + 16]\n","= (self.g(led, 8, 8) + max(0, self.g(led, 0, 8, True))).to_bytes(8, 'little')\n")]),
('m19 both: a cut below the debt stops at the debt less the holds of the step',[(A,"                setattr(s, term, p.value)","                setattr(s, term, p.value if p.value or kind == REQUESTS else p.old_value)"),(B,"self.g(h, 4, 4)\n            self.s(au, at","self.g(h, 4, 4)\n            new = new or old\n            self.s(au, at")]),
('m20 both: 65,535 clears the count',[(A,"                setattr(s, term, p.value)","                setattr(s, term, p.value)\n                if p.value == NO_LIMIT and kind == REQUESTS: s.cycle_requests = 0"),(B,"            self.s(au, at, width, new)\n","            self.s(au, at, width, new)\n            if kind == 2 and new == 65_535:\n                self.s(au, 42, 2, 0)\n")]),
('m21 both: a change of an account opened in the same window waits a step',[(A,"                if self.auth(a).status == 1:\n","                if self.auth(a).status == 1 and self.auth(a).open_to_buy != 0:\n"),(B,"                if self.g(self.auth(a), 0, 1):\n","                if self.g(self.auth(a), 0, 1) and self.g(self.auth(a), 8, 8):\n")]),
('e01 example L3: open_to_buy after the payment',[(X,"| 70,000 | 65,000 | 0 | 5,000 |","| 70,000 | 65,000 | 0 | 5,001 |")]),
('e02 example L3: the time of the clearing, inside its window',[(X,"| 4 Jan 10:30 | `CLEARING`: slot 8, 20,000 | dropped | 70,000 | 80,000 | 0 | −10,000 |","| 4 Jan 10:40 | `CLEARING`: slot 8, 20,000 | dropped | 70,000 | 80,000 | 0 | −10,000 |")]),
('e03 example N4: a word, change 2 for change 1',[(X,"Change 1 does not wait for change 0.","Change 2 does not wait for change 0.")]),
('e04 example N4: a word, three for two',[(X,"One place before change 1 is empty, and two may be.","One place before change 1 is empty, and three may be.")]),
('e05 example N9: which places are empty',[(X,"Change 5 has the places 2 and 3 empty before it","Change 5 has the places 1 and 3 empty before it")]),
('d01 design: the bound in HR-G3',[(DS,"| HR-G3 | Places that may be empty before a change | 2.","| HR-G3 | Places that may be empty before a change | 3.")]),
('d02 design: an offset of the slot',[(DS,"| 40 | i64 | `held_before`","| 32 | i64 | `held_before`")]),
('d03 design: days of notice',[(DS,"it gives 45 days' notice before it charges either","it gives 30 days' notice before it charges either")]),
('d04 design: a clause of the regulation',[(DS,"| 1026.9(c)(2)(vi) | When","| 1026.9(c)(2)(iv) | When")]),
('d05 design: the greatest amount in dollars',[(DS,"999,999.99 dollars","99,999.99 dollars")]),
('d06 design: the allowance of L21',[(DS,"In L21 that is 20,000, so 5,000 are paid.","In L21 that is 10,000, so 5,000 are paid.")]),
('d07 design: the numbers that pin a limit',[(DS,"the numbers 2, 5 and 7,","the numbers 2, 4 and 7,")]),
('d08 design: the order of the step',[(DS,"The changes come after everything it does for its closed days and before it writes `open_to_buy`.","The changes come before everything it does for its closed days and before it writes `open_to_buy`.")]),
('s01 specs: CHANGE-031 more than 3',[(SP,"*refuse* change `j` when more than 2 of the places","*refuse* change `j` when more than 3 of the places")]),
('s02 specs: CHANGE-014 the greatest limit',[(SP,"is 1 and its `primary_value` (`i64` at record byte 24), read as signed, is less than 0 or greater than 99,999,999,","is 1 and its `primary_value` (`i64` at record byte 24), read as signed, is less than 0 or greater than 9,999,999,")]),
('s03 specs: the CRC of the known record',[(SP,"0x939ADD9C","0x939ADD9D")]),
('s04 specs: CHANGE-035 the day',[(SP,"to the epoch day `(S − 1) / DAY_NS`","to the epoch day `S / DAY_NS`")]),
('s05 specs: a marker',[(SP,"- [ ] **NC-GYM-CARD-RULES-CHANGE-030**","- [x] **NC-GYM-CARD-RULES-CHANGE-030**")]),
('s06 specs: a line cites a line that does not exist',[(DS,"(`NC-GYM-CARD-RULES-SWITCH-037`)","(`NC-GYM-CARD-RULES-SWITCH-137`)")]),
('p01 proof: an example in the table of mutants',[(PR,"| Two empty places are too many | N8 |","| Two empty places are too many | N7 |")]),
('p02 decision: a section that does not exist',[(DS,"Tokens and virtual cards | None is suspended or resumed (§13.3)","Tokens and virtual cards | None is suspended or resumed (§13.9)")]),
('w01 world: a value of the set',[(WO,"`changes_max = 12` and `cut_permille = 600`","`changes_max = 12` and `cut_permille = 700`")]),
('g01 engine: the constant for no limit',[(EN,"pub const NO_REQUEST_LIMIT: u16 = 65_535;","pub const NO_REQUEST_LIMIT: u16 = 65_534;")]),
]
def sh(*c,cwd=P+'/'+M):
    q=subprocess.run(['nice','-n','15','timeout','900',*c],cwd=cwd,capture_output=True,text=True); return q.returncode,(q.stdout+q.stderr)
src={}
def rd(f):
    if f not in src: src[f]=open(P+'/'+f,encoding='utf-8').read()
    return src[f]
def checks(files):
    code=any(f.endswith('.py') for f in files); ex=X in files; out={}
    if code or ex:
        rc,o=sh('python3','changes_check.py','examples'); out['examples']=rc!=0, sorted(set(re.findall(r"changes_[ab] ([NOLRX]\d+)",o)))[:6]
    if code:
        rc,o=sh('python3','changes_check.py','compare','20','300'); m=re.search(r'(\d+) differences; (\d+) violations',o); out['streams']=rc!=0,m.groups() if m else o[-200:]
    if not code:
        rc,o=sh('python3','-c','import sys,changes_prose as c; c.noticed=lambda *a:[]; sys.exit(not c.main())'); out['prose']=rc!=0,[l[:110] for l in o.splitlines() if ': [' in l or l.startswith('Trace')][:3]
        rc,o=sh('python3',T+'/plant2_lines_check.py'); out['lines']=o!=base[0],''
        rc,o=sh('python3',T+'/plant2_sections_check.py'); out['sections']=o!=base[1],''
    if ex or SP in files: rc,o=sh('python3',T+'/model/stated_v24.py',P+'/'+X,'-q',cwd=T+'/model') if ex else (0,base[2]); out['my reader']=o!=base[2],''
    return out
base=[sh('python3',T+'/plant2_lines_check.py')[1],sh('python3',T+'/plant2_sections_check.py')[1],sh('python3',T+'/model/stated_v24.py',P+'/'+X,'-q',cwd=T+'/model')[1]]
if sys.argv[1:]==['dry']:
    for n,e in W:
        for f,a,b in e:
            if rd(f).count(a)!=1: print(n,f,rd(f).count(a))
    print(len(W),'plants'); print(base[2][-300:]); sys.exit()
if sys.argv[1:]==['clean']: print({k:v[0] for k,v in checks([B,X]).items()},{k:v[0] for k,v in checks([X]).items()}); sys.exit()
only=sys.argv[1:]
for n,e in sorted(W,key=lambda w:'mespdwg'.index(w[0][0])):
    if only and not any(n.startswith(o) for o in only): continue
    try:
        for f,a,b in e:
            assert rd(f).count(a)==1,(n,f); cur=open(P+'/'+f,encoding='utf-8').read(); assert cur; open(P+'/'+f,'w',encoding='utf-8').write(cur.replace(a,b))
        r=checks([f for f,*_ in e]); by=[k for k,v in r.items() if v[0]]
        print(n,'| noticed by',', '.join(by) or 'NOTHING','|',{k:v[1] for k,v in r.items() if v[0] and v[1]},flush=True)
    finally:
        for f,*_ in e: open(P+'/'+f,'w',encoding='utf-8').write(src[f])
print('done')
