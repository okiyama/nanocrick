#!/usr/bin/env python3
"""Reruns every value the rules text states for R = 3 (and R = 2 where it says), prints agreements and disagreements.
Usage: stated.py [directory of the card-year docs]"""
import re, sys, datetime
from streams import *
DOCS = sys.argv[1] if len(sys.argv) > 1 else '/home/julian/Projects/nanocrick-v3-text/docs/intent/gym/card-year'
ok, bad, groups = 0, [], {}
def eq(group, what, got, want):
    global ok
    g = groups.setdefault(group, [0, 0]); g[1] += 1
    if got == want: ok += 1; g[0] += 1
    else: bad.append(f'{group}: {what}: model {got}, text {want}')
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def ts(s):
    s = s.rstrip('Z'); s = s if s.count(':') == 2 else s + ':00'
    return int((datetime.datetime.fromisoformat(s) - datetime.datetime(1970, 1, 1)).total_seconds()) * 10 ** 9
NUM = r'−?\d{1,3}(?:,\d{3})+|−?\d+'
cache = {}
def run(key, *a, **k):
    if key not in cache: cache[key] = Run(*a, **k)
    return cache[key]
inv_runs = {}

# ---------------------------------------------------------------- 1. requirement lines with R = 3
def parse_line(t):
    pr = {k: num(v) for k, v in re.findall(r'(\w+) = (' + NUM + ')', t.split('when the stream consists of')[0])}
    p = Params(pr['A'], pr['START_DAY'], pr['DAYS'], pr['N'], pr['I'], 1, pr['LATE_FEE_FIRST'], pr['LATE_FEE_REPEAT'])
    body, claim = re.split(r', (?=the card year shall, after|a program of the card year that)', t.split('all records accepted, ')[1], maxsplit=1)
    lim, cd, st = re.search(r'credit limit ([\d,]+), cycle day (\d+), stamped (\S+?)\)', body).groups()
    opens = [(0, ts(st), num(lim), int(cd))]
    if '`ACCOUNT_OPEN` for slot 2 with the values' in body: opens.append((1,) + opens[0][1:])
    skip = [(ts(x), ts(y)) for x, y in re.findall(r'those after (\S+) and before (\S+?)(?=[ ,])', body)]
    m = re.search(r'up to (\d\S+), and again one at (\S+)', body)
    if m: skip.append((ts(m[1]), ts(m[2])))
    reqs = []
    for d, s1, am, iss, s2, am2 in re.findall(r'on (the first day of the range|\d{4}-\d\d-\d\d) at 09:30 an `AUTH_DECIDE` and an `AUTH_RECORD` for approval slot (\d+) \(([\d,]+) cents, issuer (\d)\) and at 15:15 a `CLEARING` for approval slot (\d+) \(([\d,]+) cents\)', body):
        assert s1 == s2 and am == am2
        a, n = divmod(int(s1) - p.approval(0, 0), p.N); assert int(iss) == a + 1
        reqs.append((a, n, p.START_DAY if d.startswith('the') else ts(d + 'T00:00') // DAY_NS, num(am)))
    assert len(reqs) == body.count('`CLEARING`')
    pays = []
    dest = 0
    pb = body
    m = re.search(r'`PAYMENT` records to slot (\d) of (.*) with `payment_number` 0, 1, 2', pb)
    if m: pays = [(int(m[1]) - 3, i, num(x), ts(y), 'after') for i, (x, y) in enumerate(re.findall(r'([\d,]+) cents at (\S+?Z)', m[2]))]
    else:
        for m in re.finditer(r'to slot (\d) a (?=`PAYMENT`)|`PAYMENT`(?: to slot (\d))? of ([\d,]+) cents \(`payment_number` ([\d,]+)\)( to slot \d)? (at|directly after the TICK at|directly after the TICK and the CHECKPOINT at) (\S+?Z)', pb):
            if m[1]: dest = int(m[1]) - 3; continue
            a = int(m[2]) - 3 if m[2] else dest
            pays.append((a, num(m[4]), num(m[3]), ts(m[7]), 'between' if m[6] == 'directly after the TICK at' else 'after'))
    assert len(pays) == len(re.findall(r'\(`payment_number`', body)) or 'records to slot' in body
    return p, opens, reqs, pays, skip, claim

def claims(claim):
    """(when, slot, field, value) of 'after X, hold in slot n `f` v ...'."""
    when = slot = None
    tok = r"after the TICK at `?(END_NS|\d\S*?Z)`?|after the `PAYMENT` with number ([\d,]+) at (\S+?Z)|in slot (\d+)|`(\w+)` (" + NUM + r')(?![\d])'
    for m in re.finditer(tok, claim.split(' (case ')[0]):
        if m[1]: when = ('tick', None if m[1] == 'END_NS' else ts(m[1]))
        elif m[2]: when = ('pay', ts(m[3]), num(m[2]))
        elif m[4]: slot = int(m[4])
        else: yield when, slot, m[5], num(m[6])
def lookup(r, when):
    if when[0] == 'tick': return r.ticks[when[1] if when[1] is not None else (r.p.START_DAY + r.p.DAYS) * DAY_NS]
    c = [t for a, n, t in r.pays if (a, n) == when[1:]]; assert len(c) == 1, when
    return c[0]

lines = 0
for l in open(DOCS + '/rules/rules-specs.md'):
    if not re.match(r'- \[.\]', l) or '`R = 3`, `LATE_FEE_FIRST' not in l or 'when the stream consists of' not in l: continue
    lines += 1
    id_ = re.search(r'RULES-(\w+-\d+)', l)[1]
    p, o, q, y, sk, claim = parse_line(l)
    key = repr((p, o, q, y, sk))
    r = run(key, 3, p, stream(p, o, q, y, sk)); inv_runs[key] = (id_, r)
    n = 0
    if claim.startswith('a program'):
        slots = [int(x) for x in re.findall(r'\d+', re.search(r'slots ([\d, and]+)', claim)[1])]
        texts = re.findall(r'`(statement account [^`]*)`', claim)
        if texts:
            for s, t in zip(slots, texts, strict=True): eq('spec ' + id_, f'line of slot {s}', statement_line(r.m, 0, s - 5), t); n += 1
        else:
            want = [num(x) for x in re.findall(NUM, claim.split('to date ')[1].split(' cents')[0])]
            for s, v in zip(slots, want, strict=True): eq('spec ' + id_, f'year to date slot {s}', r.m.year_to_date(0, s - 5), v); n += 1
            cl = [ts(x + 'T00:00') // DAY_NS for x in re.findall(r'\d{4}-\d\d-\d\d', claim)]
            got = [r.m.statement(0, s - 5).closing_day for s in slots] + [r.m.statement(0, s - 5).due_day for s in slots]
            for g, w in zip(got, cl): eq('spec ' + id_, 'close/due date', g, w); n += 1
            m = re.search(r'byte 42\) ([\d, and]+), shall', claim)
            if m:
                for s, v in zip(slots, map(num, re.findall(NUM, m[1])), strict=True): eq('spec ' + id_, 'late_fee', r.m.statement(0, s - 5).late_fee, v); n += 1
    else:
        for when, slot, f, v in claims(claim): eq('spec ' + id_, f'slot {slot} {f} {when}', r.fields(lookup(r, when), slot)[f], v); n += 1
        assert n == len(re.findall(r'`\w+` (?:' + NUM + ')', claim.split(' (case ')[0])) - len(re.findall('`END_NS` \\d', claim))
    assert n, id_
print('requirement lines with R = 3 read:', lines)

# STMT-060 and STMT-039: tables of minima
from cardrules import minimum_due
S = open(DOCS + '/rules/rules-specs.md').read()
l = re.search(r'STMT-060\*\*.*', S)[0]
pairs = [(num(a), num(b)) for a, b in re.findall(r'\((' + NUM + r'), (' + NUM + r')\)', l)]
for (b, f), w in zip(pairs, map(num, re.findall(NUM, l.split('byte 44) ')[1].split(' resp')[0])), strict=True): eq('spec STMT-060', (b, f), minimum_due(b, f), w)
l = re.search(r'STMT-039\*\*.*', S)[0]
bs = re.findall(NUM, l.split('byte 16) ')[1].split(', the card')[0]); ws = re.findall(NUM, l.split('byte 44) ')[1].split(' resp')[0])
for b, w in zip(bs, ws, strict=True): eq('spec STMT-039', b, minimum_due(num(b)), num(w))

# ---------------------------------------------------------------- 2. design 10.4, tables parsed
D = open(DOCS + '/rules/rules-design.md').read()
T = D[D.index('### 10.4'):D.index('## 11. House')]
def tables(t):
    cur = []
    for l in t.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip() for c in l.strip().strip('|').split('|')] if not l.startswith('|---') else None)
        elif cur: yield [c for c in cur if c]; cur = []
t1, t2, t3 = tables(T)
def P60(**k): return Params(2, 21184, 60, 4, 4, 1, 3000, 4100)
OPEN0 = [(0, at(21183, 23), 1_000_000, 1)]
cases = {}
for row in t1[1:]:
    if row[0]: name = row[0]
    d, h = re.match(r'(\d+) Jan (\S+)', row[1]).groups(); hh = [int(x) for x in h.split(':')] + [0]
    cases.setdefault(name, []).append((at(21183 + int(d), *hh[:3]), num(row[2]), num(row[3]), row[4], num(row[5]), row[6], num(row[7])))
def t4(name, R=3):
    y = [(0, n, x, t, 'between' if name == 'T8' and i == 0 else 'after') for i, (t, n, x, *_) in enumerate(cases[name])]
    key = f'{name} R={R}'
    r = run(key, R, P60(), stream(P60(), OPEN0, [(0, 0, 21184, 30_000 if name == 'T12' else 600_000)], y)); inv_runs[key] = (key, r)
    return r
for name, rows in cases.items():
    r = t4(name); before = 0
    for i, (t, n, x, outcome, w, owed, nxt) in enumerate(rows):
        f = r.fields(r.pays[i][2], 3)
        v, _, inner = owed.partition(' (')
        eq('10.4 first table', f'{name} pay {n} window', f['payments_window'], w)
        eq('10.4 first table', f'{name} pay {n} owed', f['payments_owed'], num(v))
        eq('10.4 first table', f'{name} pay {n} next', f['payment_next'], nxt)
        bits = [nxt - 2 - k for k in range(5) if num(v) >> k & 1]
        eq('10.4 first table', f'{name} pay {n} numbers', bits, [num(q) for q in re.findall(NUM, inner)] if inner else [])
        m = Model(3, P60()); prevn = [b for _, b, *_ in rows[:i]]
        o = 'repeat, nothing' if n in prevn else 'taken' if not prevn or n > max(prevn) else 'taken out of turn' if max(prevn) - n <= 5 else 'lost'
        eq('10.4 first table', f'{name} pay {n} outcome', o, outcome)
for row in t2[1:]:
    r = t4(row[0]); d, h = re.match(r'(\d+) Jan (\d+):00', row[1]).groups()
    f = r.fields(r.ticks[at(21183 + int(d), int(h))], 3)
    for k, v in zip(('cycle_payments', 'posted_balance', 'payments_owed', 'past_due', 'cycle_late_fee'), row[2:], strict=True): eq('10.4 second table', f'{row[0]} {row[1]} {k}', f[k], num(v))
    eq('10.4 second table', f'{row[0]} {row[1]} window', f['payments_window'], 0)
for row in t3[1:]:
    r = t4(row[0]); s1 = r.fields(r.ticks[at(21216)], 6); le = r.fields(r.ticks[at(21244)], 3)
    for k, v in zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), row[1:6]): eq('10.4 third table', f'{row[0]} S1 {k}', s1[k], num(v))
    for k, v in zip(('payments_owed', 'payment_next', 'past_due', 'cycle_late_fee', 'posted_balance'), row[6:], strict=True): eq('10.4 third table', f'{row[0]} end {k}', le[k], num(v))
    for k in ('payments_window', 'cycle_payments'): eq('10.4 third table', f'{row[0]} end {k}', le[k], 0)
