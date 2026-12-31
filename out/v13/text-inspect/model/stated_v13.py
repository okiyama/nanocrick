#!/usr/bin/env python3
"""Works every example of approval-kinds-examples.md with my model and compares every value it states.  stated_v13.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import stated_v7 as s7
FILE = '/home/julian/Projects/nanocrick-v13-text/docs/intent/gym/card-year/rules/approval-kinds-examples.md'
H, MIN = s7.H, s7.MIN; num = s7.num; tables = s7.tables; s7.MON.update(Apr=4, May=5)
when = s7.when
NAMES = ['PENDING', 'OPEN', 'CLEARED', 'DECLINED', 'EXPIRED', 'REVERSED', 'SERVED']
def build(p, w, t):
    w = w.replace('`', '')
    m = re.match(r'(AUTH_DECIDE, then AUTH_RECORD|AUTH_DECIDE|AUTH_RECORD)(, payload byte (\d+) set to (\d+))?: slot (\d+), ([\d,]*\d)(, estimate|, extending number (\d+))?$', w)
    if not m: return s7.build(p, w, t)
    k, _, off, val, slot, x, mark, first = m.groups()
    kind = 0 if not mark else 1 if 'estimate' in mark else 2; n = int(slot) - p.approval(0, 0); out = []
    for c in ((DECIDE, RECORD) if 'then' in k else (DECIDE,) if 'DECIDE' in k else (RECORD,)):
        b = bytearray(leg(c, p, 0, n, t, num(x), kind, int(first or 0)))
        if off: b[64 + int(off)] = int(val); seal(b)
        out.append(bytes(b))
    return out
def params(run):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    lim = re.search(r'limit ([\d,]*\d)', run)
    return g('R', None), Params(2, 21184, g('DAYS', 60 if g('R', 0) != 7 else 31), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7), g('ESTIMATE_DAYS', 30), g('ESTIMATE_LIFE_DAYS', 90)), 28, num(lim[1]) if lim else 50000
def stream(p, run, body, cyc, lim):
    ev = [(p.START_DAY * DAY_NS - H, 1, account_open(p, 0, p.START_DAY * DAY_NS - H, lim, cyc), None)]
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    for t in range(p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1, H):
        if lo < t < hi: continue
        ev.append((t, 0, tick(t), 'T'))
        if t % DAY_NS == 0: ev.append((t, 0, checkpoint(t, len(ev) + 1), 'C'))
    for h, rows in tables(body):
        if h[0] == 'Record at':
            for t, w, o in rows:
                for b in build(p, w, when(t)): ev.append((struct.unpack_from('<Q', b, 8)[0], 1, b, (w, o)))
    ev.sort(key=lambda e: e[:2]); return ev
def work(name, body, every=False):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = params(run); n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    m = Model(4 if name == 'X5' else R, p); ck = Checker(); viol = set(); at = {}; last = None
    for t, _, b, tag in stream(p, run, body, cyc, lim):
        eg = len(m.egress); before = bytes(m.table); o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag == 'C':
            viol |= ck.check(m)
            if name == 'X5' and t == when('3 Jan 00:00'): m = resume(m, 5)
            elif every: m = resume(m)
        elif tag:
            w, want = tag; cat = struct.unpack_from('<H', b, 20)[0]
            if want.startswith('dead'): eq(w, o, ('dead', 11)); eq(w + ' table', bytes(m.table), before)
            elif cat == 2:
                s = m.auth(0); k = struct.unpack_from('<I', b, 68)[0] - p.approval(0, 0); i = k - s.window_base; code = s.decision_log >> 4 * i & 15 if i >= 0 else 0
                if want == 'dropped': eq(w, (o, len(m.egress) - eg), ('accepted', 0))
                else: eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1) if want == 'approved, emitted' else ('accepted', int(want.split()[-1]), 0))
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    v = Model(R, p); times = []
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        for r in rows:
            v.table = bytearray(at[when(r[0])]); times.append(when(r[0])); q = v.slot(int(r[1])); l = v.ledger(0); s = v.auth(0)
            for f, x in zip(h[2:], r[2:], strict=True):
                got = getattr(l if f in ('posted_balance', 'confirmed_holds') else s if f == 'open_to_buy' else q, f)
                eq((r[0], r[1], f), got, num(x.split()[0]))
                if f == 'state': eq((r[0], 'name'), NAMES[got], x.split('`')[1])
    if times:
        v.table = bytearray(at[max(times)]); g = re.search(r'`WORLD.recon_breaks` is (\d) at the end', body)
        eq('recon', v.world.recon_breaks, int(g[1]) if g else 0)
    eq('invariants', viol, set()); return n, bad, bytes(m.table)
def examples(text): return re.findall(r'^## ([EWRDNQX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; text = open(f[0] if f else FILE).read(); tot = 0; allbad = []; ex = examples(text)
    for name, title, body in ex:
        if name == 'X4':
            for h, rows in tables(body):
                for R, N, hd, e, l, o in rows:
                    tot += 1
                    try: Model(num(R), Params(2, 21184, 60, num(N), 4, 77, 3000, 4100, num(hd), num(e), num(l))); got = 'accepted'
                    except Refused: got = 'refused'
                    if got != o: allbad.append((name, R, N, hd, e, l, 'model', got, 'text', o))
            continue
        n, bad, t = work(name, body); allbad += bad; tot += n
        n2, bad2, t2 = work(name, body, True)
        if t2 != t: allbad.append((name, 'restart at every barrier differs'))
        if '-q' not in sys.argv: print(name, n, 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:30]]
    import zlib
    for l in re.findall(r'record_crc32 = (0x[0-9A-F]{8})` for the 128-byte record `([0-9a-f ]+)`', open(FILE.replace('examples', 'specs')).read()):
        b = bytes.fromhex(l[1]).ljust(128, b'\0'); print('KAT', hex(crc(b)), crc(b) == int(l[0], 16) == struct.unpack_from('<I', b, 40)[0])
