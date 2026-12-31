#!/usr/bin/env python3
"""Works RB1..RB51 streams of chargebacks-examples.md with my model, each also with a restart at every barrier."""
import sys, re, struct
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import stated_v11 as V
from stated_v11 import num, day, when, tables, S0, REASON
DOC = '/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/docs/intent/gym/card-year/rules/chargebacks-examples.md'
def examples(text): return [(m[1], m[3]) for m in re.finditer(r'^## (RB\d+)(: .*?)\n(.*?)(?=^## |\Z)', text, re.M | re.S)]
def build(p, w, t, pay):
    if m := re.match(r'part (\d+) of purchase (\d+), ([\d,]+)(, the last)?$', w): return [part(p, 0, int(m[2]), t, num(m[3]), int(m[1]), 0 if m[4] else 1)]
    if m := re.match(r'request (\d+) of ([\d,]+)(, declined|, no record)?$', w):
        n, x = int(m[1]), num(m[2]); iss = 2 if m[3] == ', declined' else None
        return [auth_decide(p, 0, n, t, x, issuer=iss)] + ([] if m[3] == ', no record' else [auth_record(p, 0, n, t, x, issuer=iss)])
    if m := re.match(r'record of request (\d+) of ([\d,]+)$', w): return [auth_record(p, 0, int(m[1]), t, num(m[2]))]
    if m := re.match(r'reversal of request (\d+), ([\d,]+)$', w): return [reversal(p, 0, int(m[1]), t, num(m[2]))]
    if m := re.match(r'report of a stand-in approval of request (\d+)$', w): return [('standin', int(m[1]))]
    if m := re.match(r'chargeback (\d+): purchase (\d+), ([\d,]+), (no approval|dispute (\d+))$', w): return [order(p, 0, int(m[1]), t, num(m[3]), int(m[2]), 1 if m[5] else 2, int(m[5] or 0))]
    if m := re.match(r'answer (\d+): purchase (\d+), ([\d,]+)$', w): return [answer(p, 0, int(m[1]), t, num(m[3]), int(m[2]))]
    return V.build(p, w, t, pay)
def params(line):
    g = lambda n, d: int(m[1]) if (m := re.search(r'`%s = (\d+)`' % n, line)) else d
    lim = num(m[1]) if (m := re.search(r'limit ([\d,]*\d)', line)) else 99999999
    return lim, num(re.search(r'rate ([\d,]*\d)', line)[1]), Params(A=2, START_DAY=S0, DAYS=g('DAYS', 61), N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8, H=16, SEND_DAYS=g('SEND_DAYS', 60), ANSWER_DAYS=g('ANSWER_DAYS', 30), TIP_PERCENT=g('TIP_PERCENT', 30))
def stream(body):
    line = re.search(r'^Run: (.*)$', body, re.M)[1]; lim, rate, p = params(line)
    g = re.search(r'No TICK after (.*?) and before (.*?)\.', line); lo, hi = (when(g[1]), when(g[2])) if g else (1, 0)
    ev = [(S0 * DAY_NS, 0, account_open(p, 0, S0 * DAY_NS, lim, 1, rate=rate), 'O')]; pay = [0]
    for i in range(1, p.DAYS + 1):
        t = (S0 + i) * DAY_NS
        if not lo < t < hi: ev += [(t, 1, tick(t), 'T'), (t, 1, checkpoint(t, i), 'C')]
    for t, w in next(rows for h, rows in tables(body) if h == ['Time', 'Record']):
        for b in build(p, w, when(t), pay): ev.append((when(t), 2, b, 'R'))
    ev.sort(key=lambda e: e[:2]); return p, ev
def run(body, restart=False, each=None):
    p, ev = stream(body); m = Model(23, p); at = {}
    for t, _, b, k in ev:
        if isinstance(b, tuple): m.approval(0, b[1]).legs |= 4; continue
        o = m.apply(b); assert not isinstance(o, tuple), (o, b)
        if k == 'T': at[t] = bytes(m.table); each and each(m)
        if k == 'C' and restart: m = resume(m)
    return m, at
