#!/usr/bin/env python3
"""Works J1..J68 of statement-examples.md with my model and compares every value stated.  stated_v22.py [FILE] [-q]"""
import sys, re, struct, functools
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules import v22
FILE = '/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/new/docs/intent/gym/card-year/rules/statement-examples.md'
H = 3600 * 10 ** 9; MON = {k: i + 1 for i, k in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def when(s, noon=True):
    m = re.match(r'(\d+) (\w{3})(?: (\d\d):(\d\d))?$', s.strip()); d, mo, h, mi = m.groups()
    return (epoch_day(2028, MON[mo], int(d)) * 86400 + (int(h) * 3600 + int(mi) * 60 if h else 43200 * noon)) * 10 ** 9
def fee_credit(p, a, j, t, reason, x=0, rd=0, ed=0, seq=0): return pack(seq, t, p.page(a, j), 22, 1, 0xA0, x, struct.pack('<IB3xII', 1 + a, reason, rd, ed))
def opening(p, a, t, limit, cyc, rate): return pack(0, t, p.auth(a), 1, 1, 0xA0, limit, bytes([cyc, 0]) + struct.pack('<H', rate))
AMT = (1 << 31) - 1
DM = lambda d: '%d %s' % (civil(d)[2], [k for k in MON][civil(d)[1] - 1])
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip().strip('`*') for c in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
def field(run, name, default):
    m = re.search(rf'{name} ([\d,]*\d)', run) or re.search(rf'`{name} = ([\d,]*\d)`', run); return num(m[1]) if m else default
def build(run, R=22, reorder=False):
    fees = re.search(r'late fees ([\d,]*\d) and ([\d,]*\d)', run); ceil = re.search(r'ceilings ([\d,]*\d) and ([\d,]*\d)', run)
    f1, f2 = map(num, fees.groups()) if fees else (3000, 4100); c1, c2 = map(num, ceil.groups()) if ceil else (3000, 4100)
    p = Params(2, 21184, field(run, 'DAYS', 100), 6, 1, 1, f1, f2, 7, c1, c2); t0 = p.START_DAY * DAY_NS
    ev = [(t0 - H, 2, 0, opening(p, 0, t0 - H, field(run, 'limit', 99_999_999), 1, field(run, 'rate', 0)))]
    gap = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(gap[1], 0), when(gap[2], 0)) if gap else (1, 0)
    for d in range(p.DAYS + 1):
        t = t0 + d * DAY_NS
        if lo < t < hi: continue
        ev += [(t, 0, 0, tick(t)), (t, 1, 0, checkpoint(t, d + 1))]
    for x in re.findall(r'A TICK more at (.*?)\.', run): t = when(x); ev.append((t, 0, 0, tick(t)))
    sect = lambda n: (re.search(rf'{n}: (.*?)\.(?= [A-Z]|$)', run) or [0, 'none'])[1]
    n = 0; k = 0; seq = 1
    for item in re.split(r'; ', sect('Purchases')):
        if item == 'none': continue
        m = re.match(r'(request for )?([\d,]*\d) on (\d+ \w{3}(?: \d\d:\d\d)?)(?:, cleared (in part )?as (.*))?$', item); x, t = num(m[2]), when(m[3]); seq += 3
        ev += [(t, 2, seq, auth_decide(p, 0, n, t, x, merchant=7, mcc=5411)), (t, 2, seq + 1, auth_record(p, 0, n, t, x, merchant=7, mcc=5411))]
        if not m[1]: ev.append((t, 2, seq + 2, part(p, 0, n, t, x, 0, 0, merchant=7, mcc=5411)))
        elif m[5]:
            ps = m[5].split(' and ')
            for q, y in enumerate(ps): v, u = y.split(' on '); ev.append((when(u), 2, seq + 2 + q, part(p, 0, n, when(u), num(v), q, int(q < len(ps) - 1 or bool(m[4])), merchant=7, mcc=5411)))
        n += 1
    for item in re.split(r'; ', sect('Payments')):
        if item == 'none': continue
        m = re.match(r'([\d,]*\d) on (\d+ \w{3}(?: \d\d:\d\d)?)(?: as number (\d+))?$', item); no = int(m[3]) if m[3] else k; k += 1; seq += 3
        ev.append((when(m[2]), 2, seq, payment(p, 0, no, when(m[2]), num(m[1]))))
    for item in re.split(r'; ', sect('Credits')):
        if item == 'none': continue
        m = re.match(r'(correction|waiver) for S(\d+)(?: with ([\d,]*\d) from (\d+ \w{3}) to (\d+ \w{3}))? on (\d+ \w{3}(?: \d\d:\d\d)?)$', item); seq += 3; dd = lambda s: when(s) // DAY_NS if s else 0
        ev.append((when(m[6]), 2, seq, fee_credit(p, 0, int(m[2]), when(m[6]), 1 if m[1] == 'waiver' else 2, num(m[3] or '0'), dd(m[4]), dd(m[5]))))
    ev.sort(key=lambda e: e[:3]); stops = []
    m = re.search(r'The process ends after the CHECKPOINTs of (.*)\.', run)
    if m: stops = [when(x, 0) for x in re.split(r', | and ', m[1])]
    return p, ev, stops
