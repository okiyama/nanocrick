#!/usr/bin/env python3
"""Works P1..P62 of payments-examples.md with my model and compares every value the file states.   stated_v15.py [-q] [--wrong NAME ...]
Own reader of the page; nothing of the author is imported.  Each stream runs plain, and again with a restart from the table at every barrier."""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import interest, iso
from cardrules.pay import *
FILE = '/home/julian/Projects/nanocrick-pay-text/docs/intent/gym/card-year/rules/payments-examples.md'
H = 3600 * 10 ** 9; NS = 10 ** 9
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def eday(p, s):
    d, mo, y = re.match(r'(\d+) (\w{3})(?: (\d{4}))?$', s.strip()).groups()
    if y: return epoch_day(int(y), MON[mo], int(d))
    y0 = 2028; e = epoch_day(y0, MON[mo], int(d))
    return e if e >= p.START_DAY - 1 else epoch_day(y0 + 1, MON[mo], int(d))
def when(p, s):
    m = re.match(r'(\d+ \w{3}(?: \d{4})?) (\d\d):(\d\d)(?::(\d\d))?$', s.strip()); assert m, s
    return (eday(p, m[1]) * 86400 + int(m[2]) * 3600 + int(m[3]) * 60 + int(m[4] or 0)) * NS
T = r'\d+ \w{3}(?: \d{4})? \d\d:\d\d(?::\d\d)?'
def opening(p, a, ts, limit, cyc, rate):
    b = bytearray(account_open(p, a, ts, limit, cyc)); b[66:68] = rate.to_bytes(2, 'little'); seal(b); return bytes(b)
def build(body):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    f = (3000, 4100) if 'late fees 3,000 and 4,100' in run else (0, 0)
    p = Params15(2, g('START_DAY', 21184), g('DAYS', None), 4, 4, 77, f[0], f[1], 7); c = g('C', None) or int(re.search(r'`C = (\d+)`', run)[1]); assert p.C == c
    r = re.search(r'rate ([\d,]+)', run.split('Purchases')[0]); rate = num(r[1]) if r else 3650
    r = re.search(r'limit ([\d,]+)', run.split('Purchases')[0]); limit = num(r[1]) if r else 1_000_000
    r = re.search(r'cycle day (\d+)', run); cyc = int(r[1]) if r else 1
    ticks = [d * DAY_NS for d in range(p.START_DAY, p.START_DAY + p.DAYS + 1)]
    r = re.search(rf'No TICK after ({T}) and before ({T})', run)
    if r: lo, hi = when(p, r[1]), when(p, r[2]); ticks = [t for t in ticks if not lo < t < hi]
    r = re.search(rf'The TICK of ({T}) comes at ({T})', run)
    if r: ticks[ticks.index(when(p, r[1]))] = when(p, r[2])
    r = re.search(rf'The process ends after the CHECKPOINTs of ({T}) and ({T})', run); stops = {when(p, r[1]), when(p, r[2])} if r else set()
    ev = []; add = lambda t, rank, b: ev.append((t, rank, len(ev), b))
    for i, t in enumerate(ticks): add(t, 0, tick(t)); add(t, 1, checkpoint(t, i + 1))
    r = re.search(rf'(?:^|, )opened ({T})', run)
    for a in (0, 1): t = when(p, r[1]) if r and a == 0 else p.START_DAY * DAY_NS - H; add(t, 2, opening(p, a, t, limit, cyc, rate))
    n = 0
    for w in re.search(r'Purchases: (.*?)\.(?: |$)', run)[1].split('; '):
        r = re.match(rf'(request )?([\d,]+) at ({T})$', w); assert r, w; t = when(p, r[3]); x = num(r[2])
        add(t, 2, auth_decide(p, 0, n, t, x)); add(t, 2, auth_record(p, 0, n, t, x))
        if not r[1]: add(t, 2, part(p, 0, n, t, x))
        n += 1
    for w in re.search(r'Payments: (.*?)\.(?: |$)', run)[1].split('; '):
        if w == 'none': continue
        r = re.match(rf'(\d+) of ([\d,]+) from number (\d+) at ({T})$', w)
        if r:
            for j in range(int(r[1])): t = when(p, r[4]); add(t, 2, payment(p, 0, int(r[3]) + j, t, num(r[2])))
            continue
        r = re.match(rf'([\d,]+): ([\d,]+) at ({T})(.*)$', w); assert r, w; m, x, t = num(r[1]), num(r[2]), when(p, r[3]); at = t; rest = r[4]
        q = re.search(rf', arrives ({T})', rest)
        if q: at = when(p, q[1])
        add(at, 2, payment(p, 0, m, t, x))
        for u in re.findall(rf', again ({T})', rest): add(when(p, u), 2, payment(p, 0, m, t, x))
        for u in re.findall(rf', back ({T})', rest): add(when(p, u), 2, giveback(p, 0, m, when(p, u), x, t))
        assert not re.sub(rf', (?:arrives|again|back) {T}', '', rest), rest
    for a, m, x, s, t in re.findall(rf'Return (to account 1 )?of ([\d,]+): ([\d,]+) of ({T}), at ({T})', run):
        t = when(p, t); add(t, 2, giveback(p, 1 if a else 0, num(m), t, num(x), when(p, s)))
    ev.sort(key=lambda e: e[:3]); return p, ev, stops
