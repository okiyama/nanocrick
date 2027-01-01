import re
T='gym/card-year/third-model/'
def e(f,*subs):
    s=open(T+f).read()
    for a,b in subs:
        assert s.count(a)==1,(f,s.count(a),a); s=s.replace(a,b)
    open(T+f,'w').write(s)
d='docs/intent/gym/card-year/world/world-design.md'; s=open(d).read()
for a,b in ((', the first 105 those of 10, the first 84 those of 12.',', the first 105 those of 10, the first 114 those of 12, the first 124 those of 17.'),
            ('the first 105 for 10, the first 84 for 12, all for 20','the first 105 for 10, the first 114 for 12, the first 124 for 17, all for 20')):
    assert s.count(a)==1,a; s=s.replace(a,b)
open(d,'w').write(s)
e('year-change/change_docs.py',(r'(?!,\ \d+\ (?:or|and)\ \d)',r'(?!,\ \d+(?:,\ \d+)*\ (?:or|and)\ \d)'))
e('front-of-path/front_docs.py',("says(i, r'— Where `R` is (\\d+) to (\\d+),', 10, 16)","says(i, r'— Where `R` is (\\d+) to (\\d+),', 10, 19 if i == 'ENGINE-OPS-173' else 16)"),
 ("        elif re.match(r'Where (?:the run parameter )?`R` is', t):","        elif re.match(r'Where the run parameter `R` is \\d+ to', t):\n            says(i, r'— Where the run parameter `R` is (\\d+) to (\\d+),', 10, 19)\n        elif re.match(r'Where (?:the run parameter )?`R` is', t):"))
e('tokens/tokens_docs.py',(r'9, 10, (\d+), 17\]',r'9, 10, (\d+), 17, 20\]'),("(\\d+), 17, 20\\]', 12, 12)","(\\d+), 17, 20\\]', 13, 12)") if False else ("BELOW_12 + len(w.KINDS) + 10)          # and the ten of version 17","BELOW_12 + len(w.KINDS) + 10 + 6)      # and the ten of version 17, the six of version 20"),
 ('125 to 163 name no kind','125 to 163 and 174 to 187 name no kind') if False else (r'The numbers (\d+) to (\d+) and 125 to 163 name no kind',r'The numbers (\d+) to (\d+), 125 to 163 and 174 to 187 name no kind'),
 (r"10 or 11|\d+ or lower|\d to \d\b)",r"10 or 11|\d+ or lower|\d to \d\b|(?:17|20) or higher)"))
s=open(T+'tokens/tokens_docs.py').read(); s=s.replace("(\\d+), 17, 20\\]', 12, 12)","(\\d+), 17, 20\\]', 13, 12)"); open(T+'tokens/tokens_docs.py','w').write(s)
e('stand-in-complete/complete_docs.py',(r"`R` is 17(?! or higher)",r"`R` is 17(?! or higher| to 19)"),
 (r"r'rules version 17, when applying mutation kind `unknown_kind`",r"r'rules version 17 or 20, when applying mutation kind `unknown_kind`"))
e('entry-limits/entry_invariants.py',("    `waiting`, `settled`: approvals whose charge waits for a step, and those whose charge a step has posted.\"\"\"","    `waiting`, `settled`: approvals whose charge waits for a step, and those whose charge a step has posted; `decided`: by approval,\n    (late, routed, result) of the answered request, where one with a token that is not good counts as not routed.\"\"\""),
 ("        self.waiting, self.settled = set(), set()\n","        self.waiting, self.settled, self.decided = set(), set(), {}\n"),
 ("                self.told[at] = cls(r), u(r, 24, 8), int(did.split()[1])\n","                self.told[at] = cls(r), u(r, 24, 8), int(did.split()[1])\n                self.decided[at] = u(r, 80, 4) > m.TIMER, u(r, 78, 2) == 1 + at[0] % m.I and did != 'code 9', result(r)\n"),
 ("                _, late, routed, byte = history.decided.get(at, (0, True, False, 0))\n                need(routed and not late and byte >> 5 == CLAIMED, 'VE4', at)","                late, routed, shown = history.decided.get(at, (True, False, 0))\n                need(routed and not late and shown == CLAIMED, 'VE4', at)"))
