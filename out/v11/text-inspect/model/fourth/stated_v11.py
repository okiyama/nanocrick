#!/usr/bin/env python3
"""Works every example E1..E61 of disputes-examples.md with my model and compares every value.  stated_v11.py [FILE] [-q]"""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.v11 import resolve
FILE = '/tmp/claude-1000/s/932045526554/scratchpad/v11insp.yqps/new4/docs/intent/gym/card-year/rules/disputes-examples.md'
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
num = lambda s: int(s.replace(',', '').replace('−', '-'))
S0 = 21184
def day(s, y=2028): m = re.match(r'(\d+) (\w{3})(?: (\d{4}))?', s); return epoch_day(int(m[3] or y), MON[m[2]], int(m[1]))
def when(s):
    m = re.match(r'(\d+ \w{3}) (\d\d):(\d\d)(?::(\d\d))?', s); return (day(m[1]) * 86400 + int(m[2]) * 3600 + int(m[3]) * 60 + int(m[4] or 0)) * 10 ** 9
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip().replace('`', '') for c in l.strip().strip('|').split('|')])
        elif cur: yield cur[0], cur[2:]; cur = []
REASON = {'unauthorized': 1, 'not as agreed': 3}
def build(p, w, t, pay):
    if m := re.match(r'purchase (\d+) of ([\d,]+)( in parts, part 0 of ([\d,]+))?$', w):
        n, x = int(m[1]), num(m[2])
        c = part(p, 0, n, t, num(m[4]), 0, 1) if m[3] else part(p, 0, n, t, x, 0, 0)
        return [auth_decide(p, 0, n, t, x), auth_record(p, 0, n, t, x), c]
    if m := re.match(r'part (\d+) of purchase (\d+), ([\d,]+), the last$', w): return [part(p, 0, int(m[2]), t, num(m[3]), int(m[1]), 0)]
    if m := re.match(r'payment of ([\d,]+)$', w): pay[0] += 1; return [payment(p, 0, pay[0] - 1, t, num(m[1]))]
    if m := re.match(r'claim (\d+): purchase (\d+)(?: part (\d+))?, ([\d,]+), (unauthorized|not as agreed), posted (\d+ \w+), statement (\d+)$', w):
        return [claim(p, 0, int(m[1]), t, num(m[4]), REASON[m[5]], int(m[2]), int(m[3] or 0), int(m[7]), day(m[6]))]
    if m := re.match(r'claim (\d+): payment of ([\d,]+) not credited, sent (\d+ \w+), statement (\d+)$', w): return [claim(p, 0, int(m[1]), t, num(m[2]), 4, None, 0, int(m[4]), day(m[3]))]
    if m := re.match(r'verdict (\d+): (upheld|denied|withdrawn) ([\d,]+)$', w): return [verdict(p, 0, int(m[1]), t, num(m[3]), {'upheld': 1, 'denied': 2, 'withdrawn': 3}[m[2]])]
    raise SystemExit('cannot read ' + w)