# sentences of 10.4
G = '10.4 sentences'
for n in cases:
    s0 = t4(n).fields(t4(n).ticks[at(21185)], 5); eq(G, n + ' S0 minimum', s0['minimum_due'], 2500 if n == 'T12' else 6000); eq(G, n + ' S0 due', s0['due_day'], 21207)
r = t4('T1', 2); f = r.fields(r.ticks[at(21193, 13)], 3); eq(G, 'T1 R=2 credited', f['cycle_payments'], 1000)
f = r.fields(r.ticks[at(21208)], 3); eq(G, 'T1 R=2 due test fails', f['past_due'], 1)
r = t4('T12', 2); f = r.fields(r.ticks[at(21193, 13)], 3); eq(G, 'T12 R=2 taken', f['cycle_payments'], 2500)
r = t4('T8'); r8 = r.pays[0][2][3 * 64 + 32: 3 * 64 + 40]
eq(G, 'T8 bytes 32..38', r8[:6].hex(' '), 'e8 03 00 00 00 08'); eq(G, 'T8 bytes 38, 39', r8[6:].hex(' '), '02 00'); eq(G, 'T8 integer', int.from_bytes(r8[:6], 'little'), 8_796_093_023_208)
for h in list(range(13, 24)) + [24 + x for x in range(10)]:
    f = t4('T7').fields(t4('T7').ticks[at(21193) + h * H], 3); eq(G, f'T7 owed through step {h}', f['payments_owed'], 1)
