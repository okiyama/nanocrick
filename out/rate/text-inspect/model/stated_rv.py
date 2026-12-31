#!/usr/bin/env python3
"""Works T1 to T38 of second-rate-examples.md with my model.  stated_rv.py [FILE] [-q] [--mutate NAME]"""
import sys, re, struct, collections
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
FILE = '/home/julian/Projects/nanocrick-rate-text/docs/intent/gym/card-year/rules/second-rate-examples.md'
SEC = 10 ** 9; MON = dict(Jan=1, Feb=2, Mar=3, Apr=4, May=5, Jun=6, Jul=7, Aug=8, Sep=9, Oct=10, Nov=11, Dec=12)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
BASE = [2028, 1]
def when(s):
    m = re.match(r'(\d+) (\w{3})(?: (\d\d):(\d\d)(?::(\d\d))?)?$', s.strip()); d, mo, h, mi, se = m.groups()
    y = 2027 if BASE[1] == 1 and mo == 'Dec' and int(d) == 31 else BASE[0] + (MON[mo] < BASE[1])
    return (epoch_day(y, MON[mo], int(d)) * 86400 + int(h or 0) * 3600 + int(mi or 0) * 60 + int(se or 0)) * SEC
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip() for c in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
def parse_offer(s, p, a=0):
    m = re.match(r'(promotional at ([\d,]+)|deferred)(?:, least ([\d,]+), window (\d+), further (\d+), at|,) (.*)$', s.strip())
    kind = 1 if m[1].startswith('prom') else 2; t = when(m[6])
    return t, rate_offer(p, a, t, num(m[3]) if m[3] else 10000, kind, int(m[4] or 1), num(m[2]) if m[2] else 0, int(m[5] or 6))
def purchases(s, p):
    out = []
    for n, item in enumerate(s.split(';')):
        item = item.strip().rstrip('.')
        noapp = 'without an approval' in item; item = item.replace(' without an approval', '')
        if noapp:
            m = re.match(r'([\d,]+) cleared (\d.*)$', item); first = [(num(m[1]), None)]
            parts = []; rest = m[1] + ' at ' + m[2]
            for x in re.split(r' and ', rest): y, t = x.split(' at '); parts.append((num(y), when(t)))
        else:
            segs = item.split(', '); y, t = segs[0].split(' at '); x0, t0 = num(y), when(t); parts = [(x0, t0)]
            out += [(t0, auth_decide(p, 0, n, t0, x0)), (t0, auth_record(p, 0, n, t0, x0))]
            for g in segs[1:]:
                if g.startswith('reversed '): y, t = g[9:].split(' at '); out.append((when(t), reversal(p, 0, n, when(t), num(y))))
                elif ' at ' in g: parts = [(num(z.split(' at ')[0]), when(z.split(' at ')[1])) for z in g.replace('cleared ', '').split(' and ')]
                else: parts = [(x0, when(g.replace('cleared ', '')))]
        for k, (y, t) in enumerate(parts): out.append((t, part(p, 0, n, t, y, k, int(k < len(parts) - 1))))
    return out
def start(run):
    g = re.search(r'`START_DAY = ([\d,]+)`', run); sd = num(g[1]) if g else 21184; BASE[:] = civil(sd)[:2]; return sd
