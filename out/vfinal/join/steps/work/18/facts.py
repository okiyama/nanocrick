"""Step 18: counts of the whole year that only the scripts of other folders check, and these scripts.  usage: facts.py CLONE"""
import sys
W=sys.argv[1]+'/'; D='docs/intent/gym/card-year/'; T='gym/card-year/third-model/'
def ed(f,*p):
    t=open(W+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t)
ed(D+'world/world-design.md',
 ('the first 173 those of 17, the first 179 those of 20.','the first 173 those of 17, the first 177 those of 18, the first 183 those of 20.'),
 ('§25.6, §28.6 and §29.6 are among them. The numbers 174 to 187 name no kind.','§25.6, §26.5, §28.6 and §29.6 are among them. The numbers 178 to 187 name no kind.'),
 ('the first 173 for 17, the first 179 for 20,','the first 173 for 17, the first 177 for 18, the first 183 for 20,'),
 ('version 17 the kinds 164 to 173, in §25.6, version 20','version 17 the kinds 164 to 173, in §25.6, version 18 the kinds 174 to 177, in §26.5, version 20'))
ed(D+'rules/approval-kinds-examples.md',('| 18 | 4 | 7 | 30 | 90 | refused |','| 25 | 4 | 7 | 30 | 90 | refused |'))
ed(D+'rules/stand-in-complete-examples.md',('| `R = 18` | refused |','| `R = 25` | refused |'))
V='1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, '
ed(T+'tokens/tokens_docs.py',(r"13, 14, 15, 16, 17, 20, 21\]', 19, 12)",r"13, 14, 15, 16, 17, 18, 20, 21\]', 20, 12)"),
 ("BELOW_12 + len(w.KINDS) + 11 + 13 + 10 + 5 + 10 + 6 + 9)","BELOW_12 + len(w.KINDS) + 11 + 13 + 10 + 5 + 10 + 4 + 6 + 9)"),("the ten of version 17, the six of version 20","the ten of version 17, the four of version 18, the six of version 20"),
 ("max(w.KINDS) + 11 + 13 + 10 + 5 + 10 + 1)                # those of versions 13 to 17 follow","max(w.KINDS) + 11 + 13 + 10 + 5 + 10 + 4 + 1)            # those of versions 13 to 18 follow"))
ed(T+'entry-limits/entry_docs.py',(r"17, (\d+), 21\]', 19, 20)",r"17, 18, (\d+), 21\]', 20, 20)"),("r'the lines of version 17, and (\\w+) more, so that","r'the lines of version 18, and (\\w+) more, so that"),
 ("r'the first (\\d+) for 17, the first (\\d+) for 20'","r'the first (\\d+) for 18, the first (\\d+) for 20'"),("each of the (\\w+) that version 17 does not have","each of the (\\w+) that version 18 does not have"),
 ("zero but for byte (\\d+) of every AUTH slot and the bytes that `PAYOUT-076` leaves out, so that (\\d+) to (\\d+) are the reserved', 39, 46, 47)","zero but for byte (\\d+) of every AUTH slot and the bytes that `PAYOUT-076` leaves out, so that an AUTH slot has no reserved byte', 39)"))
ed(T+'card-numbers/numbers_docs.py',(r"15, 16, 17, 20, (\d+)\]', 19, 21)",r"15, 16, 17, 18, 20, (\d+)\]', 20, 21)"),('BELOW, LATE, ENTRY = 179, 10, 4','BELOW, LATE, ENTRY = 183, 10, 4'))
print('facts done')
ed(T+'approval-parts/parts_prose.py',("OTHERS = [t[t.index(a):] for t, a in ((read('engine', 'engine-specs.md'), '## Rules version 7'), (read('proof', 'proof-specs.md'), '## 12. '))]",
 "OTHERS = [t[t.index(a):t.index(b)] for t, a, b in ((read('engine', 'engine-specs.md'), '## Rules version 7', '## Rules version 8'), (read('proof', 'proof-specs.md'), '## 12. ', '## 13. '))]"))