for i, d in enumerate(range(10, 17)):
    f = t4('T4').fields(t4('T4').ticks[at(21183 + d, 13)], 3); eq(G, f'T4 step {d} credits 1,000', f['cycle_payments'], 1000 * (i + 1))
e9 = [t4(n).ticks[at(21244)] for n in ('T9a', 'T9b')]; eq(G, 'T9a and T9b end the same', e9[0] == e9[1], True)
eq(G, 'only T3b and T6b have a fee on S1', [n for n in cases if t4(n).m.statement(0, 1).late_fee], ['T3b', 'T6b', 'T13'])
# 5.6 / AUTH-053: numbers 3, 4, 5 and 5, 3, 4 in one window
for R, nums, w in ((3, (3, 4, 5), 7), (2, (3, 4, 5), 7), (2, (5, 3, 4), 4), (3, (5, 3, 4), 7)):
    m = Model(R, P60()); [m.apply(payment(m.p, 0, n, at(21184, 1), {3: 1, 4: 2, 5: 4}[n])) for n in nums]; eq('5.6 sentences', (R, nums), m.ledger(0).payments_window, w)
m = Model(3, P60()); [m.apply(payment(m.p, 0, n, at(21184, 1), 1)) for n in (15, 16, 10)]; eq('5.6 sentences', '10 lost after 16', m.ledger(0).payments_window, 2)
m = Model(3, P60()); [m.apply(payment(m.p, 0, n, at(21184, 1), 1)) for n in (15, 10)]; eq('5.6 sentences', '10 taken after 15', m.ledger(0).payments_window, 2)
for R in (2, 3):
    m = Model(R, P60()); [m.apply(payment(m.p, 0, n, at(21184, 1), 99_999_999)) for n in range(43)]; eq('WIRE-138/148', f'43 payments R={R}', m.ledger(0).payments_window, 4_299_999_957)

