#!/usr/bin/env python3
"""Scores model.py against every value of interest-examples.md: score.py EXAMPLES.md. Streams and expectations are read from the text."""
import re, sys, struct, datetime
from model import *
txt = open(sys.argv[1], encoding='utf8').read()
H = DAY // 24
num = lambda s: int(s.replace(',', '').replace('−', '-'))
MON = {'Jan': 1, 'Feb': 2, 'Mar': 3, 'Apr': 4, 'Oct': 10, 'Nov': 11, 'Dec': 12}
res, cur, n = {}, None, 0
def eq(what, got, want):
    global n
    n += 1; res.setdefault(cur, [])
    if got != want: res[cur].append((what, got, want)); print(cur, what, 'model', got, 'example', want)
def day_of(s, p, year=None):
    d, m = s.split()[:2]
    for y in range(2028, 2030):
        k = (datetime.date(y, MON[m], int(d)) - EPOCH).days
        if p.START_DAY <= k <= p.START_DAY + p.DAYS + 60: return k
def ts(s, p):
    s = s.strip(); m = re.match(r'(\d+ \w+) (\d+):(\d+)(?::(\d+))?', s)
    return day_of(m[1], p) * DAY + (int(m[2]) * 3600 + int(m[3]) * 60 + int(m[4] or 0)) * 10 ** 9
def parse(head):
    g = lambda pat, d: (lambda m: num(m[1]) if m else d)(re.search(pat, head))
    late = 'late fees 3,000 and 4,100' in head.split('Purchases:')[0]
    p = Params(2, g(r'`START_DAY = ([\d,]+)`', 21184), g(r'`DAYS = (\d+)`', 60), 4, FIRST=3000 if late else 0, REPEAT=4100 if late else 0)
    c = re.search(r'`C = (\d+)`', head)
    if c: eq('C', p.C, int(c[1]))
    pur = [(num(a), ts(t, p)) for a, t in re.findall(r'([\d,]+) cleared (\d+ \w+ [\d:]+)', head.split('Payments:')[0])]
    pay = [(num(a), ts(t, p)) for a, t in re.findall(r'([\d,]+) at (\d+ \w+ [\d:]+)', head.split('Payments:')[1].split('No TICK')[0])]
    q = re.search(r'No TICK after (\d+ \w+ [\d:]+) and before (\d+ \w+ [\d:]+)', head)
    gap = (ts(q[1], p), ts(q[2], p)) if q else (0, 0)
    o = re.search(r'opened (\d+ \w+ [\d:]+)', head)
    return p, dict(rate=g(r'Rate ([\d,]+)', 0), cyc=g(r'cycle day (\d+)', 1), pur=pur, pay=pay, gap=gap, open=ts(o[1], p) if o else p.START - H)
