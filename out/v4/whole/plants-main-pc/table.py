#!/usr/bin/env python3
"""Makes the table of ../PLANTS-main-pc.md from the run logs."""
import re
D = {
'B1-CALENDAR-DAYS':('pipeline and oracle: the term counts calendar days, not seconds','tests of both programs','LIFE-017'),
'B2-LATE-CAPPED':('pipeline and oracle: a late clearing is posted at no more than the approved amount','tests of both programs','LIFE-021'),
'B3-SINGLE-DAY-STEPS':('pipeline and oracle: holds end only at a step that closes exactly one day','tests of both programs','LIFE-009, 011'),
'B4-MINUTE-EARLY':('pipeline and oracle: a hold ends up to a minute early','tests of both programs','LIFE-017'),
'B5-NOT-WHILE-PAST-DUE':('pipeline and oracle: no hold of a past-due account ends','tests of both programs','LIFE-011'),
'P1-CALENDAR-DAYS':('pipeline alone: B1','`settle`, `attack oracle`','LIFE-017'),
'P2-SINGLE-DAY-STEPS':('pipeline alone: B3','`settle`, `attack oracle`','LIFE-011'),
'P3-TERM-IN-A-BYTE':('pipeline: the term is cut to 8 bits','`settle`, `attack oracle`','LIFE-017 (term 3,660)'),
'P4-LAST-REQUEST-MISSED':("pipeline: the account's last approval slot is never looked at",'`settle`, `attack oracle`','LIFE-011'),
'P5-NOT-WHILE-PAST-DUE':('pipeline alone: B5','`settle`, `attack oracle`','LIFE-011'),
'P6-HOLDS-SET-TO-ZERO':('pipeline: an expiry sets `confirmed_holds` to 0 and does not subtract the hold','`settle`, `attack oracle`','LIFE-012'),
'P7-OVER-AT-EQUAL':('pipeline: `OVER_CLEARED` also when the clearing equals the approved amount','`settle`, `attack oracle`','LIFE-023'),
'P8-ONLY-ON-A-FULL-PASS':('pipeline: holds end only when the step visits all approvals, not with the list of due ones','`settle`, `attack oracle`','ENGINE TICK-031 to 034'),
'P9-LATE-NOT-IN-CYCLE':("pipeline: a late clearing is missing from the cycle's purchases",'`settle`, `attack oracle`','LIFE-021'),
'O1-NOT-ON-THE-FIRST':('oracle: no hold ends on the first of a month','oracle tests, `attack oracle`','LIFE-011'),
'O2-MINUTE-EARLY':('oracle alone: B4','oracle tests, `attack oracle`','LIFE-017'),
'C1-V26-A-DAY-LATE':('checker: V26 reports a day late','`proof-check`','LIFE-029'),
'C2-V30-ONLY-FORWARD':('checker: V30 reports a second moved forward only','`proof-check`','LIFE-033'),
'C3-V27-ONE-WAY':('checker: V27 does not report a missing `AFTER_END`','`proof-check`','LIFE-030'),
'C4-V29-FROM-THE-HEADER':('checker: V29 takes at most 7 days as the term','`proof-check`','LIFE-032'),
'K1-DEAF-TO-EXPIRED-SECOND':('comparison: deaf to an `EXPIRED` slot that differs in `settled_s` alone','`proof::compare` unit tests','PROOF-1233'),
'K2-LATE-ROWS-DROPPED':('comparison: the stated rows with a late clearing are not asked for','`proof::compare` unit tests','PROOF-1209, 1211'),
'K3-HOSTILE-EXPIRY-MISSING':('`attack oracle` leaves `hostile-expiry` out','`proof::compare` unit tests','PROOF-1221'),
'W1-TERM-FROM-THE-DAY-BEFORE':('world: the term is counted from the midnight before the confirming TICK','world tests','WORLD-388, 390'),
'W2-UNCLEARED-BY-DAY':('world: the "never cleared" draw ignores the candidate','world tests','WORLD-378'),
'W3-SHARE-OF-A-PROMPT':('world: a never-cleared first request is not counted','world tests','WORLD-379, 386'),
'L1-REPORT-FLAGS-OF-3':('command line: the report names the flags of version 3 only','`proof-core`','PROOF-1194'),
'L2-VERSION-4-RESETS-THE-TERM':('command line: `--rules-version 4` resets a `hold_days` already set','`proof-core`, `world-params`','WORLD-371'),
}
rows = {}
for l in open('run.log'):
    m = re.match(r'(\S+)\s+(\S+)\s+exit (\S+) (RED|green) (\d+) .* ([\d.]+) s$', l)
    if not m: continue
    n, w, rc, c, k, s = m.groups()
    if w == 'agree': x = re.search(r'RUN (\d) \| COMPARE (\d)', l); c = 'RED' if x[1]+x[2] != '00' else 'green'; k = '0'
    log = open(f'logs/{n}.{w.replace(":","_")}.log', errors='replace').read()
    f = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', log, re.M))); k = len(f)
    if w == 'attack': x = re.search(r'found (\d+) failed', log); k = int(x[1]) if x else 0
    rows.setdefault(n, []).append((w, c, k, float(s), f))
b = {m[1]: m[2] for f in ('build0.log', 'build1.log') for m in re.finditer(r'(?m)^(\S+) built (\d+) s', open(f).read())}
print('| Plant | What it changes | Requirement | Expected to catch it | Result | What failed; a named test | Build, run |\n|---|---|---|---|---|---|---|')
for n, (what, exp, req) in D.items():
    r = rows[n]; red = [x for x in r if x[1] == 'RED']; tests = [x for x in r if x[4]]
    parts = ', '.join(f'`{w}` ' + (str(k) + (' cases' if w == 'attack' else '') if c == 'RED' and w != 'agree' else 'red' if c == 'RED' else 'green') for w, c, k, _, _ in r)
    print(f"| {n} | {what} | {req} | {exp} | {'**red**' if tests else '**GREEN**'} | {parts}" + (f"; `{tests[0][4][0]}`" if tests else '') + f" | {b[n]} s, {sum(x[3] for x in r):.0f} s |")