# ---------------------------------------------------------------- 3. design 10.3, transcribed by hand
G = '10.3'
def fee_case(name, purchase, pays=(), start=21184, days=60, cyc=1, first=3000, rep=4100, skip=(), more=(), opens=(), R=3, mutate=()):
    p = Params(2, start, days, 4, 4, 1, first, rep)
    o = [(0, at(start - 1, 23), 1_000_000, cyc)] + [(a, at(start - 1, 23), 1_000_000, cyc) for a in opens]
    q = ([(0, 0, start, purchase)] if purchase else []) + list(more)
    y = [(a, n, x, t, 'after') for a, n, x, t in pays]
    key = f'{name} R={R} {mutate}'
    r = run(key, R, p, stream(p, o, q, y, skip), mutate)
    if not mutate: inv_runs[key] = (key, r)
    return r
def D8(y, mo, d, h=0, mi=0, s=0): return at(epoch_day(y, mo, d), h, mi, s)
def led(r, when, a=0): return r.fields(r.ticks[when], 3 + a)
def st(r, c, a=0, when=None): return r.fields(r.ticks[when if when is not None else (r.p.START_DAY + r.p.DAYS) * DAY_NS], r.p.statement(a, c))
def chk(what, f, **want):
    for k, v in want.items(): eq(G, f'{what} {k}', f[k], v)
