#!/usr/bin/env python3
"""Works E1..E68 of interest-examples.md with my model and compares every value the file states.   stated_v8.py [FILE] [-q]
Own reader of the page; nothing of the author is imported.  Each stream runs plain, and again with a restart from the table at every barrier."""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import interest, year, iso
FILE = '/home/julian/Projects/nanocrick-v8-text/docs/intent/gym/card-year/rules/interest-examples.md'
H = 3600 * 10 ** 9; S1 = 10 ** 9
MON = dict(Jan=1, Feb=2, Mar=3, Apr=4, May=5, Oct=10, Nov=11, Dec=12)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
class Ctx: pass
def when(c, s):
    m = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)(?::(\d\d))?$', s.strip()); d, mo, h, mi, se = m.groups()
    y = 2028
    e = epoch_day(y, MON[mo], int(d))
    if e < c.p.START_DAY - 1: e = epoch_day(y + 1, MON[mo], int(d))
    return (e * 86400 + int(h) * 3600 + int(mi) * 60 + int(se or 0)) * S1
def day(c, s):
    d, mo = re.match(r'(\d+) (\w{3})$', s).groups(); e = epoch_day(2028, MON[mo], int(d))
    return e if e >= c.p.START_DAY - 1 else epoch_day(2029, MON[mo], int(d))
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([x.strip().strip('`*') for x in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
def account_open8(p, a, ts, limit, cyc, rate, extra=()):
    b = bytearray(account_open(p, a, ts, limit, cyc)); b[66:68] = rate.to_bytes(2, 'little')
    for i in extra: b[i] = 1
    seal(b); return bytes(b)
def parse(run, R=8, over=None):
    c = Ctx(); g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    f = (3000, 4100) if 'late fees 3,000 and 4,100' in run else (0, 0)
    c.p = Params(2, g('START_DAY', 21184), g('DAYS', None), 4, 4, 77, f[0], f[1], 7); c.R = R
    c.C = g('C', None); assert c.C == c.p.C, (c.C, c.p.C)
    c.rate = num(re.search(r'rate ([\d,]+)', run)[1]); c.limit = 1_000_000
    c.cyc = int((re.search(r'cycle day (\d+)', run) or [0, 1])[1])
    o = re.search(r'opened (\d+ \w{3} [\d:]+)', run); c.open = when(c, o[1]) if o else c.p.START_DAY * DAY_NS - H
    c.req = int((re.search(r'limit of (\d+) request', run) or [0, 0])[1])
    q = re.search(r'No TICK after (.*?) and before (.*?)\.', run); c.gap = (when(c, q[1]), when(c, q[2])) if q else (1, 0)
    c.purch = re.search(r'Purchases: (.*?)\. Payments', run)[1]; c.pay = re.search(r'Payments: (.*?)\.(?: |$)', run)[1]
    s = re.search(r'The process ends after the CHECKPOINTs of (.*?) and (.*?)\.', run); c.stops = {when(c, s[1]), when(c, s[2])} if s else set()
    return c
def events(c, a=0, rate=None, issuer_ok=True):
    p = c.p; ticks = [t for t in range(p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1, H) if not c.gap[0] < t < c.gap[1]]
    floor = lambda t: max((x for x in ticks if x <= t), default=p.START_DAY * DAY_NS - H)
    ev = []; k = 0
    def put(t, r, b, w=None): ev.append((t, r, len(ev), b, w))
    if a == 0:
        for t in ticks:
            put(t, 0, tick(t))
            if t % DAY_NS == 0: k += 1; put(t, 1, checkpoint(t, k))
    op = account_open8(p, a, c.open, c.limit, c.cyc, c.rate if rate is None else rate) if c.R >= 8 else account_open(p, a, c.open, c.limit, c.cyc)
    put(c.open, 2, op)
    if c.req: put(c.open, 2, limit_set(p, a, c.open, c.req))
    todo = []; cur = None                                                     # purchases, grouped by request, numbered in stream order
    for w in re.split(r'[;,] (?=[\dprf])', c.purch):
        m = re.match(r'([\d,]+) cleared (.*)$', w)
        if m: t = when(c, m[2]); x = num(m[1]); todo.append((floor(t), t, x, [('part', 0, 0, x, t)], None)); continue
        m = re.match(r'request (\d+) of ([\d,]+) at (.*)$', w)
        if m: t = when(c, m[3]); cur = []; todo.append((t, t, num(m[2]), cur, int(m[1]))); continue
        m = re.match(r'(final )?part (\d+) of ([\d,]+) at (.*)$', w)
        if m: cur.append(('part', int(m[2]), 0 if m[1] else 1, num(m[3]), when(c, m[4]))); continue
        m = re.match(r'reversal of ([\d,]+) at (.*)$', w)
        if m: cur.append(('rev', 0, 0, num(m[1]), when(c, m[2]))); continue
        raise SystemExit('cannot read purchase ' + w)
    todo.sort(key=lambda e: e[0])
    for n, (rt, _, x, recs, given) in enumerate(todo):
        assert given in (None, n), (given, n)
        put(rt, 3, auth_decide(p, a, n, rt, x), ('decide', n)); put(rt, 3, auth_record(p, a, n, rt, x))
        for kind, no, more, y, t in recs: put(t, 4, part(p, a, n, t, y, no, more) if kind == 'part' else reversal(p, a, n, t, y))
    if c.pay != 'none':
        for i, w in enumerate(c.pay.split('; ')):
            m = re.match(r'([\d,]+) at (.*?)(?: as number (\d+))?$', w); t = when(c, m[2])
            put(t, 4, payment(p, a, int(m[3]) if m[3] else i, t, num(m[1])))
    return ev
def play(c, ev, every=False, extra=()):
    ev = sorted(ev, key=lambda e: e[:3]); m = Model(c.R, c.p); ck = Checker(); bad = set(); at = {}
    for t, r, _, b, w in ev:
        o = m.apply(b)
        assert o in ('accepted', 'tick', 'checkpoint'), o
        if o == 'tick': at[t] = bytes(m.table)
        if o == 'checkpoint':
            bad |= ck.check(m)
            if every or t in c.stops: m = resume(m)
    m.at = at; m.viol = bad; return m
def view(m, t):
    v = Model(m.R, m.p); v.table = bytearray(m.at[t]); return v
class Tally:
    n = 0; bad = []
T = Tally()
def eq(where, got, want):
    T.n += 1
    if got != want: T.bad.append((where, 'text', want, 'model', got))
def table_rows(name, c, m, body, a=0):
    for h, rows in tables(body):
        if h[0] != 'Statement' or h[1] != 'purchases': continue
        eq((name, 'statements'), m.ledger(a).cycles_closed, len(rows)); prev = 0
        for r in rows:
            k, cl, _, cut = re.match(r'S(\d) \(closes (\d+ \w{3})(, cut (\d+ \w{3}))?\)$', r[0]).groups(); k = int(k); s = m.statement(a, k)
            eq((name, k, 'closing_day'), s.closing_day, day(c, cl)); eq((name, k, 'cut_day'), s.cut_day, day(c, cut) if cut else day(c, cl) + 1)
            eq((name, k, 'status'), (s.status, s.cycle_index, s.previous_balance), (1, k, prev))
            for f, x in zip(h[1:], r[1:], strict=True):
                if f == 'interest': got = interest(s.interest_sum, m.auth(a).rate)
                else: got = getattr(s, f)
                if f == 'due_day': d, z = re.match(r'([\d,]+) \((.*)\)', x).groups(); eq((name, k, 'due date'), got, day(c, z)); x = d
                eq((name, k, f), got, num(x))
            prev = num(r[h.index('new_balance')])
def ledgers(name, c, m, body, a=0):
    for t, what, rest in re.findall(r'^After the TICK at (\d+ \w{3} [\d:]+), (LEDGER|approval \d+): (.*)\.$', body, re.M):
        v = view(m, when(c, t)); s = v.ledger(a) if what == 'LEDGER' else v.approval(a, int(what.split()[1]))
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((name, t, f), getattr(s, f), num(x))
def text_of(m, a, c):
    s = m.statement(a, c); r = m.auth(a).rate; y = year(s.closing_day)
    ytd = sum(interest(m.statement(a, j).interest_sum, r) for j in range(c + 1) if year(m.statement(a, j).closing_day) == y)
    fee = sum(m.statement(a, j).late_fee for j in range(c + 1) if year(m.statement(a, j).closing_day) == y)
    say = 'neither' if s.new_balance <= 0 or r == 0 else 'no date' if s.flags & 2 else iso(s.due_day)
    return dict(apr='%d.%02d%%' % divmod(r, 100), balance=s.interest_sum, period=interest(s.interest_sum, r), ytd=ytd, fee=fee, say=say)
def main():
    f = [x for x in sys.argv[1:] if not x.startswith('-')]; text = open(f[0] if f else FILE).read(); runs = {}
    ex = re.findall(r'^## (E\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
    for name, title, body in ex:
        run = re.search(r'^Run: (.*)$', body, re.M); n0 = T.n
        if run:
            c = parse(run[1]); ev = events(c); m = play(c, ev); runs[name] = (c, m, ev)
            table_rows(name, c, m, body); ledgers(name, c, m, body); eq((name, 'invariants'), m.viol, set())
            z = play(c, ev, every=True); eq((name, 'restart'), (bytes(z.table), z.at, z.egress), (bytes(m.table), m.at, m.egress))
            if '-q' not in sys.argv: print(name, T.n - n0, 'values')
    p = runs['E1'][0].p
    # E39, E40, E41
    body = {n: b for n, _, b in ex}
    for r in list(tables(body['E39']))[0][1]:
        R = int(r[0][-1]); m = Model(R, p); t = p.START_DAY * DAY_NS - H; o = m.apply(account_open8(p, 1, t, 50000, 1, num(r[1]), () if r[2] == '—' else (int(r[2]),)))
        if r[3].startswith('accepted'): eq(('E39', r), (o, m.auth(1).rate), ('accepted', num(re.search(r'`? (\d[\d,]*)$', r[3])[1])))
        else: eq(('E39', r), (o, any(m.table), m.dead[0][45]), (('dead', 11), False, 0))
    m = Model(8, p); t = p.START_DAY * DAY_NS - H
    m.apply(account_open8(p, 1, t, 50000, 1, 2499)); eq('E40', m.apply(account_open8(p, 1, t, 90000, 7, 1)), 'accepted')
    s = m.auth(1); eq('E40', (s.credit_limit, s.cycle_day, s.rate), (50000, 1, 2499)); eq('E40', m.apply(account_open8(p, 1, t, 50000, 1, 10001)), ('dead', 11))
    hexes = re.findall(r'^([0-9a-f]{32})', body['E41'], re.M); b = bytes.fromhex(''.join(hexes) + '00' * 32)
    eq('E41', len(b), 128); eq('E41', crc(b), 0xFC5E43C7); eq('E41', b[40:44], (0xFC5E43C7).to_bytes(4, 'little'))
    mine = bytearray(account_open8(p, 0, 1_830_294_000_000_000_000, 50000, 1, 2499)); mine[0] = 1; seal(mine); eq('E41', bytes(mine), b)
    # E42: account 1 too
    c, m, ev = runs['E1']; m2 = play(c, ev + [(t, r, 10 ** 6 + i, b, w) for t, r, i, b, w in events(c, 1, 1999)])
    for a, want in ((0, (930000, 930, 30930, 2500, 3)), (1, (930000, 509, 30509, 2500, 3))):
        s = m2.statement(a, 1); eq(('E42', a), (s.interest_sum, interest(s.interest_sum, m2.auth(a).rate), s.new_balance, s.minimum_due, s.flags), want)
    # E43
    c, _, _ = runs['E1']; c.limit = 31000; ev = events(c); t3 = when(c, '3 Feb 10:30')
    ev += [(t3, 5, 10 ** 6 + i, b, None) for i, b in enumerate((auth_decide(c.p, 0, 1, t3, 71), auth_decide(c.p, 0, 2, t3, 70)))]
    m = play(c, ev); c.limit = 1_000_000
    eq('E43', view(m, when(c, '1 Feb 23:00')).auth(0).open_to_buy, 1000); eq('E43', view(m, when(c, '2 Feb 00:00')).auth(0).open_to_buy, 70)
    eq('E43', [m.approval(0, 1).response, m.approval(0, 2).response], [2, 1])
    # E44
    c, m8, ev = runs['E19']; c7 = Ctx(); c7.__dict__.update(c.__dict__); c7.R = 7; m7 = play(c7, events(c7)); s = m7.statement(0, 1)
    eq('E44', (s.new_balance, s.minimum_due, s.flags, any(s.raw()[56:])), (30000, 2500, 1, False)); s = m8.statement(0, 1); eq('E44', (s.new_balance, s.minimum_due, s.flags, s.interest_sum), (30000, 2500, 3, 930000))
    def strip(tb, p):
        tb = bytearray(tb)
        for a in range(p.A):
            i = 64 * p.ledger(a); tb[i + 40:i + 48] = bytes(8); tb[i + 57] = 0
            for k in range(p.C): i = 64 * p.statement(a, k); tb[i + 56:i + 64] = bytes(8); tb[i + 41] &= 1
        return bytes(tb)
    eq('E44', [strip(m8.at[t], c.p) for t in m8.at], [m7.at[t] for t in m7.at]); eq('E44', (m8.egress, m8.dead), (m7.egress, m7.dead))
    # E45, E46
    for r in list(tables(body['E45']))[0][1]: q, rt, i, rem = map(num, r); eq(('E45', q), (interest(q, rt), q * rt - i * 3_650_000), (i, rem))
    for r in list(tables(body['E46']))[0][1]: eq(('E46', r[0]), minimum_due(num(r[0]), num(r[1]), num(r[2])), num(r[3]))
    # E25, E47, E51, E67 as text
    x = [text_of(runs['E25'][1], 0, k) for k in range(4)]; eq('E25 ytd', [y['ytd'] for y in x], [0, 950, 1979, 1218]); eq('E25 fees', [y['fee'] for y in x], [0, 2500, 6284, 4100])
    eq('E47', x[2], dict(apr='36.50%', balance=1029988, period=1029, ytd=1979, fee=6284, say='no date')); eq('E47', (x[3]['period'], x[3]['ytd']), (1218, 1218))
    eq('E67', [text_of(runs['E67'][1], 0, k)['ytd'] for k in range(4)], [0, 930, 1858, 988])
    for r in list(tables(body['E51']))[0][1]:
        k, e = re.match(r'S(\d) of (E\d+)', r[0]).groups(); m = runs[e][1]; s = m.statement(0, int(k)); y = text_of(m, 0, int(k))
        eq(('E51', r[0]), (s.flags, s.new_balance, m.auth(0).rate), (num(r[1]), num(r[2]), num(r[3]))); eq(('E51', r[0]), y['say'] in r[4].replace('no date;', 'no date'), True)
    # E52
    c, m, ev = runs['E48']; t = when(c, '2 Feb 00:00')
    for wrong in (0, 1):
        for given in (0, 1):
            v = Model(8, c.p); upto = sorted(ev, key=lambda e: e[:3]); 
            for e in upto:
                v.apply(e[3])
                if e[0] == t and e[1] == 1: break
            if wrong:
                s = v.statement(0, 1); s.interest_sum = 926000; s.new_balance += 1; v.ledger(0).posted_balance += 1; v.auth(0).open_to_buy -= 1; eq('E52 slot', c.p.statement(0, 1), 6)
            k = Checker(); k.no_ingress = not given; eq(('E52', wrong, given), k.check(v), {('VI5', 0, 1)} if wrong and given else set())
    # E53's wrong table
    c, m, ev = runs['E53']; v26, v27 = (view(m, when(c, x)) for x in ('26 Jan 00:00', '27 Jan 00:00')); v27.ledger(0).grace = 0; k = Checker(); k.no_ingress = True
    k.check(v26); eq('E53', {x[0] for x in k.check(v27) if x[0].startswith('VI')}, {'VI6'})
    print(len(ex), 'examples', T.n, 'values', len(T.bad), 'differences'); [print('  ', b) for b in T.bad[:40]]
if __name__ == '__main__': main()