def play(p, ev, stops=(), R=22, cls=Model, every=False, mutate=()):
    m = cls(R, p, mutate); at = {}
    for t, k, _, r in ev:
        o = m.apply(r)
        if k == 2: assert o == 'accepted', (o, r.hex())
        if o == 'tick': at[t] = bytes(m.table)
        if o == 'checkpoint' and (every or t in stops): m = resume(m)
    return m, at
def check(name, body, cls=Model, **kw):
    n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; p, ev, stops = build(run); m, at = play(p, ev, stops, cls=cls, **kw); C = re.search(r'`C = (\d+)`', run); eq('C', p.C, int(C[1]))
    dash = lambda v, d: '—' if not v else f'{v:,}'
    J = m.judge(0); v = lambda s: num(s) if s != '—' else 0
    dn = lambda s: epoch_day(2028, MON[s.split()[1]], int(s.split()[0]))
    for h, rows in tables(body):
        if h[0] == 'Statement':
            eq('rows', len(rows), m.ledger(0).cycles_closed - 1)
            for r in rows:
                c, clo, due = re.match(r'S(\d+) \((\d+ \w+), due (\d+ \w+)\)', r[0]).groups(); c = int(c); s = m.statement(0, c)
                eq((c, 'closing'), s.closing_day, dn(clo)); eq((c, 'due'), s.due_day, dn(due))
                for f, x in zip(h[1:], r[1:], strict=True): f = f.strip('`*'); eq((c, f), m.interest(0, c) if f == 'interest' else getattr(s, f), num(x))
        elif h[0] == 'Place':
            for r in rows:
                j = int(r[0][1:]); g = m.page(0, j); _, need, hold, cnt = J[j][1], J[j][2], J[j][3], g.counted
                eq((j, 'counted'), cnt, v(r[1])); eq((j, 'required'), need, v(r[2])); eq((j, 'holds'), hold, v(r[3])); eq((j, 'counts as'), m.counts_as(0, j), r[4])
                ask = [x for x in (f'correction with {g.asked & AMT:,} from {DM(g.right_day)} to {DM(g.entered_day)}' if g.asked & AMT else '', 'waiver' if g.asked >> 31 else '') if x]
                eq((j, 'asked'), sorted(ask), sorted(re.split(r'; | and |, (?=waiver|correction)', r[5])) if r[5] != '—' else [])
                for f, d, x in (('waived', 'waived_day', r[6]), ('fees_back', 'corrected_day', r[7]), ('interest_back', 'corrected_day', r[8])):
                    got = (getattr(g, f), getattr(g, d)) if getattr(g, d) else '—'
                    want = '—' if x == '—' else (num(x.split(' on ')[0]), dn(x.split(' on ')[1])); eq((j, f), got, want)
    for w, kind, rest in re.findall(r'^After the TICK at (.*?), (LEDGER|AUTH): (.*)\.$', body, re.M):
        q = cls(22, p); q.table = bytearray(at[when(w)]); s = q.ledger(0) if kind == 'LEDGER' else q.auth(0)
        for f, x in re.findall(r'`(\w+)` (−?[\d,]*\d)', rest): eq((w, f), getattr(s, f), num(x))
    for f, x in re.findall(r'`(\w+)` (−?[\d,]*\d)', (re.search(r'^At the end: (.*)\.$', body, re.M) or ['', ''])[1]): eq(('end', f), getattr(m.auth(0) if f == 'open_to_buy' else m.ledger(0), f), num(x))
    for c, rest in re.findall(r'^On the page of S(\d+): (.*)\.$', body, re.M):
        F = m.figures(0, int(c)); want = []; eq((c, 'adds up'), F['adds up'], True); D = lambda d: '%d %s' % (civil(d)[2], [k for k in MON][civil(d)[1] - 1])
        want += [f'{D(d)} purchase of {x:,}' for d, _, _, x in F['buys']]
        if F['other parts']: want.append(f'other parts {F["other parts"]:,}'.replace('-', '−'))
        order = {'late fee waived': 0, 'late fees given back': 1, 'interest given back': 2}
        want += [f'{D(d)} {k}, S{j}, {x:,}' for d, k, j, x in sorted(F['credits'], key=lambda e: (e[2], order[e[1]]))] + [f'{x:,} for S{j} count from {D(d)}' for j, x, d in F['in time']]
        if 'time' in F: want.append(f'{F["time"]} at the minimum, in total {F["cost"]:,}'); want.append(f'36 payments of {F["36"]:,}, saving {F["saving"]:,}' if F['notice'] == 1 else 'no line for 36 months')
        eq((c, 'page'), sorted(want), sorted(re.split(r'; ', rest)))
    eq('fees_back never lowered', getattr(m, 'negative', 0), 0)
    return n, bad, m
