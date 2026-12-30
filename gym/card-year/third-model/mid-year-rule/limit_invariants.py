"""VL1 to VL5 (LIMIT-040 to -044) and V1 to V30 at version 5, as predicates over a table of model A at a barrier.

VL5 is computed from the records and the TICKs alone: the numbers of each account's requests since its limit, and which of them
are above all before them. That is a third way to say the limit test, beside the two models."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-life'))
import invariants as life
from model_a import u


class History:
    """What the ingress says of each account's limit: fed with every record of the stream, before or after it is applied."""
    def __init__(self, m):
        self.m, self.limit, self.numbers, self.closes = m, {}, {}, {}

    def feed(self, r, did):
        """`did` is what model A said of the record; cycles closed are read from the statements' cut days."""
        m = self.m
        if r[22] == 1 and not did.startswith('dead') and did != 'after-end':
            a, cat = u(r, 16, 4) - 1, u(r, 20, 2)
            if cat == 6:
                self.limit.setdefault(a, u(r, 24, 8))
            elif cat == 2 and a in self.limit:
                self.numbers.setdefault(a, []).append((u(r, 68, 4) - m.P0) % m.N)
        if did == 'tick':
            for a in range(m.A):
                c = m.ledger(a).cycles_closed
                if c != self.closes.get(a, (0, 0))[0]:
                    self.closes[a] = c, len(self.numbers.get(a, []))

    def values(self, a):
        seen = self.numbers.get(a, [])
        rising = [i for i, n in enumerate(seen) if all(k < n for k in seen[:i])]
        since = sum(i >= self.closes.get(a, (0, 0))[1] for i in rising)
        limit = self.limit.get(a, 0)
        return limit, min(limit, since), max(seen, default=-1) + 1


def fields(m, a):
    s = m.auth(a)
    return s.request_limit, s.cycle_requests, s.limit_next, m.ledger(a).cycles_closed


def check(m, earlier=(), history=None):
    """Names of violated lines. earlier: snapshots (snap) of earlier barriers."""
    slots = [m.auth(a) for a in range(m.A)]
    keep = [bytes(s.b[40:46]) for s in slots]
    if m.R >= 5:                                            # LIMIT-045: V13 leaves these six bytes to VL1 to VL5
        for s in slots:
            s.b[40:46] = bytes(6)
    bad = life.check(m, [e[0] for e in earlier])
    for s, b in zip(slots, keep):
        s.b[40:46] = b
    if m.R < 5:
        return bad
    for a, s in enumerate(slots):
        def need(ok, name):
            if not ok:
                bad.append('%s %d' % (name, a))
        limit, count, seen, closed = fields(m, a)
        need(limit or not count and not seen, 'VL1')
        need(count <= limit and count <= seen <= s.window_next, 'VL2')
        five = [n for n in range(m.N) if m.approval(a, n).response == 5]
        five += [s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 == 5]
        need(all(limit and s.status == 1 and n < seen for n in five), 'VL3')
        for _, old in earlier:
            l, c, n, k = old[a]
            need((not l or limit == l) and seen >= n and (closed != k or count >= c), 'VL4')
        if history:
            need((limit, count, seen) == history.values(a), 'VL5')
    return bad


def snap(m):
    return life.snap(m), [fields(m, a) for a in range(m.A)]
