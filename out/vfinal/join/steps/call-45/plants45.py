"""Every example of versions-together-examples.md and every joined case that notices each plant of call 45 (joined_misread.py stops at the first).
JOINED=<line>/gym/card-year/third-model/joined python3 plants45.py"""
import os, sys
sys.path.insert(0, os.environ['JOINED']); os.chdir(os.environ['JOINED'])
import joined_cases, joined_hand, joined_misread as jm, joined_rows
NEW = {'a claim is judged again at every return', 'a claim on which no payment stood is judged again', 'a payment is gone for every claim of the day of its return',
       'a claim is judged again only where the test has another end', 'a day below 0 counts as it stands up to the due day', 'a day below 0 counts as it stands where a cycle is formed anew',
       'only the payments of this step count for a claim', 'a claim of the day of the payment keeps what it found', 'a claim is judged by what is missing today'}
LEFT = {'A': [('H2', ('(r < y.returned_day or y.o in earlier)', '(r <= y.returned_day or y.o in earlier)')), ('H10', ('or y.o in earlier)', 'or y.returned_day == f)')),
              ('F144', ("sum(max(0, on(d, 'purchases')) for d in days)", "sum(on(d, 'purchases') for d in days)"))],
        'B': [('H2', ('else self.g(m, 56, 2))', 'else self.g(m, 56, 2) + 1)')), ('H10', ('f + 1 if m in self.lasted else', 'f + 1 if self.g(m, 56, 2) == f else'))]}
CASES = {**joined_cases.CASES, **joined_hand.CASES, **joined_rows.cases()}
def by(which, edits):
    try: make = jm.planted(which, edits)
    except AssertionError as e: return 'CANNOT BE PLANTED %s' % (e,)
    out = []
    for name, case in CASES.items():
        try: bad = joined_cases.play(make, case)[1]
        except Exception as e: bad, name = 1, '%s(%s)' % (name, type(e).__name__)
        if bad: out.append(name)
    return ' '.join(out) or '-'
print(len(CASES), 'cases and examples')
for which, plants in (('A', jm.A), ('B', jm.B)):
    for name, version, line, *edits in plants:
        if name in NEW: print(which, '|', name, '|', line, '|', by(which, edits), flush=True)
    for name, *edits in LEFT[which]: print(which, '| (not in the list) the plant of', name, '|', by(which, edits), flush=True)