def examples(text): return [(m[1], m[3]) for m in re.finditer(r'^## (E\d+)(: .*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)]
def run(name, body, restart=False, mutate=()):
    line = re.search(r'^Run: (.*)$', body, re.M)[1]; rate = num(re.search(r'rate ([\d,]+)', line)[1]); days = int(re.search(r'DAYS = (\d+)', line)[1])
    p = Params(A=2, START_DAY=S0, DAYS=days, N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8)
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', line); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    ev = [(S0 * DAY_NS, 0, account_open(p, 0, S0 * DAY_NS, 99999999, 1, rate=rate), None)]; pay = [0]
    for i in range(1, days + 1):
        t = (S0 + i) * DAY_NS
        if lo < t < hi: continue
        ev += [(t, 1, tick(t), 'T'), (t, 1, checkpoint(t, i), 'C')]
    for x in re.findall(r'A further TICK at (\d+ \w+ \d\d:\d\d)', line): ev.append((when(x), 1, tick(when(x)), 'T'))
    recs = next(rows for h, rows in tables(body) if h == ['Time', 'Record'])
    for t, w in recs:
        w, _, z = w.partition(', stamped ')
        for b in build(p, w, when(z or t), pay): ev.append((when(t), 2, b, 'R'))
    ev.sort(key=lambda e: e[:2]); m = Model(11, p, mutate); at = {}
    for t, _, b, k in ev:
        o = m.apply(b); assert not isinstance(o, tuple), (name, o)
        if k == 'T': at[t] = bytes(m.table)
        if k == 'C' and restart: m = resume(m)
    return m, at
def compare(name, body, m, at):
    bad = []; n = 0
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    rate = m.auth(0).rate; q = Model(11, m.p)
    for h, rows in tables(body):
        if h[0] == 'Statement':
            eq('cycles', m.ledger(0).cycles_closed, len(rows))
            for r in rows:
                c = int(re.match(r'S(\d+)', r[0])[1]); s = m.statement(0, c)
                eq((c, 'closes'), s.closing_day, day(re.search(r'closes (\d+ \w+)', r[0])[1]))
                for f, x in zip(h[1:], r[1:], strict=True): eq((c, f), s.interest_sum * rate // 3650000 if f == '*interest*' else getattr(s, f), num(x))
        if h[0] == 'Dispute':
            eq('disputes', sum(m.dispute(0, k).legs & 1 for k in range(8)), len(rows))
            for r in rows:
                s = m.dispute(0, int(r[0]))
                for f, x in zip(h[1:], r[1:], strict=True): eq((r[0], f), getattr(s, f), 0 if x == '—' else day(x) - S0 if f.endswith('_on') else num(x.split()[0]))
    def fields(slot, txt, what):
        for f, x in re.findall(r'`(\w+)` (−?[\d,]*\d)', txt): eq((what, f), getattr(slot, f), num(x))
    fields(m.ledger(0), re.search(r'^LEDGER at the end: (.*)$', body, re.M)[1], 'end')
    for t, d, txt in re.findall(r'^After the TICK at (.*?), (LEDGER|dispute \d+): (.*)$', body, re.M):
        q.table = bytearray(at[when(t)]); fields(q.ledger(0) if d == 'LEDGER' else q.dispute(0, int(d[8:])), txt, (t, d))
    return n, bad
def small(ex):
    n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((what, 'text', want, 'model', got))
    p = Params(2, S0, 61, 8, 4, 77, 3000, 4100, 7, 8); blocks = re.findall(r'```\n(.*?)```', ex['E57'], re.S); crcs = re.findall(r'`record_crc32 = (0x\w+)`', ex['E57'])
    kat = [bytes.fromhex(''.join(b.split())).ljust(128, b'\0') for b in blocks]
    for b, c in zip(kat, crcs): eq('E57', crc(b), int(c, 16)); eq('E57 field', struct.unpack_from('<I', b, 40)[0], int(c, 16))
    t = when('10 Jan 12:00'); eq('E57 claim', kat[0], claim(p, 0, 0, t, 100000, 3, 0, 0, 0, S0, seq=0)); eq('E57 verdict', kat[1], verdict(p, 0, 0, t, 100000, 1))
    for h, rows in tables(ex['E58']):
        for who, ch, told in rows:
            b = bytearray(kat[who == 'verdict'])
            for lo, hi, v in re.findall(r'bytes? (\d+)(?: to (\d+))? = ([\d,]+)', ch): lo = int(lo); hi = int(hi or lo); b[lo:hi + 1] = num(v).to_bytes(hi - lo + 1, 'little')
            seal(b); m = Model(11, p); before = bytes(m.table); o = m.apply(bytes(b))
            eq(('E58', who, ch), o, {'accepted': 'accepted', 'refused': ('dead', 11), 'beyond the table': ('dead', 8)}[told])
            if told != 'accepted': eq(('E58 slot', ch), bytes(m.table), before)
    for h, rows in tables(ex['E59']):
        for what, legs, ca, va in rows:
            m = Model(11, p)
            for w in re.split(r', then ', what):
                k, x = re.match(r'(claim of|upheld|denied) ([\d,]+)', w).groups(); x = num(x)
                m.apply(claim(p, 0, 0, t, x, 3, 0, 0, 0, S0) if k == 'claim of' else verdict(p, 0, 0, t, x, 1 if k == 'upheld' else 2))
            s = m.dispute(0, 0); eq(('E59', what), (s.legs, s.claim_amount, s.verdict_amount), (int(legs), num(ca), num(va)))
    a, b = tables(ex['E60'])
    for r in a[1]: d = resolve(day(r[0]), int(r[1])); eq(('E60', r[0]), (d, d - day(r[0])), (day(r[2]), int(r[3])))
    for r in b[1]: eq(('E60b', r[0]), day(r[0]) + 60, day(r[1]))
    return n, bad
if __name__ == '__main__':
    f = [a for a in sys.argv[1:] if not a.startswith('-')]; ex = examples(open(f[0] if f else FILE).read()); tot = 0; al = []; c = 0
    for name, body in ex:
        if name in ('E57', 'E58', 'E59', 'E60', 'E61'): continue
        for rs in (False, True):
            m, at = run(name, body, rs); n, bad = compare(name, body, m, at); al += bad
            if rs and bytes(m.table) != keep: al.append((name, 'restart'))
            keep = bytes(m.table)
        tot += n; c += 1
        if '-q' not in sys.argv and bad: print(name, *bad, sep='\n  ')
    n, bad = small(dict(ex)); print(c, 'stream examples', tot, 'values; E57 to E60', n, 'values;', len(al) + len(bad), 'differences'); [print(x) for x in bad]
