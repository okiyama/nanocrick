"""less.py N FIRST: the streams of oneday.py: when an account and its twin part, at the credit or later. oneday.py N FIRST: two to four claims on one part that all meet on one day with several TICKs, numbers and times in any order, withdrawals stamped with any day, and a last claim for the
whole. The order is worked out here from the steps alone, beside the model; then both of the author's models, restarts at every CHECKPOINT, and the year without the purchase."""
import sys, random, collections; from cmp_author import *
import cardrules; from cardrules import *; from cardrules.records import *; import cardrules.v11 as v
S0 = 21184; C = collections.Counter(); bad = []; KEEP = []
for seed in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[1])):
    r = random.Random(seed); days = 75; day = r.randrange(3, 40); x, y = 160000, r.choice((1500, 50000))
    p = Params(A=1, START_DAY=S0, DAYS=days, N=4, I=1, RUN_TAG=5, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8); T = lambda d, h: ((S0 + d) * 24 + h) * 3600 * 10 ** 9
    noon = sorted(r.sample(range(2, 23, 2), r.choice((0, 1, 2, 3, 4)))); ev = [(T(0, 0), 0, account_open(p, 0, T(0, 0), 99999999, 1, rate=7300)), (T(0, 12), 1, part(p, 0, 0, T(0, 12), x, 0, 0)), (T(0, 13), 1, part(p, 0, 1, T(0, 13), y, 0, 0))]
    skip = range(day - 1, day) if r.random() < .3 else ()                                    # the TICK before the day is missing: one step holds two days
    ticks = [T(d, 0) for d in range(1, days + 1) if d not in skip] + [T(day, h) for h in noon]
    n = r.choice((2, 3, 4)); ks = list(range(4)); r.shuffle(ks); at = sorted(r.sample(range(1, 24), n)); cl = {}; reason = r.choice((1, 3))
    for i in range(n):
        k = ks[i]; h = at[i]; early = i == 0 and r.random() < .5; d = day - r.randrange(1, 3) if early else day; h2 = r.randrange(h + 1, 25 + 12)
        z = r.choice((40000, 60000, 80000)); why = reason if i % 2 == 0 else 4 - reason
        cl[k] = (T(d, h) + 1, T(day, h2) + 2); st = lambda t: t if r.random() < .5 else T(r.randrange(1, 45), r.randrange(24))
        ev += [(cl[k][0], 1, claim(p, 0, k, st(cl[k][0]), z, why, 0, 0, 0, S0)), (cl[k][1], 1, verdict(p, 0, k, st(cl[k][1]), z, 3))]
    a = day + 3 + r.randrange(10); b = a + r.randrange(1, 20); ev += [(T(a, 5), 1, claim(p, 0, 6, T(a, 5), x, reason, 0, 0, 0, S0)), (T(b, 5), 1, verdict(p, 0, 6, T(b, 5), x, 1))]; cl[6] = (T(a, 5), T(b, 5))
    for i in range(r.choice((0, 0, 1))): d = r.randrange(2, 60); ev.append((T(d, 7), 1, payment(p, 0, 0, T(d, 7), y)))
    for i, t in enumerate(sorted(ticks)): ev += [(t, 2, tick(t)), (t, 3, checkpoint(t, i + 1))]
    ev.sort(key=lambda e: e[:2]); recs = [e[2] for e in ev]; m = Model(11, p); w = Model(11, p)
    KEEP.append((dict(R=11, A=1, START_DAY=S0, DAYS=days, N=4, I=1, D=8, RUN_TAG=5, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7), recs)); continue
    for q in recs: m.apply(q); w.apply(q); w = cardrules.resume(w) if q[22] == 0xFF else w
    step = lambda t: sum(1 for z in ticks if z <= t); D = {k: m.dispute(0, k) for k in cl}; op = [k for k in cl if D[k].state in range(1, 7)]
    order = sorted(op, key=lambda k: (step(cl[k][0]), k)); B = v.Book(m, 0)
    for i, e in enumerate(order):
        if D[e].turn != i + 1: bad.append((seed, 'turn', e))
        for d in order[:i]:
            gone = step(cl[d][1]) < step(cl[e][0]); C['pairs one after another' if gone else 'pairs open at once'] += 1; C['pairs in one step or day out of the order of times'] += D[d].claim_s > D[e].claim_s
            if B.over(B.by[e], B.by[d]) != gone: bad.append((seed, 'over', e, d, gone))
    C[f'{len(op)} opened'] += 1; C['TICKs on the day', len(noon) + 1] += 1
    if bytes(w.table) != bytes(m.table): bad.append((seed, 'restart'))
    par = dict(R=11, A=1, START_DAY=S0, DAYS=days, N=4, I=1, D=8, RUN_TAG=5, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7); z = run(par, recs); j = dc.judged(par, recs)
    if z or j: bad.append((seed, z and z[:4], j))
    if D[6].state == 2 and D[6].credited == x:
        t = Model(11, p)
        for q in recs:
            if not (q[22] == 1 and (q[20] in (9, 10) or q[20] in (4,) and int.from_bytes(q[16:20], 'little') == p.approval(0, 0))): t.apply(q)
        o, u = m.ledger(0), t.ledger(0); s = lambda l: l.interest_sum if l.grace else 0; C['whole credited: ' + ('as never bought' if (o.posted_balance, s(o)) == (u.posted_balance, s(u)) else 'less' if o.posted_balance <= u.posted_balance else 'MORE')] += 1
        if o.posted_balance > u.posted_balance: bad.append((seed, 'more', o.posted_balance - u.posted_balance))

from collections import Counter
Z = Counter(); shown = 0
for par, recs in KEEP:
    p = Params(**{k: x for k, x in par.items() if k != 'R'}); a, b = Model(11, p), Model(11, p); first = None; when = None; s = lambda l: (l.posted_balance, l.interest_sum if l.grace else 0, l.grace)
    for q in recs:
        dis = q[22] == 1 and q[20] in (9, 10); a.apply(q)
        if not (dis or q[22] == 1 and q[20] == 4 and int.from_bytes(q[16:20], 'little') == p.approval(0, 0)): b.apply(q)
        if q[22] == 0xFF and a.dispute(0, 6).credited:
            x, y = s(a.ledger(0)), s(b.ledger(0))
            if first is None: first = x[:2] == y[:2]; Z['at the credit: ' + ('same' if first else 'balance less' if x[0] < y[0] else 'sum differs')] += 1; f = (x, y)
            if first and when is None and x[:2] != y[:2]: when = int.from_bytes(q[8:16], 'little') // DAY_NS - 21184; w = (x, y)
    x, y = s(a.ledger(0)), s(b.ledger(0)); k = 'same' if x[:2] == y[:2] else 'balance less' if x[0] < y[0] else 'sum less' if x[0] == y[0] and x[1] < y[1] else 'MORE'; Z[('same' if first else 'less') + ' at the credit, at the end: ' + k] += 1
    if first and k != 'same' and shown < 4: shown += 1; print('parted on day', when, w, 'end', x, y, [(c, a.statement(0, c).fields()['new_balance'], b.statement(0, c).fields()['new_balance'], a.statement(0, c).minimum_due, b.statement(0, c).minimum_due, a.statement(0, c).late_fee, b.statement(0, c).late_fee) for c in range(a.ledger(0).cycles_closed)])
print(dict(Z)); sys.exit()
print({str(k): c for k, c in sorted(C.items(), key=str)}); print('bad', len(bad), bad[:8])