J25, F25 = D8(2028, 1, 25), D8(2028, 2, 25)
F0 = dict(purchase=600_000, days=91); r = fee_case('F0', **F0)
chk('F0 S0', st(r, 0, when=D8(2028, 1, 2)), new_balance=600000, late_fee=0, minimum_due=6000, due_day=21207, flags=0, closing_day=21184, cut_day=21185, purchases=600000, purchase_count=1, previous_balance=0, payments=0)
chk('F0 25 Jan', led(r, J25), past_due=1, cycle_late_fee=3000, posted_balance=603000, cycle_purchases=0)
eq(G, 'F0 otb', r.fields(r.ticks[J25], 1)['open_to_buy'], 397000)
chk('F0 S1', st(r, 1, when=D8(2028, 2, 2)), previous_balance=600000, purchases=0, payments=0, late_fee=3000, new_balance=603000, minimum_due=9030, closing_day=21215, due_day=21238, purchase_count=0, flags=1, cut_day=21216)
chk('F0 2 Feb', led(r, D8(2028, 2, 2)), past_due=0, cycle_late_fee=0); eq(G, 'F0 ytd S1', r.m.year_to_date(0, 1), 3000)
chk('F1 25 Feb', led(r, F25), past_due=1, cycle_late_fee=4100, posted_balance=607100)
chk('F1 S2', st(r, 2, when=D8(2028, 3, 2)), previous_balance=603000, purchases=0, payments=0, late_fee=4100, new_balance=607100, minimum_due=10171, closing_day=21244, due_day=21267, flags=1)
eq(G, 'F1 ytd S2', r.m.year_to_date(0, 2), 7100); chk('F1 25 Mar', led(r, D8(2028, 3, 25)), cycle_late_fee=4100, posted_balance=611200)
eq(G, 'F0 text S0', statement_line(r.m, 0, 0).endswith('late fee 0, fees this year 0, late fee up to 4100'), True)
eq(G, 'F0 text S1', statement_line(r.m, 0, 1).endswith('late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE'), True)
pf = [(0, i, 10000, D8(2028, 2 + i, 20, 12)) for i in range(6)]
r = fee_case('F2', 600000, pf[:5], days=274)
for c, row in enumerate([(0, 3000, 603000, 9030, 1), (10000, 0, 593000, 5930, 0), (10000, 0, 583000, 5830, 0), (10000, 0, 573000, 5730, 0), (10000, 0, 563000, 5630, 0), (10000, 0, 553000, 5530, 0), (0, 4100, 557100, 9671, 1)], 1):
    chk(f'F2 S{c}', st(r, c), **dict(zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), row)), closing_day=epoch_day(2028, 1 + c, 1))
eq(G, 'F2 ytd S7', r.m.year_to_date(0, 7), 7100)
chk('F2 S8', st(r, 8), late_fee=4100, new_balance=561200, minimum_due=9712, flags=1)
eq(G, 'F2 wrong program', fee_case('F2', 600000, pf[:5], days=274, mutate=('only uncapped fees',)).m.statement(0, 8).late_fee, 3000)
r = fee_case('F3', 600000, pf, days=274)
chk('F3 S7', st(r, 7), payments=10000, late_fee=0, new_balance=543000, minimum_due=5430, flags=0)
chk('F3 S8', st(r, 8), late_fee=3000, new_balance=546000, minimum_due=8460, flags=1); eq(G, 'F3 ytd S8', r.m.year_to_date(0, 8), 6000)
two = {'F4': (30000, [], (30000, 2500), (1, 2500, 32500), (0, 2500, 32500, 2825, 1)), 'F5': (1500, [], (1500, 1500), (1, 1500, 3000), (0, 1500, 3000, 2500, 1)),
 'F6': (30000, [(0, 0, 2499, D8(2028, 1, 20, 12))], (30000, 2500), (1, 2500, 30001), (2499, 2500, 30001, 2800, 1)), 'F7': (0, [(0, 0, 10000, D8(2028, 1, 1, 15, 15))], (-10000, 0), (0, 0, -10000), (0, 0, -10000, 0, 0)),
 'F8': (30000, [(0, 0, 30000, D8(2028, 1, 24, 23, 59, 59))], (30000, 2500), (0, 0, 0), (30000, 0, 0, 0, 0)), 'F9': (30000, [(0, 0, 30000, D8(2028, 1, 25, 0, 0, 1))], (30000, 2500), (1, 2500, 32500), (30000, 2500, 2500, 2500, 1)),
 'F9 on the TICK': (30000, [(0, 0, 30000, J25)], (30000, 2500), (1, 2500, 32500), (30000, 2500, 2500, 2500, 1))}
for n, (pu, y, a, b, c) in two.items():
    r = fee_case(n, pu, y)
    chk(n + ' S0', st(r, 0), new_balance=a[0], minimum_due=a[1], late_fee=0, flags=0, payments=10000 if n == 'F7' else 0, purchases=pu, purchase_count=int(pu > 0), closing_day=21184, due_day=21207, cut_day=21185)
    chk(n + ' test', led(r, J25), past_due=b[0], cycle_late_fee=b[1], posted_balance=b[2])
    chk(n + ' S1', st(r, 1), **dict(zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), c)), purchases=0, purchase_count=0, previous_balance=a[0], closing_day=21215, due_day=21238, cut_day=21216)
