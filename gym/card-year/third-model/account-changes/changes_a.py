"""Model A of rules version 24: version 7's model A (../approval-parts/parts_a.py) with numbered changes of an account's limits,
in the words of account-changes-design.md and in the order of the settlement step: after the closed days, before open-to-buy.
Below version 24 it is version 7's model."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_a as parts
from parts_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5 and 7

F['CHANGE'] = dict(legs=(0, 1, 0), kind=(1, 1, 0), value=(4, 4, 0), change_s=(12, 4, 0), held_before=(40, 8, 0),
                   state=(48, 1, 0), day=(52, 4, 0), old_value=(56, 4, 0), next_request=(60, 2, 0))
WAITING, APPLIED, OVERTAKEN, REFUSED = range(4)
CREDIT, REQUESTS = 1, 2
GAP, NO_LIMIT = 2, 65_535


class Change:
    """A CHANGE slot, read and written by field name. (Slot keeps the name `kind` for itself.)"""
    def __init__(self, slot):
        self.__dict__['b'] = slot.b

    def __getattr__(self, f):
        o, n, _ = F['CHANGE'][f]
        return u(self.b, o, n)

    def __setattr__(self, f, v):
        o, n, _ = F['CHANGE'][f]
        self.b[o:o + n] = v.to_bytes(n, 'little')


class Model(parts.Model):
    def __init__(self, R=24, Q=8, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 24):
            raise Refused('R')
        super().__init__(R=min(R, 7), **kw)                 # the ranges of version 7
        self.R, self.Q = R, Q if R >= 24 else 0
        if not 0 <= self.Q <= 255:
            raise Refused('Q')
        self.G0 = self.slot_count                           # first CHANGE slot
        self.slot_count += self.A * self.Q
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        return 'CHANGE' if s >= self.G0 else super().kind(s)

    def change(self, a, j):
        return Change(self.slot(self.G0 + a * self.Q + j))

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 24 or self.ended or rec[22] != 1 or u(rec, 20, 2) != 21 or self.host(rec):
            return super().push(rec)
        if not self.change_fits(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.account_change(rec)

    def change_fits(self, r):
        h, v = u(r, 16, 4), int.from_bytes(r[24:32], 'little', signed=True)
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and h >= self.G0
                    and u(r, 64, 4) == 1 + (h - self.G0) // self.Q
                    and (r[68] == CREDIT and 0 <= v <= 99_999_999 or r[68] == REQUESTS and 1 <= v <= 65_535)
                    and not any(r[32:40]) and not any(r[69:]))

    def account_change(self, r):
        s = Change(self.slot(u(r, 16, 4)))
        if s.legs & 1:
            if (s.kind, s.value) != (r[68], u(r, 24, 8)):
                s.legs |= 2
                return 'applied'
            return 'ignored'
        s.legs, s.kind, s.value, s.change_s = 1, r[68], u(r, 24, 8), self.sec(u(r, 8, 8))
        return 'applied'

    def limit_test(self, s, n):
        if self.R >= 24 and s.request_limit in (0, NO_LIMIT):
            return True
        return super().limit_test(s, n)

    # -- settlement
    def tick(self, S):
        did = super().tick(S)
        if self.R >= 24 and did == 'tick':
            for a in range(self.A):
                if self.auth(a).status == 1:
                    self.changes(a, (S - 1) // DAY_NS)
        return did

    def changes(self, a, day):
        places = [self.change(a, j) for j in range(self.Q)]
        top = max((j for j, p in enumerate(places) if p.state in (APPLIED, OVERTAKEN)), default=-1)
        passed = []
        for j, p in enumerate(places):
            if not p.legs & 1 or p.state != WAITING:
                continue
            p.day = day
            if sum(not q.legs & 1 for q in places[top + 1:j]) > GAP:
                p.state = REFUSED
            else:
                passed.append(j)
                top = max(top, j)
        s, led = self.auth(a), self.ledger(a)
        for kind, term in ((CREDIT, 'credit_limit'), (REQUESTS, 'request_limit')):
            new = [j for j in passed if places[j].kind == kind]
            if not new:
                continue
            highest = max((j for j, p in enumerate(places) if p.state == APPLIED and p.kind == kind), default=-1)
            for j in new:
                places[j].state = OVERTAKEN
            if new[-1] > highest:
                p = places[new[-1]]
                p.state, p.old_value = APPLIED, getattr(s, term)
                if kind == CREDIT:
                    p.held_before, p.next_request = led.confirmed_holds, s.window_next
                setattr(s, term, p.value)
        s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds

    # -- what a payout would read
    def payout_limit(self, a):
        """CHANGE-070, term by term: every hold stays within the limits that the account has had since the hold was approved."""
        cuts = [p for p in (self.change(a, j) for j in range(self.Q)) if p.state == APPLIED and p.kind == CREDIT]
        now = self.auth(a).credit_limit
        since = lambda i: max([now] + [p.old_value for p in cuts[i:]])
        older = lambda p: sum(self.approval(a, n).hold for n in range(min(self.N, p.next_request)))
        return min([since(0)] + [since(i + 1) + min(p.held_before, older(p)) for i, p in enumerate(cuts)])

    def asked(self, a):
        """(payout limit, credit, room, what a payout of the whole credit would be)"""
        led, top = self.ledger(a), self.payout_limit(a)
        credit, room = max(0, -led.posted_balance), top - led.posted_balance - led.confirmed_holds
        return top, credit, room, max(0, min(credit, room))


def CHANGE(acc, slot, kind, value, t, tail=b'', seq=0):
    return data(21, slot, value, t, acc.to_bytes(4, 'little') + bytes([kind]) + tail, seq)