def rows(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([x.strip().strip('`*') for x in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
def work(body, wrong=(), every=False):
    p, ev, stops = build(body); snaps = {}; m = Model15(p, wrong); ck = Checker();
    for t, rank, _, b in ev:
        o = m.apply(b); assert o in ('accepted', 'tick', 'checkpoint'), o
        if rank == 1:
            snaps[t] = bytes(m.table)
            if every or t in stops: m = resume15(m)
    return p, m, snaps
def compare(body, p, m, snaps):
    bad = []; n = 0; v = Model15(p); v.table = bytearray(m.table)
    def chk(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((what, got, want))
    seen = set(); st_table = False
    for head, rs in rows(body):
        if not head[0] == 'Statement': continue
        st_table = True
        for r in rs:
            q = re.match(r'S(\d+) \((\d+ \w{3}(?: \d{4})?)(?:, cut (\d+ \w{3}))?\)$', r[0]); assert q, r[0]; c = int(q[1]); seen.add(c); s = m.statement(0, c); chk((c, 'status'), s.status, 1)
            chk((c, 'closing'), s.closing_day, eday(p, q[2])); chk((c, 'cut'), s.cut_day, eday(p, q[3]) if q[3] else s.closing_day + 1)
            for h, x in zip(head[1:], r[1:]): chk((c, h), interest(s.interest_sum, m.auth(0).rate) if h == 'interest' else getattr(s, h), num(x))
    if st_table:
        for c in range(m.ledger(0).cycles_closed):
            s = m.statement(0, c)
            if c not in seen: chk((c, 'no row'), (s.purchases, s.payments, s.late_fee, s.interest_sum, s.new_balance, s.minimum_due, s.flags), (0,) * 7)
    for t, what in re.findall(rf'^After the TICK at ({T}), (.*?)\.$', body, re.M):
        v.table = bytearray(snaps[when(p, t)] if when(p, t) in snaps else b''); where, vals = what.split(': ', 1); a = 0
        if where.startswith('account 1 '): a = 1; where = where[10:]
        s = v.ledger(a) if where == 'LEDGER' else v.auth(a) if where == 'AUTH' else v.pay(a, int(where.split()[1])) if where.startswith('payment') else v.approval(a, int(where.split()[1]))
        got = re.findall(r'`(\w+)` ([−\d,]*\d)', vals); assert len(got) == vals.count('`') // 2, vals
        for f, x in got: chk((t, where, f), getattr(s, f), num(x))
    r = re.search(r'Charged in all: interest ([\d,]+), late fees ([\d,]+)', body)
    if r:
        S = [m.statement(0, c) for c in range(m.ledger(0).cycles_closed)]
        chk('interest in all', sum(interest(s.interest_sum, m.auth(0).rate) for s in S) + sum(m.pay(0, i).interest_added for i in range(p.PLACES)), num(r[1])); chk('fees in all', sum(s.late_fee for s in S), num(r[2]))
    return n, bad
def sections():
    t = open(FILE).read(); s = re.split(r'^## (P\d+): .*$', t, flags=re.M)[1:]; return dict(zip(s[::2], s[1::2]))
def records():
    """P44, P45."""
    p = Params15(2, 21184, 32, 4, 4, 77, 0, 0, 7); S = sections(); n = 0; bad = []
    hexes = [bytes.fromhex(''.join(x.split())) for x in re.findall(r'```\n(.*?)```', S['P44'], re.S)]
    t = when(p, '10 Jan 12:00'); u = when(p, '12 Jan 12:00'); mine = [payment(p, 0, 3, t, 2500, 7), giveback(p, 0, 3, u, 2500, t, 8)]
    for a, b in zip(hexes, mine): n += 1; a == b or bad.append('P44')
    for head, rs in rows(S['P45']):
        for kind, how in rs:
            b = bytearray(mine[kind == 'RETURN']); q = re.match(r'(\w+)`? (?:is )?([\d,]+)', how); f, x = q[1], num(q[2])
            if f == 'byte': b[x] = 1
            else: o, k = dict(domain_id=(16, 4), account_slot=(64, 4), payment_number=(68, 2), primary_value=(24, 8), secondary_value=(32, 8))[f]; b[o:o + k] = x.to_bytes(k, 'little')
            seal(b); m = Model15(p); o = m.apply(bytes(b)); n += 1
            if o != ('dead', 11) or m.dead[0][45] or any(m.table): bad.append((kind, how, o))
    b = bytearray(mine[1]); b[72] ^= 1; seal(b); m = Model15(p); m.apply(mine[0]); o = m.apply(bytes(b)); n += 1
    if o != 'accepted' or m.pay(0, 3).returns_refused != 1: bad.append('other time')
    return n, bad
if __name__ == '__main__':
    wrong = sys.argv[sys.argv.index('--wrong') + 1:] if '--wrong' in sys.argv else (); total = 0; fails = 0
    for k, body in sections().items():
        if k in ('P44', 'P45'): continue
        p, m, snaps = work(body, wrong); n, bad = compare(body, p, m, snaps); total += n
        p, m2, s2 = work(body, wrong, True)
        if s2 != snaps: bad.append('restart')
        if bad: fails += 1; print(k, bad[:6])
    n, bad = records(); print('records', n, bad); print('examples', len(sections()), 'with a difference', fails, 'values', total + n)
