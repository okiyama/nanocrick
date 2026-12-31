#!/usr/bin/env python3
"""Which of the author's misreadings (all, or the silent ones) and of mine do cheap relations on the saved table catch?
X0  INV-023 as the text bounds it (recon_breaks = 0, where its condition on the stream holds)
X1  per account at any barrier: AUTH[28..32] = sum of APPROVAL[4..8] over the log entries 1 and 12, judged where each such approval has legs bit 0 and
    no late answer in the stream names another amount than its request
X2  per account at any barrier: AUTH[28..32] = 0 or AUTH[28..32] <= AUTH[8..16] as i64
X3  per account at any barrier: AUTH[0] = 0 implies AUTH[28..32] = 0 and no log entry 1 or 12
X4  with ingress: each log entry 12 and each response 12 has an accepted late answer of the account's issuer before the barrier"""
import sys, os, collections
AUTH = os.environ.get('AUTH_DIR') or os.path.join(os.path.dirname(os.path.abspath(__file__)), '../tree/gym/card-year/third-model/stand-in-complete')
sys.path[:0] = [AUTH, os.path.join(AUTH, '../stand-in'), os.path.join(AUTH, '../mid-year-rule'), os.path.join(AUTH, '../approval-life')]
import complete_check as c, complete_streams as st, complete_examples as ex, complete_a
from standin_check import life
u = c.u
def clean023(d, recs):
    m = c.new_a(d); amt, rec, opened = {}, {}, {}
    for r in recs:
        n = len(m.egress); got = m.push(r)
        if r[22] == complete_a.TICK if hasattr(complete_a, 'TICK') and isinstance(complete_a.TICK, int) else r[22] == 1 and False: pass
        if r[22] == 1 and not got.startswith('dead'):
            k, a, x = u(r, 20, 2), u(r, 68, 4), u(r, 24, 8)
            if k == 2: amt.setdefault(a, x)
            if k == 17 and amt.get(a) not in (None, x): return False
            if k == 2 and len(m.egress) > n: opened[a] = x
            if k == 3:
                if a in rec: return False
                rec[a] = x
                if a in opened and opened.pop(a) != x: return False
        elif r[22] not in (1, 0xFF) and opened: return False
    return True
def other_amount(recs):
    a, bad = {}, set()
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 2: a.setdefault(u(r, 68, 4), u(r, 24, 8))
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 17 and a.get(u(r, 68, 4)) != u(r, 24, 8): bad.add(u(r, 68, 4))
    return bad
def cheap(d, recs, make):
    x, base, bad = make(d), c.new_a(d), set(); ok023 = clean023(d, recs); oth = other_amount(recs); lates = set(); P0 = base.P0; A, N, I = d['A'], d['N'], base.I
    for r in recs:
        got = base.push(r); x.push(r)
        if r[22] == 1 and u(r, 20, 2) == 17 and d['R'] == 17 and not got.startswith('dead') and u(r, 78, 2) == 1 + (u(r, 16, 4) - 1) % I: lates.add(u(r, 68, 4))
        if r[22] != 0xFF or got == 'ignored': continue
        t = life.table(x); f = lambda h, o, n, s=False: int.from_bytes(t[64 * h + o:64 * h + o + n], 'little', signed=s)
        if ok023 and f(0, 28, 4): bad.add('X0')
        for a in range(A):
            h = 1 + a; log, hw, wb = f(h, 16, 8), f(h, 28, 4), f(h, 2, 2); ent = [(P0 + a * N + wb + i, log >> 4 * i & 15) for i in range(16) if log >> 4 * i & 15 in (1, 12)]
            if all(e[0] < P0 + a * N + N and f(e[0], 0, 1) & 1 and e[0] not in oth for e in ent) and sum(f(e[0], 4, 4) for e in ent) != hw: bad.add('X1')
            if hw and hw > f(h, 8, 8, True): bad.add('X2')
            if not f(h, 0, 1) and (hw or ent): bad.add('X3')
            if any(e[1] == 12 and e[0] not in lates for e in ent) or any(f(P0 + a * N + n, 49, 1) == 12 and P0 + a * N + n not in lates for n in range(min(N, max(0, wb - 40)), min(N, wb + 16))): bad.add('X4')
    return bad
SILENT = 3, 4, 2, 17, 9, 11, 7, 6, 5, 10, 12, 16, 46, 48, 51, 53    # the author's sixteen that pass every invariant
if __name__ == '__main__':
    n, part, of = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
    import random_v17
    seeds = [s for k in range(n) for s in (4 * k + 3, st.AIMED + k, 4 * k)]; cases = [st.make(s) for s in seeds]
    reg = [i for i, s in enumerate(seeds) if s % 4 == 3 and s < st.AIMED]
    right = collections.Counter()
    for i, (d, recs) in enumerate(cases):
        if i % of == part: right.update(cheap(d, recs, c.new_a) or {'none'}); right['INV-023 applies'] += clean023(d, recs)
    print('right model:', dict(right), 'of', len(range(part, len(cases), of)), flush=True)
    for what, *pairs in ([c.W[i] for i in SILENT] if len(sys.argv) > 4 else c.W)[part::of]:
        mod = c.plant(pairs); make = lambda d: c.new_b(d, mod); got, old, diff = collections.Counter(), collections.Counter(), 0
        for i, (d, recs) in enumerate(cases):
            try:
                if c.state(c.played(make, d, recs)[0]) == c.state(c.played(c.new_a, d, recs)[0]): continue
                diff += 1
                if diff > 25: break
                b = cheap(d, recs, make); got.update(b)
                if i in reg: got.update(k + ' in a well-formed stream' for k in b)
            except c.STOPS: got['stops'] += 1
        print(f'{what} | differs on {min(diff, 25)} | ' + ', '.join(f'{k} {v}' for k, v in sorted(got.items())), flush=True)
