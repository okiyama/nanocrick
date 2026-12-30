"""Model A of rules version 19: version 9's model A (../refunds/refunds_a.py) with the banks of the merchants' side, written from
acquirers-specs.md alone, line by line: intake kind by kind, then what each posting and each credited refund books, then the
close of the day. Below version 19 it is version 9's model, and `Q` is not read."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_a as refunds
from refunds_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5, 7 and 9

F['APPROVAL'].update(acquirer=(40, 2, 0))
F['REFUND'].update(wrong_bank=(2, 1, 0))
F['PARTY'] = dict(position=(0, 8, 1), day_net=(8, 8, 1), last_net=(16, 8, 1), last_day=(24, 4, 0))
AT = 100                                                    # the acquirer's number: payload 36..38 of five kinds
PLAIN = bytes(2)


class Model(refunds.Model):
    def __init__(self, R=19, Q=3, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 9, 19):
            raise Refused('R')
        super().__init__(R=min(R, 9), **kw)
        self.R, self.Y0 = R, self.slot_count                # first PARTY slot, or the end of the table
        self.Q = Q if R >= 19 else 0
        if R >= 19:
            if not 1 <= Q <= 65_534:
                raise Refused('Q')
            self.slot_count += self.I + Q + 1
            if self.slot_count > M32:
                raise Refused('slot_count')

    def kind(self, s):
        return 'PARTY' if s >= self.Y0 else super().kind(s)

    def issuer(self, i):                                    # i from 1
        return self.slot(self.Y0 + i - 1)

    def acquirer(self, q):                                  # q from 1; Q + 1 is the unassigned one
        return self.slot(self.Y0 + self.I + q - 1)

    def parties(self):
        return [self.slot(h) for h in range(self.Y0, self.slot_count)]

    def bank_of(self, merchant):
        return 1 + merchant % self.Q

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R < 19 or self.ended or rec[22] != 1 or kind not in (2, 3, 4, 8, 11) or self.host(rec):
            return super().push(rec)
        plain = rec[:AT] + PLAIN + rec[AT + 2:]
        right = u(rec, AT, 2) == self.bank_of(u(rec, 72, 4))
        good = {2: self.application, 3: self.application, 4: lambda r: self.names_an_approval(r) and self.part_fits(r) and right,
                8: lambda r: self.names_an_approval(r) and not any(r[80:]), 11: self.refund_fits}[kind](plain)
        if not good:
            return self.dead(rec, 11, 0)
        self.clean = False
        if kind == 11:
            s = self.slot(u(rec, 16, 4))
            if s.legs & 1:
                return 'ignored'
            did = super().push(sealed(plain))
            s.wrong_bank = int(not right)
            return did
        return {2: self.auth_decide, 3: self.auth_record, 4: self.part, 8: self.reversal}[kind](rec)

    def refund_fits(self, r):
        return u(r, 16, 4) < self.Y0 and super().refund_fits(r)

    def auth_decide(self, r):
        if self.R < 19 or u(r, AT, 2) == self.bank_of(u(r, 72, 4)):
            return super().auth_decide(r)
        astray = bytearray(r)                               # no route: what version 9 says of a request to another issuer
        astray[78:80] = PLAIN
        return super().auth_decide(bytes(astray))

    # -- the settlement step
    def book(self, account, bank, amount):
        for p, x in ((self.issuer(1 + account % self.I), -amount), (self.acquirer(bank), amount)):
            p.position += x
            p.day_net += x

    def post_parts(self, s, led, now):
        d = s.clearing_amount - s.posted
        super().post_parts(s, led, now)
        if self.R >= 19 and d:
            if s.acquirer == 0:
                s.acquirer = self.bank_of(s.merchant) if s.legs & 1 else self.Q + 1
            self.book(next(a for a in range(self.A) if self.ledger(a) is led), s.acquirer, d)

    def credit(self, a, r, led, day, open_day):
        super().credit(a, r, led, day, open_day)
        if self.R >= 19:
            self.book(a, self.bank_of(r.merchant), -r.refund_amount)

    def tick(self, S):
        before = self.slot(0).days_closed
        did = super().tick(S)
        if self.R >= 19 and self.slot(0).days_closed != before:
            for p in self.parties():
                p.last_net, p.day_net, p.last_day = p.day_net, 0, S // DAY_NS - 1
        return did


def sealed(r):
    return seal(bytearray(r))


def via(r, bank=None, Q=3, merchant=None):
    """The record r, sent through a bank (that of the merchant it names when left out); merchant: put in its place first."""
    r = bytearray(r)
    if merchant is not None:
        r[72:76] = merchant.to_bytes(4, 'little')
    r[AT:AT + 2] = (1 + u(r, 72, 4) % Q if bank is None else bank).to_bytes(2, 'little')
    return seal(r)
