"""Call 45: the clone's working tree cut into the two commits of the build.  python3 build45.py CLONE floor|all

The clone holds the whole build, uncommitted (and the draw's figures in the design). `floor` keeps a copy of every changed
file under CLONE/../final, resets the tree and applies what belongs to the day below 0 alone (B-148): the tree is then
ready for the first commit. `all` puts the kept files back: ready for the second. Every replaced text must occur once."""
import os
import shutil
import subprocess
import sys

CLONE, WHAT = os.path.abspath(sys.argv[1]), sys.argv[2]
KEEP = os.path.join(os.path.dirname(CLONE), 'final')
J, R = 'gym/card-year/third-model/joined/', 'docs/intent/gym/card-year/rules/'
FILES = [J + 'joined_a.py', J + 'joined_b.py', J + 'joined_payouts.py', J + 'joined_misread.py', J + 'joined_rows.py',
         R + 'payments-specs.md', R + 'payments-design.md', R + 'versions-together-examples.md']
read = lambda p: open(p, encoding='utf-8').read()


def edit(path, *pairs):
    s = read(os.path.join(CLONE, path))
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:80])
        s = s.replace(old, new)
    open(os.path.join(CLONE, path), 'w', encoding='utf-8').write(s)


def line_of(text, start):
    got = [x for x in text.split('\n') if x.startswith(start)]
    assert len(got) == 1, (start, len(got))
    return got[0]


if WHAT == 'floor':
    changed = subprocess.run(['git', '-C', CLONE, 'status', '--porcelain'], capture_output=True, text=True).stdout.split('\n')
    assert sorted(x[3:] for x in changed if x) == sorted(FILES), changed
    os.makedirs(KEEP, exist_ok=True)
    for f in FILES:
        assert '⟦' not in read(os.path.join(CLONE, f)), f
        shutil.copy(os.path.join(CLONE, f), os.path.join(KEEP, f.replace('/', '__')))
    final = {f: read(os.path.join(KEEP, f.replace('/', '__'))) for f in FILES}
    subprocess.run(['git', '-C', CLONE, 'checkout', '-q', '--'] + FILES, check=True)
    edit(J + 'joined_a.py', ("""                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(on(d, 'purchases') for d in days)
            q = max(0, q)""", """                q += sum(max(0, on(d, 'purchases') if d <= z.due_day else on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(max(0, on(d, 'purchases')) for d in days)           # PAY-144: a day that a credit put below 0 counts as 0
            q = max(0, q)"""))
    edit(J + 'joined_b.py', ("                total += max(0, owed) if began or failed and d > z.due else bought if c == v or failed else 0",
                             "                total += max(0, owed if began or failed and d > z.due else bought if c == v or failed else 0)"))
    edit(J + 'joined_payouts.py', ("        total = sum(max(0, owed) if began or led.grace and q > z.due_day else bought for q, owed, bought in days if owed != joined_a.SHUT)",
                                   "        total = sum(max(0, owed if began or led.grace and q > z.due_day else bought) for q, owed, bought in days if owed != joined_a.SHUT)"))
    plants = [x for x in final[J + 'joined_misread.py'].split('\n') if "('a day below 0 counts as it stands" in x]
    assert len(plants) == 2, plants
    s = read(os.path.join(CLONE, J + 'joined_misread.py')).split('\n')
    at = [i for i, x in enumerate(s) if x.startswith("    ('the payment credited last says from when claims are judged again'")]
    assert len(at) == 2, at
    s[at[1] + 1:at[1] + 1] = [plants[1]]
    s[at[0] + 1:at[0] + 1] = [plants[0]]
    open(os.path.join(CLONE, J + 'joined_misread.py'), 'w', encoding='utf-8').write('\n'.join(s))
    edit(J + 'joined_rows.py', ('assert len(out) == 121, sorted(out)', 'assert len(out) == 122, sorted(out)'))
    edit(R + 'payments-specs.md',
         ("plus the sum of `purchases(d)` over its closed days up to `z.due_day`,", "plus the sum of the greater of 0 and `purchases(d)` over its closed days up to `z.due_day`,"),
         ("the card year shall take the sum of `purchases(d)` over its closed days as the cent-days `q(v)`", "the card year shall take the sum of the greater of 0 and `purchases(d)` over its closed days as the cent-days `q(v)`"))
    d = final[R + 'payments-design.md']
    old = read(os.path.join(CLONE, R + 'payments-design.md'))
    tail = "a sum that is formed anew from the days does not (`PAY-219`, PB18 and §19, item 5)."
    more = d[d.index(tail) + len(tail):d.index('\n', d.index(tail))]
    assert more.startswith(' In that sum each day counts at least 0'), more[:60]
    edit(R + 'payments-design.md',
         ("| what is missing × (`due_day + 1 − cut_day`), plus `purchases` of its days up to the due day,", "| what is missing × (`due_day + 1 − cut_day`), plus `max(0, purchases)` of its days up to the due day,"),
         (line_of(old, '   | neither | 0 if it is closed.'), line_of(d, '   | neither | 0 if it is closed.')),
         (tail, tail + more),
         ("| **Files** | A design, a specs and an examples file of its own |", line_of(d, '| **A day below 0 where a cycle is formed anew**') + "\n| **Files** | A design, a specs and an examples file of its own |"),
         (line_of(old, '8. Whether a closed day may stand below 0'), line_of(d, '8. Whether a claim may name the statement')))
    e = final[R + 'versions-together-examples.md']
    sec = e[e.index('### PB27. '):e.index('### PB28. ')]
    edit(R + 'versions-together-examples.md', ('## An offer beside refunds, estimates and a silent issuer', sec + '## An offer beside refunds, estimates and a silent issuer'))
    print('the tree holds the day below 0 alone; the whole build is kept in', KEEP)
else:
    assert WHAT == 'all'
    for f in FILES:
        shutil.copy(os.path.join(KEEP, f.replace('/', '__')), os.path.join(CLONE, f))
    print('the tree holds the whole build')
