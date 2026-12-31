"""Third look: what stands on the statements that the held day adds against the last day of the window.  cost3.py mine N SEED | author N"""
import third as t, collections, struct, sys
from third import *
def one(job):
    name, p, recs = job; h, l, r_ = Held(18, p), Last(18, p), Raw(18, p); op = {}; fs = {}; top = 0; c = collections.Counter(); msg = []
    for r in recs:
        t0 = h.world.last_settle_ns; cyc = [h.ledger(a).cycles_closed for a in range(p.A)]
        ts = struct.unpack_from('<Q', r, 8)[0]; o = h.apply(r); l.apply(r); r_.apply(r)

        for a in range(p.A):
            if h.auth(a).status and a not in op: op[a] = (top // DAY_NS, h.world.last_settle_ns == 0)
            if h.ledger(a).cycles_closed and not cyc[a]: fs[a] = (t0, h.world.last_settle_ns)
        if not (r[22] == 1 and int.from_bytes(r[20:22], 'little') == 1): top = max(top, ts)
    for a in fs:
        x = h.statement(a, 0); D = lambda m: p.START_DAY + m.ledger(a).opening_day - 2; cd = h.auth(a).cycle_day
        if not nxt(D(h), cd) < nxt(D(l), cd): continue
        c['added first statements that were cut'] += 1; owed = abs(x.new_balance) > 100; c['  with a balance of more than $1'] += owed
        cl = [h.approval(a, i) for i in range(p.N)]; before = sum(q.clearing_amount for q in cl if q.legs & 2 and q.clearing_s and day_of(h, q.clearing_s) <= x.closing_day)
        c['  owed, and no purchase cleared on or before the closing day'] += owed and before == 0
        f = lambda m: sum(m.statement(a, i).late_fee for i in range(min(p.C, m.ledger(a).cycles_closed))) + m.ledger(a).cycle_late_fee
        c['  owed, none cleared by the closing day, and more late fees'] += owed and before == 0 and f(h) > f(l); c['  more late fees'] += f(h) > f(l)
        c['  closing day on or before the day on which the message was read (by the greatest timestamp before it)'] += x.closing_day <= op[a][0]; c['  closing day before that day'] += x.closing_day < op[a][0]
        c['  found by the first step of the run'] += fs[a][0] == 0
        c['  days from the closing day to the cut: ' + ('1' if x.cut_day - x.closing_day == 1 else '2 to 7' if x.cut_day - x.closing_day < 8 else 'more')] += 1
        c['  two or more statements in that step'] += h.statement(a, 1).status == 1 and h.statement(a, 1).cut_day == x.cut_day
    return name, c, {}, msg
def day_of(m, s):
    for f in (lambda: m.p.START_DAY - 1 + s // 86400,): return f()
if __name__ == '__main__':
    T = collections.defaultdict(collections.Counter)
    for j in jobs():
        n, c, _, _ = one(j); T['dated' if str(n).startswith('dated') else 'other'] += c
    for g in T: print('==', g); [print(f'{v:6} {k}') for k, v in sorted(T[g].items())]
