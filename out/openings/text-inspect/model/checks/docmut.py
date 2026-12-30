"""Errors of my own in the documents (copy auth2). For each: does openings_prose.py, the examples run of the author, or my own example reader notice?"""
import subprocess, sys, os
H = os.path.dirname(os.path.abspath(__file__)); D = H + '/auth2/docs/intent/gym/card-year/'; O = H + '/auth2/gym/card-year/third-model/openings'
DE, SP, EX, PR, WO, EN, DC = 'rules/account-openings-design.md', 'rules/account-openings-specs.md', 'rules/account-openings-examples.md', 'proof/proof-design.md', 'world/world-design.md', 'engine/engine-design.md', 'decisions/account-openings.md'
M = [
 (DE, 'in a gap of the TICKs from the 9th to the 12th', 'in a gap of the TICKs from the 9th to the 11th'),
 (DE, 'Its first statement is that of 3 February, not that of 3 January (C14)', 'Its first statement is that of 4 February, not that of 3 January (C14)'),
 (DE, "is 0 or at least that barrier's `days_closed + 2`", "is 0 or at least that barrier's `days_closed + 3`"),
 (DE, 'credit balance of more than $1', 'credit balance of more than $5'),
 (DE, 'there are at most 31 days in every stream', 'there are at most 30 days in every stream'),
 (DE, 'The first cycle has 2 to 32 such days', 'The first cycle has 2 to 31 such days'),
 (DE, 'is cut for 10 June, five months and a day after the opening', 'is cut for 10 July, five months and a day after the opening'),
 (DE, 'so the greatest value is 3,661 and fits', 'so the greatest value is 3,662 and fits'),
 (DE, 'since the last possible one is 63,659', 'since the last possible one is 63,660'),
 (DE, 'With an hourly TICK an account opened at 14:00 is found at 15:00', 'With an hourly TICK an account opened at 14:00 is found at 16:00'),
 (DE, '`opening_day <= days_closed + 2`, and', '`opening_day <= days_closed + 1`, and'),
 (DE, 'the first amount, capped by the missed minimum', 'the repeat amount, capped by the missed minimum'),
 (DE, '29 to 31 days in 2028, and 28 from the February of a common year', '29 to 31 days in 2028, and 29 from the February of a common year'),
 (DE, '`previous_balance` of 0, whatever month', '`previous_balance` of 1, whatever month'),
 (SP, 'shall set `opening_day` to `(S − 1) / DAY_NS − START_DAY + 2`', 'shall set `opening_day` to `S / DAY_NS − START_DAY + 2`'),
 (SP, 'is not 0 and satisfies `d > START_DAY + opening_day − 2`', 'is not 0 and satisfies `d >= START_DAY + opening_day − 2`'),
 (SP, 'within `0 ..= DAYS + 1`', 'within `0 ..= DAYS + 2`'),
 (PR, 'so the suite has **35 openings streams**', 'so the suite has **34 openings streams**'),
 (PR, '| when the handler returns from the TICK of 11 February 00:00 | 42 |', '| when the handler returns from the TICK of 11 February 00:00 | 41 |'),
 (PR, '| A cycle can close on the opening day | C3 |', '| A cycle can close on the opening day | C5 |'),
 (PR, '70 days and 48 accounts', '71 days and 48 accounts'),
 (EX, 'The due day is the first 5th of a month that is at least', 'The due day is the first 6th of a month that is at least'),
 (EX, 'the 10th closes a cycle, one day before the account existed', 'the 10th closes a cycle, two days before the account existed'),
 (EX, 'Its place decides and its timestamp does not, so the table is that of C7.', 'Its place decides and its timestamp does not, so the table is that of C6.'),
 (EX, 'With 366 days `C = 12`: statements 5 to 16 and 17 to 28', 'With 366 days `C = 12`: statements 5 to 16 and 17 to 27'),
 (DC, '22 to 25 days after the cut with a TICK at every midnight', '23 to 25 days after the cut with a TICK at every midnight'),
 (DC, 'The third option gives it the 4th as its opening day', 'The third option gives it the 5th as its opening day'),
 (EN, 'and find the accounts' if False else 'The value stored is at most `DAYS + 1`, 3,661', 'The value stored is at most `DAYS + 1`, 3,660'),
]
run = lambda *a: subprocess.run([sys.executable, *a], cwd=O, capture_output=True, text=True, env={**os.environ, 'PYTHONDONTWRITEBYTECODE': '1'})
for f, old, new in M:
    p = D + f; s = open(p, encoding='utf-8').read()
    if s.count(old) != 1: print('NOT PLANTED', s.count(old), f, old, flush=True); continue
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))
    try:
        r = run('openings_prose.py'); a = 'prose rc %d' % r.returncode + ('' if r.returncode == 0 else ' ' + '; '.join(l for l in r.stdout.splitlines() if ': ' in l and not l.endswith('right'))[:140] + r.stderr[-80:].replace('\n', ' '))
        b = ''
        if f == EX: r = run('openings_check.py', 'examples'); b = 'examples rc %d' % r.returncode
    finally: open(p, 'w', encoding='utf-8').write(s)
    print('NOTICED' if 'rc 1' in a + b else 'silent ', '|', f.split('/')[-1], '|', new[:90], '|', a, b, flush=True)
