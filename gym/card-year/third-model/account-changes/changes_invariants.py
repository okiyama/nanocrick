"""The invariants of rules version 24 as predicates over a table of model A at a barrier: those of version 7, judged by the code
of version 7 (../approval-parts/parts_invariants.py) on the table without its CHANGE slots, three of them (VL2, VL4, VL5) in the
form of version 24, and VG1 to VG7.

VG7 and VL5 are computed from the records and the TICKs alone: which record came first to each place, which steps found the
account open, and what each step then had to say. That is a third way to say the numbering, beside the two models."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_invariants as parts
from changes_a import APPLIED, CREDIT, DAY_NS, NO_LIMIT, OVERTAKEN, REFUSED, REQUESTS, WAITING, u

MAX = 99_999_999
RESTATED = 'VL2', 'VL4', 'VL5'


class History(parts.History):
    def __init__(self, m):
        super().__init__(m)
        self.first, self.said, self.events = {}, {}, {a: [] for a in range(m.A)}
        self.term, self.cycles, self.asked, self.mark = {}, {}, {}, {}

    def feed(self, r, did):
        """`did` is what model A said of the record; the only thing taken from its table is the number of closed cycles."""
        super().feed(r, did)
        m = self.m
        if m.R < 24:
            return
        if r[22] == 1 and not did.startswith('dead') and did != 'after-end':
            h, cat, v = u(r, 16, 4), u(r, 20, 2), u(r, 24, 8)
            if cat == 1:
                self.term.setdefault((h - 1, CREDIT), v)
            elif cat == 6:
                self.events[h - 1].append(('set', v))
            elif cat == 2:
                n = (u(r, 68, 4) - m.P0) % m.N
                self.events[h - 1].append(('ask', n))
                self.asked[h - 1] = max(self.asked.get(h - 1, 0), n + 1)
            elif cat == 21:
                kind, value, second, mark = self.first.setdefault(h, [r[68], v, m.sec(u(r, 8, 8)), 1])
                self.first[h][3] |= 2 * ((kind, value) != (r[68], v))
        if did == 'tick':
            day = (u(r, 8, 8) - 1) // DAY_NS
            for a in range(m.A):
                if m.ledger(a).cycles_closed != self.cycles.get(a, 0):
                    self.cycles[a] = m.ledger(a).cycles_closed
                    self.events[a].append(('close', 0))
                if (a, CREDIT) in self.term:                # open
                    self.judge(a, day)

    def judge(self, a, day):
        here = range(self.m.G0 + a * self.m.Q, self.m.G0 + (a + 1) * self.m.Q)
        done = {h for h in here if self.said.get(h, (0,))[0] in (APPLIED, OVERTAKEN)}
        let_pass = []
        for h in here:
            if h in self.first and h not in self.said:
                low = max([x for x in done if x < h], default=here[0] - 1) if not done or h > max(done) else h - 1
                missing = [x for x in range(low + 1, h) if x not in self.first]
                if len(missing) >= 3:
                    self.said[h] = REFUSED, day, 0
                else:
                    done.add(h)
                    let_pass.append(h)
        for kind in (CREDIT, REQUESTS):
            mine = [h for h in let_pass if self.first[h][0] == kind]
            before = [h for h in here if self.said.get(h, (0,))[0] == APPLIED and self.first[h][0] == kind]
            for h in mine:
                self.said[h] = OVERTAKEN, day, 0
            if mine and max(mine) > max(before, default=-1):
                h = max(mine)
                old = self.term[a, CREDIT] if kind == CREDIT else self.limits(a)[0]
                self.said[h] = APPLIED, day, old
                if kind == CREDIT:
                    self.term[a, CREDIT] = self.first[h][1]
                    self.mark[h] = self.asked.get(a, 0)
                else:
                    self.events[a].append(('change', self.first[h][1]))

    def limits(self, a):
        """request_limit, cycle_requests, limit_next"""
        limit = count = seen = 0
        for what, v in self.events[a]:
            if what == 'change' or what == 'set' and limit == 0:
                limit = v
            elif what == 'close':
                count = 0
            elif what == 'ask' and limit not in (0, NO_LIMIT) and v >= seen:
                count, seen = count + (count < limit), v + 1
        return limit, count, seen


class without:
    """The model with the table of version 7: no CHANGE slot."""
    def __init__(self, m):
        self.m, self.n = m, m.slot_count

    def __enter__(self):
        self.m.slot_count = self.m.G0

    def __exit__(self, *_):
        self.m.slot_count = self.n


def places(m, a):
    return [m.change(a, j) for j in range(m.Q)]


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    with without(m):
        bad = parts.check(m, [e[0] for e in earlier], history)
    if m.R < 24:
        return bad
    bad = [v for v in bad if v.split()[0] not in RESTATED]
    last_day = m.START_DAY + m.slot(0).days_closed
    for a in range(m.A):
        def need(ok, name):
            if not ok:
                bad.append('%s %d' % (name, a))
        au, ps = m.auth(a), places(m, a)
        applied = {k: [p for p in ps if p.state == APPLIED and p.kind == k] for k in (CREDIT, REQUESTS)}
        for p in ps:
            need(not any(p.b[2:4]) and not any(p.b[8:12]) and not any(p.b[16:40]) and not any(p.b[49:52]) and not any(p.b[62:]), 'INV-013')
            got = p.legs & 1
            need(p.legs in (0, 1, 3) and p.state <= REFUSED and (got or not any(p.b)), 'VG1')
            need(not got or p.kind == CREDIT and p.value <= MAX or p.kind == REQUESTS and 1 <= p.value <= NO_LIMIT, 'VG1')
            need(p.state == APPLIED or not p.old_value and not p.held_before, 'VG1')
            need(p.next_request <= (au.window_next if p.state == APPLIED and p.kind == CREDIT else 0), 'VG1')
            need(p.held_before == 0 or p.kind == CREDIT and p.held_before <= m.N * MAX, 'VG1')
            need(p.old_value <= (MAX if p.kind == CREDIT else NO_LIMIT), 'VG1')
            need(m.START_DAY <= p.day <= last_day or p.day == m.START_DAY - 1 and p.state if p.state else p.day == 0, 'VG1')
            need(au.status == 1 or p.state == WAITING, 'VG1')
            need(not m.clean or au.status == 0 or not got or p.state != WAITING, 'VG2')
        for k, term in ((CREDIT, au.credit_limit), (REQUESTS, au.request_limit)):
            chain = applied[k]
            need(not chain or chain[-1].value == term, 'VG3')
            need(all(q.old_value == p.value and q.day >= p.day for p, q in zip(chain, chain[1:])), 'VG3')
            need(all(any(q.kind == k and q.state == APPLIED for q in ps[j + 1:]) for j, p in enumerate(ps) if p.state == OVERTAKEN and p.kind == k), 'VG3')
        marks = [p.next_request for p in applied[CREDIT]]
        need(marks == sorted(marks), 'VG3')
        empty = 0
        for p in ps:                                        # VG4: at most two empty places before a change that was taken
            empty += not p.legs & 1
            if p.state in (APPLIED, OVERTAKEN):
                need(empty <= 2, 'VG4')
                empty = 0
        for _, (then, terms, limits) in earlier:
            for p, was in zip(ps, then[a]):
                need(not was[0] & 1 or p.legs & was[0] == was[0] and bytes(p.b[1:16]) == was[1:16], 'VG5')
                need(not was[48] or bytes(p.b[40:]) == was[40:], 'VG5')
            opened, credit, requests = terms[a]
            for k, old, term, fixed in ((CREDIT, credit, au.credit_limit, opened), (REQUESTS, requests, au.request_limit, requests)):
                new = [p for p, was in zip(ps, then[a]) if p.state == APPLIED and p.kind == k and was[48] != APPLIED]
                need(not fixed or (new[0].old_value if new else term) == old, 'VG6')
        limit, count, seen = au.request_limit, au.cycle_requests, au.limit_next
        need(count <= max([limit] + [p.old_value for p in applied[REQUESTS]]) and count <= seen <= au.window_next, 'VL2')
        for e in earlier:
            l, c, n, k = e[0][0][1][a]
            need((not l or limit) and seen >= n and (m.ledger(a).cycles_closed != k or count >= c), 'VL4')
        if history:
            need((limit, count, seen) == history.limits(a), 'VL5')
            for j, p in enumerate(ps):
                h = m.G0 + a * m.Q + j
                kind, value, second, legs = history.first.get(h, (0, 0, 0, 0))
                need((p.legs, p.kind, p.value, p.change_s, p.state, p.day, p.old_value, p.next_request)
                     == (legs, kind, value, second, *history.said.get(h, (WAITING, 0, 0)), history.mark.get(h, 0)), 'VG7')
    return bad


def snap(m):
    with without(m):
        old = parts.snap(m)
    if m.R < 24:
        return old, None
    return old, ([[bytes(p.b) for p in places(m, a)] for a in range(m.A)],
                 [(m.auth(a).status, m.auth(a).credit_limit, m.auth(a).request_limit) for a in range(m.A)], None)
