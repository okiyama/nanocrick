#!/usr/bin/env python3
"""Works every example N, O, L, R, X of account-changes-examples.md with my model and compares every value the file states.  stated_v24.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import cardrules.model as MM
FILE = '/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw/c3/docs/intent/gym/card-year/rules/account-changes-examples.md'
H = 3600 * 10 ** 9; MIN = 60 * 10 ** 9; MON = dict(Jan=1, Feb=2, Mar=3)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
def when(s):
    d, mo, h, mi = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)$', s).groups()
    return (epoch_day(2028, MON[mo], int(d)) * 86400 + int(h) * 3600 + int(mi) * 60) * 10 ** 9
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip() for c in l.strip().strip('|').split('|')])
        elif cur: yield [h.strip('`') for h in cur[0]], cur[2:]; cur = []
def examples(text): return re.findall(r'^## ([NOLRX]\d+): (.*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)
def raw(b): b = bytearray(b); b[40:44] = bytes(4); seal(b); return bytes(b)
def build(p, w, t):
    w = w.replace('`', ''); kw = dict(merchant=77, mcc=5411); base = p.approval(0, 0)
    if w == '—': return []
    k, _, rest = w.partition(': ')
    sl = re.search(r'slots? (\d+)(?: to (\d+))?', rest); x = lambda: num(re.search(r'([−\d,]*\d)$', rest)[1]); a0 = lambda s: divmod(s - base, p.N)
    if k.startswith('AUTH_DECIDE'):
        lo = int(sl[1]); hi = int(sl[2] or lo); out = []
        for i, s in enumerate(range(lo, hi + 1)):
            a, n = a0(s); out.append(auth_decide(p, a, n, t + i, x(), **kw))
            if 'AUTH_RECORD' in k: out.append(auth_record(p, a, n, t + i, x(), **kw))
        return out
    if k == 'AUTH_RECORD': a, n = a0(int(sl[1])); return [auth_record(p, a, n, t, x(), **kw)]
    if k == 'LIMIT_SET': return [limit_set(p, int(sl[1]) - 1, t, x())]
    if k == 'PAYMENT': return [payment(p, int(sl[1]) - 1 - p.A, int(re.search(r'number (\d+)', rest)[1]), t, x())]
    if k == 'REVERSAL': a, n = a0(int(sl[1])); return [reversal(p, a, n, t, x(), **kw)]
    if k == 'CLEARING':
        a, n = a0(int(sl[1])); q = re.search(r'part (\d+), more (\d)', rest)
        return [part(p, a, n, t, x(), int(q[1]) if q else 0, int(q[2]) if q else 0, **kw)]
    if k == 'ACCOUNT_OPEN': return [account_open(p, int(sl[1]) - 1, t, num(re.search(r'limit ([\d,]*\d)', rest)[1]), int(re.search(r'cycle day (\d+)', rest)[1]))]
    if k == 'ACCOUNT_CHANGE':
        s = int(sl[1]); acct = re.search(r'account_slot (\d+)', rest); tail = b'\1' if 'payload[5] 1' in rest else b''
        base = 1 + p.A * (2 + p.C + p.N); kind = 1 if 'credit limit' in rest else 2 if 'request limit' in rest else int(re.search(r'kind (\d)', rest)[1])
        return [pack(0, t, s, 21, 1, 0xA0, x(), struct.pack('<IB', int(acct[1]) if acct else 1, kind) + tail)]
    raise SystemExit('cannot read ' + w)
FIELD = dict(credit_limit='A', request_limit='A', cycle_requests='A', limit_next='A', open_to_buy='A', posted_balance='L', confirmed_holds='L')
def run(name, body, every=False, mutate=(), only24=False):
    head = (re.search(r'^Run: (.*)$', body, re.M) or ['', ''])[1] + ' ' + re.search(r'Starts: .*$', body, re.M)[0]
    g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', head)[1]) if f'`{n} =' in head else d
    R = g('R', 24); p = Params(2, 21184, g('DAYS', 31), g('N', 4), 4, 77, 3000, 4100, 7, g('Q', 8)); cyc = re.search(r'cycle day (\d+)', head); cyc = int(cyc[1]) if cyc else 28
    t0 = p.START_DAY * DAY_NS; ev = []; n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    if 'nothing' not in head.split('Starts:')[1]: ev.append((t0 - 12 * H, 1, account_open(p, 0, t0 - 12 * H, 100000, cyc), None))
    if 'owes 60,000' in head:
        t = t0 + 9 * H + 30 * MIN; ev += [(t, 1, b, None) for b in (auth_decide(p, 0, 0, t, 60000), auth_record(p, 0, 0, t, 60000), clearing(p, 0, 0, t, 60000))]
    if 'holds 20,000' in head: t = t0 + 9 * H + 40 * MIN; ev += [(t, 1, b, None) for b in (auth_decide(p, 0, 1, t, 20000), auth_record(p, 0, 1, t, 20000))]
    t = t0
    while t <= t0 + p.DAYS * DAY_NS:
        ev.append((t, 0, tick(t), 'T'))
        if t % DAY_NS == 0: ev.append((t, 0, 'C', 'C'))
        t += H
    rows = []; view = []
    for h, rr in tables(body):
        if h[0] != 'At': continue
        for r in rr:
            t = when(r[0]); rows.append((h, r, t))
            if 'CHECKPOINT' in r[1]: ev.append((t, 1, 'C', 'kill')); continue
            m0 = re.match(r'`TICK`, stamped (.*)$', r[1])
            if m0: ev.append((t, 1, tick(when(m0[1])), ('T?', r[2]))); continue
            for b in build(p, r[1], t): ev.append((t, 1, b, (r[1], r[2])))
    ev.sort(key=lambda e: e[:2])
    sw = 'Version 4 applies' in head; m = Model(4 if sw else R, p, mutate); ck = Checker(); viol = set(); at = {}; ep = 0
    for t, _, b, tag in ev:
        if b == 'C': ep += 1; b = checkpoint(t, ep)
        eg = len(m.egress); before = bytes(m.table); s = m.auth(0); lg = s.decision_log; o = m.apply(b)
        if tag == 'T': at[t] = bytes(m.table)
        elif tag in ('C', 'kill'):
            viol |= {x[0] for x in ck.check(m)}
            if every or tag == 'kill' or f'ends after the CHECKPOINT of 4 Jan 00:00' in body and t == when('4 Jan 00:00'): m = resume(m)
            if sw and t == when('3 Jan 00:00'): m = resume(m, 5)
        elif tag:
            w, want = tag
            if want.startswith('dead'): eq(w, o, ('dead', int(want.split()[-1]))); eq(w + ' table', bytes(m.table), before)
            elif want == 'ignored': eq(w, bytes(m.table)[64:], before[64:])
            elif 'AUTH_DECIDE' in w:
                if b[20] == 2:
                    k = struct.unpack_from('<I', b, 68)[0] - p.approval(0, 0) - m.auth(0).window_base; code = m.auth(0).decision_log >> 4 * k & 15 if k >= 0 else None
                    if want == 'approved, emitted': eq(w, (o, code, len(m.egress) - eg), ('accepted', 1, 1))
                    elif want == 'dropped': eq(w, (o, len(m.egress) - eg), ('accepted', 0))
                    else: eq(w, (o, code, len(m.egress) - eg), ('accepted', int(want.split()[-1]), 0))
                else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
            else: eq(w, (o, len(m.egress) - eg), ('accepted', 0))
    def fields(tab, slot):
        k = m.table; m.table = bytearray(tab)
        try: return m.slot(slot).fields()
        finally: m.table = k
    for i, (h, r, t) in enumerate(rows):
        w = t if '—' in r[1] else (t // H + 1) * H; f = {**fields(at[w], 1), **{k: v for k, v in fields(at[w], 3).items() if k in ('posted_balance', 'confirmed_holds')}}
        for c, x in zip(h[3:], r[3:], strict=True):
            if x: eq((r[0], c), f[c], num(x))
        if not any(r[3:]): assert i + 1 < len(rows) and (rows[i + 1][2] // H) == t // H, (name, r)
    for h, rr in tables(body):
        if h[0] == 'Slot':
            for r in rr:
                f = fields(m.table, int(r[0]))
                for c, x in zip(h[1:], r[1:], strict=True): eq((r[0], c), f[c], num(x))
    pre = re.findall(r'^After the TICK of (.*?), slot (\d+) has (.*)\.$', body, re.M)
    for t, s, rest in pre:
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((t, f), fields(at[when(t)], int(s))[f], num(x))
    for s, rest in re.findall(r'^At the end, slot (\d+) (.*)\.$', body, re.M):
        if rest == 'is empty': eq((s, 'empty'), any(m.table[int(s) * 64:int(s) * 64 + 64]), False); continue
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((s, f), fields(m.table, int(s))[f], num(x))
    for s, rest in re.findall(r'^`statement\(.*?\)`, slot (\d+): (.*)\.$', body, re.M):
        for f, x in re.findall(r'`(\w+)` ([\d,]*\d)', rest): eq((s, f), fields(m.table, int(s))[f], num(x))
    for t, rest in re.findall(r'^Asked after the TICK of (.*?): (.*)\.$', body, re.M):
        k = m.table; m.table = bytearray(at[when(t)]); got = m.asked(0); m.table = k; w = re.findall(r'`(\w+)` (−?[\d,]*\d)', rest); assert len(w) == 4, rest
        for f, x in w: eq((t, f), got[f], num(x))
    if not mutate: eq('recon', m.world.recon_breaks, 1 if 'slot 0 has `recon_breaks` 1' in body else 0); eq('invariants', viol, set())
    m.viol = viol
    return n, bad, m
def x1(body):
    bad = []; k = 0; MM.bytearray = lambda n: b''
    for h, rows in tables(body):
        for r in rows:
            v = dict(zip(['R', 'A', 'N', 'Q'], map(num, r[:4]))); k += 1; R = v.pop('R')
            try: Model(R, Params(v['A'], 21184, 31, v['N'], 4, 77, 3000, 4100, 7, v['Q'])); got = 'accepted'
            except Refused: got = 'refused'
            if got != r[4]: bad.append(('X1', r, got))
    del MM.bytearray; return k, bad
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; ex = examples(open(f[0] if f else FILE).read()); tot = 0; al = []
    for name, title, body in ex:
        if name == 'X1': n, bad = x1(body)
        else:
            n, bad, m = run(name, body); e = run(name, body, True)
            if bytes(e[2].table) != bytes(m.table): bad.append((name, 'restart at every barrier differs'))
        tot += n; al += bad
        if '-q' not in sys.argv or bad: print(name, n, 'OK' if not bad else bad)
    print(len(ex), 'examples', tot, 'values', len(al), 'differences')
    sp = open(FILE.replace('examples', 'specs')).read()
    for want, h in re.findall(r'`record_crc32 = (0x[0-9A-F]{8})` for the 128-byte record `([0-9a-f ]+)`', sp):
        b = bytes.fromhex(h.replace(' ', '')) + bytes(48); print('KAT', len(b), hex(crc(b)), crc(b) == int(want, 16) == struct.unpack_from('<I', b, 40)[0])