def setup(run, body):
    sd = start(run); days = num(re.search(r'`DAYS = ([\d,]+)`', run)[1]); N = re.search(r'`N = (\d+)`', run); fee = re.search(r'late fees ([\d,]+) and ([\d,]+)', run)
    p = Params(2, sd, days, int(N[1]) if N else 4, 4, 77, num(fee[1]) if fee else 0, num(fee[2]) if fee else 0, 7, 1); C = re.search(r'`C = (\d+)`', run)
    assert int(C[1]) == p.C, run
    ev = [(p.START_DAY * DAY_NS - 3600 * SEC, 0, account_open(p, 0, p.START_DAY * DAY_NS - 3600 * SEC, 1_000_000, 1, rate=num(re.search(r'rate ([\d,]+),', run)[1])))]
    g = re.search(r'No TICK after (.*?) and before (.*?)(, and one then)?\.', run + ' ' + body); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    ts = {p.START_DAY * DAY_NS + i * DAY_NS for i in range(days + 1)}
    ticks = {t for t in ts if not lo < t < hi} | ({hi} if g else set())
    for t in sorted(ticks): ev.append((t, 0, tick(t)))
    for t in sorted(ts): ev.append((t, 1, checkpoint(t, (t // DAY_NS) - p.START_DAY + 1)))
    q = re.search(r'Offer: (.*?\d\d:\d\d)\. Purchases', run)
    if q: t, b = parse_offer(q[1], p); ev.append((t, 2, b))
    for t, b in purchases(re.search(r'Purchases: (.*?)\.(?= |$)', run)[1], p): ev.append((t, 2, b))
    pay = re.search(r'Payments: (.*?)\.(?= |$)', run)[1]
    if pay != 'none':
        for i, x in enumerate(pay.split(', ')) if ' as number ' not in pay else enumerate(re.split(r', (?=[\d,]+ at)', pay)):
            y, t = x.split(' at '); no = i
            if ' as number ' in t: t, no = t.split(' as number ')
            ev.append((when(t), 2, payment(p, 0, int(no), when(t), num(y))))
    ev.sort(key=lambda e: e[:2]); return p, [e[2] for e in ev]
def pays_fix(run): return re.sub(r'Payments: (.*?)\.(?= |$)', lambda m: 'Payments: ' + ', '.join(re.split(r', (?=[\d,]+ at )', m[1])) + '.', run)
def run_all(p, recs, every=False, stops=(), R=RV, mutate=(), check=None):
    m = Model(R, p, mutate); at = {}; n = 0; ep = 0
    for r in recs:
        o = m.apply(r); assert not isinstance(o, tuple), o
        if r[22] == TICK: at[struct.unpack_from('<Q', r, 8)[0]] = bytes(m.table)
        if o == 'checkpoint':
            if check: check(m)
            if every or struct.unpack_from('<Q', r, 8)[0] in stops: m = resume(m)
    return m, at
def examples(text): return re.findall(r'^## (T\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def compare(name, body, mutate=(), every=False, check=None):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; p, recs = setup(run, body); bad = []; n = 0
    if name == 'T7': pass
    stops = [when(x) for g in re.findall(r'The process ends after the CHECKPOINTs of (.*?)\.', run) for x in g.split(' and ')]
    m, at = run_all(p, recs, every, stops, mutate=mutate, check=check)
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'mine', got))
    written = set(); s = m.auth(0)
    for h, rows in tables(body):
        for r in rows:
            g = re.match(r'([SO])(\d+) \((\d+ \w+)(?:, cut (\d+ \w+))?\)$', r[0]); c = int(g[2]); day = when(g[3]) // DAY_NS; t, o = m.statement(0, c), m.offer_statement(0, c)
            eq((r[0], 'closing'), t.closing_day, day); g[1] == 'O' or eq((r[0], 'cut'), t.cut_day, when(g[4]) // DAY_NS if g[4] else day + 1)
            d = t.cut_day + 21
            while dom(d) != 24: d += 1
            eq((r[0], 'due'), t.due_day, d); eq((r[0], 'status'), (t.status, o.status if g[1] == 'O' else 1), (1, 1)); written |= {c} if g[1] == 'O' else set()
            of = m.offer(0)
            for f, x in zip(h[1:], r[1:], strict=True):
                f = f.strip('`')
                if f == '*interest*': got = t.interest_sum * s.rate // 3650000
                elif f == '*offer interest*': got = o.offer_interest_sum * of.rate // 3650000
                elif f == '*accrued interest charged*':
                    prev = m.offer_statement(0, c - 1).offer_balance if c else 0
                    got = o.accrued_sum * s.rate // 3650000 if of.offer_kind == 2 and t.closing_day == of.end_day and prev + o.offer_purchases > o.offer_paid else 0
                else: got = getattr(t if g[1] == 'S' else o, f)
                eq((r[0], f), got, num(x))
    if written: eq('status of the rows left out', {c for c in range(p.C) if m.offer_statement(0, c).status} - {0}, written)
    v = Model(RV, p)
    for t, what, rest in re.findall(r'^After the TICK at (.*?), (OFFER|LEDGER|approval \d+): (.*)\.$', body, re.M):
        v.table = bytearray(at[when(t)]); q = v.offer(0) if what == 'OFFER' else v.ledger(0) if what == 'LEDGER' else v.approval(0, int(what.split()[1]))
        for f, x in re.findall(r'`(\w+)` ([−\d,]*\d)', rest): eq((t, f), getattr(q, f), num(x))
    eq('recon', m.world.recon_breaks, 0)
    return n, bad, m, at
def t30(body, mutate=()):
    m = Model(RV, Params(1, 21184, 31, 1, 1, 1, 0, 0, 7, 1), mutate); bad = []; n = 0
    for h, rows in tables(body):
        for r in rows:
            n += 1; got = m.divide(num(r[1]), num(r[2]), num(r[3]), num(r[4]), r[0] == 'last two')
            if got != (num(r[5]), num(r[6])): bad.append(('T30', r, got))
    return n, bad
def t31(body):
    bad = []; n = 0
    for h, rows in tables(body):
        for r in rows:
            p = Params(2, 21184, 60, 4, 4, 77, 0, 0, 7, 1); t0 = when(r[0]); ev = [(t0, 2, account_open(p, 0, t0, 1000000, int(r[1]), rate=3650))]
            for x in r[2].split('; '): t, b = parse_offer(x, p); ev.append((t, 2, b))
            for i in range(61): t = (p.START_DAY + i) * DAY_NS; ev += [(t, 0, tick(t))]
            m, _ = run_all(p, [e[2] for e in sorted(ev, key=lambda e: e[:2])]); o = m.offer(0)
            for f, x in zip(('state', 'offer_kind', 'first_day', 'last_day', 'end_day'), r[3:]):
                n += 1; w = when(x) // DAY_NS if ' ' in x else int(x)
                if getattr(o, f) != w: bad.append(('T31', r, f, getattr(o, f), w))
    return n, bad
def t32(body):
    bad = []; n = 0; p1 = Params(2, 21184, 32, 4, 4, 77, 0, 0, 7, 1); assert (p1.slot_count, p1.offer(0), p1.offer(1), p1.offer_statement(0, 0)) == (23, 17, 18, 19)
    for h, rows in tables(body):
        for ch, res in rows:
            f = dict(domain_id=17, account_slot=1, offer_kind=1, window_cycles=1, rate=730, further_cycles=6, primary_value=10000, secondary_value=0, byte=None, timestamp_ns=p1.START_DAY * DAY_NS + 9 * 3600 * SEC); R, O, flags = RV, 1, 1
            c = ch.replace('`', '')
            for x in c.split(', ') if c != 'none' and 'CRC' not in c else ():
                if c == 'primary_value 99,999,999' or c == 'primary_value 100,000,000' or c.startswith('rate 1'): x = c
                g = re.match(r'(\w+) = (\d+)$', x)
                if g: 
                    if g[1] == 'R': R, O = int(g[2]), None
                    else: O = int(g[2])
                else: k, v = x.split(' ', 1); f[k] = p1.START_DAY * DAY_NS if v == 'START_NS' else (p1.START_DAY + 32) * DAY_NS if v == 'END_NS' else num(v)
                if x == c: break
            if 'no CRC' in c: flags = 0
            tail = bytearray(55)
            if f['byte']: tail[f['byte'] - 73] = 1
            p = Params(2, 21184, 32, 4, 4, 77, 0, 0, 7, O); b = pack(1, f['timestamp_ns'], f['domain_id'], 16, 1, 0xA0, f['primary_value'], struct.pack('<IBBHB', f['account_slot'], f['offer_kind'], f['window_cycles'], f['rate'], f['further_cycles']) + tail, sec=f['secondary_value'], flags=flags)
            m = Model(R, p); o = m.apply(b); n += 1; got = 'accepted' if o == 'accepted' else f'`dlq_reason` {o[1]}, `dlq_op_index` {m.dead[-1][45]}'
            if got != res: bad.append(('T32', ch, got, res))
    return n, bad
def show(m, c):
    """second-rate-design 8, OFFER-084 to 091, INTEREST-056 to 063, from the slots, in the order of T33's columns."""
    s, t, o, w = m.auth(0), m.statement(0, c), m.offer(0), m.offer_statement(0, c); D = lambda q, r: q * r // 3650000; y = lambda j: civil(m.statement(0, j).closing_day)[0]
    def i3(j):
        x = m.offer_statement(0, j)
        if not (x.status and o.offer_kind == 2 and m.statement(0, j).closing_day == o.end_day): return 0
        return D(x.accrued_sum, s.rate) if (m.offer_statement(0, j - 1).offer_balance if j else 0) + x.offer_purchases - x.offer_paid > 0 else 0
    ytd = sum(D(m.statement(0, j).interest_sum, s.rate) + D(m.offer_statement(0, j).offer_interest_sum, o.rate) + i3(j) for j in range(c + 1) if y(j) == y(c))
    iso = lambda d: '%04d-%02d-%02d' % civil(d); S = max(0, t.new_balance - w.offer_balance); f = lambda x: f'{x:,}'
    near = w.status and o.offer_kind == 2 and t.closing_day < o.end_day <= m._closing_after(0, t.closing_day, 2)
    if S <= 0 or s.rate == 0: date, amt = '—', '—'
    elif t.flags & 2: date, amt = 'none', '—'
    else: date, amt = iso(t.due_day), f(S + w.offer_balance if near else S + min(t.minimum_due, w.offer_balance))
    r = [f'{s.rate // 100}.{s.rate % 100:02}%', f(t.interest_sum), f(D(t.interest_sum, s.rate)), f(ytd), date, amt]
    if not w.status: return r + ['—'] * 9
    P = o.offer_kind == 1; ends = t.closing_day == o.end_day
    r += ['promotional' if P else 'deferred', f'{o.rate // 100}.{o.rate % 100:02}%' if P else '—', f(w.offer_balance), f(w.offer_purchases), f(w.offer_paid)]
    r += [f(w.offer_interest_sum) if P else f(0 if ends else D(w.accrued_sum, s.rate)), f(D(w.offer_interest_sum, o.rate)) if P else f(i3(c))]
    if P: r.append(iso(t.due_day) if w.offer_balance > 0 and o.rate > 0 and not w.flags & 1 else '—')
    else: r.append('yes' if near and w.offer_balance > 0 else 'no')
    return r + [iso(o.end_day)]
def everything(text, mutate=(), quiet=True, every=False, check=None):
    ex = {n: b for n, _, b in examples(text)}; tot = 0; bad = []; ms = {}; BASE[:] = [2028, 1]
    for name, body in sorted(ex.items(), key=lambda x: x[0] in ('T33',)):
        k = int(name[1:])
        if k <= 29 or k >= 35: n, b, m, at = compare(name, body, mutate, every, check); ms[name] = m; BASE[:] = [2028, 1]
        elif k == 30: n, b = t30(body, mutate)
        elif k == 31: n, b = t31(body)
        elif k == 32: n, b = t32(body)
        elif k == 33:
            n, b = 0, []
            for h, rows in tables(body):
                for r in rows:
                    c, t = re.match(r'S(\d+) of (T\d+)', r[0]).groups()
                    for hh, x, g in zip(h[1:], r[1:], show(ms[t], int(c)), strict=True): n += 1; x == g or b.append(('T33', r[0], hh, x, g))
        else:
            hx = [re.sub(r'\s+\d+\.\..*', '', l) for l in re.search(r'```\n(.*?)```', body, re.S)[1].splitlines()]; raw = bytes.fromhex(''.join(hx)) + bytes(32)
            p = Params(2, 21184, 32, 4, 4, 77, 0, 0, 7, 1); mine = rate_offer(p, 0, 1830330000 * SEC, 10000, 1, 1, 730, 6, seq=1); n = 2; b = [] if raw == mine and crc(raw) == int(re.search(r'record_crc32 = 0x(\w+)', body)[1], 16) else [('T34', raw.hex(), mine.hex())]
        tot += n; bad += b
        if not quiet: print(name, n, 'values', 'OK' if not b else b[:6])
    return tot, bad, ms
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; text = open(f[0] if f else FILE).read()
    tot, bad, _ = everything(text, quiet='-q' in sys.argv); print(tot, 'values,', len(bad), 'differences'); [print(' ', b) for b in bad[:30]]
    tot, bad, _ = everything(text, every=True); print('with a restart at every barrier:', len(bad), 'differences')