chk('F4 25 Feb', led(fee_case('F4', 30000), F25), cycle_late_fee=2825, posted_balance=35325); chk('F5 25 Feb', led(fee_case('F5', 1500), F25), cycle_late_fee=2500, posted_balance=5500)
r = fee_case('F7 without payment', 0)
for c in (0, 1): chk(f'F7 no payment S{c}', st(r, c), new_balance=0, minimum_due=0, late_fee=0)
chk('F9 01:00', led(fee_case('F9', *two['F9'][:2]), D8(2028, 1, 25, 1)), past_due=1, cycle_late_fee=2500, posted_balance=2500)
for nm, s, d, due, tk, cl, s0, s1 in (('F10 2027', 20850, 59, 20877, D8(2027, 3, 1), 20882, (20854, 20855, 20877), (20882, 20883, 20905)), ('F10 2028', 21215, 60, 21242, D8(2028, 2, 29), 21248, (21219, 21220, 21242), (21248, 21249, 21271))):
    r = fee_case(nm, 600000, start=s, days=d, cyc=5)
    chk(nm + ' S0', st(r, 0), new_balance=600000, minimum_due=6000, due_day=due, closing_day=s0[0], cut_day=s0[1])
    chk(nm + ' step', led(r, tk), cycle_late_fee=3000); chk(nm + ' step before', led(r, tk - H), cycle_late_fee=0)
    chk(nm + ' S1', st(r, 1), late_fee=3000, new_balance=603000, minimum_due=9030, flags=1, closing_day=cl, cut_day=s1[1], due_day=s1[2])
r = fee_case('F11', 600000, start=21458, days=123); N25 = [D8(2028, 10, 25), D8(2028, 11, 25), D8(2028, 12, 25)]
for c, (cl, f, nb, mi, y) in enumerate([(21458, 0, 600000, 6000, 0), (21489, 3000, 603000, 9030, 3000), (21519, 4100, 607100, 10171, 7100), (21550, 4100, 611200, 10212, 4100)]):
    chk(f'F11 S{c}', st(r, c), closing_day=cl, late_fee=f, new_balance=nb, minimum_due=mi); eq(G, f'F11 ytd S{c}', r.m.year_to_date(0, c), y)
    if c: chk(f'F11 fee at {c}', led(r, N25[c - 1]), cycle_late_fee=f); chk(f'F11 none before {c}', led(r, N25[c - 1] - H), cycle_late_fee=0)
