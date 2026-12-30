"""VT1 to VT7 and the invariants of version 10 at version 12, as predicates over a table of model A at a barrier.

The invariants of version 10 judge a view of the table without numbers: a request that was refused for its number (9) or by a
control of the virtual card (10) shows as one that was not routed (4), and bytes 48 to 63 of every AUTH slot are 0.  What the view
hides is judged here.  VT2, VT3, VT4 and VT7 are computed from the records and the egress alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path'))
import front_invariants as ten
from tokens_a import ACTIVE, CARD, DAY_NS, ENDED, FINISH, FITS, MOST, parts, u

NAMES = {1: 'token_1', 2: 'token_2', 3: 'card_word'}


def cls(r):
    return u(r, 32, 8) // 10**14 % 10


def bare(r):
    """What an egress record has in common with the record that was answered."""
    return r[:22] + r[24:40] + r[64:]


class History(ten.History):
    """`issued`: by (account, class) the record that filled the word; `ended`: those with an accepted end; `good`: the decision legs
    whose number was good where it was used, when they came; `said`: by approval, the class of the answered request."""
    def __init__(self, m):
        super().__init__(m)
        self.issued, self.ended, self.good, self.said = {}, set(), set(), {}

    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if m.R < 12 or did == 'after-end' or did.startswith('dead') or r[22] != 1:
            return
        kind = u(r, 20, 2)
        if kind == 12:
            key = u(r, 16, 4) - 1, cls(r)
            if r[64] == FINISH:
                self.ended.add(key)
            elif key not in self.issued and key not in self.ended:
                self.issued[key] = r
        if kind != 2:
            return
        at, c = divmod(u(r, 68, 4) - m.P0, m.N), cls(r)
        got = self.issued.get((at[0], c))
        if got is not None and (at[0], c) not in self.ended:
            what, lock = got[65], u(got, 68, 4)
            if (r[84] in FITS[what] if c < CARD else r[84] > 3) and (what not in (2, 6, 7) or lock == u(r, 72, 4)):
                self.good.add(bare(r))
        if did.startswith('code'):
            self.said[at] = c
            if did == 'code 9':                             # VF4 at version 12: another refusal came first
                code, late, _, byte = self.decided[at]
                self.decided[at] = code, late, False, byte


def view(m):
    keep = {}

    def change(h, off, b):
        keep.setdefault(h, bytes(m.slot(h).b))
        m.slot(h).b[off:off + len(b)] = b
    for a in range(m.A):
        log = m.auth(a).decision_log
        change(1 + a, 16, sum((4 if e in (9, 10) else e) << 4 * i for i in range(16) for e in (log >> 4 * i & 15,)).to_bytes(8, 'little'))
        change(1 + a, 48, bytes(16))
        for n in range(m.N):
            if m.approval(a, n).response in (9, 10):
                change(m.P0 + a * m.N + n, 49, b'\4')
    return keep


back = ten.back


def words(m):
    return {(a, c): (getattr(m.auth(a), name), m.auth(a).card_left if c == CARD else 0) for a in range(m.A) for c, name in NAMES.items()}


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines."""
    if m.R < 12:
        return ten.check(m, [e[0] for e in earlier], history, regular)
    bad = []

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    S, paid, wrong = m.slot(0).last_settle_ns, {}, set()
    for r in m.egress if history else ():
        at = u(r, 64, 4) - 1, cls(r)
        if at[1]:
            paid.setdefault(at, []).append(u(r, 24, 8))
            if bare(r) not in history.good:
                wrong.add(at)
    for (a, c), (w, left) in words(m).items():
        kind, state, month, merchant = parts(w)
        at = a, c
        need(state < 3 and (kind in ((0, 4, 5, 6, 7) if c == CARD else (0, 1, 2, 3))) and (kind != 0 or not month and not merchant and state != ACTIVE)
             and (kind == 0 or state != 0) and (not merchant or kind in (2, 6, 7)) and left <= MOST and (kind != 0 or left == 0), 'VT1', at)
        if m.clean and S:
            need(state != ACTIVE or month >= m.month(S // DAY_NS), 'VT5', at)
        for e in earlier:
            w0, left0 = e[1].get(at, (0, 0))
            k0, s0, m0, l0 = parts(w0)
            need(state >= s0 and (k0 == 0 or (kind, month, merchant) == (k0, m0, l0)) and (s0 == 0 or left <= left0)
                 and not (k0 == 0 and s0 == ENDED and kind), 'VT6', at)
        if history:
            got = history.issued.get(at)
            want = (got[65], got[66], u(got, 68, 4)) if got else (0, 0, 0)
            need((kind, month, merchant) == want and (state != 0) == (got is not None or at in history.ended) and (state == ENDED or at not in history.ended)
                 and (state != ENDED or at in history.ended or kind in (5, 7) and at in paid or month < (m.month(S // DAY_NS) if S else 0)), 'VT2', at)
            need(at not in wrong, 'VT4', at)
            if c == CARD:
                sums = paid.get(at, [])
                need(left == (u(got, 24, 8) if got else 0) - sum(sums) and (kind not in (5, 7) or len(sums) <= (state == ENDED)), 'VT3', at)
    if history:
        for (a, n), c in history.said.items():
            q, s = m.approval(a, n), m.auth(a)
            i = n - s.window_base
            code = q.response or (s.decision_log >> 4 * i & 15 if 0 <= i < 16 else 0)
            need(code not in ({0: (9, 10), 1: (10,), 2: (10,), 3: (6,)}[c]), 'VT7', (a, n))
    keep = view(m)
    bad += ten.check(m, [e[2] for e in earlier], history, regular)
    back(m, keep)
    return bad


def snap(m):
    if m.R < 12:
        return ten.snap(m), None, None
    keep = view(m)
    got = ten.snap(m)
    back(m, keep)
    return None, words(m), got
