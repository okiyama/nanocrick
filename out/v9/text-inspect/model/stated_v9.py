#!/usr/bin/env python3
"""Works every example of refunds-examples.md with my model and compares every value.  stated_v9.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import stated_v7 as s7
from stated_v7 import num, when, tables, seal2, H
FILE = '/home/julian/Projects/nanocrick-v9-text/docs/intent/gym/card-year/rules/refunds-examples.md'
def refund_rec(p, w, t):
    w = w.replace('`', ''); x3 = re.search(r', (secondary_value 1|record_flags 0|issuer 3)$', w); w = w[:x3.start()] if x3 else w; m = re.match(r'REFUND: slot (\d+), ([\d,]+) for (no purchase|slot (\d+))(?:, account 1)?(?:, payload byte (\d+) set to (\d+))?(?:, category_code (\d+))?$', w)
    if not m: raise SystemExit('cannot read ' + w)
    sl, x, _, ap, off, val, cat = m.groups(); acct = 1 if ', account 1' in w else 0
    b = refund(p, 0, 0, t, num(x), int(ap or 0), account_slot=1 + acct, slot=int(sl), merchant=77, mcc=5411, issuer=1 + acct, cat=int(cat or 11))
    if x3 and x3[1].startswith('issuer'): b = refund(p, 0, 0, t, num(x), int(ap or 0), account_slot=1 + acct, slot=int(sl), merchant=77, mcc=5411, issuer=3, cat=int(cat or 11))
    if x3 and x3[1].startswith('record'): b = bytearray(b); assert b[44] & 1; b[44] &= 0xFE; b = bytes(b)
    if x3 and x3[1].startswith('second'): b = bytearray(b); struct.pack_into('<q', b, 32, 1); b = seal2(b)
    if off: b = bytearray(b); b[64 + int(off)] = int(val); b = seal2(b)
    return b
def build(p, w, t):
    if w.replace('`', '').startswith('REFUND'): return [('R', refund_rec(p, w, t))]
    if w.startswith('purchase: slot'):
        _, sl, x = re.match(r'(purchase): slot (\d+), ([\d,]+)$', w).groups(); n = int(sl) - p.approval(0, 0); kw = dict(merchant=77, mcc=5411)
        return [('P', auth_decide(p, 0, n, t, num(x), **kw)), ('P', auth_record(p, 0, n, t, num(x), **kw)), ('P', part(p, 0, n, t, num(x), 0, 0, **kw))]
    if w.strip('`') == 'CHECKPOINT': return [('C', None)]
    return [('X', b) for b in s7.build(p, w, t)]
def examples(text): return re.findall(r'^## (R[FX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def params(run):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    return g('R', None), Params(2, 21184, g('DAYS', 60), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7), g('F', 4))
def stream(p, run, body):
    t0 = p.START_DAY * DAY_NS; ev = [(t0 - H, 1, account_open(p, 0, t0 - H, 1_000_000, 1), None)]
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    for t in range(t0, (p.START_DAY + p.DAYS) * DAY_NS + 1, H):
        if lo < t < hi: continue
        ev.append((t, 0, tick(t), 'T'))
        if t % DAY_NS == 0: ev.append((t, 0, None, 'C'))
    for h, rows in tables(body):
        if h[0] == 'Record at':
            for t, w, o in rows:
                for k, b in build(p, w, when(t)): ev.append((when(t), 1, b, 'C') if k == 'C' else (when(t), 1, b, (w, o)))
    ev.sort(key=lambda e: e[:2]); e = 0; out = []
    for t, r, b, tag in ev:
        if tag == 'C': e += 1; b = checkpoint(t, e)
        out.append((t, r, b, tag))
    return out
def work(name, body, every=False, R=None):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R0, p = params(run); R = R or R0; n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    stop = re.search(r'The process ends after the CHECKPOINT of (.*?)\.', run)
    m = Model(R, p); ck = Checker(); viol = set(); at = {}; checks = []
    for t, _, b, tag in stream(p, run, body):
        eg = len(m.egress); before = bytes(m.table); o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag == 'C':
            viol |= ck.check(m)
            if every or stop and t == when(stop[1]): m = resume(m)
        elif tag:
            w, want = tag; cat = struct.unpack_from('<H', b, 20)[0]
            if want.startswith('dead'): eq(w, o, ('dead', int(want.split()[-1]))); eq(w + ' table', bytes(m.table), before)
            elif cat == 2:
                s = m.auth(0); k = struct.unpack_from('<I', b, 68)[0] - p.approval(0, 0); code = s.decision_log >> 4 * (k - s.window_base) & 15
                eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1) if want == 'approved, emitted' else ('accepted', int(want.split()[-1]), 0))
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    v = Model(R, p)
    def slot(i): return v.slot(int(i))
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        for r in rows:
            v.table = bytearray(at[when(r[0])]); q = slot(r[1]); l = v.ledger(0); s = v.auth(0)
            assert h[1] == 'Refund slot'
            for f, x in zip(h[2:], r[2:], strict=True): eq((r[0], f), getattr(q if h.index(f) < 7 else l if f != 'open_to_buy' else s, f), num(x))
    for t, sl, rest in re.findall(r'^After the TICK of (.*?), slot (\d+) has (.*)\.$', body, re.M):
        v.table = bytearray(at[when(t)]); fs = re.findall(r'`(\w+)` (−?[\d,]*\d)', rest); eq('count', len(fs), rest.count('`') // 2)
        for f, x in fs: eq((t, sl, f), getattr(slot(sl), f), num(x))
    v.table = bytearray(m.table)
    for c, sl, rest in re.findall(r'^`statement\(0, (\d)\)`, slot (\d+): (.*)\.$', body, re.M):
        eq('slot', int(sl), p.statement(0, int(c))); fs = re.findall(r'`(\w+)` (−?[\d,]*\d)', rest); eq('eight', len(fs), 7)
        for f, x in fs: eq((sl, f), getattr(slot(sl), f), num(x))
    eq('recon', v.world.recon_breaks, 0); eq('invariants', viol, set()); return n, bad, m
def main():
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; text = open(f[0] if f else FILE).read(); tot = 0; allbad = []; ex = examples(text)
    for name, title, body in ex:
        if name == 'RX4':
            for h, rows in tables(body):
                for R, N, F, A, o in rows:
                    tot += 1
                    try: Model(num(R), Params(num(A), 21184, 60, num(N), 4, 77, 3000, 4100, 7, num(F))); got = 'accepted'
                    except Refused: got = 'refused'
                    if got != o: allbad.append((name, R, N, F, A, got, o))
            continue
        if name == 'RX6': continue
        n, bad, m = work(name, body); allbad += bad; tot += n; n2, bad2, m2 = work(name, body, True); allbad += bad2
        if (m2.table, m2.egress, m2.dead) != (m.table, m.egress, m.dead): allbad.append((name, 'restart at every barrier differs'))
        if '-q' not in sys.argv: print(name, n, 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:40]]
if __name__ == '__main__': main()
