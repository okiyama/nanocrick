"""The world generator of world-design.md at rules version 24 (its section 16) in Python, with model A in place of the oracle, to
choose and check the values of the named set `changes` before any code is written.

    python3 changes_world.py          version 24 without changes beside version 7 (the set `parts`); the changes floor of `changes`;
                                      the property W23 on its stream
    python3 changes_world.py attacks  the mutation kinds 69 to 79 on it

It writes ingress bytes only, no manifest. What versions 1 to 7 bring is taken from ../approval-parts/parts_world.py: its generator
runs on a model that puts the changes between the records by their time."""
import collections
import hashlib
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_world as seven
from parts_world import DAY, D, put
import changes_a as A
from changes_a import CHANGE, seal, u

MAX, NONE = 99_999_999, 65_535
CHANGES = dict(places=12, credit=900, requests=700, changes_max=12, cut=600)
changes = {**seven.parts, 'R': 24, 'accounts': 32, 'P': 86_400, 'limit_range': (5, 40), 'over_max': 200_000,
           'payers': (('over', 6), ('full', 2), ('minimum', 1), ('stop', 1)), **CHANGES}


def drawn(p, a, opening):
    """The changes of account a: [(time in ms, kind, value)] in the order of their numbers (world-design.md 16.2)."""
    end, lo = (p['end'] + 1) * DAY, p['start'] * DAY
    r = D(p['seed'], 13, a)
    hit, v, dy, ms = r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1), r.below(p['limit_spread']), r.below(DAY)
    t = (p['start'] + p['limit_first'] + dy) * DAY + ms
    hit, low = hit and t < end, p['limit_range'][0]
    r = D(p['seed'], 16, a)
    credit, requests, n = r.chance(p['credit']), r.chance(p['requests']), 1 + r.below(p['changes_max'])
    if not credit and not requests:
        return []
    lo = t + 1 if requests and hit else lo
    out, x, y = [], opening, low + v if hit else 0
    for t in sorted(lo + r.below(end - lo) for _ in range(n)):
        which, cut, h, gone, new = r.below(2), r.chance(p['cut']), r.below(100), r.below(4), low + r.below(p['limit_range'][1] - low + 1)
        if credit and not (requests and which):
            x = x * h // 100 if x == MAX or x and cut else min(MAX, x + max(1, opening * (h + 1) // 100))
            out.append((t, 1, x))
        else:
            if y not in (0, NONE) and gone == 0:
                y = NONE
            else:
                new -= new in (NONE, y)
                y = new or 2
            out.append((t, 2, y))
    return out


def generate(p):
    """-> (records, model parameters, counts)"""
    log = []

    class Model(A.Model):
        def __init__(self, **d):
            super().__init__(**d, Q=p['places'])
            self.todo = []

        def push(self, r):
            if r[22] == 1 and u(r, 20, 2) == 1:
                a = u(r, 16, 4) - 1
                self.todo += [(t, self.G0 + a * self.Q + j, a, kind, v) for j, (t, kind, v) in enumerate(drawn(p, a, u(r, 24, 8)))]
                self.todo.sort()
            while self.todo and self.todo[0][0] * 10**6 < u(r, 8, 8):
                t, h, a, kind, v = self.todo.pop(0)
                log.append(CHANGE(1 + a, h, kind, v, t * 10**6))
                super().push(log[-1])
            log.append(bytes(r))
            return super().push(r)
    keep, seven.Model = seven.Model, Model
    try:
        _, par, count = seven.generate(p)
    finally:
        seven.Model = keep
    out, n, last = [], 0, None
    for r in log:                                           # the message numbers of the whole stream
        if r[22] == 1:
            this = u(r, 20, 2) == 21 and len(out), u(r, 0, 8)
            n, last = n + (this != last), this
            r = bytearray(r)
            r[0:8] = n.to_bytes(8, 'little')
            r = seal(r)
        else:
            last = None if r[22] == 0xFE else last
        out.append(bytes(r))
    count['changes'] = sum(r[22] == 1 and u(r, 20, 2) == 21 for r in out)
    return out, {**par, 'Q': p['places']}, count


def wrong(recs, par):
    """Violations of W23."""
    m, bad, count, last, opened, changed = A.Model(**par), [], collections.Counter(), {}, {}, set()
    for i, r in enumerate(recs):
        cat, h, x = u(r, 20, 2) if r[22] == 1 else 0, u(r, 16, 4), u(r, 24, 8)
        if cat == 1:
            opened[h - 1] = x
        if cat == 6 and h - 1 in changed:
            bad.append((i, 'the old record later'))
        if cat == 21 and m.G0 <= h < m.slot_count:
            a, j = divmod(h - m.G0, m.Q)
            if j != count[a] or a not in opened or x == last.get((a, r[68]), opened.get(a) if r[68] == 1 else None):
                bad.append((i, 'number, opening or value'))
            count[a] += 1
            last[a, r[68]] = x
            changed |= {a} if r[68] == 2 else set()
    return bad


