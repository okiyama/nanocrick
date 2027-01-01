#!/usr/bin/env python3
"""gen_limits.py REPO : writes src/proof/compare/payments/limits.rs from mid-year-rule-examples.md.
Reads the page and nothing of either program. What is decided by hand and not read from a table stands in CHANGED and SENTENCES."""
import re, sys
R = sys.argv[1]
page = open(R + '/docs/intent/gym/card-year/rules/mid-year-rule-examples.md').read()
IDS = [f'K{i}' for i in range(1, 34)] + 'Y1 Y5 Y6 Y7 Y8 Y9 Y12 Y13 Y16'.split()
# A row inside a window or before a further record, and no later row before the next barrier.
CHANGED = {
    # Requests 0 to 2 follow before the barrier of 13 January: the limit alone stands.
    'K19': [('12 Jan 09:30', 1, ['cycle_requests', 'limit_next', 'window_next', 'decision_log', 'holds_window', 'open_to_buy'])],
    # The TICK of 13:00 credits the payment of 12:05 before the barrier of 4 February.
    'Y12': [('3 Feb 12:05', 3, ['payments_window', 'cycle_payments', 'posted_balance'])],
}
SENTENCES = {'K24': ('Both statements have `cut_day` 21,226.', [('12 Feb 00:00', 5, 'cut_day', 21226), ('12 Feb 00:00', 6, 'cut_day', 21226)])}
def num(s):
    s = s.strip().replace(',', '').replace('−', '-')
    return int(s, 16) if s.startswith('0x') else int(s)
def u(n):
    return f'{n:_}'.replace('-', '-')
def at(s):
    d, m, c = s.split()
    c = ([int(x) for x in c.split(':')] + [0])[:3]
    return f"({m.upper()} + {int(d)}, {c[0]}, {c[1]}, {c[2]})"
def key(s):
    d, m, c = s.split()
    return ({'Dec': 0, 'Jan': 1, 'Feb': 2, 'Mar': 3}[m], int(d), *([int(x) for x in c.split(':')] + [0])[:3])
def what(s):
    acct = 1 if s.endswith(', account 1') else 0
    s = s.removesuffix(', account 1')
    for pattern, form in [
        (r'request (\d+) of ([\d,]+)$', lambda m: f'Request({acct}, {m[1]}, {u(num(m[2]))})'),
        (r'request (\d+) of ([\d,]+), issuer (\d)$', lambda m: f'RequestTo({m[3]}, {m[1]}, {u(num(m[2]))})' if not acct else None),
        (r'requests (\d+) to (\d+) of ([\d,]+)$', lambda m: f'Requests({acct}, [{m[1]}, {m[2]}], {u(num(m[3]))})'),
        (r'leg (\d+) of ([\d,]+)$', lambda m: f'Leg({acct}, {m[1]}, {u(num(m[2]))})'),
        (r'`CLEARING` (\d+) of ([\d,]+)$', lambda m: f'Clearing({acct}, {m[1]}, {u(num(m[2]))})'),
        (r'`PAYMENT` (\d+) of ([\d,]+)$', lambda m: f'Payment({acct}, {m[1]}, {u(num(m[2]))})'),
        (r'`LIMIT_SET` ([−\d,]+)$', lambda m: f'Limit({acct}, {u(num(m[1]))})'),
        (r'`LIMIT_SET` 2, record byte (\d+) is 1$', lambda m: f'LimitWithByte({m[1]})'),
        (r'`LIMIT_SET` 2, `domain_id` (\d)$', lambda m: f'LimitOfSlot({m[1]})'),
        (r'`ACCOUNT_OPEN`, account 1, limit ([\d,]+), cycle day (\d+)$', lambda m: f'Open(1, {u(num(m[1]))}, {m[2]})'),
        (r'`CHECKPOINT`$', lambda m: 'Barrier'),
    ]:
        m = re.match(pattern, s)
        if m: return form(m)
    sys.exit(f'no record: {s!r}')