chk('F11 last', led(r, D8(2029, 1, 25)), cycle_late_fee=4100)
gap = [(D8(2028, 1, 24, 23), D8(2028, 2, 2))]
r = fee_case('F12', 600000, skip=gap); chk('F12', led(r, D8(2028, 2, 2)), past_due=0, cycle_late_fee=0, posted_balance=603000)
eq(G, 'F12 S1 bytes as F0', r.ticks[D8(2028, 2, 2)][6 * 64:7 * 64], fee_case('F0', **F0).ticks[D8(2028, 2, 2)][6 * 64:7 * 64])
r = fee_case('F13', 600000, [(0, 0, 6000, D8(2028, 1, 26, 12))], skip=gap); chk('F13 S1', st(r, 1, when=D8(2028, 2, 2)), payments=6000, late_fee=0, new_balance=594000, minimum_due=5940, flags=0)
r = fee_case('F14', 600000, first=0); chk('F14 25 Jan', led(r, J25), past_due=1, cycle_late_fee=0); chk('F14 S1', st(r, 1), flags=1, late_fee=0, new_balance=600000, minimum_due=6000); chk('F14 25 Feb', led(r, F25), past_due=1, cycle_late_fee=0, posted_balance=600000)
eq(G, 'F14 wrong program', led(fee_case('F14', 600000, first=0, mutate=('marks not fees',)), F25)['cycle_late_fee'], 4100)
m2 = [(0, 1, 21186, 600000)]; r = fee_case('F15', 30000, more=m2); chk('F15 25 Jan', led(r, J25), cycle_late_fee=2500); chk('F15 S1', st(r, 1), purchases=600000, purchase_count=1, late_fee=2500, new_balance=632500, minimum_due=8825); chk('F15 25 Feb', led(r, F25), cycle_late_fee=4100, posted_balance=636600)
eq(G, 'F15 wrong program', led(fee_case('F15', 30000, more=m2, mutate=('only uncapped fees',)), F25)['cycle_late_fee'], 3000)
k16 = dict(purchase=600000, pays=[(1, 0, 10000, D8(2028, 1, 20, 12))], more=[(1, 0, 21184, 600000)], opens=(1,)); r = fee_case('F16', **k16)
chk('F16 a0 Jan', led(r, J25), cycle_late_fee=3000); chk('F16 a0 Feb', led(r, F25), cycle_late_fee=4100); chk('F16 a1 Jan', led(r, J25, 1), cycle_late_fee=0, past_due=0)
chk('F16 a1 S1', st(r, 1, 1), payments=10000, late_fee=0, new_balance=590000, minimum_due=5900); chk('F16 a1 Feb', led(r, F25, 1), cycle_late_fee=3000, posted_balance=593000)
eq(G, 'F16 slots', (r.p.auth(1), r.p.ledger(1), r.p.statement(1, 0), r.p.statement(1, 1), r.p.approval(1, 0)), (2, 4, 7, 8, 13)); eq(G, 'F16 wrong program', led(fee_case('F16', mutate=('no bound at 0',), **k16), F25, 1)['cycle_late_fee'], 4100)
k17 = dict(purchase=600000, days=61, skip=[(D8(2028, 1, 24, 23), D8(2028, 3, 2))]); r = fee_case('F17', **k17)
chk('F17 S1', st(r, 1), late_fee=3000, new_balance=603000, minimum_due=9030, flags=1, closing_day=21215, cut_day=21245, due_day=21267); chk('F17 S2', st(r, 2), late_fee=0, new_balance=603000, minimum_due=6030, flags=0, closing_day=21244, cut_day=21245, due_day=21267)
w = fee_case('F17', mutate=('fee cleared at end of step',), **k17); eq(G, 'F17 wrong program', [w.m.statement(0, c).late_fee for c in (1, 2)], [3000, 3000])
k18 = dict(purchase=600000, skip=[(D8(2028, 1, 1, 23), D8(2028, 1, 15)), (D8(2028, 1, 31, 23), D8(2028, 2, 26))]); r = fee_case('F18', **k18)
chk('F18 S0', st(r, 0), closing_day=21184, cut_day=21198, due_day=21238); chk('F18 S1', st(r, 1), closing_day=21215, cut_day=21240, due_day=21267, flags=0, late_fee=0); chk('F18', led(r, D8(2028, 2, 26)), past_due=0, cycle_late_fee=0, posted_balance=600000)
w = fee_case('F18', mutate=('tests before closes',), **k18); eq(G, 'F18 wrong program', w.m.statement(0, 1).late_fee, 3000)
r = fee_case('F19', 600000, start=21458, days=123, cyc=28)
for c, (cl, f, y) in enumerate([(21485, 0, 0), (21516, 3000, 3000), (21546, 4100, 7100), (21577, 4100, 4100)]): chk(f'F19 S{c}', st(r, c), closing_day=cl, late_fee=f); eq(G, f'F19 ytd S{c}', r.m.year_to_date(0, c), y)
chk('F19 S0', st(r, 0), cut_day=21486, due_day=21511); chk('F19 S1', st(r, 1), cut_day=21517, due_day=21541)
eq(G, 'F19 wrong program', [r.m.year_to_date(0, c, 'due_day') for c in range(4)], [0, 3000, 4100, 8200])
r = fee_case('F20', 600000, days=274, rep=0); chk('F20 S1', st(r, 1), late_fee=3000, new_balance=603000)
for c in range(2, 8): chk(f'F20 S{c}', st(r, c), late_fee=0, new_balance=603000, minimum_due=6030, flags=1)
chk('F20 S8', st(r, 8), late_fee=3000, new_balance=606000, minimum_due=9060, flags=1)
y21 = [(0, 0, 10000, D8(2028, 11, 20, 12)), (0, 1, 10000, D8(2028, 12, 20, 12))]; r = fee_case('F21', 600000, y21, start=21458, days=123)
for c, (pa, f, nb, mi, fl, y) in enumerate([(0, 3000, 603000, 9030, 1, 3000), (10000, 0, 593000, 5930, 0, 3000), (10000, 0, 583000, 5830, 0, 0)], 1): chk(f'F21 S{c}', st(r, c), payments=pa, late_fee=f, new_balance=nb, minimum_due=mi, flags=fl); eq(G, f'F21 ytd S{c}', r.m.year_to_date(0, c), y)
chk('F21 S3', st(r, 3), due_day=21573); chk('F21 25 Jan', led(r, D8(2029, 1, 25)), cycle_late_fee=4100, posted_balance=587100)
eq(G, 'F21 wrong program', led(fee_case('F21', 600000, y21, start=21458, days=123, mutate=('same calendar year',)), D8(2029, 1, 25))['cycle_late_fee'], 3000)
r = fee_case('F22', 600000, first=4100, rep=3000); chk('F22 25 Jan', led(r, J25), cycle_late_fee=4100); chk('F22 S1', st(r, 1), late_fee=4100, new_balance=604100, minimum_due=10141); chk('F22 25 Feb', led(r, F25), cycle_late_fee=3000, posted_balance=607100)
z = fee_case('F22 zero', 600000, first=0, rep=0); chk('F22 zero S1', st(z, 1), late_fee=0, new_balance=600000, minimum_due=6000, flags=1)
T3 = D[D.index('### 10.3'):D.index('### 10.4')]
tl = re.findall(r'^statement account .*$', T3, re.M)
for got, want in zip([statement_line(x.m, 0, c) for x in (r, z) for c in (0, 1)], tl, strict=True): eq('10.3 text lines', want[:40], got, want)
pd = open(DOCS + '/proof/proof-design.md').read(); eq('10.3 text lines', 'proof-design line of F0', statement_line(fee_case('F0', **F0).m, 0, 1), re.search(r'^statement account 0 cycle 1.*late fee up to.*$', pd, re.M)[0])
# end-of-run table
end = [t for t in tables(T3) if t[0] == ['Case', '`past_due`', '`cycle_late_fee`', '`posted_balance`']][0]
RUN = {'F0, F1': 'F0', 'F10, both ranges': 'F10 2027', 'F16, account 0': 'F16', 'F16, account 1': 'F16', 'F22, both amounts 0': 'F22 zero'}
for row in end[1:]:
    names = ['F10 2027', 'F10 2028'] if 'both ranges' in row[0] else [RUN.get(row[0], row[0])]
    for n in names:
        r = cache[f'{n} R=3 ()']; f = r.fields(r.ticks[(r.p.START_DAY + r.p.DAYS) * DAY_NS], 4 if 'account 1' in row[0] else 3)
        for k, v in zip(('past_due', 'cycle_late_fee', 'posted_balance'), row[1:], strict=True): eq('10.3 end of each run', f'{n} {k}', f[k], num(v))
        for k in ('cycle_purchases', 'cycle_payments', 'payments_window'): eq('10.3 end of each run', f'{n} {k}', f[k], 0)
