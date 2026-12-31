#!/usr/bin/env python3
"""Every order of two banks on one purchase, on my model: who is owed, who sent the money.  python3 orders19.py
Q = 3, merchant 77 (bank 3) has the approval of 10,000; merchant 78 has bank 1. Amounts in cents."""
import sys; sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.invariants import *
D0 = 21184; T = lambda d, h, mi=0: (D0 + d - 1) * DAY_NS + (h * 60 + mi) * 60 * 10 ** 9
p = Params(2, D0, 45, 4, 2, 7, 2500, 3500, 7, 2, 3)
def dec(m=77, bank=None, n=0, x=10000, d=1): return [through(p, auth_decide(p, 0, n, T(d, 9, 30), x, merchant=m), bank)]
def rec(m=77, bank=None, n=0, x=10000, d=1): return [through(p, auth_record(p, 0, n, T(d, 9, 30), x, merchant=m), bank)]
def clr(d, x, k=0, more=0, m=77, bank=None): return [through(p, part(p, 0, 0, T(d, 10, 20), x, k, more, merchant=m), bank)]
def rev(d, x, m=77, bank=None): return [through(p, reversal(p, 0, 0, T(d, 10, 20), x, merchant=m), bank)]
def ref(d, x, k=0, m=77, bank=None, named=True): return [through(p, refund(p, 0, k, T(d, 10, 20), x, p.approval(0, 0) if named else 0, merchant=m), bank)]
def run(days, last=12):
    m = Model(19, p); ck = Checker(); m.apply(account_open(p, 0, T(1, 8), 1000000, 5)); e = 0; sent = {}; bad = set()
    for d in range(1, last + 1):
        if d > 1: m.apply(tick(T(d, 0)))
        for r in days.get(d, []):
            did = m.apply(r); k = U(r, 20, 2)
            if k in (4, 11) and not str(did).startswith('dead'): sent[U(r, 100, 2)] = sent.get(U(r, 100, 2), 0) + (U(r, 24, 8) if k == 4 else -U(r, 24, 8))
        m.apply(tick(T(d, 13))); e += 1; m.apply(checkpoint(T(d, 13), e)); bad |= {x[0] for x in ck.check(m)}
    a = m.approval(0, 0); l = m.ledger(0)
    return m, [m.party(p.I + k).position for k in range(4)], m.party(0).position, l.posted_balance, a, sent, bad
def U(b, o, n): return int.from_bytes(b[o:o + n], 'little')
OK = dec() + rec()
C = [('approval A, charge B (B of its own merchant)', {1: OK, 2: clr(2, 10000, m=78)}),
 ('approval A, charge of merchant 77 through bank 1', {1: OK, 2: clr(2, 10000, bank=1)}),
 ('the same, then through bank 3', {1: OK, 2: clr(2, 10000, bank=1), 3: clr(3, 10000)}),
 ('parts: 6,000 by 77, 4,000 by 78', {1: OK, 2: clr(2, 6000, 0, 1), 3: clr(3, 4000, 1, 0, m=78)}),
 ('parts: 6,000 by 78, 4,000 by 77', {1: OK, 2: clr(2, 6000, 0, 1, m=78), 3: clr(3, 4000, 1, 0)}),
 ('charge by 78, then the true charge as the same part', {1: OK, 2: clr(2, 10000, m=78), 3: clr(3, 10000)}),
 ('charge by 78, then the true charge as part 1', {1: OK, 2: clr(2, 10000, m=78), 3: clr(3, 10000, 1)}),
 ('charge by 78 of 1 cent, final, then the true 10,000 as part 0', {1: OK, 2: clr(2, 1, m=78), 3: clr(3, 10000)}),
 ('reversal by bank 1 of the approval, nothing cleared', {1: OK, 2: rev(2, 10000, bank=1)}),
 ('reversal by 78 (bank 1, right for 78) of the approval', {1: OK, 2: rev(2, 10000, m=78)}),
 ('reversal by bank 1, then the charge', {1: OK, 2: rev(2, 10000, bank=1), 3: clr(3, 10000)}),
 ('charge by 77, refund by 78 naming the purchase', {1: OK, 2: clr(2, 10000), 3: ref(3, 10000, m=78)}),
 ('charge by 77, refund by 77 through bank 1', {1: OK, 2: clr(2, 10000), 3: ref(3, 10000, bank=1)}),
 ('charge by 78, refund by 78', {1: OK, 2: clr(2, 10000, m=78), 3: ref(3, 10000, m=78)}),
 ('charge by 77, reversal of 4,000 by bank 1, refund of 6,000 through 3', {1: OK, 2: clr(2, 6000), 3: rev(3, 4000, bank=1), 4: ref(4, 6000)}),
 ('reversal in full, then a refund through 3 with nothing posted', {1: OK, 2: rev(2, 10000), 3: ref(3, 10000)}),
 ('request through bank 0', {1: dec(bank=0) + rec(bank=0), 2: clr(2, 10000)}),
 ('request through bank 4 (no bank)', {1: dec(bank=4) + rec(bank=4), 2: clr(2, 10000)}),
 ('DECIDE names 77 through 3, RECORD names 78 through 1, charge by 77', {1: dec() + rec(m=78), 2: clr(2, 10000)}),
 ('no RECORD, charge by 77', {1: dec(), 2: clr(2, 10000)}),
 ('no RECORD, charge by 77, refund by 77', {1: dec(), 2: clr(2, 10000), 3: ref(3, 10000)})]
if __name__ == '__main__':
    print(f"{'case':72} {'account':>8} {'issuer':>8} | bank 1, 2, 3, unassigned | net sent by the banks | acquirer response | my invariants")
    for name, days in C:
        m, q, i, bal, a, sent, bad = run(days)
        print(f'{name:72} {bal:8} {i:8} | {q} | {dict(sorted(sent.items()))} | {a.acquirer} {a.response} | {sorted(bad) or "hold"}')
