#!/usr/bin/env python3
"""Works every example of approval-life-examples.md with the model and compares every value the file states.
   stated_v4.py [card-year docs dir] [--mutate NAME]"""
import sys, re, struct
from cardrules import *
from cardrules.records import *
from cardrules.model import civil
H = 3600 * 10 ** 9
MON = dict(zip('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(), range(1, 13)))
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def when(s, p):
    m = re.match(r'(\d+) (\w{3})(?: (\d{4}))? (\d\d):(\d\d)', s); d, mo, y, h, mi = m.groups()
    for yy in ([int(y)] if y else range(civil(p.START_DAY - 1)[0], civil(p.START_DAY + p.DAYS)[0] + 1)):
        e = epoch_day(yy, MON[mo], int(d))
        if p.START_DAY - 1 <= e <= p.START_DAY + p.DAYS: return e * DAY_NS + (int(h) * 60 + int(mi)) * 60 * 10 ** 9
    raise ValueError(s)
def params(run):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run).group(1)) if re.search(rf'`{n} = ([\d,]+)`', run) else d
    c = re.search(r'cycle day (\d+)', run)
    return g('R', None), Params(2, g('START_DAY', 21184), g('DAYS', 31), 4, 4, 1, 3000, 4100, g('HOLD_DAYS', 7)), int(c.group(1)) if c else 28
def resume(m):
    """A new process: the bytes of the table and nothing else (outputs are kept only to be compared)."""
    n = Model(m.R, m.p, m.mutate); n.table = bytearray(m.table); n.last_epoch = m.last_epoch; n.clean = m.clean; return n