ed(T+'card-numbers/numbers_docs.py',("says(W_, r'(\\w+) rules versions\\.\\*\\*', 'Nineteen')","says(W_, r'(\\w+) rules versions\\.\\*\\*', 'Twenty')"))
p=W+D+'engine/engine-specs.md'; t=open(p,encoding='utf-8').read(); q='NC-GYM-CARD-ENGINE-TICK-'
a='| `%s042`, `%s221`, `%s223`, `%s224`, `%s239` | `%s271` |'%((q,)*6); assert t.count(a)==1; t=t.replace(a,'| `%s042`, `%s239` | `%s271` |'%((q,)*3))
i=t.index('- [ ] **%s238** '%q); i=t.index('\n',i)+1
t=t[:i]+'\n| Line that ends at version 17 | Its counterpart where `R` is 18 or higher |\n|---|---|\n| `%s221`, `%s224` | `%s239` |\n| `%s223` | `%s233` |\n'%((q,)*5)+t[i:]
open(p,'w',encoding='utf-8').write(t)
ed(T+'entry-limits/entry_docs.py',("ENDS = r'`R` is (6|10|12|17) to 19|","ENDS = r'`R` is (6|10|12|17) to 19|`R` is 18 or 19|"))
ed(T+'stand-in-complete/complete_docs.py',("r'rules version 17, 20 or 21, when applying mutation kind","r'rules version 17, 18, 20 or 21, when applying mutation kind"),("come after those of version 14'","come after those of version 16'"))
ed(T+'joined/joined_check.py',("    'entry-limits': (entry_streams.make, entry_a, PARTS + REFUNDS + INTEREST + BLOCKS + PLACES),","    'entry-limits': (entry_streams.make, entry_a, PARTS + REFUNDS + INTEREST + BLOCKS + PLACES + ['AUTH.stated_day', 'LEDGER.opening_day']),"))
import os,shutil
H=os.path.dirname(os.path.abspath(__file__))
for f in 'entry-limits','card-numbers':
    if os.path.exists(H+'/vectors-'+f+'.json'): shutil.copy(H+'/vectors-'+f+'.json',W+T+f+'/vectors.json')
ed(T+'joined/joined_check.py',("def later():\n","""def opened_before(make):
    \"\"\"A model that takes each opening of the first day as one of the day before.\"\"\"
    def made(par):
        m, start = make(par), joined_a.Model(**par).START_DAY * joined_a.DAY_NS
        push = m.push

        def earlier(r):
            r = bytes(r)
            if r[22] == 1 and r[20:22] == b'\\1\\0' and start <= int.from_bytes(r[8:16], 'little') < start + joined_a.DAY_NS:
                r = joined_a.seal(r[:8] + (start - 1).to_bytes(8, 'little') + r[16:])
            return push(r)
        m.push = earlier
        return m
    return made


def later():
"""),
 ("    14 are played with held money taken as 0, and then hold as printed.\"\"\"\n    ok = True\n    for name, versions in (('disputes-ex","    14 are played with held money taken as 0, and then hold as printed.  The pages of version 11 open their account on 1 January, which is its\n    cycle day: from 18 on it has no statement of that day, so there the opening states the day before.  T29 compares whole tables, which have the two days of version 18.\"\"\"\n    ok = True\n    for name, versions in (('disputes-ex"),
 ("                got = ex.play(name, lambda par: make({**par, 'R': R if par['R'] == own else par['R']}))\n","                at = (lambda make: lambda par: make({**par, 'R': R if par['R'] == own else par['R']}))(make)\n                got = ex.play(name, opened_before(at) if R >= 18 and own == 11 else at)\n"),
 ("'credit-balance-examples.md': ['CX1', 'CX4', 'CX5']}","'credit-balance-examples.md': ['CX1', 'CX4', 'CX5'], 'second-rate-examples.md': ['T29'] * (R >= 18)}"))