def cells(line): return [c.strip() for c in line.strip().strip('|').split('|')]
made, out = {}, []
for id, title, body in re.findall(r'^## (\w+): (.*?)\n(.*?)(?=^#|\Z)', page, re.M | re.S):
    if id not in IDS: continue
    run = re.search(r'^Run: (.*)$', body, re.M)[1]
    f, known = [], run
    def g(n):
        m = re.search(rf'`{n} = ([\d,]+)`', run)
        return num(m[1]) if m else None
    if g('R') != 5: f.append(f"rules_version: {g('R')}")
    for n, name in [('HOLD_DAYS', 'hold_days'), ('DAYS', 'days'), ('N', 'approvals')]:
        if g(n): f.append(f'{name}: {u(g(n))}')
    rest = re.sub(r'`\w+ = [\d,]+`,? ?', '', run)
    m = re.search(r'No TICK after (.*?) and before (.*?)\.', rest)
    if m: f.append(f'ticks: Ticks::Without({at(m[1])}, {at(m[2])})'); rest = rest.replace(m[0], '')
    if 'TICKs at 00:00 and 12:00 only.' in rest: f.append('ticks: Ticks::Halves'); rest = rest.replace('TICKs at 00:00 and 12:00 only.', '')
    stamp = re.search(r'Request (\d+) is stamped (.*?)\.', rest)
    if stamp: rest = rest.replace(stamp[0], '')
    base = None
    for words, kind in [('The records of Y1 and one CHECKPOINT more.', '+'), ('The records of Y1 and one leg more.', '+'), ('The records of Y1 and one more.', '+'),
                        ("The records of Y1, with another `LIMIT_SET` in place of its own.", '=')]:
        if words in rest: base = kind; rest = rest.replace(words, '')
    if rest.strip(' .'): sys.exit(f'{id}: what is {rest!r}?')
    blocks = [[cells(l) for l in b.split('\n') if l.startswith('|') and not l.startswith('|---')] for b in body.split('\n\n') if b.startswith('|')]
    recs = [(r[0], r[1]) for b in blocks if b[0][0] == 'Record at' for r in b[1:]]
    if base == '+': recs = sorted(made['Y1'] + recs, key=lambda r: key(r[0]))
    if base == '=':
        # A record of the table takes the place of the one of Y1 at its time.
        assert all(r[0] in [x[0] for x in made['Y1']] for r in recs)
        own = dict(recs); recs = [(t, own.get(t, w)) for t, w in made['Y1']]
    made[id] = recs
    assert [key(r[0]) for r in recs] == sorted(key(r[0]) for r in recs), id
    f.append('records: &[' + ''.join(f'\n            ({at(t)}, {what(w)}),' for t, w in recs) + '\n        ]')
    if stamp:
        place, = [t for t, w in recs if w.startswith(f'request {stamp[1]} of')]
        f.append(f'stamped: Some(({at(place)}, {at(stamp[2])}))')
    tables, responses = [], []
    for b in blocks:
        if b[0][0] != 'At': continue
        head = [c.strip('`') for c in b[0]]; assert head[1] == 'Slot'
        cols = [i for i in range(2, len(head)) if head[i] != 'Responses']
        rows = ''.join(f"\n                    ({at(r[0])}, {r[1]}, &[{', '.join(u(num(r[i])) if not r[i].startswith('0x') else r[i].lower() for i in cols)}])," for r in b[1:])
        tables.append('\n            (\n                &[' + ', '.join(f'"{head[i]}"' for i in cols) + f'],\n                &[{rows}\n                ],\n            ),')
        if 'Responses' in head:
            for r in b[1:]:
                if r[-1] == '—': continue
                parts = [(p.split(' × ') + ['1'])[:2] for p in r[-1].split(', ')]
                responses.append(f"\n            ({at(r[0])}, {r[1]}, &[{', '.join(f'({a}, {n})' for a, n in parts)}]),")
    if tables: f.append('tables: &[' + ''.join(tables) + '\n        ]')
    if responses: f.append('responses: &[' + ''.join(responses) + '\n        ]')
    if id in CHANGED: f.append('changed: &[' + ', '.join(f"({at(t)}, {s}, &[{', '.join(chr(34) + n + chr(34) for n in names)}])" for t, s, names in CHANGED[id]) + ']')
    if id in SENTENCES:
        words, values = SENTENCES[id]; assert words in body
        f.append(f'// "{words.replace("`", "")}"\n        sentences: &[' + ', '.join(f'({at(t)}, {s}, "{n}", {u(v)})' for t, s, n, v in values) + ']')
    digests = re.findall(r'^\| (\d+) \| `([0-9a-f]{64})` \|$', body, re.M)
    if digests: f.append('digests: &[' + ''.join(f'\n            ({e}, "{h}"),' for e, h in digests) + '\n        ]')
    m = re.search(r'^At the end: (\d+) egress records?, (\d+) dead letters?\.$', body, re.M)
    f.append(f'egress: {m[1]}')
    if m[2] != '0': f.append(f'dead_letters: {m[2]}')
    out.append(f'    // {title[0].upper() + title[1:]}.\n    LimitExample {{\n        id: "{id}",\n' + ''.join(f'        {x},\n' for x in f) + '        ..USUAL\n    },')
assert list(made) == IDS
head = open(__file__.replace('.py', '.head.rs')).read()
open(R + '/gym/card-year/src/proof/compare/payments/limits.rs', 'w').write(
    head + '/// The 42 streams, in the order of the page.\npub const EXAMPLES: [LimitExample; 42] = [\n' + '\n'.join(out) + '\n];\n')