F = 'state response hold posted flags settled_s posted_balance confirmed_holds cycle_purchases cycle_purchase_count open_to_buy'.split()
def run_example(name, body, mutate=()):
    """Returns (values compared, [differences])."""
    run = re.search(r'^Run: (.*)$', body, re.M).group(1); R, p, cyc = params(run); bad = []; count = 0
    ev = [(p.START_DAY * DAY_NS - H, 2, account_open(p, 0, p.START_DAY * DAY_NS - H, 50_000, cyc))]
    gap = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(gap.group(1), p), when(gap.group(2), p)) if gap else (1, 0)
    only = re.search(r'The only TICKs are those of (.*?), each', run)
    late = re.search(r'The TICK of (.*?) is stamped 0\.9 seconds later', run); late = when(late.group(1), p) if late else None
    ticks = [when(x, p) for x in re.split(r', | and ', only.group(1))] if only else [t for t in range(p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1, H) if not lo < t < hi]
    for t in ticks:
        ev.append((t, 0, tick(t + (900_000_000 if t == late else 0))))
        if t % DAY_NS == 0: ev.append((t, 1, 'C'))
    for x in re.findall(r'The TICK of (\d+ \w{3} \d\d:\d\d) has a CHECKPOINT after it', run): ev.append((when(x, p), 1, 'C'))
    expect = {}
    for t, what, outcome in re.findall(r'^\| (\d[^|]*?) \| (`(?:AUTH|CLEAR)[^|]*?) \| ([^|]*?) \|$', body, re.M):
        t = when(t, p); s = re.search(r'slot (\d+), ([\d,]+)', what); a, n = divmod(int(s.group(1)) - p.approval(0, 0), 4); x = num(s.group(2)); rs = []
        if 'AUTH_DECIDE' in what: rs.append(auth_decide(p, a, n, t, x))
        if 'AUTH_RECORD' in what: rs.append(auth_record(p, a, n, t, x))
        if 'CLEARING' in what:
            b = bytearray(clearing(p, a, n, t, x))
            if 'category_code` 6' in what: b[20] = 6
            if 'payload byte 16 set to 1' in what: b[80] = 1
            seal(b); rs.append(bytes(b))
        expect[len(ev)] = outcome; ev += [(t, 2, r) for r in rs]
    order = sorted(range(len(ev)), key=lambda i: ev[i][:2])
    rows = re.findall(r'^\| (\d+ \w{3}[^|]*?\d\d:\d\d) \| (\d+) \|(.*)\|$', body, re.M); want = {}
    for t, slot, v in rows: want.setdefault(when(t, p), []).append((int(slot), [num(re.match(r'[−\d,]+', c.strip()).group(0)) for c in v.split('|')]))
    stop = re.search(r'ends after the CHECKPOINT of (.*?),', run); stop = when(stop.group(1), p) if stop else None
    m = Model(R, p, mutate); ck = Checker(); ep = 0; viol = set()
    for i in order:
        t, k, r = ev[i]
        if r == 'C': ep += 1; r = checkpoint(t, ep)
        eg = len(m.egress); o = m.auth(0).window_next; log = m.auth(0).decision_log; out = m.apply(r)
        if i in expect:
            count += 1; e = expect[i]
            if e.startswith('approved'): ok = out == 'accepted' and len(m.egress) == eg + 1
            elif e.startswith('declined'):
                c = int(re.search(r'code (\d+)', e).group(1)); nr = struct.unpack_from('<I', r, 68)[0] - p.approval(0, 0) - m.auth(0).window_base
                ok = out == 'accepted' and len(m.egress) == eg and m.auth(0).decision_log >> 4 * nr & 15 == c
            elif e.startswith('dead'): ok = out == ('dead', num(re.search(r'reason (\d+)', e).group(1)))
            else: ok = out == 'accepted' and len(m.egress) == eg
            if not ok: bad.append((name, 'record', i, e, out))
        if out == 'tick':
            for slot, v in want.pop(t, []):
                q, l, s = m.slot(slot), m.ledger(0), m.auth(0)
                got = [getattr(q, f) for f in F[:6]] + [getattr(l, f) for f in F[6:10]] + [s.open_to_buy]
                for f, x, y in zip(F, v, got):
                    count += 1
                    if x != y: bad.append((name, t, slot, f, 'text', x, 'model', y))
        if out == 'checkpoint':
            viol |= ck.check(m)
            if t == stop: e = m.egress; m = resume(m); m.egress = e
    if want: bad.append((name, 'rows without a TICK', want))
    for c, slot, v in re.findall(r'^`statement\(0, (\d)\)`, slot (\d+): (.*?)\.$', body, re.M):
        s = m.slot(int(slot)); count += 1
        if p.statement(0, int(c)) != int(slot): bad.append((name, 'slot of statement', c))
        for f, x in re.findall(r'`(\w+)` ([\d,]+)', v):
            count += 1
            if getattr(s, f) != num(x): bad.append((name, 'statement', c, f, 'text', num(x), 'model', getattr(s, f)))
    b = re.search(r'`WORLD.recon_breaks` is (\d+) at the end', body); count += 1
    if m.world.recon_breaks != (int(b.group(1)) if b else 0): bad.append((name, 'recon_breaks', m.world.recon_breaks))
    return count, bad, viol
def sections(d): 
    s = open(d + '/rules/approval-life-examples.md').read()
    return re.findall(r'^## ([LX]\d+): (.*?)\n(.*?)(?=^## |\Z)', s, re.M | re.S)
def x2(body):
    c, bad = 0, []
    for R, h, o in re.findall(r'^\| (\d) \| ([\d,]+).*?\| (.*?) \|$', body, re.M):
        c += 1
        try: Model(int(R), Params(2, 21184, 31, 4, 4, 1, 3000, 4100, num(h))); g = 'accepted'
        except Refused: g = 'refused'
        if not o.startswith(g): bad.append(('X2', R, h, o, g))
    return c, bad, set()
def main(d, mutate=(), quiet=False):
    tot, allbad, caught = 0, [], []
    for n, title, body in sections(d):
        c, bad, viol = x2(body) if n == 'X2' else run_example(n, body, mutate); tot += c; allbad += bad
        if bad: caught.append(n)
        if not quiet: print(f'{n:4} {c:3} values, {len(bad)} differ, invariants violated: {sorted(viol) or "none"}   {title}')
    return tot, allbad, caught
if __name__ == '__main__':
    a = sys.argv[1:]; mu = (a[a.index('--mutate') + 1],) if '--mutate' in a else ()
    tot, bad, _ = main(a[0] if a and a[0][0] != '-' else '/home/julian/Projects/nanocrick-v4-text/docs/intent/gym/card-year', mu)
    print(tot, 'values,', len(bad), 'differ'); [print('  ', b) for b in bad]
