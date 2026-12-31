#!/usr/bin/env python3
"""Works every example of credit-balance-examples.md with my model and compares every value.  stated_v14.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import stated_v7 as s7, stated_v9 as s9
MON = dict(Jan=1, Feb=2, Mar=3, Apr=4, May=5, Jun=6, Jul=7, Dec=12); s7.MON.update(MON)
from stated_v7 import num, tables, seal2, H
DOCS = '/home/julian/Projects/nanocrick-v14-text/docs/intent/gym/card-year/rules/'; FILE = DOCS + 'credit-balance-examples.md'
def when(s):
    d, mo, h, mi = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)$', s).groups()
    return (epoch_day(2027 if mo == 'Dec' else 2028, MON[mo], int(d)) * 86400 + int(h) * 3600 + int(mi) * 60) * 10 ** 9
def build(p, w, t, acct=None):
    w = w.replace('`', ''); g = re.search(r', stamped (.*)$', w)
    if g: t = when(g[1]); w = w[:g.start()]
    a = 1 if w.endswith(', account 1') else 0; w = re.sub(', account 1$', '', w) if not w.startswith('REFUND:') else w
    m = re.match(r'PAYOUT_REQUEST: slot (\d+)(?:, amount (\d+))?(?:, payload byte (\d+) set to (\d+))?$', w)
    if m: b = ask(p, a, t, int(m[2] or 1), slot=int(m[1])); o, v = m[3], m[4]
    else:
        m = re.match(r'REFUND_TAKE_BACK: slot (\d+), ([\d,]+), reason (\d+)(?:, payload byte (\d+) set to (\d+))?$', w)
        if m: b = take(p, a, 0, t, num(m[2]), int(m[3]), slot=int(m[1])); o, v = m[4], m[5]
        elif re.match('PAYMENT: numbers', w):
            m = re.match(r'PAYMENT: numbers (\d+) to (\d+), ([\d,]+) each$', w); return [('X', payment(p, 0, i, t, num(m[3]))) for i in range(int(m[1]), int(m[2]) + 1)]
        else: return s9.build(p, w, t)
    if o: b = bytearray(b); b[64 + int(o)] = int(v); b = seal2(b)
    return [('Q', b)]
def params(run):
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', run)[1]) if f'`{n} =' in run else d
    return g('R', None), Params(2, 21184, g('DAYS', 60), g('N', 4), 4, 77, 3000, 4100, g('HOLD_DAYS', 7), g('F', 4), g('PAYOUT_DAYS', 5), g('PAYOUT_CYCLES', 6))
def stream(p, run, body):
    t0 = p.START_DAY * DAY_NS; ev = [(t0 - H, 1, 0, account_open(p, 0, t0 - H, 100_000, 1), None)]
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', run); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    for t in range(t0, (p.START_DAY + p.DAYS) * DAY_NS + 1, H):
        if lo < t < hi: continue
        ev.append((t, 0, 0, tick(t), 'T'))
        if t % DAY_NS == 0: ev.append((t, 0, 1, None, 'C'))
    i = 0
    for h, rows in tables(body):
        if h[0] == 'Record at':
            for t, w, o in rows:
                for k, b in build(p, w, when(t)): i += 1; ev.append((when(t), 1, i, b, (w, o)))
    ev.sort(key=lambda e: e[:3]); e = 0; out = []
    for t, r, _, b, tag in ev:
        if tag == 'C': e += 1; b = checkpoint(t, e)
        out.append((t, r, b, tag))
    return out
def books(m, recs):
    """Money by the stream alone against the table: payments taken, first clearing of each part, first refund of each slot, accepted take-backs from the notes, fees from the statements."""
    p = m.p; bad = []; M = 99999999
    for a in range(p.A):
        given = 0; seen = set(); hi = -1; nums = set()
        for num_, x in m.payments_seen.get(a, []):
            if num_ > hi or (num_ not in nums and hi - num_ <= 5): given += x
            hi = max(hi, num_); nums.add(num_)
        given += sum(v[1] for k, v in m.refunds_seen.items() if p.refund(a, 0) <= k < p.refund(a, 0) + p.F)
        for n in range(p.N):
            first = {}
            for no, more, x, t in m.part_seen.get(p.approval(a, n) * 64, []): first.setdefault(no, x)
            given -= sum(first.values())
        l = m.ledger(a); fees = l.cycle_late_fee + sum(m.statement(a, j).late_fee for j in range(m.C))
        back = sum(m.refund(a, w[2]).refund_amount for w in m.noted if w[0] == 'take' and w[1] == a and w[4] is None)
        cash = sum(w[3] for w in m.noted if w[0] == 'pay' and w[1] == a)
        if cash != sum(m.pay(a, y).amount for y in range(1, p.Y)): bad.append((a, 'cash and places'))
        if cash - l.posted_balance != given - back - fees: bad.append((a, cash, l.posted_balance, given, back, fees))
    return bad
def work(name, body, every=False, R=None, p=None, mutate=()):
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R0, p = params(run); R = R or R0; n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    stop = re.search(r'The process ends after the CHECKPOINT of (.*?) and', run)
    m = Model(R, p, mutate); ck = Checker(); viol = set(); at = {}
    for t, _, b, tag in stream(p, run, body):
        eg = len(m.egress); o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag == 'C':
            viol |= ck.check(m)
            if every or stop and t == when(stop[1]): m = resume(m)
        elif tag:
            w, want = tag; cat = struct.unpack_from('<H', b, 20)[0]
            if cat == 2: eq(w, (o, len(m.egress) - eg), ('accepted', 1) if want == 'approved, emitted' else None)
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0) if want in ('dropped', 'approved, emitted') else None)
    v = Model(R, p)
    for h, rows in tables(body):
        if h[0] != 'After the TICK': continue
        for t, sl, rest in rows:
            v.table = bytearray(m.table if t == 'end of the run' else at[when(t)]); q = v.slot(int(sl))
            rest = rest if rest.startswith('`') else '`' + rest
            fs = re.findall(r'`(\w+)` (−?[\d,]*\d)', rest); eq('count', len(fs), rest.count('`') // 2)
            for f, x in fs:
                k = v.auth(int(sl) - p.ledger(0)) if f == 'open_to_buy' and q.k == 'LEDGER' else q
                eq((t, sl, f), getattr(k, f), num(x))
    eq('recon', m.world.recon_breaks, 0); eq('invariants', viol, set()); eq('books', books(m, None), []); return n, bad, m
def single(text, tot, allbad):
    b = dict((x[0], x[2]) for x in s_examples(text))
    for h, rows in tables(b['CX1']):
        for R, days, pd, pc, y, sc in rows:
            tot += 1
            try: m = Model(int(R), q := Params(2, 21184, int(days), 4, 4, 77, 3000, 4100, 7, 4, int(pd), int(pc))); got = (str(q.Y if R == '14' else 0), str(m.slot_count))
            except Refused: got = ('refused',) * 2
            if got != (y, sc): allbad.append(('CX1', R, days, pd, pc, got, y, sc))
    for name, R in (('CX2', 14), ('CX3', 9)):
        for h, rows in tables(b[name]):
            for w, o in rows:
                p = Params(2, 21184, 60, 4, 4, 77, 3000, 4100, 7, 4); m = Model(R, p); t0 = p.START_DAY * DAY_NS
                m.apply(account_open(p, 0, t0 - H, 100000, 1))
                for t in range(t0, t0 + 58 * H + 1, H): m.apply(tick(t))
                b0 = bytes(m.table); tot += 1; r = m.apply(build(p, w, t0 + 58 * H + 20 * 60 * 10 ** 9)[0][1])
                if r != ('accepted' if o == 'dropped' else ('dead', 11)) or (o != 'dropped') != (b0 == bytes(m.table)): allbad.append((name, w, o, r))
    return tot
def s_examples(text): return re.findall(r'^## (C[BX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def main():
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; text = open(f[0] if f else FILE).read(); tot = 0; allbad = []; ex = s_examples(text)
    tot = single(text, tot, allbad)
    for name, title, body in ex:
        if name[1] == 'X': continue
        n, bad, m = work(name, body); allbad += bad; tot += n; n2, bad2, m2 = work(name, body, True); allbad += bad2
        if (m2.table, m2.egress, m2.dead) != (m.table, m.egress, m.dead): allbad.append((name, 'restart at every barrier differs'))
        if '-q' not in sys.argv: print(name, n, 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(allbad), 'differences'); [print(b) for b in allbad[:40]]
    for h, want in (('10000000000000000060181a834b6719190000000e0001a0010000000000000000000000000000005734660c0100000000000000000000000000000000000000' + '01000000' + '00' * 60, 0x0C663457),
                    ('11000000000000000060181a834b6719110000000f0001a0307500000000000000000000000000009351' + '2a5501000000' + '00' * 16 + '0100000002' + '00' * 59, 0x552A5193)):
        b = bytes.fromhex(h); print('KAT', len(b), hex(crc(b)), crc(b) == want == struct.unpack_from('<I', b, 40)[0])
if __name__ == '__main__': main()
