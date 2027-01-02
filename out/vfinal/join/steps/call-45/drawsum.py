"""Call 45: the table of the draw from the outputs of draw45.sh.  python3 drawsum.py DIR [PREFIX]

One line per row of the draw (the candidate R4.G.F against the account without the payments), then the other copies
against the candidate over the whole draw, and what the floor (F) and the beginning (G) change, seed by seed."""
import ast
import collections
import glob
import os
import re
import sys

DIR, PRE = sys.argv[1], (sys.argv[2:] or ['draw'])[0]
ROWS = ['ret-15-0', 'ret-15-fee', 'tight-15-0', 'tight-15-fee', 'ret-16-0', 'ret-17-0', 'ret-17-fee', 'ret-18-0', 'ret-18-fee', 'ret-19-0',
        'ret-20-0', 'ret-20-fee', 'ret-21-0', 'ret-21-fee', 'tight-17-0', 'tight-18-0', 'tight-20-0']
KINDS = ['same', 'nothing came back', 'by the days (PAY-219)', 'another day (PB19, PB20)', 'other late fees', 'another answer', 'dead letter', 'wrong']
total, cents, claims, runs, fee_runs, ab = collections.Counter(), collections.Counter(), collections.Counter(), 0, 0, []
more, less, begin, other_marks = [], [], [], collections.Counter()
copy = lambda name, line: re.search(r'\| %s ([a-z][a-zA-Z ,()0-9-]*?) (-?\d+) (\[.*?\])(?: first| TABLE| \|)' % re.escape(name), line)
print('| draw | version | fee | seeds | runs | same | nothing came back | by the days | another day | other late fees | wrong | A and B differ | ends otherwise than X |')
print('|---|---|---|---|---|---|---|---|---|---|---|---|---|')
for row in ROWS:
    files = sorted(glob.glob(os.path.join(DIR, '%s-%s-[0-9]*.txt' % (PRE, row))))
    if not files:
        print('| %s | not run |' % row)
        continue
    t, n, lo, hi, differ = collections.Counter(), 0, None, None, []
    for f in files:
        for l in open(f):
            if l.startswith('d45 '):
                m = re.search(r'd45 (\w+) version (\d+) fee (\d+) seeds (\d+) to (\d+): (\d+) runs \| A and B differ: (\[.*?\]) \| (\{.*?\}) \| claims: (\{.*?\}) \| cents apart from \S+ at the end: (\{.*\})', l)
                lo, hi = min(lo or int(m[4]), int(m[4])), max(hi or 0, int(m[5]))
                n += int(m[6])
                differ += ast.literal_eval(m[7])
                t.update(ast.literal_eval(m[8]))
                claims.update(ast.literal_eval(m[9]))
                cents.update(ast.literal_eval(m[10]))
                draw, version, fee = m[1], m[2], m[3]
            elif l.startswith('seed '):
                seed = int(l.split()[1])
                c, g, b = copy('R4.G.F', l.replace('seed %d ' % seed, '', 1)), copy('R4.G', l), copy('R4.F', l)
                if c and g and 'R4.G %s' % g[1] in l and re.search(r'\| R4\.G [^|]*TABLE', l):
                    d = int(c[2]) - int(g[2])
                    (more if d > 0 else less if d < 0 else []).append((seed, d, c[1], g[1]))
                if c and b and re.search(r'\| R4\.F [^|]*TABLE', l):
                    begin.append((seed, int(c[2]) - int(b[2]), c[1], b[1]))
                if c and 'other late fees' in c[1]:
                    other_marks[any(x != y for x, y in ast.literal_eval(c[3]))] += 1
    if not n or n < {'ret-15-0': 4000}.get(row, 1):
        print('| %s | not finished |' % row)
        continue
    ab += differ
    k = lambda name: t.get('R4.G.F ' + name, 0)
    print('| %s | %s | %s | %d to %d | %d | %d | %d | %d | %d | %d | %d | %s | %d |' % (
        draw, version, fee, lo, hi, n, k('same'), k('nothing came back'), k('by the days (PAY-219)'), k('another day (PB19, PB20)'), k('other late fees'), k('wrong'),
        len(differ), t.get('X.G.F ends with another table than R4.G.F', 0)))
    assert sum(k(x) for x in KINDS) == n, (row, n, {x: k(x) for x in KINDS})
    total.update(t)
    runs += n
    fee_runs += n * (fee != '0')
print('\nruns %d, with a late fee %d; A and B differ in %s' % (runs, fee_runs, ab or 'none'))
print('candidate R4.G.F:', {x: total.get('R4.G.F ' + x, 0) for x in KINDS})
for name in ('X.G.F', 'R1.G.F', 'R2.G.F', 'R3.G.F', 'W.G.F', 'R4', 'R4.G', 'R4.F', 'R4.GO.F'):
    print('%-8s ends with another table than the candidate in %4d runs, %6d cents apart together; wrong %d' % (
        name, total.get('%s ends with another table than R4.G.F' % name, 0), cents.get(name, 0), total.get(name + ' wrong', 0)))
print('claims', dict(claims))
print('runs with other late fees: SET_ASIDE at the end equal to the account without in %d, not in %d' % (other_marks[False], other_marks[True]))
print('the floor: the candidate ends above the copy without it in %d runs, %d cents together, %d at most; below in %d' % (
    len(more), sum(d for _, d, *_ in more), max([d for _, d, *_ in more] or [0]), len(less)))
print('   of them the copy without the floor was same:', sum(g == 'same' for *_, g in more), '| wrong or by the days and the candidate same:', sum(c == 'same' and g != 'same' for _, _, c, g in more))
print('   greatest five:', sorted(more, key=lambda x: -x[1])[:5])
print('the beginning: the candidate ends apart from the copy without it in %d runs: %s' % (len(begin), sorted(begin)[:12]))
