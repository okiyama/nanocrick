"""Exactness of version 22 at 0e396988: one account played twice through the whole model. w1: payments entered late and corrected by a FEE_CREDIT; w0: the same payments on
their right days, no correction. Compared after the last correction: what is owed, grace, the running sum, all judged rows, every statement cut since.
exact_v22b.py N FIRST [after] [gaps] [restart]"""
import sys, random; sys.dont_write_bytecode = True
from collections import Counter
from gen import *
from cardrules import resume
def carry(m):
    k = resume(m); k.below = getattr(m, 'below', False); k.negative = getattr(m, 'negative', 0); return k      # only the table goes on; the two notes are this test's own
def twin(seed, after=False, gaps=False, restart=False):
    g = random.Random(f'exact b {seed}'); days = g.choice((130, 190, 260)); f = g.choice(((3000, 4100), (3000, 4100), (4100, 3000), (500, 4100))); p = Params(1, 21184 + g.randrange(200), days, 14, 1, 1, *f, 7, 4100, 4100); t0 = p.START_DAY * D8
    rate = g.choice((0, 999, 2400, 2400, 2999, 10000)); cyc = g.choice((1, 2, 9, 15, 28)); size = g.choice((60_000, 600_000)); noon = H * 9
    buys = sorted((g.randrange(20) if n == 0 else g.randrange(days), g.randrange(size // 10, size)) for n in range(g.randrange(3, 14)))
    first = g.randrange(1, 3); wrongs = {first: g.randrange(1, 9)}
    if g.random() < .5: wrongs[first + g.randrange(1, 3)] = g.randrange(1, 9)
    habit = [g.choice(('full', 'full', 'need', 'some', 'over')) for _ in range(20)]; early = [g.choice((0, 0, 1, 4, 11)) for _ in range(20)]; lag = [g.choice((0, 1, 6, 15, 33, 70)) for _ in range(20)]
    waive = {j: g.choice((2, 40)) for j in range(9) if g.random() < .12}
    ticks = {d for d in range(days + 1) if d in (0, days) or not gaps or g.random() > .12}; counted = lambda q: p.START_DAY + max(d for d in ticks if d <= q - p.START_DAY)
    def play(late, amounts):
        m = Model(22, p); m.apply(opening(p, 0, t0 - H, 99_999_999, cyc, rate)); plan = []; seen = no = 0; tickets = []; used = {}; m.done = []
        for d in range(days + 1):
            today = p.START_DAY + d
            if d in ticks: m.apply(tick(t0 + d * D8)); done = m.done; m = carry(m) if restart else m; m.done = done
            if d == days: break
            T = t0 + d * D8 + noon; cc = m.ledger(0).cycles_closed
            for n, (q, x) in enumerate(buys):
                if q == d: m.apply(auth_decide(p, 0, n, T, x, issuer=1)); m.apply(auth_record(p, 0, n, T, x, issuer=1)); m.apply(part(p, 0, n, T, x, 0, 0, issuer=1))
            if cc and cc != seen:
                seen = cc; j = cc - 1; z = m.statement(0, j); r = m.judgement(0)[j]
                x = amounts.get(j, 0) if amounts is not None else max(0, {'full': r.b, 'need': r.need, 'some': (r.b + r.need) // 2, 'over': r.need + 1}[habit[j]])
                if j in wrongs and amounts is None: x = max(x, r.need)
                used[j] = x; t = z.due_day - early[j]; e = z.due_day + wrongs[j] + (9 if after else 0) if j in wrongs else t; plan += [(e if late else t, x)] if x > 0 else []
                if j in wrongs and x > 0 and late: tickets.append((e + 1 + lag[j], j, x, t, e))
                if j in waive: tickets.append((z.due_day + waive[j], j, None, 0, 0))
            for e, x in [q for q in plan if q[0] <= today]: plan.remove((e, x)); assert m.apply(payment(p, 0, no, T, x)) == 'accepted'; no += 1
            for q in [q for q in tickets if q[0] == today]:
                tickets.remove(q); _, j, x, t, e = q
                if x is None: assert m.apply(fee_credit(p, 0, j, T, 1)) == 'accepted'
                elif counted(t) < counted(e): assert m.apply(fee_credit(p, 0, j, T, 2, x, counted(t), counted(e))) == 'accepted'; m.done.append((j, x, counted(t), counted(e)))
        m.left = any(q[2] for q in tickets); m.tail = sorted(plan); m.used = used; return m
    w1 = play(True, None); return p, w1, play(False, w1.used), wrongs
def measure(n, first, after, gaps, restart):
    c = Counter(); bad = []
    for s in range(first, first + n):
        p, w1, w0, wrongs = twin(s, after, gaps, restart); a, b = w1.ledger(0), w0.ledger(0); cc = a.cycles_closed; places = [j for j, *_ in w1.done if w1.page(0, j).corrected_day]
        if w1.left or w1.tail != w0.tail or len(places) < len(w1.done) or not places: c['left out: range over before the correction, or no day apart'] += 1; continue
        x = a.posted_balance - b.posted_balance; c['a part went up'] += bool(getattr(w1, 'negative', 0)); c['owe more'] += x > 0
        if any(w1.page(0, j).fees_back + w1.page(0, j).interest_back for j in places): c['something came back'] += 1
        if w0.below or w1.below: c['in credit on some day: ' + ('equal' if x == 0 else 'owe less' if x < 0 else 'OWE MORE')] += 1; c['greatest gap in credit'] = max(c['greatest gap in credit'], abs(x)); continue
        q = max(w1.page(0, j).corrected_day for j in places); f = lambda l: (l.posted_balance, l.grace, l.interest_sum if l.grace else l.cycle_purchases)
        same = f(a) == f(b) and [(r.b, r.need, r.hold, r.lost, r.i) for r in w1.judgement(0)] == [(r.b, r.need, r.hold, r.lost, r.i) for r in w0.judgement(0)]
        since = [k for k in range(cc) if w1.statement(0, k).closing_day >= q]
        for k in since: u, v = w1.statement(0, k), w0.statement(0, k); same &= (u.new_balance, u.minimum_due, u.interest_sum) == (v.new_balance, v.minimum_due, v.interest_sum)
        c['compared'] += 1; c['corrections'] += len(places); c['two mistakes'] += len(places) > 1; c['with a waiver'] += any(w1.page(0, j).waived_day for j in range(cc)); c['statements cut since'] += len(since)
        c['entered after the next cut'] += any(j + 1 < cc and e > w1.statement(0, j + 1).closing_day for j, _, _, e in w1.done); c['equal'] += same; same or bad.append((s, x, w1.done, wrongs))
    print(dict(after=after, gaps=gaps, restart=restart), dict(c)); print('   differ:', len(bad), bad[:4])
if __name__ == '__main__': a = sys.argv; measure(int(a[1]), int(a[2]), 'after' in a, 'gaps' in a, 'restart' in a)
