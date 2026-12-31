#!/usr/bin/env python3
"""Works every example of account-openings-examples.md with my model and compares every value the file states.  stated_v18.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
FILE = '/home/julian/Projects/nanocrick-openings-text/docs/intent/gym/card-year/rules/account-openings-examples.md'
H = 3600 * 10 ** 9; M3 = {n: i + 1 for i, n in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
num = lambda s: int(s.replace(',', '').replace('−', '-')); U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def when(s, eoy=False):
    d, mo, y, h, mi = re.match(r'(\d+) (\w{3})(?: (\d{4}))?(?: (\d\d):(\d\d))?$', s.strip()).groups()
    y = int(y) if y else 2027 if mo == 'Dec' else 2028
    return (epoch_day(y, M3[mo], int(d)) * 86400 + int(h or 0) * 3600 + int(mi or 0) * 60) * 10 ** 9
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip() for c in l.strip().strip('|').split('|')])
        elif cur: yield [c.strip('`') for c in cur[0]], cur[2:]; cur = []
def build(p, w, t, ck):
    w = w.replace('`', ''); kw = dict(merchant=77, mcc=5411)
    m = re.match(r'(.*?), stamped (\d+ \w+ \d\d:\d\d)(.*)$', w)
    if m: t = when(m[2]); w = m[1] + m[3]
    if w == 'TICK': return [tick(t)]
    if w == 'CHECKPOINT': return [('ck', t)]
    head, rest = w.split(':'); kinds = [k.strip() for k in head.split(',')]; slot = int(re.search(r'slot (\d+)', rest)[1])
    if kinds == ['ACCOUNT_OPEN']: g = re.search(r'limit ([\d,]+), cycle day (\d+)', rest); return [account_open(p, slot - 1, t, num(g[1]), int(g[2]))]
    x = num(re.search(r'([\d,]*\d)$', rest)[1])
    if kinds == ['LIMIT_SET']: return [limit_set(p, slot - 1, t, x)]
    if kinds == ['PAYMENT']: return [payment(p, slot - 1 - p.A, int(re.search(r'number (\d+)', rest)[1]), t, x)]
    a, n = divmod(slot - p.approval(0, 0), p.N); out = []; g = re.search(r'part (\d+), more (\d+)', head); k, more = (int(g[1]), int(g[2])) if g else (0, 0)
    g = re.search(r'issuer (\d+)', head)
    if g: kw['issuer'] = int(g[1])
    for q in kinds:
        if q == 'AUTH_DECIDE': out.append(auth_decide(p, a, n, t, x, **kw))
        elif q == 'AUTH_RECORD': out.append(auth_record(p, a, n, t, x, **kw))
        elif q == 'CLEARING': out.append(part(p, a, n, t, x, k, more, **kw) if p.R >= 7 else clearing(p, a, n, t, x, **kw))
        elif q == 'REVERSAL': out.append(reversal(p, a, n, t, x, **kw))
        elif not re.match(r'part \d+|more \d+|issuer \d+', q): raise SystemExit('cannot read ' + w)
    return out
def examples(text): return re.findall(r'^## ([FCRPX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def setup(body):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    p = Params(2, 21184, g('DAYS', 60), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7)); p.R = g('R', None); return run, p
def stream(run, p, body):
    ev = []; g = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    t0 = p.START_DAY * DAY_NS
    for t in range(t0, t0 + p.DAYS * DAY_NS + 1, H):
        if lo < t < hi: continue
        ev.append((t, 0, 0, tick(t), 'T')); t % DAY_NS or ev.append((t, 1, 0, ('ck', t), 'C'))
    i = 0
    for h, rows in tables(body):
        if h[0] != 'Record at': continue
        for t, w, o in rows:
            for b in build(p, w, when(t), None): i += 1; ev.append((when(t), 2, i, b, (w, o)))
    ev.sort(key=lambda e: e[:3]); ep = 0; out = []
    for t, _, _, b, tag in ev:
        if isinstance(b, tuple): ep += 1; b = checkpoint(b[1], ep)
        out.append((t, b, tag))
    return out
def work(name, body, sw=None, throughout=False, R=None, mutate=()):
    run, p = setup(body); n = 0; bad = []; R = R or p.R
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    g = re.search(r'Version (\d) applies the stream up to the CHECKPOINT of (.*?), version (\d+) the rest', run); first = not throughout and g
    stop = re.search(r'The process ends after the CHECKPOINT of (.*?),', run)
    m = Model(int(g[1]) if first else R, p, mutate); ck = Checker(); viol = set(); at = {}; cks = {}; ctl = []
    for t, b, tag in stream(run, p, body):
        eg = len(m.egress); ign = m.world.ticks_ignored; o = m.apply(b)
        if b[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if b[22] == TICK and tag == 'T': at[t] = bytes(m.table)
        if b[22] == CHECKPOINT:
            cks[t] = bytes(m.table); eq('ck', o, 'checkpoint'); viol |= {x[0] for x in ck.check(m)}
            if first and t == when(g[2]): m = resume(m, int(g[3]))
            elif sw == 'all' or stop and t == when(stop[1]): m = resume(m)
        if isinstance(tag, tuple):
            w, want = tag; cat = U(b, 20, 2)
            if b[22] == TICK: eq(w, (want, m.world.ticks_ignored), ('ignored', ign + 1))
            elif b[22] == CHECKPOINT: eq(w, want, 'committed')
            elif cat == 2 and want != 'dropped':
                k = U(b, 68, 4) - p.approval(0, 0); a, k = divmod(k, p.N); s = m.auth(a); code = s.decision_log >> 4 * (k - s.window_base) & 15
                eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1) if want == 'approved, emitted' else ('accepted', int(re.fullmatch(r'declined, code (\d)', want)[1]), 0))
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    v = Model(max(R, 7), p)
    def slot(tb, i): v.table = bytearray(tb); return v.slot(i)
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        for r in rows:
            tb = at[when(r[0])]; i = int(r[1]); q = slot(tb, i); s = v.auth(i - 1 - p.A)
            for f, x in zip(h[2:], r[2:], strict=True): eq((r[0], f), getattr(s if f == 'open_to_buy' else q, f), num(x))
    for kind, t, sl, rest in re.findall(r'^(After the TICK|At the CHECKPOINT) of (.*?), slot (\d+) has (.*)\.$', body, re.M):
        got = re.findall(r'`(\w+)` ([\d,]*\d)', rest); assert got
        for f, x in got: eq((t, f), getattr(slot((at if kind[0] == 'A' and kind[1] == 'f' else cks)[when(t)], int(sl)), f), num(x))
    for a, c, sl, rest in re.findall(r'^`statement\((\d+), (\d+)\)`, slot (\d+): (.*)\.$', body, re.M):
        eq('slot', p.statement(int(a), int(c)), int(sl)); fs = re.findall(r'`(\w+)` ([\d,]*\d)(?: \((.*?)\))?', rest); assert len(fs) == 11
        for f, x, dt in fs:
            eq((sl, f), getattr(slot(m.table, int(sl)), f), num(x))
            if dt: eq((sl, f, 'date'), when(dt) // DAY_NS, num(x))
        eq((sl, 'cycle_index'), slot(m.table, int(sl)).cycle_index, int(c))
    for sl in re.findall(r'^At the end, slot (\d+) is empty\.$', body, re.M): eq((sl, 'empty'), any(slot(m.table, int(sl)).raw()), False)
    eq('dead', len(m.dead), 0); eq('recon', m.world.recon_breaks, 0)
    if name != 'X2': eq('invariants', viol, set())
    m.viol = viol; m.ctl = ctl; return n, bad, m
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; ex = examples(open(f[0] if f else FILE).read()); tot = 0; allbad = []; q = '-q' in sys.argv
    for name, title, body in ex:
        if name == 'X1':
            for h, rows in tables(body):
                for R, N, hd, o in rows:
                    tot += 1
                    try: Model(num(R), Params(2, 21184, 60, num(N), 4, 77, 3000, 4100, num(hd))); got = 'accepted'
                    except Refused: got = 'refused'
                    if got != o: allbad.append((name, R, N, hd, got, o))
            continue
        n, bad, m = work(name, body); tot += n; allbad += bad
        if name not in ('P3', 'X2'):
            x = work(name, body, 'all'); allbad += x[1]
            if x[2].ctl != m.ctl: allbad.append((name, 'restart at every barrier differs'))
        else:
            x = work(name, body, None, True)[2]; same = x.ctl == m.ctl and x.egress == m.egress
            if same != (name == 'P3'): allbad.append((name, 'as throughout?', same))
        if not q or bad: print(name, n, 'values', 'OK' if not bad else bad, 'invariants ' + str(sorted(m.viol)) if m.viol else '')
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:20]]
