"""Two cheap checks the text does not have, tried on the four wrong programs that pass every invariant.   heldcheck_v15.py STREAMS SEED
HELD: from the tables of two successive steps.  With E = posted_balance before the step + what the step posted to approvals + the payments of earlier steps that it took back - the new payments with a smaller number,
      a payment credited in the step has held = max(0, amount - max(0, E + confirmed_holds after the step)).
MARK: from one table.  The payment with MINIMUM_MISSED has the lowest number of those in time for the same statement that came back on the same day."""
import sys, types, collections
sys.dont_write_bytecode = True
import cardrules.pay as pay, random_v15 as rnd
from cardrules import *
from cardrules.records import *
SRC = open(pay.__file__).read()
W = [('as written', None, None),
 ('the whole payment is held', 'q.held = max(0, x - max(0, l.posted_balance + l.confirmed_holds))', 'q.held = x'),
 ('an open hold is not owed', 'max(0, l.posted_balance + l.confirmed_holds)', 'max(0, l.posted_balance)'),
 ('new money is credited before the old is taken back', "if 'new money first' in W: credit(); back(False)", "if True: credit(); back(False)"),
 ('the highest number carries the mark', 'q = m.pay(a, min(of)); q.marks |= 2', 'q = m.pay(a, max(of)); q.marks |= 2')]
def mod(old, new):
    if old is None: return pay
    assert SRC.count(old) == 1, old; t = types.ModuleType('cardrules.w'); t.__package__ = 'cardrules'; exec(compile(SRC.replace(old, new), 'w', 'exec'), t.__dict__); return t
def check(t, p, recs):
    m = t.Model15(p); bad = set(); n = 0; prev = None
    def snap(): return [(m.ledger(a).posted_balance, {i: m.pay(a, i).state for i in m.live[a]}, sum(m.approval(a, i).posted for i in range(p.N))) for a in range(p.A)]
    prev = snap()
    for r in recs:
        k = m.steps; m.apply(r)
        if m.steps == k: continue
        now = snap()
        for a in range(p.A):
            b0, s0, p0 = prev[a]; _, s1, p1 = now[a]; new = sorted(i for i in s1 if s1[i] and not s0.get(i)); E = b0 + p1 - p0 + sum(m.pay(a, i).amount for i in s1 if s1[i] == 2 and s0.get(i) == 1); H = m.ledger(a).confirmed_holds
            for i in new: q = m.pay(a, i); n += 1; (q.held == max(0, q.amount - max(0, E + H))) or bad.add('HELD'); E -= q.amount
            for i in s1:
                q = m.pay(a, i)
                if q.marks & 2:
                    z = m.statement(a, q.credited_cycle - 1); g = [j for j in s1 if (x := m.pay(a, j)).state == 2 and x.returned_day == q.returned_day and x.credited_cycle == q.credited_cycle and x.credited_day <= z.due_day]
                    if i != min(g): bad.add('MARK')
        prev = now
    return bad, n
if __name__ == '__main__':
    N, s = int(sys.argv[1]), int(sys.argv[2]); S = [rnd.make(i)[:2] for i in range(s, s + N)]
    for name, old, new in W:
        t = mod(old, new); c = collections.Counter(); n = 0
        for p, recs in S: b, k = check(t, p, recs); c.update(b); n += k
        print(name, dict(c) or 'no violation', 'of', N, 'streams,', n, 'credits', flush=True)
