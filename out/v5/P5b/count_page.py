#!/usr/bin/env python3
"""count_page.py REPO : a second look, sharing nothing with gen_limits.py.
1. Per example: the cells of the page's tables of slots, those a later row before the same barrier replaces, those whose value is gone
   at the barrier, and the values asked for (each approval and each barrier counted).
2. Every cell of those tables against the same cell of limits.rs, every record, every digest and the two numbers at the end."""
import re, sys
R = sys.argv[1]
page = open(R + '/docs/intent/gym/card-year/rules/mid-year-rule-examples.md').read()
rust = open(R + '/gym/card-year/src/proof/compare/payments/limits.rs').read()
DAY0 = {'Dec': 21183 - 31, 'Jan': 21183, 'Feb': 21183 + 31, 'Mar': 21183 + 31 + 29}
def second(t):
    d, m, c = t.split(); h, mi, *s = map(int, c.split(':'))
    return (DAY0[m] + int(d)) * 86400 + h * 3600 + mi * 60 + sum(s)
def value(c): return int(c, 16) if c[:2] == '0x' else int(c.replace(',', '').replace('−', '-'))
GONE = {('K19', '12 Jan 09:30'): 6, ('Y12', '3 Feb 12:05'): 3}   # all but request_limit; all but payments_owed and payment_next
sections = {}
for part in re.split(r'^#+ ', page, flags=re.M)[1:]:
    m = re.match(r'(K\d+|Y\d+): ', part)
    if m and '| Record at |' in part: sections[m[1]] = part
# --- limits.rs, read as text ---
typed = {}
for part in rust.split('    LimitExample {\n')[1:]:
    typed[re.search(r'id: "(\w+)"', part)[1]] = part
RAT = r'\((\w+) \+ (\d+), (\d+), (\d+), (\d+)\)'
def rs(m): return (DAY0[m[0].capitalize()] + int(m[1])) * 86400 + int(m[2]) * 3600 + int(m[3]) * 60 + int(m[4])
def rint(s): s = s.strip().replace('_', ''); return int(s, 16) if s[:2] == '0x' else int(s)
total, equal, rows_out = [0] * 4, 0, []
assert list(typed) == list(sections) and len(typed) == 42
for id, text in sections.items():
    run = re.search(r'^Run: (.*)$', text, re.M)[1]
    def setting(n, d):
        m = re.search(rf'`{n} = ([\d,]+)`', run); return value(m[1]) if m else d
    days, N = setting('DAYS', 60), setting('N', 32)
    first_statement, first_approval = 5, 5 + 2 * ((days + 1) // 30)
    bars = [(21184 + d) * 86400 for d in range(days + 1)]
    m = re.search(r'No TICK after (.*?) and before (.*?)\.', run)
    if m: bars = [b for b in bars if not second(m[1]) < b < second(m[2])]
    if id in ('Y5', 'Y16'): bars = sorted(bars + [second('30 Jan 10:10')])
    cells = []
    for table in re.findall(r'(?:^\|.*\n?)+', text, re.M):
        lines = [[c.strip().strip('`') for c in l.strip()[1:-1].split('|')] for l in table.strip().split('\n')]
        if lines[0][0] != 'At': continue
        for l in lines[2:]:
            for name, c in zip(lines[0][2:], l[2:]):
                if c != '—': cells.append((second(l[0]), int(l[1]), name, c, l[0]))
    at_bar = lambda t: next(i for i, b in enumerate(bars) if b >= t)
    last = {}
    for t, slot, name, c, w in cells:
        k = (at_bar(t), slot, name)
        if k not in last or last[k][0] <= t: last[k] = (t, w)
    replaced, gone = len(cells) - len(last), 0
    asked = set()   # one of each: K1, K11, K20 and K30 state a response in two tables
    for (b, slot, name), (t, w) in last.items():
        if (id, w) in GONE: continue
        if name == 'Responses': asked |= {(b, first_approval + (slot - 1) * N + n, 'response') for n in range(N)}
        else: asked |= {(x, slot, name) for x in (range(b, len(bars)) if first_statement <= slot < first_approval else [b])}
    for (i, w), n in GONE.items():
        if i == id:
            gone = n; row = [(b, slot, name) for (b, slot, name), (_, v) in last.items() if v == w]
            asked |= {k for k in row if k[2] in ('request_limit', 'payments_owed', 'payment_next')}; assert len(row) - gone in (1, 2)
    if id == 'K24': asked |= {(x, s, 'cut_day') for s in (5, 6) for x in range(at_bar(second('12 Feb 00:00')), len(bars))}
    counts = [len(cells), replaced, gone, len(asked)]; total = [a + b for a, b in zip(total, counts)]
    rows_out.append(f'    ("{id}", {counts}),')
    # --- the same cells in limits.rs ---
    t = typed[id]; found = []
    for names, body in re.findall(r'\n            \(\n                &\[([^\]]*)\],\n                &\[\n(.*?)\n                \],', t, re.S):
        names = re.findall(r'"(\w+)"', names)
        for m in re.finditer(r'\(' + RAT + r', (\d+), &\[([^\]]*)\]\)', body):
            vs = [rint(v) for v in m[7].split(',')]; assert len(vs) == len(names), id
            found += [(rs(m.groups()[:5]), int(m[6]), n, v) for n, v in zip(names, vs)]
    resp = t.split('responses: &[')[1].split('\n        ]')[0] if 'responses: &[' in t else ''
    for m in re.finditer(r'\(' + RAT + r', (\d+), &\[(.*)\]\),', resp):
        found.append((rs(m.groups()[:5]), int(m[6]), 'Responses', [int(a) for a, n in re.findall(r'\((\d+), (\d+)\)', m[7]) for _ in range(int(n))]))
    def listed(c): return [int(x.split(' × ')[0]) for x in c.split(', ') for _ in range(int((x.split(' × ') + ['1'])[1]))]
    want = [(a, s, n, listed(c) if n == 'Responses' else value(c)) for a, s, n, c, _ in cells]
    assert sorted(map(str, want)) == sorted(map(str, found)), id
    equal += len(want)
    assert re.findall(r'^\| (\d+) \| `(\w{64})` \|', text, re.M) == re.findall(r'\((\d+), "(\w{64})"\)', t), id
    e, d = re.search(r'At the end: (\d+) egress records?, (\d+) dead letter', text).groups()
    assert (e, d) == (re.search(r'egress: (\d+)', t)[1], (re.search(r'dead_letters: (\d+)', t) or [0, '0'])[1]), id
    # Records: number of rows, and the multiset of their times.
    table = text.split('| Record at |')[1].split('\n\n')[0].split('\n')[2:]
    own = [second(l.split('|')[1].strip()) for l in table if l.startswith('|')]
    there = [rs(m) for m in re.findall(r'^            \(' + RAT + r', [A-Z]', t.split('records: &[')[1].split('\n        ]')[0], re.M)]
    if 'The records of Y1' in run:
        y1 = [second(l.split('|')[1].strip()) for l in sections['Y1'].split('| Record at |')[1].split('\n\n')[0].split('\n')[2:] if l.startswith('|')]
        own = sorted(y1 + [x for x in own if not ('in place of' in run and x in y1)])
    assert own == there, (id, len(own), len(there))
print('\n'.join(rows_out)); print('cells, replaced, gone, asked for:', total); print('cells equal in limits.rs:', equal)
