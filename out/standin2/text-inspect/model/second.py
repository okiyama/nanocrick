#!/usr/bin/env python3
"""Second look, head b51bf9ff.  second.py N SEED
VS11 in the new wording, VS12 to VS15 (STANDIN-175 to -178) and INV-023, written here from the lines alone and judged on my model at every barrier of N random streams;
VS12 also without the condition on the record leg (my own X1 of the first look)."""
import sys, collections
from multiprocessing import Pool
from random_v17 import *
u = U
class Ingress:
    """What the lines need of the records: per approval the amounts named by accepted decision, record and late answer; owners; the condition of INV-023."""
    def __init__(s): s.am = collections.defaultdict(set); s.am0 = collections.defaultdict(set); s.own = set(); s.open = {}; s.rec = set(); s.first = {}; s.ok = True
    def feed(s, p, r, accepted, emitted):
        if r[22] == TICK and accepted and s.open: s.ok = False
        if r[22] != 1 or not accepted: return
        k, h, x = u(r, 20, 2), u(r, 68, 4), u(r, 24, 8); a = (h - p.approval(0, 0)) // p.N
        if k in (2, 3, 17): s.am[h].add(x)
        if k in (2, 17): s.am0[h].add(x)
        if k == 17:
            if u(r, 78, 2) == 1 + a % p.I: s.own.add(h)
        if k == 2:
            if emitted:
                if h in s.rec: s.ok = False
                s.open[h] = x
        if k == 3:
            if h in s.rec or s.open.pop(h, x) != x: s.ok = False
            s.rec.add(h)
        if k in (2, 17) and len(s.am0[h]) > 1: s.ok = False      # a little stricter than the line: also two decisions of unlike amounts
def judge(p, t, g, loose=False):
    f = lambda h, o, n, sg=False: int.from_bytes(t[64 * h + o:64 * h + o + n], 'little', signed=sg); bad = set()
    for a in range(p.A):
        h = p.auth(a); log, hw, wb = f(h, 16, 8), f(h, 28, 4), f(h, 2, 2); ent = [(p.approval(a, wb + i), log >> 4 * i & 15) for i in range(16) if log >> 4 * i & 15 in (1, 12)]
        am = g.am0 if loose else g.am
        if all(f(q, 0, 1) & 1 and len(am[q]) == 1 for q, _ in ent) and hw != sum(f(q, 4, 4) for q, _ in ent): bad.add('VS12')
        if hw and hw > f(h, 8, 8, True): bad.add('VS13')
        if not f(h, 0, 1) and (hw or ent): bad.add('VS14')
        if any(c_ == 12 and q not in g.own for q, c_ in ent) or any(f(p.approval(a, n), 49, 1) == 12 and p.approval(a, n) not in g.own for n in range(p.N)): bad.add('VS15')
    if g.ok and f(0, 28, 4): bad.add('INV-023')
    return bad
def one2(seed):
    p, recs, _ = make(seed); m = Model(17, p); g = Ingress(); ck = Checker(); c = collections.Counter(streams=1); bad = []
    for r in recs:
        e, d = len(m.egress), len(m.dead); o = m.apply(r); acc = len(m.dead) == d and o not in ('ignored',); g.feed(p, r, acc, len(m.egress) > e)
        if o == 'checkpoint':
            c['barriers'] += 1; t = bytes(m.table)
            for x in judge(p, t, g): bad.append((seed, x))
            for x in judge(p, t, g, True) - judge(p, t, g): c['reported by my first form of VS12 alone'] += 1
            for x in ck.check(m): bad.append((seed, x))
            c['barriers with INV-023 judged'] += g.ok; c['barriers with something reserved'] += any(m.auth(a).holds_window for a in range(p.A)); c['with a 12 in a log'] += any(m.auth(a).decision_log >> 4 * i & 15 == 12 for a in range(p.A) for i in range(16))
    c['breaks'] += m.world.standin_breaks
    return c, bad
def vs12_case():
    K = dict(LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5, STANDIN_DAY2_SUM=75000, STANDIN_DAY3_SUM=75000, STANDIN_DAY4_SUM=75000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
    p = Params(A=1, START_DAY=21184, DAYS=9, N=40, I=1, RUN_TAG=7, **K); m = Model(17, p); T = m.START_NS; g = Ingress()
    for r in (account_open(p, 0, T - H, 50000, 1), tick(T), auth_decide(p, 0, 0, T + H // 2, 10000), auth_record(p, 0, 0, T + H // 2, 10001), checkpoint(T + H // 2, 1)): e = len(m.egress); m.apply(r); g.feed(p, r, True, len(m.egress) > e)
    q = m.approval(0, 0); print('decision 10,000, record leg 10,001, barrier before the step: reserved', m.auth(0).holds_window, 'recorded', q.request_amount, '| my first form reports', sorted(judge(p, bytes(m.table), g, True)) or 'nothing', '| STANDIN-175 reports', sorted(judge(p, bytes(m.table), g)) or 'nothing')
if __name__ == '__main__':
    n, s0 = int(sys.argv[1]), int(sys.argv[2]); vs12_case(); tot = collections.Counter(); bad = []
    with Pool(2) as pool:
        for c, b in pool.imap_unordered(one2, range(s0, s0 + n), 2): tot += c; bad += b
    print(dict(tot), '| reported on the right model:', bad[:8] or 'nothing')
