#!/usr/bin/env python3
"""Plays cases written in the format of versions-together-examples.md on both joined models.

usage: python3 play_md.py CLONE PAGE.md [NAME ...]
  CLONE    a clone of the repository at the line's head (7d935085)
  PAGE.md  a page of cases: '### NAME. title', a line 'Run: `R = 15`, ...', and a table When | Record | Outcome

A row of **state** holds the values worked by hand; the script prints for each model how many values were
compared and each one where the model gives another figure (the model's figure first).  Standard library only.
Runs go through ~/projects/slot.sh."""
import re, sys, os
sys.dont_write_bytecode = True
clone, page, want = sys.argv[1], sys.argv[2], sys.argv[3:]
sys.path.insert(0, os.path.join(clone, 'gym/card-year/third-model/joined'))
import joined_a, joined_b, joined_cases as c, joined_rows as jr

def cases(text):
    out = {}
    for ex in re.split(r'^### ', text, flags=re.M)[1:]:
        name = ex.split('. ')[0]
        run = re.search(r'^Run: (.*)$', ex, re.M)
        par = {k: jr.num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', run[1])}
        gap = re.search(r'No TICK after (.*?\d\d:\d\d) and before (.*?\d\d:\d\d)\.', run[1])
        g, rows = c.Geometry(**{**c.RUN, **par}), []
        for when, what, outcome in re.findall(r'^\| (\**\d+ \w{3} [\d:]+\**) \| (.*?) \| (.*) \|$', ex, re.M):
            when = when.strip('*')
            if what == '**state**':
                # 'KIND #n' is slot n of that kind for account 0, so that a case need not know the table's geometry
                base = {'STATEMENT': g.S0, 'APPROVAL': g.P0, 'REFUND': g.Q0, 'DISPUTE': g.D0, 'PAYOUT': g.Y0, 'PAYMENT': g.M0, 'OFFER': g.O0}
                outcome = re.sub(r'(\w+) #(\d+)', lambda m: '%s %d' % (m[1], base[m[1]] + int(m[2])), outcome)
                rows.append((when, jr.state(outcome, g)))
            else:
                asks = what.startswith('request')
                rows.append((when, jr.reader(what), jr.OUTCOMES[outcome], *[jr.DEAD if outcome == 'refused' else jr.DROPPED] * asks))
        out[name] = (par, gap and gap.groups(), rows)
    return out

bad = 0
for name, case in cases(open(page, encoding='utf-8').read()).items():
    if want and name not in want:
        continue
    for which, make in (('A', lambda p: joined_a.Model(**p)), ('B', lambda p: joined_b.Model(**p))):
        try:
            n, err = c.play(make, case)
        except Exception as e:
            n, err = 0, [('stopped', type(e).__name__, str(e)[:300])]
        print(name, 'model', which, n, 'values,', len(err), 'differ')
        for e in err:
            print('    ', *e)
        bad += len(err)
sys.exit(bool(bad))