# open_to_buy = 1,000,000 - posted_balance from 16:00 of the first day on; F15 lower by the hold from 10:00 to 15:00 on 3 Jan
for key, r in list(cache.items()):
    if not key.startswith('F') or 'R=3 ()' not in key: continue
    lo = r.p.START_DAY * DAY_NS + 16 * H; worst = [t for t, tb in r.ticks.items() if t >= lo and r.fields(tb, 1)['open_to_buy'] != 1_000_000 - r.fields(tb, 3)['posted_balance']]
    eq('10.3 open_to_buy rule', key, worst, [at(21186, h) for h in range(10, 16)] if key.startswith('F15') else [])

# ---------------------------------------------------------------- 4. R = 2 on the same streams
G = 'R = 2'
for name in cases:
    r2 = t4(name, 2); eq(G, name + ' reserved / no fee', [r2.fields(r2.ticks[at(21244)], 3)['cycle_late_fee'], r2.m.statement(0, 1).late_fee], [0, 0])
r2 = t4('T1', 2); f2 = r2.fields(r2.ticks[at(21244)], 3)
eq(G, 'T1 bytes 32..38 hold no owed bits after payment 1', r2.pays[0][2][3 * 64 + 32:3 * 64 + 38].hex(), 'e80300000000')
for n in ('F7', 'F8'):                      # no failed test, numbers from 0: equal tables (1, WIRE-145)
    a, b = fee_case(n, *two[n][:2]), fee_case(n, *two[n][:2], R=2); eq(G, n + ' equal tables at R=2 and 3', a.ticks == b.ticks, True)
z2 = fee_case('F22 zero', 600000, first=0, rep=0, R=2); eq(G, 'WIRE-146: both amounts 0', z.ticks == z2.ticks, True)

viol = 0; cps = preds = 0
for key, (n, r) in inv_runs.items(): cps += r.checkpoints; preds += r.predicates; viol += len(r.violations); [print('INVARIANT', n, v) for v in r.violations[:3]]
print(f'invariants: {len(inv_runs)} runs, {cps} CHECKPOINTs, {preds} predicates, {viol} CHECKPOINTs with a violation')
for g, (a, b) in groups.items():
    if not g.startswith('spec ') or a != b: print(f'{g}: {a} of {b}')
sp = [v for g, v in groups.items() if g.startswith('spec ')]; print(f'spec lines: {sum(a for a, _ in sp)} of {sum(b for _, b in sp)} values in {len(sp)} lines')
print(f'TOTAL: {ok} of {ok + len(bad)} stated values agree')
for b in bad: print('DISAGREES', b)
if __name__ == "__main__": sys.exit(bool(bad or viol))