def examples(text): return re.findall(r'^## (J\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def special(name, body):
    n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    T = list(tables(body)); K = dict(none=0, full=1, short=2, never=3); K['too long'] = 4; vv = lambda s: num(s) if s != '—' else 0; pr = lambda k: f'{k} months' if k < 24 else f'{(k + 6) // 12} years'
    if name == 'J52':
        for r in T[0][1]:
            b, rate, q = map(num, r[:3]); g = v22.notice(b, q, rate); eq(r[0], (g[0], g[1], g[2], g[3]), (K[r[3]], vv(r[4]), vv(r[6]), vv(r[7]))); eq(r[0] + ' printed', pr(g[1]) if g[1] else '—', r[5])
    elif name in ('J53', 'J54'):
        x, rate = map(num, re.search(r'Months: ([\d,]+) at rate ([\d,]+)', body).groups()); k = 0; rows = {num(r[0]): list(map(num, r[1:])) for r in T[0][1] if r[0] != '…'}; cost = 0
        while x > 0:
            k += 1; i, pay, rest = v22.month(x, rate); cost += pay
            if k in rows: eq(k, [x, i, x + i, pay, rest], rows[k])
            x = rest
        m = re.search(r'^(\d+) months, cost ([\d,]+)', body, re.M); eq('sum', (k, cost), (int(m[1]), num(m[2])))
    elif name == 'J55':
        for r in T[0][1]:
            k, lo, hi = num(r[0]), num(r[2]), num(r[3]); f = lambda b: v22.notice(b, 2500, 2400)[1]; eq(k, (f(lo - 1) < k, f(lo), f(hi), f(hi + 1) > k, pr(k)), (True, k, k, True, r[1]))
    elif name == 'J56':
        for r in T[0][1]:
            b, f, i, ob, of, oi, md, need = map(num, r[1:]); eq(r[0], (minimum_due(b, f, i), minimum_due(b - ob, f - of, i - oi)), (md, need))
    elif name == 'J58':
        for what, want in T[0][1]:
            p = Params(2, 21184, 100, 6, 1, 1, 3000, 4100, 7); R = 8 if 'version 8' in what else 22; b = bytearray(fee_credit(p, 0, 1, p.START_DAY * DAY_NS, 2, 500, 21188, 21190)); w = what.replace('−', '-')
            for k, x in re.findall(r'(reason|amount|place|account|byte|time|from|to) (-?[\d,]*\d)', w):
                x = num(x)
                if k == 'byte': b[x] = 1; continue
                o, f = dict(reason=(68, 'B'), amount=(24, 'q'), place=(16, 'I'), account=(64, 'I'), time=(8, 'Q'))[k] if k not in ('from', 'to') else ((72, 'I') if k == 'from' else (76, 'I'))
                struct.pack_into('<' + f, b, o, x)
            seal(b); m = Model(R, p); o = m.apply(bytes(b))
            if want.startswith('taken'):
                g = m.slot(struct.unpack_from('<I', b, 16)[0]); eq(what, (o, 'waiver' if g.asked >> 31 else f'{g.asked & AMT:,} from {g.right_day:,} to {g.entered_day:,}'), ('accepted', want[7:].replace('a waiver', 'waiver')))
            else: eq(what, (o, m.dead[-1][45]), (('dead', num(want.split()[-1])), 0 if want.endswith('11') else 255))
    elif name == 'J59':
        h = ''.join(re.search(r'```\n(.*?)```', body, re.S)[1].split()); b = bytes.fromhex(h); p = Params(2, 21184, 100, 6, 1, 1, 3000, 4100, 7)
        eq('bytes', b, fee_credit(p, 0, 1, 1_835_870_400_000_000_000, 2, 100_000, 21238, 21240, seq=7)); eq('time', when('5 Mar'), 1_835_870_400_000_000_000); eq('crc', crc(b), 0x38d86cc1); eq('days', (when('24 Feb') // DAY_NS, when('26 Feb') // DAY_NS), (21238, 21240))
    elif name == 'J60':
        for r in T[0][1]:
            x = list(map(num, r[:4]))
            try: Model(22, Params(2, 21184, 100, 6, 1, 1, x[0], x[1], 7, x[2], x[3])); g = 'runs'
            except Refused: g = 'refused'
            eq(r, g, r[4])
    elif name == 'J61':
        p = Params(20, 21184, 366, 300, 1, 1, 3000, 4100, 7); f = {'C': p.C, 'slot_count` at version 8': p.slots(8), 'slot_count` at this version': p.slots(22), 'page(0, 0)': p.page(0, 0), 'page(1, 0)': p.page(1, 0), 'page(1, 11)': p.page(1, 11)}
        for r in T[0][1]: eq(r[0], f[r[0].strip('`')], num(r[1]))
    return n, bad, None
def main(path, quiet=False, cls=Model):
    tot = 0; allbad = []; ex = examples(open(path).read())
    for name, title, body in ex:
        f = check if re.search(r'^Run: ', body, re.M) else special; n, bad, m = f(name, body); tot += n; allbad += bad
        if f is check:
            q = check(name, body, every=True)[2]
            if bytes(q.table) != bytes(m.table): allbad.append((name, 'restart at every barrier differs'))
        if not quiet: print(name, n, 'values', 'OK' if not bad else '%d differ' % len(bad), title)
    return len(ex), tot, allbad
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if a[0] != '-']; k, n, bad = main(f[0] if f else FILE, '-q' in sys.argv); print(k, 'examples', n, 'values', len(bad), 'differences'); [print(' ', b) for b in bad[:60]]
