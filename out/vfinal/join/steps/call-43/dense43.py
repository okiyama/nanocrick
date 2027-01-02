"""Fresh runs for call 43 on one purchase with claims, refunds and take-backs (rules version 14).
python3 dense43.py DRAW FIRST N [daily]     DRAW: dense (rdense.draw), late (rlate.late), both numbered against their times at random
Each run: models A and B have equal tables at the end; the lines of lines43.py hold on model A at every TICK; and the balance is that of
the same records without the refunds that were taken back.  Every run that is not: printed with its records cut down, its cents, and the
cause by cure43.py (which copy of model A, knowing what the slots do not tell, ends right)."""
import collections
import sys
import rdense
from rdense import *
import rlate
import cure43
import lines43

named = collections.Counter()


def run(rows, make, R=14, sparse=0, **more):               # rdense.run, with the lines looked at after every TICK on a model A
    p = {**c.RUN, 'R': R, 'DAYS': 45, 'F': 4, 'D': 3, 'N': 1, **more}
    k = c.Records(p)
    m = make(**p)
    evs, ts = [(k.g.OPEN_NS + 1, 0, k.open(0, 9_000_000, 1, 0))], set()
    for h, _, f, _ in rows:
        x = f(k)
        for q in (x if isinstance(x, list) else [x]):
            evs.append((k.g.START_NS + h * H + 600 * 10**9, 0, q))
        ts.add(k.g.START_NS + (h + 1) * H if not sparse else k.g.START_NS + (h // 24 + 1) * 24 * H)
    for d in range(0, 44):
        ts.add(k.g.START_NS + d * 24 * H)
    for t in ts:
        evs.append((t, 1, tick(t)))
    looks = LOOK and make is joined_a.Model
    for i, (t, s, x) in enumerate(sorted(evs, key=lambda e: (e[0], e[1]))):
        m.push(x if s else seal(x[:8] + t.to_bytes(8, 'little') + x[16:]))
        if s and looks:
            named.update(set(lines43.check(m)))
    return m


LOOK = True
rdense.run = run
if __name__ == '__main__':
    kind, first, n = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    sp = int('daily' in sys.argv)
    draw = {'dense': rdense.draw, 'late': rlate.late}[kind]
    seen, wrong, ab = collections.Counter(), [], []
    for s in range(first, first + n):
        rows = draw(s)
        before = sum(named.values())
        LOOK = True
        w, x, a, _ = rdense.judge(rows, sparse=sp)
        seen[w] += 1
        if sum(named.values()) != before:
            print('LINES seed', s, dict(named), flush=True)
        LOOK = False
        if bytes(run(rows, joined_b.Model, sparse=sp).t) != bytes(a.t):
            ab.append(s)
            print('A AND B DIFFER seed', s, flush=True)
        if w == 'wrong':
            cause = cure43.name(rows, rdense.judge, sparse=sp)
            wrong.append((s, x, cause))
            seen['wrong: ' + cause] += 1
            print('WRONG seed', s, 'cents', x, 'cause', cause, flush=True)
            small = rdense.small(rows, sparse=sp)
            rdense.tell(small)
            q = rdense.judge(small, sparse=sp)
            print('   cut down:', q[0], q[1], 'cause', cure43.name(small, rdense.judge, sparse=sp), '| with', [(d.state, d.disputed, d.credited, d.refunded, d.credited_on) for d in q[2].disputes(0)],
                  [(r.state, r.refund_amount, r.debit, r.stays, r.posted_then, r.credited_day - q[2].START_DAY) for r in q[2].refunds(0) if r.state], q[2].ledger(0).posted_balance,
                  '| without', [(d.state, d.disputed, d.credited, d.refunded) for d in q[3].disputes(0)], q[3].ledger(0).posted_balance, flush=True)
    print('%s %s seeds %d to %d: %d runs' % (kind, 'one step a day' if sp else 'a step after each record', first, first + n - 1, n), dict(seen), '| A and B differ:', ab, '| lines named:', dict(named),
          '| wrong:', wrong, flush=True)