def floor(p):
    recs, par, count = generate(p)
    out, found = dict(count, records=len(recs)), collections.Counter()
    m, bare = A.Model(**par), A.Model(**par)
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if r[22] == 0xFC:
            states = {(a, j): m.change(a, j).state for a in range(m.A) for j in range(m.Q)}
        if kind == 2:
            limit = m.auth(u(r, 64, 4) - 1).request_limit
        a = m.push(r)
        b = bare.push(r) if kind != 21 else None
        if kind == 2:
            found['1 a cut decides'] += (a, b) == ('code 2', 'code 1')
            found['2 a rise decides'] += (a, b) == ('code 1', 'code 2')
            found['7 a removal decides'] += limit == NONE and b == 'code 5' and a != b
        if r[22] == 0xFC:
            for (a, j), was in states.items():
                q, au, led = m.change(a, j), m.auth(a), m.ledger(a)
                if q.state == A.APPLIED != was:
                    cut = q.kind == 1 and q.value < q.old_value and q.held_before > 0
                    found['3 above the limit after a change'] += q.kind == 1 and au.open_to_buy < 0
                    found['4 a cut with holds'] += cut
                    found['5 a cut in credit with holds'] += cut and led.posted_balance < 0
                    found['6 a request limit below the count'] += q.kind == 2 and au.request_limit < au.cycle_requests
                found['8 overtaken'] += q.state == A.OVERTAKEN != was
    states = collections.Counter(m.change(a, j).state for a in range(m.A) for j in range(m.Q) if m.change(a, j).legs)
    out.update({'applied': states[1], 'refused': states[3], 'dead letters': len(m.dlq), 'violations of W23': len(wrong(recs, par))})
    return out, found


def mutated(recs, par, kind, i, x):
    """Mutation kind 69 to 79 on the change at i -> records, or None when the record is no target. x: the drawn place in the list."""
    recs, r, m = list(recs), recs[i], A.Model(**par)
    h, v = u(r, 16, 4), u(r, 24, 8)
    a, j = divmod(h - m.G0, m.Q)
    after = next(k for k in range(i, len(recs)) if recs[k][22] == 0xFC) + 1
    later = next((k for k in range(i + 1, len(recs)) if recs[k][22] == 1 and u(recs[k], 20, 2) == 21 and (u(recs[k], 16, 4) - m.G0) // m.Q == a), None)
    if kind in (71, 72) and later is None or kind == 73 and j + 3 >= m.Q:
        return None
    if kind == 69: recs.insert(after, r)
    if kind == 70: recs.insert(after, put(r, (24, 8, v - 1 if v > 1 else 2)))
    if kind == 71: recs[i], recs[later] = recs[later], recs[i]
    if kind == 72: recs.pop(i)
    if kind == 73: recs[i] = put(r, (16, 4, h + 3))
    if kind == 74: recs[i] = put(r, (68, 1, (0, 3, 255)[x % 3]))
    if kind == 75: recs[i] = put(r, (24, 8, (-1, 10**8, 2**63 - 1, -2**63)[x % 4]))
    if kind == 76: recs[i] = put(r, (69 + x % 59, 1, 1))
    if kind == 77: recs[i] = put(r, (16, 4, m.G0 + (a + 1) % m.A * m.Q + j))
    if kind == 78: recs.insert(next(k for k, q in enumerate(recs) if q[22] == 1 and u(q, 20, 2) == 1 and u(q, 16, 4) == a + 1), recs.pop(i))
    if kind == 79: recs[i] = put(r, (8, 8, (0, m.OPEN_NS - 1, m.END_NS, 2**64 - 1)[x % 4]))
    return recs


def attacks(p, tries=12):
    recs, par, _ = generate(p)
    rng = random.Random(1)

    def played(recs):
        m = A.Model(**par)
        for r in recs:
            m.push(r)
        return m
    base, targets = played(recs), [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 21]
    for kind in range(69, 80):
        seen, n = collections.Counter(), 0
        for i in rng.sample(targets, len(targets)):
            out = mutated(recs, par, kind, i, n)
            if out is None:
                continue
            m, h = played(out), u(recs[i], 16, 4)
            a, j = divmod(h - base.G0, base.Q)
            marks = sum(m.change(b, k).legs == 3 for b in range(m.A) for k in range(m.Q))
            seen['breaks W23'] += bool(wrong(out, par))
            seen['dead letters'] += len(m.dlq)
            seen['marked'] += marks
            seen['every slot as in the base but for marks'] += all(
                bytes(m.slot(k).b)[k >= m.G0:] == bytes(base.slot(k).b)[k >= m.G0:] for k in range(1, m.slot_count))
            seen['refused'] += any(m.change(b, k).state == A.REFUSED for b in range(m.A) for k in range(m.Q))
            seen['another limit at the end'] += (m.auth(a).credit_limit, m.auth(a).request_limit) != (base.auth(a).credit_limit, base.auth(a).request_limit)
            seen['judged by the first step'] += m.change(a, j).day == par['START_DAY'] - 1
            n += 1
            if n == tries:
                break
        print('kind', kind, n, 'targets', {k: v for k, v in seen.items() if v}, flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(changes))
    quiet = generate({**changes, 'credit': 0, 'requests': 0})[0]
    base = seven.generate(seven.parts)[0]
    print('without changes as the set `parts` at version 7:', quiet == base, len(base), 'records')
    out, found = floor(changes)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(changes)[0])).hexdigest())
