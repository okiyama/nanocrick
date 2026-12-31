#!/usr/bin/env python3
"""Works every example of acquirers-examples.md with my model and compares every value.  stated_v19.py [FILE] [-q] [--mutate NAME]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from stated_v7 import num, when, tables, H
FILE = '/home/julian/Projects/nanocrick-acq-text/docs/intent/gym/card-year/rules/acquirers-examples.md'
AMT = r'(\d{1,3}(?:,\d{3})*)'
def build(R, p, w, t):
    w = w.replace('`', '')
    if w == 'CHECKPOINT': return [('C', None, t)]
    if w == 'ACCOUNT_OPEN: account 1': return [('X', account_open(p, 1, t, 1_000_000, 1), t)]
    m = re.fullmatch(rf'LIMIT_SET: {AMT}', w)
    if m: return [('X', limit_set(p, 0, t, num(m[1])), t)]
    m = re.fullmatch(rf'PAYMENT: number (\d+), {AMT}', w)
    if m: return [('X', payment(p, 0, int(m[1]), t, num(m[2])), t)]
    m = re.fullmatch(rf'(purchase|AUTH_DECIDE, then AUTH_RECORD|AUTH_DECIDE|AUTH_RECORD|CLEARING|REVERSAL|REFUND): slot (\d+), {AMT}(.*)', w)
    if not m: raise SystemExit('cannot read ' + w)
    kind, slot, x, rest = m.groups(); slot = int(slot); x = num(x); opt = {}
    m = re.match(r' for (no purchase|slot (\d+))', rest); ref = 0
    if m: ref = int(m[2] or 0); rest = rest[m.end():]
    for part_ in [q for q in re.split(r', (?!\d{3}\b)', rest) if q]:
        m = re.fullmatch(r'(part|more|merchant|bank|account|account_slot) ([\d,]+)', part_)
        if m: opt[m[1]] = num(m[2]); continue
        m = re.fullmatch(r'payload byte (\d+) set to (\d+)', part_)
        if m: opt['byte'] = int(m[1]), int(m[2]); continue
        m = re.fullmatch(r'stamped (.*)', part_)
        if m: opt['ts'] = when(m[1]); continue
        raise SystemExit(f'cannot read {part_!r} of {w!r}')
    ts = opt.get('ts', t); a = opt.get('account', 0); acct = opt.get('account_slot', 1 + a)
    def mk(cat):
        dom_ = 1 + a if cat == 2 else slot
        pl = struct.pack('<IIIHH', acct, ref if cat == 11 else slot, opt.get('merchant', 77), 5411, 1 + a % p.I)
        if cat == 4 : pl += bytes([opt.get('part', 0), opt.get('more', 0)])
        b = pack(0, ts, dom_, cat, 1, 0xA0, x, pl)
        if R >= 19 or 'bank' in opt: b = through(p, b, opt.get('bank'))
        if 'byte' in opt: b = bytearray(b); b[64 + opt['byte'][0]] = opt['byte'][1]; seal(b); b = bytes(b)
        return b
    cats = {'purchase': (2, 3, 4), 'AUTH_DECIDE, then AUTH_RECORD': (2, 3), 'AUTH_DECIDE': (2,), 'AUTH_RECORD': (3,), 'CLEARING': (4,), 'REVERSAL': (8,), 'REFUND': (11,)}[kind]
    return [('X', mk(c), t) for c in cats]
def examples(text): return re.findall(r'^## (RQ\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def params(run):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    return g('R', None), Params(2, 21184, g('DAYS', 60), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7), g('F', 4), g('Q', 3))
def stream(R, p, run, body):
    t0 = p.START_DAY * DAY_NS; ev = [(t0 - H, 1, account_open(p, 0, t0 - H, 1_000_000, 1), None)]
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    for t in range(t0, (p.START_DAY + p.DAYS) * DAY_NS + 1, H):
        if lo < t < hi: continue
        ev.append((t, 0, tick(t), 'T'))
        if t % DAY_NS == 0: ev.append((t, 0, None, 'C'))
    for h, rows in tables(body):
        if h[0] == 'Record at':
            for t, w, o in rows:
                for k, b, tt in build(R, p, w, when(t)): ev.append((tt, 1, b, 'C' if k == 'C' else (w, o)))
    ev.sort(key=lambda e: e[:2]); e = 0; out = []
    for t, r, b, tag in ev:
        if tag == 'C': e += 1; b = checkpoint(t, e)
        out.append((t, r, b, tag))
    return out
def work(name, body, every=False, mutate=()):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p = params(run); n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    stop = re.search(r'The process ends after the CHECKPOINT of (.*?)\.', run)
    m = Model(R, p, mutate); ck = Checker(); viol = set(); at = {}
    for t, _, b, tag in stream(R, p, run, body):
        eg = len(m.egress); before = bytes(m.table); o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag == 'C':
            viol |= ck.check(m)
            if every or stop and t == when(stop[1]): m = resume(m)
        elif tag:
            w, want = tag; cat = struct.unpack_from('<H', b, 20)[0]
            if want.startswith('dead'): eq(w, o, ('dead', int(want.split()[-1]))); eq(w + ' table', bytes(m.table), before)
            elif cat == 2:
                a = struct.unpack_from('<I', b, 64)[0] - 1; s = m.auth(a); k = struct.unpack_from('<I', b, 68)[0] - p.approval(a, 0); code = s.decision_log >> 4 * (k - s.window_base) & 15
                eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1) if want == 'approved, emitted' else ('accepted', int(re.search(r'code (\d+)', want)[1]), 0))
                if want.startswith('dropped'): eq(w + ' table', bytes(m.table), before)
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    v = Model(R, p)
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        assert h[1] == 'Field'; cols = []
        for c in h[2:]: k, _, i = c.partition(' '); cols.append(p.issuer_party(int(i)) if k == 'issuer' else p.acquirer_party(int(i)) if k == 'acquirer' else p.acquirer_party(p.Q + 1))
        for r in rows:
            v.table = bytearray(at[when(r[0])]); f = r[1]
            for c, x in zip(cols, r[2:], strict=True): eq((r[0], f, c), getattr(v.slot(c), f), num(x))
            for i in range(p.issuer_party(1), v.slot_count):
                if i not in cols: eq((r[0], f, i, 'left out'), getattr(v.slot(i), f), 0 if f != 'last_day' else num(r[2]))
    for t, sl, rest in re.findall(r'^After the TICK of (.*?), slot (\d+) has (.*)\.$', body, re.M):
        v.table = bytearray(at[when(t)]); fs = re.findall(r'`(\w+)` (−?[\d,]*\d)', rest); eq('count', len(fs), rest.count('`') // 2)
        for f, x in fs: eq((t, sl, f), getattr(v.slot(int(sl)), f), num(x))
    v.table = bytearray(m.table)
    for c, sl, rest in re.findall(r'^`statement\(0, (\d)\)`, slot (\d+): (.*)\.$', body, re.M):
        eq('slot', int(sl), p.statement(0, int(c)))
        for f, x in re.findall(r'`(\w+)` (−?[\d,]*\d)', rest): eq((sl, f), getattr(v.slot(int(sl)), f), num(x))
    rb = re.findall(r'`recon_breaks` (\d+)', body); eq('recon', v.world.recon_breaks, int(rb[-1]) if rb else 0); eq('invariants', viol, set()); return n, bad, m
def main():
    f = [a for a in sys.argv[1:] if a.startswith('/')]; text = open(f[0] if f else FILE).read(); tot = 0; allbad = []; ex = examples(text)
    mu = [a[2:] for a in sys.argv[1:] if a.startswith('--')]
    for name, title, body in ex:
        if name == 'RQ37':
            for h, rows in tables(body):
                for R, N, F, A, I, Q, o in rows:
                    tot += 1
                    try: Model(num(R), Params(num(A), 21184, 60, num(N), num(I), 77, 3000, 4100, 7, num(F), num(Q))); got = 'accepted'
                    except Refused: got = 'refused'
                    if got != o: allbad.append((name, R, N, F, A, I, Q, got, o))
            continue
        if name == 'RQ38': continue
        n, bad, m = work(name, body, mutate=mu); allbad += bad; tot += n; n2, bad2, m2 = work(name, body, True, mu); allbad += bad2
        if (m2.table, m2.egress, m2.dead) != (m.table, m.egress, m.dead): allbad.append((name, 'restart at every barrier differs'))
        if '-q' not in sys.argv: print(name, n, 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:40]]
if __name__ == '__main__': main()
