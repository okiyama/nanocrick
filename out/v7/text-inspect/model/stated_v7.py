#!/usr/bin/env python3
"""Works every example P1..P23, B1..B18, X1..X6 of approval-parts-examples.md with my model and compares every value the file states.
   stated_v7.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
FILE = '/home/julian/Projects/nanocrick-v7-text/docs/intent/gym/card-year/rules/approval-parts-examples.md'
H = 3600 * 10 ** 9; MIN = 60 * 10 ** 9; MON = dict(Jan=1, Feb=2, Mar=3, Dec=0)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def when(s):
    d, mo, h, mi, se = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)(?::(\d\d))?$', s).groups()
    day = epoch_day(2027, 12, int(d)) if mo == 'Dec' else epoch_day(2028, MON[mo], int(d))
    return (day * 86400 + int(h) * 3600 + int(mi) * 60 + int(se or 0)) * 10 ** 9
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip().strip('`') for c in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
def seal2(b): b = bytearray(b); seal(b); return bytes(b)
def build(p, w, t):
    w = w.replace('`', ''); kw = dict(merchant=77, mcc=5411)
    z = re.search(r', stamped (\d+ \w{3} [\d:]{5,8}(?=:))', w)      # the timestamp where it is not the place
    if z: t = when(z[1]); w = w.replace(z[0], '')
    m = re.match(r'(?:(\d+) × )?(AUTH_DECIDE, then AUTH_RECORD|CLEARING|REVERSAL|LIMIT_SET|PAYMENT)(.*): (?:slot (\d+), |number (\d+), )?([\d,]+)$', w)
    if not m: raise SystemExit('cannot read ' + w)
    many, k, mod, slot, no, x = m.groups(); x = num(x); n = int(slot) - p.approval(0, 0) if slot else None
    if k.startswith('AUTH'): return [auth_decide(p, 0, n, t, x, **kw), auth_record(p, 0, n, t, x, **kw)]
    if k == 'LIMIT_SET': return [limit_set(p, 0, t, x)]
    if k == 'PAYMENT': return [payment(p, 0, int(no), t, x)]
    if k == 'CLEARING':
        if many: return [part(p, 0, n, t + i * MIN, x, i, int(re.search(r'more (\d)', mod)[1]), **kw) for i in range(int(many))]
        b = part(p, 0, n, t, x, int(re.search(r'part (\d+)', mod)[1]), int(re.search(r'more (\d+)', mod)[1]), **kw)
    else: b = reversal(p, 0, n, t, x, cat=int((re.search(r'category_code (\d)', mod) or [0, 8])[1]), **kw)
    z = re.search(r'payload byte (\d+) set to (\d+)', mod)
    if z: b = bytearray(b); b[64 + int(z[1])] = int(z[2]); b = seal2(b)
    return [b]
def examples(text): return re.findall(r'^## ([PBX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def params(run, body):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    cyc = re.search(r'cycle day (\d+)', run); lim = re.search(r'limit ([\d,]*\d)', run)
    return g('R', None), Params(2, 21184, g('DAYS', 31), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7)), int(cyc[1]) if cyc else 28, num(lim[1]) if lim else 50000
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
                for i, b in enumerate(build(p, w, when(t))): ev.append((when(t) + (i * MIN if ' × ' in w else 0), 1, b, (w, o)))
    ev.sort(key=lambda e: e[:2]); return ev
def work(name, body, switch=None, live=None):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = params(run, body); n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    m = Model(4 if live == 'X6' else R, p); ck = Checker(); viol = set(); at = {}; restart = 'The process ends after' in run
    for t, _, b, tag in stream(p, run, body, cyc, lim):
        eg = len(m.egress); before = bytes(m.table); o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag == 'C':
            viol |= ck.check(m)
            if live == 'X6' and t == when('3 Jan 00:00'): m = resume(m, 5)
            elif switch == 'all' or restart and t == when('4 Jan 00:00'): m = resume(m)
        elif tag:
            w, want = tag; cat = struct.unpack_from('<H', b, 20)[0]
            if want.startswith('dead'): eq(w, o, ('dead', 11)); eq(w + ' table', bytes(m.table), before)
            elif cat == 2:
                a = Model(R, p); a.table = bytearray(m.table); s = a.auth(0); k = struct.unpack_from('<I', b, 68)[0] - p.approval(0, 0); code = s.decision_log >> 4 * (k - s.window_base) & 15
                eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1) if want == 'approved, emitted' else ('accepted', int(want.split()[-1]), 0))
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    v = Model(R, p)
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        for r in rows:
            v.table = bytearray(at[when(r[0])]); q = v.slot(int(r[1])); l = v.ledger(0); s = v.auth(0)
            for f, x in zip(h[2:], r[2:], strict=True):
                got = getattr(q if h.index(f) < 11 else l if f != 'open_to_buy' else s, f)
                eq((r[0], f), got, num(x.split()[0]))
                if f == 'state': eq((r[0], 'name'), ['PENDING', 'OPEN', 'CLEARED', 'DECLINED', 'EXPIRED', 'REVERSED'][got], x.split('`')[1])
    for t, sl, rest in re.findall(r'^After the TICK of (.*?), slot (\d+) has (.*)\.$', body, re.M):
        v.table = bytearray(at[when(t)])
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((t, f), getattr(v.slot(int(sl)), f), num(x))
    v.table = bytearray(m.table)
    for sl, rest in re.findall(r'^`statement\(.*?\)`, slot (\d+): (.*)\.$', body, re.M):
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((sl, f), getattr(v.slot(int(sl)), f), num(x))
    eq('recon', v.world.recon_breaks, 0); eq('invariants', viol, set()); return n, bad, m
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; text = open(f[0] if f else FILE).read(); tot = 0; allbad = []; ex = examples(text)
    for name, title, body in ex:
        if name == 'X4':
            for h, rows in tables(body):
                for R, N, hd, o in rows:
                    tot += 1
                    try: Model(num(R), Params(2, 21184, 31, num(N), 4, 77, 3000, 4100, num(hd))); got = 'accepted'
                    except Refused: got = 'refused'
                    if got != o: allbad.append((name, R, N, hd, got, o))
            continue
        for sw in (None, 'all'):
            n, bad, m = work(name, body, sw, name if name == 'X6' else None); allbad += bad
            if sw is None: tot += n; plain = bytes(m.table)
            elif bytes(m.table) != plain: allbad.append((name, 'restart at every barrier differs'))
        if name == 'X6' and bytes(work(name, body)[2].table) != plain: allbad.append(('X6', 'not as version 5 throughout'))
        if '-q' not in sys.argv: print(name, n, 'values', 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:20]]
    # known-answer records LIFE-052, 053
    for h, want in (('0c000000000000000060c988eefc6619 07000000080001a01027000000000000 0000000000000000e09c857301000000 00000000000000000000000000000000 01000000070000004d00000023150100' + '00' * 48, 0x73859CE0),
                    ('0d000000000000000060c988eefc6619 07000000040001a0e02e000000000000 0000000000000000f446eebb01000000 00000000000000000000000000000000 01000000070000004d00000023150100 00010000000000000000000000000000' + '00' * 32, 0xBBEE46F4)):
        b = bytes.fromhex(h); print('KAT', len(b), hex(crc(b)), crc(b) == want == struct.unpack_from('<I', b, 40)[0])
