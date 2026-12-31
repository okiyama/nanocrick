#!/usr/bin/env python3
"""Third look. The wider rule (LIFE-164 without the condition EXPIRED for what was reversed) beside the rule of the text: hand cases, VK10, a VK10 with bounds, and
two histories that leave the same slot byte for byte.  wide_v13.py STREAMS SEED [DIR: the author's model directory, for 50 `ending` streams through visit_v13]"""
import sys, collections
sys.dont_write_bytecode = True
from random_v13 import *
import eight_v13 as e8, cardrules.invariants as I
at = e8.at; P = 'claim'; R = 'rev'
OLD = "if fresh and any(ap[n].state == 4 for n in ns) and not any(n in opened for n in ns):"
WIDE = e8.variant((OLD, "if fresh and not any(n in opened for n in ns):\n                ended = any(ap[n].state == 4 for n in ns)"), ("k = min(m.left(q), o.clearing_amount)", "k = min(m.left(q), o.clearing_amount) if ended else 0"))
def vk10(m, a):
    """-> (exact, bounded, judged, judged with a reversal under an ended number)"""
    e = b = True; j = jr = 0
    for r, ns in m.purchases(a).items():
        q = [m.approval(a, n) for n in ns]
        if any(x.state in (0, 3, 4) or x.flags & 1 for x in q): continue
        want = sum(m.first_rec[x.o][2] for x in q); got = sum(x.request_amount for x in q); rev = sum(x.reversed_amount for x in q if x.state != 1)
        j += 1; jr += len(ns) > 1 and rev > 0; e &= got == want; b &= want <= got <= want + rev
    return e, b, j, jr
C = [('G3', [('est', at(1, 9), 0, 30000), (R, at(5, 9), 0, 30000), (R, at(6, 9), 0, 35000), ('ext', at(7, 9), 1, 25000, 0)]),
     ('G4 = W37', [('est', at(1, 9), 0, 30000), (P, at(4, 12), 0, 10000, 0, 1), (R, at(5, 9), 0, 20000), (R, at(6, 9), 0, 30000), ('ext', at(7, 9), 1, 25000, 0)]),
     ('M = W38', [('est', at(1, 9), 0, 30000), (R, at(4, 9), 0, 10000), (P, at(5, 12), 0, 25000, 0, 1), ('ext', at(7, 9), 1, 5000, 0)]),
     ('R', [('est', at(1, 9), 0, 30000), (R, at(4, 9), 0, 30000), (P, at(5, 12), 0, 10000, 0, 1), ('ext', at(7, 9), 1, 25000, 0)]),
     ('G4 with its claim of 25,000', [('est', at(1, 9), 0, 30000), (P, at(4, 12), 0, 10000, 0, 1), (R, at(5, 9), 0, 20000), (R, at(6, 9), 0, 30000), ('ext', at(7, 9), 1, 25000, 0), (P, at(8, 9), 0, 25000, 1, 0)])]
for name, ev in C:
    for w, mod in (('text', e8.M), ('wide', WIDE)):
        m, *_ = e8.run(ev, days=10, mod=mod, show=False); l = m.ledger(0); print(f'{name:30} {w}: held {l.confirmed_holds:6} posted {l.posted_balance:6}', [(q.request_amount, q.state, q.flags) for q in (m.approval(0, 0), m.approval(0, 1))])
X = [[('est', at(1, 9), 0, 30000), (P, at(4, 9), 0, 30000, 0, 1), (R, at(4, 15), 0, 10000)], [('est', at(1, 9), 0, 30000), (R, at(4, 8), 0, 10000), (P, at(4, 9), 0, 30000, 0, 1)]]
s = [bytes(e8.run(ev, days=8, show=False)[0].approval(0, 0).raw()) for ev in X]; print('claim of all, then 10,000 back later | 10,000 back, then a claim of 30,000: same slot, all 64 bytes:', s[0] == s[1])
c = collections.Counter()
for sd in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[1])):
    p, recs, _ = make(sd); a, b = Model(13, p), WIDE.Model(13, p); ca, cb = I.Checker(), I.Checker(); bad = collections.Counter(); diff = 0
    for r in recs:
        o = a.apply(r); b.apply(r)
        if r[22] == TICK: diff |= a.table != b.table
        if o == 'checkpoint':
            ca.check(a); names = {x[0] for x in cb.check(b)}
            for z in names: bad[z] += 1
            for x in range(p.A):
                e, d, j, jr = vk10(b, x); bad['bounded VK10'] += not d; e2, d2, j, jr = vk10(a, x); c['purchases judged (text)'] += j; c['of them more than one request and a reversal under an ended number'] += jr; c['text: exact broken'] += not e2; c['text: bounded broken'] += not d2
    c['streams'] += 1; c['streams that differ'] += diff
    for z in bad:
        if bad[z]: c['wide: streams that break ' + z] += 1
for k, v in sorted(c.items()): print(f'{k:75} {v}')