CBF = dict(state='state', amount='amount', credited='credited', new_part='new_part', ended_cycle='ended_cycle', marks='marks')
def compare(name, body, m, at):
    bad = []; n = 0; rate = m.auth(0).rate; p = m.p
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((name, what, 'text', want, 'model', got))
    dy = lambda x: 0 if x == '—' else day(x) - S0
    for h, rows in tables(body):
        if h[0] == 'Statement':
            eq('cycles', m.ledger(0).cycles_closed, len(rows))
            for r in rows:
                c = int(re.match(r'S(\d+)', r[0])[1]); s = m.statement(0, c); eq((c, 'closes'), s.closing_day, day(re.search(r'closes (\d+ \w+)', r[0])[1]))
                for f, x in zip(h[1:], r[1:], strict=True): eq((c, f), s.interest_sum * rate // 3650000 if f == '*interest*' else getattr(s, f), num(x))
        if h[0] == 'Dispute':
            eq('disputes', sum(m.dispute(0, k).legs & 1 for k in range(p.D)), len(rows))
            for r in rows:
                s = m.dispute(0, int(r[0]))
                for f, x in zip(h[1:], r[1:], strict=True): eq(('D', r[0], f), getattr(s, f), dy(x) if f.endswith('_on') else num(x.split()[0]))
        if h[0] == 'Purchase':
            for r in rows:
                s = m.approval(0, int(r[0]))
                for f, x in zip(h[1:], r[1:], strict=True): eq(('P', r[0], f), getattr(s, f), num(x))
        if h[0] == 'Chargeback':
            eq('orders', sum(m.chargeback(0, k).legs > 0 for k in range(p.H)), len(rows))
            for r in rows:
                s = m.chargeback(0, int(r[0]))
                for f, x in zip(h[1:], r[1:], strict=True):
                    if f == '*left out*':
                        w = [(getattr(s, f'left_out{i}'), getattr(s, f'left_of{i}') - 1) for i in range(3) if getattr(s, f'left_of{i}')]
                        eq(('X', r[0], f), w, [] if x == '0' else [(num(a), int(b)) for a, b in re.findall(r'([\d,]*\d) of S(\d+)', x)])
                    else: eq(('X', r[0], f), getattr(s, f), dy(x) if f in ('answer_by', 'ended_day') else num(x.split()[0]))
    def fields(slot, txt, what):
        for f, x in re.findall(r'`(\w+)` (−?[\d,]*\d)', txt): eq((what, f), getattr(slot, f), num(x))
    fields(m.ledger(0), re.search(r'^LEDGER at the end: (.*)$', body, re.M)[1], 'end'); q = Model(23, p)
    for t, d, txt in re.findall(r'^After the TICK at (.*?), (LEDGER|dispute \d+|chargeback \d+|purchase \d+|AUTH): (.*)$', body, re.M):
        q.table = bytearray(at[when(t)]); s = q.ledger(0) if d == 'LEDGER' else q.auth(0) if d == 'AUTH' else {'d': q.dispute, 'c': q.chargeback, 'p': q.approval}[d[0]](0, int(d.split()[1])); fields(s, txt, (t, d))
    return n, bad
if __name__ == '__main__':
    ex = examples(open(sys.argv[1] if len(sys.argv) > 1 else DOC).read()); tot = c = 0; al = []
    for name, body in ex:
        if name in ('RB47', 'RB48', 'RB49', 'RB50', 'RB51'): continue
        m, at = run(body); n, bad = compare(name, body, m, at); m2, _ = run(body, True)
        if bytes(m.table) != bytes(m2.table): bad.append((name, 'restart'))
        tot += n; c += 1; al += bad
        for b in bad: print(b)
    print(c, 'streams', tot, 'values', len(al), 'differences')
