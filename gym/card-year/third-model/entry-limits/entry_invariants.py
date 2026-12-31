"""VE1 to VE9 and the invariants of version 12 at version 20, as predicates over a table of model A at a barrier.

The invariants of version 12 judge a view of the table without limits by entry method: a request refused by them (11) shows as one that
was not routed (4), bit 7 of every presentation and byte 39 of every AUTH slot are 0, and the amount left is what version 12 would have
left.  What the view hides is judged here.  VE2 to VE5 are computed from the records and the egress.

VE7 to VE9 speak of one record: `step` is given the account's slot from before it and from after it.

VE5 is a line for well-formed streams.  Here it is asked of every account whose legs agree, at every barrier, clean or not."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens'))
import tokens_invariants as twelve
import entry_a
from entry_a import CARD, LOWEST, MARK, MOST, cost, parts, result, CLAIMED, u
from tokens_invariants import bare, cls


class History(twelve.History):
    """`cycle`: by decision leg, the cycles that its account had closed when it came; `leg`: by approval, (class, amount, whether a step
    had posted a charge before it) of the first record leg; `told`: by approval, (class, amount) of the answered decision, and its code; `charged`:
    by account, what was charged to marked approvals; `early`: accounts with such a charge before the card was issued;
    `waiting`, `settled`: approvals whose charge waits for a step, and those whose charge a step has posted; `decided`: by approval,
    (late, routed, result) of the answered request, where one with a token that is not good counts as not routed."""
    def __init__(self, m):
        super().__init__(m)
        self.cycle, self.leg, self.told, self.cleared, self.charged, self.early = {}, {}, {}, set(), {}, set()
        self.waiting, self.settled, self.decided = set(), set(), {}

    def feed(self, r, did):
        if did == 'dropped':                                # no slot has a byte of it
            return
        super().feed(r, did)
        m = self.m
        if did == 'tick':
            self.settled |= self.waiting
            self.waiting = set()
        if m.R < 20 or did == 'after-end' or did.startswith('dead') or r[22] != 1 or u(r, 20, 2) not in (2, 3, 4):
            return
        at = divmod((u(r, 68, 4) if u(r, 20, 2) != 4 else u(r, 16, 4)) - m.P0, m.N)
        if u(r, 20, 2) == 2:
            self.cycle.setdefault(bare(r), m.ledger(at[0]).cycles_closed)
            if did.startswith('code'):
                self.told[at] = cls(r), u(r, 24, 8), int(did.split()[1])
                self.decided[at] = u(r, 80, 4) > m.TIMER, u(r, 78, 2) == 1 + at[0] % m.I and did != 'code 9', result(r)
        elif u(r, 20, 2) == 3:
            self.leg.setdefault(at, (cls(r), u(r, 24, 8), at in self.settled))
        elif at not in self.cleared:
            self.cleared.add(at)
            self.waiting.add(at)
            self.charged[at[0]] = self.charged.get(at[0], 0) + u(r, 24, 8)
            if (at[0], CARD) not in self.issued:
                self.early.add(at[0])

    def agree(self, a):
        """No approved request of the account has a record leg that says something else, and nothing can have met a stop."""
        return a not in self.early and self.charged.get(a, 0) < 2**31 - MOST and all(
            self.leg.get(at, (c, x))[:2] == (c, x) for at, (c, x, code) in self.told.items() if at[0] == a and code in (1, 6))


def would_be(m, a, history):
    """What version 12 would have left: the limit issued less every approval by the card."""
    got = history.issued.get((a, CARD)) if history else None
    return max(0, u(got, 24, 8) - sum(u(r, 24, 8) for r in m.egress if u(r, 64, 4) == a + 1 and cls(r) == CARD)) if got else 0


def view(m, history):
    keep = {}

    def change(h, off, b):
        keep.setdefault(h, bytes(m.slot(h).b))
        m.slot(h).b[off:off + len(b)] = b
    for a in range(m.A):
        s = m.auth(a)
        log, left = s.decision_log, would_be(m, a, history)
        change(1 + a, 16, sum((4 if e == 11 else e) << 4 * i for i in range(16) for e in (log >> 4 * i & 15,)).to_bytes(8, 'little'))
        change(1 + a, 39, b'\0')
        change(1 + a, 56, left.to_bytes(4, 'little'))
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            if q.presentation & MARK:
                change(h, 1, bytes([q.presentation & ~MARK]))
            if q.response == 11:
                change(h, 49, b'\4')
    return keep


back = twelve.back


def asked(m, r):
    """(account, number, whether the request is routed, in time and unproven by a claim with no token that is not good, whether it is
    proven), before the record is applied; None for a record that is no decision leg."""
    if r[22] != 1 or u(r, 20, 2) != 2:
        return None
    a, n = divmod(u(r, 68, 4) - m.P0, m.N)
    asks = result(r) == CLAIMED and u(r, 80, 4) <= m.TIMER and u(r, 78, 2) == 1 + a % m.I and not (cls(r) in (1, 2) and not m.token_good(m.auth(a), r))
    return a, n, asks, result(r) == entry_a.PROVEN


def step(m, r, asked_, old, new, closed):
    """VE7 to VE9. old, new: the AUTH slot before and after the record, or for a TICK, with asked_ None, of one account, of which a
    cycle was closed or not."""
    at = lambda s, off, size: int.from_bytes(s[off:off + size], 'little')
    if asked_ is None:
        return [] if new[39] == (0 if closed else old[39]) else ['VE7']
    a, n, asks, proven = asked_
    i, x, bad = n - at(old, 2, 2), u(r, 24, 8), []
    leap = not proven and n - at(old, 36, 2) >= entry_a.WINDOW
    fresh = not leap and (i > 15 or i >= 0 and not at(old, 16, 8) >> 4 * i & 15)
    top = m.CEILING.get(r[84], 0)
    passes = not (top and x > top) and (not m.POINTS or n >= at(old, 36, 2) and old[39] + cost(x) <= m.POINTS)
    if new[39] != old[39] + (cost(x) if fresh and asks and passes and m.POINTS else 0):
        bad.append('VE7')
    if fresh and i < 16:
        code, limit = at(new, 16, 8) >> 4 * i & 15, at(old, 40, 2)
        if code in (1, 2, 10) and asks and not passes or code == 11 and not (
                asks and not passes and old[0] == 1 and (cls(r) != CARD or old[60] >> 3 & 3 == 1 and r[84] > 3)
                and (not limit or n >= at(old, 44, 2) and at(old, 42, 2) < limit)):
            bad.append('VE8')
    if leap and old != new:
        bad.append('VE9')
    return bad


def facts(m):
    return [(m.auth(a).entry_points, m.ledger(a).cycles_closed, [(m.approval(a, n).legs & 1, m.approval(a, n).presentation & MARK) for n in range(m.N)])
            for a in range(m.A)]


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines."""
    if m.R < 20:
        return twelve.check(m, [e[0] for e in earlier], history, regular)
    bad = []

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    now = facts(m)
    used = [0] * m.A
    for r in m.egress if history else ():
        a, x = u(r, 64, 4) - 1, u(r, 24, 8)
        if result(r) == CLAIMED and u(r, 80, 4) <= m.TIMER:
            need(not m.CEILING[r[84]] or x <= m.CEILING[r[84]], 'VE3', a)
            used[a] += cost(x) * (history.cycle.get(bare(r)) == now[a][1])
    for a, (points, closed, marks) in enumerate(now):
        s = m.auth(a)
        need(points <= m.POINTS and LOWEST <= s.card_left <= MOST and (parts(s.card_word)[0] or not s.card_left)
             and all(leg or not mark for leg, mark in marks), 'VE1', a)
        for e in earlier:
            points0, closed0, marks0 = e[1][a]
            need((closed != closed0 or points >= points0) and all(not leg0 or mark == mark0 for (leg0, mark0), (_, mark) in zip(marks0, marks)), 'VE6', a)
        if not history:
            continue
        need(not m.POINTS or used[a] <= points, 'VE3', a)
        use = 0
        for n, (_, mark) in enumerate(marks):
            q, at = m.approval(a, n), (a, n)
            c, x, early = history.leg.get(at, (0, 0, True))
            need(bool(mark) == (c == CARD and not early), 'VE2', at)
            i = n - s.window_base
            code = q.response or (s.decision_log >> 4 * i & 15 if 0 <= i < 16 else 0)
            if code == 11:
                late, routed, shown = history.decided.get(at, (True, False, 0))
                need(routed and not late and shown == CLAIMED, 'VE4', at)
            use += (q.hold + q.posted) * bool(mark)
            c, x, code = history.told.get(at, (0, 0, 0))
            if c == CARD and code == 1 and (not mark or not q.state or not q.response):
                use += x
        got = history.issued.get((a, CARD))
        if parts(s.card_word)[0] in (5, 7):                 # single use: the form that VT3 has at version 20
            sold = sum(u(r, 64, 4) == a + 1 and cls(r) == CARD for r in m.egress)
            need(sold <= (parts(s.card_word)[1] == 2), 'VT3', a)
        if got and history.agree(a):
            need(u(got, 24, 8) - s.card_left == use, 'VE5', a)
    keep = view(m, history)
    bad += [v for v in twelve.check(m, [e[2] for e in earlier], history, regular) if v.split()[0] != 'VT3']
    back(m, keep)
    return bad


def snap(m, history=None):
    if m.R < 20:
        return twelve.snap(m), None, None
    now = facts(m)
    keep = view(m, history)
    got = twelve.snap(m)
    back(m, keep)
    return None, now, got
