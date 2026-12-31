"""Cases of the inspector's second look.   second_v15.py"""
import sys, random
sys.dont_write_bytecode = True
from cases_v15 import *
import random_v15 as rnd, stated_v15 as st15
from cardrules.records import seal
def rec(q): return dict(state=q.state, marks=q.marks, returned_day=q.returned_day, held=q.held, added=q.interest_added, cc=q.credited_cycle, rc=q.returned_cycle)
print('-- A, MARK from one table: payments 5 and 3 in time for S0, 5 back in the step of 06:00 and 3 in that of 12:00 on 27 Jan')
r = Run(days=32, rate=0, hours=6); r.buy(0, 30000); r.pay(9, 3, 1000); r.pay(10, 5, 2000); r.back(26, 5, 2000, 10, h=1); r.back(26, 3, 1000, 9, h=7); m = r.go(); print(rec(m.pay(0, 5)), rec(m.pay(0, 3)))
print('-- B, HELD from two tables: a request at 01:00, held by the step of 02:00, reversed before midnight; a payment of the same step')
r = Run(days=5, rate=0, hours=2); x = 10000; snap = {}
r.at(1, 1, lambda m, t: [auth_decide(r.p, 0, 0, t, x), auth_record(r.p, 0, 0, t, x)]); r.pay(1, 0, x, h=1.5); r.at(1, 10, lambda m, t: [reversal(r.p, 0, 0, t, x)])
def w(m, d, t):
    if (t // H) % 24 == 0: snap[d] = (m.ledger(0).posted_balance, m.ledger(0).confirmed_holds, m.pay(0, 0).held, 0)
m = r.go(w); print({d: v[:3] for d, v in snap.items()}); q = m.approval(0, 0); print('approval slot at the end: legs', q.legs, 'state', q.state, 'request_s', q.request_s, 'settled_s', q.settled_s)
l = m.ledger(0); print('formula from the table: max(0, x - max(0, E)) with E =', 0, '->', x, '; held in the slot', m.pay(0, 0).held)
print('-- C, PAY-178 as worded on P55')
S = st15.sections(); p, m, sn = st15.work(S['P55']); print('payment 0', rec(m.pay(0, 0)), 'payment 1', rec(m.pay(0, 1)))
print('-- C2, "the closed cycles": P56 at a barrier after the next close (S3)')
def y(bad):
    r = Run(days=100, rate=3650, fees=(0, 0)); r.buy(0, 30000, h=12)
    if bad != 'never':
        r.pay(33, 1, 1000, h=12); r.pay(40, 0, 29000, h=12)
        if bad == 'back': r.back(64, 1, 1000, 33, ph=12, h=12); r.back(64, 0, 29000, 40, ph=12, h=13)
    return r.go()
a, b, c = y('back'), y('never'), y('kept'); I = lambda m: [interest(m.statement(0, k).interest_sum, 3650) for k in range(m.ledger(0).cycles_closed)]
print('interest_added', a.pay(0, 0).interest_added, 'statements', a.ledger(0).cycles_closed); print('all closed cycles with them out', I(b), 'with them in', I(c), 'difference over cycles 0..2', sum(I(b)[:3]) - sum(I(c)[:3]), ', over 0..3', sum(I(b)[:4]) - sum(I(c)[:4]))
print('-- E(a): balance on 21 Feb: never paid; paid 20 Jan and back 20 Feb; paid 5 Feb and back 20 Feb; paid 5 Feb, not back')
def e(k):
    r = Run(days=51, rate=3650, fees=(0, 0)); r.buy(0, 30000)
    if k: r.pay(k, 0, 30000)
    if k and not z: r.back(50, 0, 30000, k)
    return r.go().ledger(0).posted_balance
z = 0; print(e(0), e(19), e(35)); z = 1; print(e(35), e(19))
print('-- too late: limit 50,000, 50,000 owed, 99,999,999 on day 5, back on day 66')
r = Run(days=75, limit=50000, rate=0, fees=(0, 0)); r.buy(0, 50000); r.pay(5, 0, 99_999_999); r.buy(67, 99_999_999); r.back(68, 0, 99_999_999, 5); o = {}; m = r.go(lambda m, d, t: o.update({d: m.auth(0).open_to_buy})); print({d: o[d] for d in (5, 6, 65, 66, 67, 68)}, 'owes', m.ledger(0).posted_balance, pl(m, 0))
print('-- room: limit 50,000, 30,000 owed, bad 30,000 on day 2, good 30,000 on day 10, back on day 12')
for bad in (1, 0):
    r = Run(days=80, limit=50000, rate=0, fees=(0, 0)); r.buy(0, 30000); r.pay(10, 1, 30000)
    if bad: r.pay(2, 0, 30000); r.back(12, 0, 30000, 2)
    o = {}; r.go(lambda m, d, t: o.update({d: m.auth(0).open_to_buy})); print({d: o[d] for d in (10, 11, 13, 70, 71)})
print('-- D, PAY-108 and PAY-109 on drawn streams')
def tab(p, recs): m = Model15(p); [m.apply(x) for x in recs]; return bytes(m.table), [bytes(x) for x in m.egress] if hasattr(m, 'egress') else [], len(m.dead)
n8 = n9 = 0; bad = []
for s in range(7000, 7060):
    p, recs, _, _ = rnd.make(s); zz = random.Random(s); base = tab(p, recs); cat = lambda b: int.from_bytes(b[20:22], 'little'); f = lambda b, o, k: int.from_bytes(b[o:o + k], 'little'); lo, hi = (p.START_DAY - 1) * DAY_NS, 0
    J = [i for i, b in enumerate(recs) if cat(b) == 20 and b[22] == 1 and f(b, 64, 4) and f(b, 68, 2) < p.PLACES]
    for i in zz.sample(J, min(3, len(J))):
        b = bytearray(recs[i]); b[8:16] = (f(b, 8, 8) - 1).to_bytes(8, 'little'); seal(b); q = recs[:i] + [bytes(b)] + recs[i + 1:]; t = tab(p, q); n8 += 1
        if t != base: bad.append((s, 'PAY-108'))
        dom_, t1 = f(recs[i], 16, 4), f(recs[i], 72, 8); t2 = t1 + 1; q = []; used = False
        for r0 in recs:
            b = bytearray(r0)
            if r0[22] == 1 and f(b, 16, 4) == dom_ and cat(b) in (5, 20):
                o = 8 if cat(b) == 5 else 72; used |= f(b, o, 8) == t2
                if f(b, o, 8) == t1: b[o:o + 8] = t2.to_bytes(8, 'little'); seal(b)
            q.append(bytes(b))
        if used: continue
        t = tab(p, q); n9 += 1; d = [k for k in range(len(t[0])) if t[0][k] != base[0][k]]
        if t[1:] != base[1:] or any(not (64 * dom_ + 24 <= k < 64 * dom_ + 32) for k in d): bad.append((s, 'PAY-109', d[:5]))
print('PAY-108', n8, 'PAY-109', n9, 'differences', bad[:5])