def play(p, k, limit=10 ** 6, extra=(), rate1=None, hook=None):
    s = Stream(p)
    ticks = [t for t in range(p.START, p.END + 1, H) if not k['gap'][0] < t < k['gap'][1]]
    ev = []
    for a, r in [(0, k['rate'])] + ([(1, rate1)] if rate1 is not None else []):
        ev.append((k['open'], 0, lambda a=a, r=r: s.open(a, limit, k['cyc'], r, k['open'])))
        for i, (amt, t) in enumerate(sorted(k['pur'], key=lambda x: x[1])):
            w = max(x for x in ticks if x <= t)
            ev += [(w, 1, lambda a=a, i=i, amt=amt, w=w: (s.leg(2, a, i, amt, w), s.leg(3, a, i, amt, w))), (t, 2, lambda a=a, i=i, amt=amt, t=t: s.leg(4, a, i, amt, t))]
    for i, (amt, t) in enumerate(k['pay']): ev.append((t, 2, lambda i=i, amt=amt, t=t: s.pay(0, i, amt, t)))
    ev += extra(s) if extra else []
    ev.sort(key=lambda e: e[:2]); j = 0
    for t in ticks:
        while j < len(ev) and ev[j][0] < t: ev[j][2](); j += 1
        s.tick(t)
        if t % DAY == 0: s.send(t, 0xFF, seq=t // DAY - p.START_DAY + 1)
        for v in check(s.m.table(), p) if t % DAY == 0 else (): eq('invariant at %d' % (t // DAY), v, None)
        if hook: hook(s.m, t)
    eq('dead letters', len(s.m.dlq), 0)
    return s.m
cases = {}
for sec in re.split(r'\n(?=\*\*E\d+, |## )', txt):
    m = re.match(r'\*\*(E\d+), ', sec)
    if not m: continue
    cur, k = m[1], int(m[1][1:]); res[cur] = []
    if k > 38: cases[k] = sec; continue
    head = sec.split('\n')[0]; p, q = parse(head); cases[k] = (p, q)
    seen = {}
    M = play(p, q, hook=lambda m, t: seen.__setitem__(t, dict(m.le[0])))
    prev = 0
    for row in re.findall(r'^\| S(\d) \(closes (\d+ \w+)(?:, cut (\d+ \w+))?\) \|(.*)\|$', sec, re.M):
        c, cells = int(row[0]), [x.strip() for x in row[3].split('|')]
        v = [num(x) for x in cells[:-2]] + [num(cells[-2])]
        t = M.st[0][c]; close = day_of(row[1], p)
        for f, w in zip(['purchases', 'payments', 'late_fee', 'interest_sum', None, 'new_balance', 'minimum_due', 'flags'], v):
            eq('S%d %s' % (c, f or 'interest'), t[f] if f else interest(t.interest_sum, q['rate']), w)
        dd = re.match(r'([\d,]+) \((\d+ \w+)\)', cells[-1])
        eq('S%d due_day' % c, t.due_day, num(dd[1])); eq('S%d due date' % c, day_of(dd[2], p) if not dd[2] == '1 Jan' else 0, num(dd[1]))
        eq('S%d previous_balance' % c, t.previous_balance, prev); prev = v[5]
        eq('S%d closing_day' % c, t.closing_day, close); eq('S%d cut_day' % c, t.cut_day, day_of(row[2], p) if row[2] else close + 1)
        eq('S%d status, index' % c, (t.status, t.cycle_index), (1, c))
    for t, body in re.findall(r'After the TICK at (\d+ \w+ [\d:]+), LEDGER: (.*)', sec):
        for f, w in re.findall(r'`(\w+)` ([−\d,]*\d)', body): eq('LEDGER %s %s' % (t, f), seen[ts(t, p)][f], num(w))
P60 = Params(2, 21184, 60, 4, FIRST=0, REPEAT=0)
cur = 'E25'
p, q = cases[25]; M = play(p, q)
eq('interest to date', [M.text(0, c)['interest_ytd'] for c in range(4)], [0, 950, 1979, 1218]); eq('fees to date', [M.text(0, c)['fees_ytd'] for c in range(4)], [0, 2500, 6284, 4100])
cur = 'E47'
x, y = M.text(0, 2), M.text(0, 3)
eq('S2 text', (x['apr'], x['balance_subject'], x['interest_period'], x['interest_ytd'], x['pay_by']), ('36.50%', 1029988, 1029, 1979, '2028-12-24')); eq('S3 totals', (y['interest_period'], y['interest_ytd']), (1218, 1218))
cur = 'E35'
p, q = cases[35]; M = play(p, q); eq('declined, NO_APPROVAL', (M.ap[(0, 0)].response, M.ap[(0, 0)].flags), (3, 1))
cur = 'E39'
for R, rate, b65, tail, want in [(4, 10000, 0, b'', 1), (4, 0, 0, b'', 1), (4, 10001, 0, b'', 0), (4, 65535, 0, b'', 0), (4, 2499, 1, b'', 0), (4, 2499, 0, b'\1', 0), (3, 1, 0, b'', 0)]:
    s = Stream(Params(2, 21184, 60, 4, R=R)); r = s.open(0, 50000, 1, rate, None, tail, b65)
    eq('R %d rate %d' % (R, rate), (r, s.m.au[0].rate, any(pack(AUTH_F, s.m.au[0]))), ('ok', rate, True) if want else ((11, 0), 0, False))
cur = 'E40'
s = Stream(P60); s.open(0, 50000, 1, 2499); r = s.open(0, 90000, 7, 1); u = s.m.au[0]; eq('second', (r, u.credit_limit, u.cycle_day, u.rate), ('ok', 50000, 1, 2499))
cur = 'E41'
s = Stream(P60); b = s.raw(1830294000000000000, 1, 0xA0, 1, 1, 50000, bytes([1, 0]) + struct.pack('<H', 2499))
L = re.findall(r'^([0-9a-f]{32})', cases[41], re.M); eq('bytes', b.hex(), ''.join(L[:5]) + L[5] * 3); eq('crc', crc(b), 0xFC5E43C7); eq('stamp', 1830294000000000000, P60.START - H)
cur = 'E42'
p, q = cases[1]; M = play(p, q, rate1=1999)
for a, i in ((0, 930), (1, 509)):
    t = M.st[a][1]; eq('account %d' % a, (t.interest_sum, interest(t.interest_sum, M.au[a].rate), t.new_balance, t.minimum_due, t.flags), (930000, i, 30000 + i, 2500, 3))
cur = 'E43'
for later in (0, 1):
    ot, ans = {}, []
    t3 = P60.START + 33 * DAY + 9 * H                                      # 3 February 09:00
    ex = lambda s: [(t3 + 1, 1, lambda: ans.append(s.leg(2, 0, 1, 71, t3 + 1))), (t3 + 2 + later * H, 1, lambda: ans.append(s.leg(2, 0, 2, 70, t3 + 2 + later * H)))]
    M = play(p, q, limit=31000, extra=ex, hook=lambda m, t: ot.__setitem__(t, m.au[0].open_to_buy))
    eq('open_to_buy', (ot[P60.START + 32 * DAY - H], ot[P60.START + 32 * DAY]), (1000, 70))
    eq('answers', (ans, M.ap[(0, 1)].response, M.ap[(0, 2)].response), (['ok', 'emit'], 2, 1))
cur = 'E44'
p, q = cases[19]; M4 = play(p, q)
def three():
    p3 = Params(2, 21184, 60, 4, R=3, FIRST=0, REPEAT=0)
    global check; keep, check = check, lambda *a: ()                       # the checker is written for R = 4
    m = play(p3, q); check = keep; return m
M3 = three(); a, b = M3.st[0][1], M4.st[0][1]
eq('v3', (a.new_balance, a.minimum_due, a.flags, a.interest_sum), (30000, 2500, 1, 0)); eq('v4', (b.new_balance, b.minimum_due, b.flags, b.interest_sum), (30000, 2500, 3, 930000))
eq('egress, dead letters', (M3.egress, M3.dlq), (M4.egress, M4.dlq))
diff = {i for i, (u, v) in enumerate(zip(M3.table(), M4.table())) if u != v}
off = lambda sl, lo, hi: set(range(64 * sl + lo, 64 * sl + hi))
stm = {p.statement(a_, c) for a_ in range(2) for c in range(2)}
ledger_ok = off(3, 40, 48) | off(3, 57, 58)
eq('bytes that differ outside the ones named', sorted((i // 64, i % 64) for i in diff - ledger_ok), sorted((i // 64, i % 64) for i in diff & set().union(*(off(x, 56, 64) | off(x, 41, 42) for x in stm))))
cur = 'E45'
for q_, r, w, rem in re.findall(r'^\| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \|$', cases[45], re.M):
    eq('q %s rate %s' % (q_, r), (interest(num(q_), num(r)), num(q_) * num(r) % DEN), (num(w), num(rem)))
cur = 'E46'
for t in re.findall(r'^\| ([−\d,]+) \| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \| ', cases[46], re.M): eq(str(t[:3]), minimum(*map(num, t[:3])), num(t[3]))
bad = [k for k, v in res.items() if v]
print('%d examples, %d equal, %d not equal %s; %d values compared' % (len(res), len(res) - len(bad), len(bad), bad, n))
