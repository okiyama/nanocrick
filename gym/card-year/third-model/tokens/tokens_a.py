"""Model A of rules version 12: version 10's model A (../front-of-path/front_a.py) and numbers that stand in for the card, written
from tokens-specs.md alone, line by line: the number, the record that issues and ends one, the decision with two tests more, and
the settlement step that ends what is past its last good month.

Model(R=12, ...).push(record); load(table, epoch) goes on from a table alone.  Version 11 is not in this tree and is refused."""
import os
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path')]
import evidence_a
import front_a as front
from front_a import *  # noqa: F401,F403  the builders and constants of the versions before
from front_a import u
from model_a import DAY_NS, data, date

F['AUTH'].update(token_1=(48, 4, 0), token_2=(52, 4, 0), card_left=(56, 4, 0), card_word=(60, 4, 0))
FIRST, SECOND, CARD = 1, 2, 3                               # the class digit
WALLET, STORED, CHECKOUT, REUSABLE, SINGLE, REUSABLE_LOCKED, SINGLE_LOCKED = range(1, 8)
NEVER_ISSUED, ACTIVE, ENDED = range(3)
ISSUE, FINISH = 1, 2
DECLINED_CREDENTIAL, DECLINED_CONTROL = 9, 10
MOST = 99_999_999                                           # the greatest account within an issuer, and no limit as an amount
FITS = {WALLET: (CONTACTLESS,), STORED: (ON_FILE,), CHECKOUT: (ONLINE,)}


def number(a, cls, I):
    """The 16 digits for account a."""
    digits = '9%d%05d%08d' % (cls, 1 + a % I, a // I)
    total = 0
    for i, c in enumerate(digits):
        d = int(c) * (2 if i % 2 == 0 else 1)
        total += d - 9 if d > 9 else d
    return int(digits + str(-total % 10))


def word(kind, state, month, merchant=0):
    return kind | state << 3 | month << 5 | merchant << 12


def parts(w):
    """kind, state, last good month, merchant"""
    return w & 7, w >> 3 & 3, w >> 5 & 127, w >> 12


class Model(front.Model):
    def __init__(self, R=12, **kw):
        if R not in (1, 2, 3, 4, 5, 6, 10, 12):
            raise Refused('R')
        if R >= 12 and kw.get('A', 2) >= 1 and kw.get('I', 4) >= 1 and (kw.get('A', 2) - 1) // kw.get('I', 4) > MOST:
            raise Refused('I')
        super().__init__(R=min(R, 10), **kw)
        self.R = R

    def cls(self, r):
        """The class of the number that a record carries, 0 without one."""
        return u(r, 32, 8) // 10**14 % 10

    # -- records
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 12 or self.ended or rec[22] != 1 or u(rec, 20, 2) != 12 or self.host(rec):
            return super().push(rec)
        if not self.credential_ok(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.credential(rec)

    def application(self, r):
        if self.R >= 10 and u(r, 20, 2) in (2, 3) and result(r) == REFUSED:
            return False                                    # whatever its number is
        if self.R >= 12 and u(r, 20, 2) in (2, 3) and any(r[32:40]):
            acc = u(r, 64, 4)
            if not 1 <= acc <= self.A or u(r, 32, 8) not in [number(acc - 1, c, self.I) for c in (FIRST, SECOND, CARD)]:
                return False
            r = r[:32] + bytes(8) + r[40:]                  # version 10 judges the rest, with the value that this leg would have
            r = r[:88] + evidence_a.value(r) + r[96:] if r[85] & 1 else r
        return super().application(r)

    def credential_ok(self, r):
        x, action, kind, month, merchant = int.from_bytes(r[24:32], 'little', signed=True), r[64], r[65], r[66], u(r, 68, 4)
        if not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or not 1 <= x <= MOST:
            return False
        if self.kind(u(r, 16, 4)) != 'AUTH' or r[67] or any(r[72:]):
            return False
        c = self.cls(r)
        if c not in (FIRST, SECOND, CARD) or u(r, 32, 8) != number(u(r, 16, 4) - 1, c, self.I):
            return False
        if action == FINISH:
            return not kind and not month and not merchant and x == MOST
        if action != ISSUE or month > 127 or merchant >= 2**20:
            return False
        if kind not in ((REUSABLE, SINGLE, REUSABLE_LOCKED, SINGLE_LOCKED) if c == CARD else (WALLET, STORED, CHECKOUT)):
            return False
        return (c == CARD or x == MOST) and (merchant == 0 or kind in (STORED, REUSABLE_LOCKED, SINGLE_LOCKED))

    def credential(self, r):
        s, c = self.slot(u(r, 16, 4)), self.cls(r)
        name = {FIRST: 'token_1', SECOND: 'token_2', CARD: 'card_word'}[c]
        kind, state, month, merchant = parts(getattr(s, name))
        if r[64] == FINISH:
            setattr(s, name, word(kind, ENDED, month, merchant))
            return 'applied'
        if state != NEVER_ISSUED:
            return 'ignored'
        setattr(s, name, word(r[65], ACTIVE, r[66], u(r, 68, 4)))
        if c == CARD:
            s.card_left = u(r, 24, 8)
        return 'applied'

    # -- the decision
    def token_good(self, s, r):
        kind, state, _, merchant = parts(s.token_1 if self.cls(r) == FIRST else s.token_2)
        return state == ACTIVE and r[84] in FITS[kind] and (kind != STORED or merchant == u(r, 72, 4))

    def auth_decide(self, r):
        if self.R < 12:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s, c = u(r, 24, 8), self.auth(a), self.cls(r)
        within = self.limit_test(s, n)
        i = n - s.window_base
        if i < 0 or i <= 15 and s.decision_log >> 4 * i & 15:
            return 'ignored'
        routed, late = u(r, 78, 2) == 1 + a % self.I, u(r, 80, 4) > self.TIMER
        kind, state, month, lock = parts(s.card_word)
        if not routed:
            code = 4
        elif c in (FIRST, SECOND) and not self.token_good(s, r):
            code = DECLINED_CREDENTIAL                      # the network, before it asks whether the issuer is late
        elif late and c == CARD:                            # the network cannot see what the card may still do
            code = STANDIN_DECLINED
        elif late:
            code = self.network_answers(s, n, x)
        elif c == CARD and not (state == ACTIVE and r[84] in (KEYED, ON_FILE, ONLINE)):
            code = DECLINED_CREDENTIAL
        elif s.status == 0:
            code = 3
        elif not within:
            code = 5
        elif c == CARD and (x > s.card_left or kind in (REUSABLE_LOCKED, SINGLE_LOCKED) and lock != u(r, 72, 4)):
            code = DECLINED_CONTROL
        elif x > s.open_to_buy - s.holds_window:
            code = 2
        else:
            code = 1
        s.network_next = max(s.network_next, n + 1)
        s.window_next = max(s.window_next, n + 1)
        if i >= 16:
            return 'unlogged'
        s.decision_log |= code << 4 * i
        if code == 1:
            s.holds_window += x
            if c == CARD:
                s.card_left -= x
                if kind in (SINGLE, SINGLE_LOCKED):
                    s.card_word = word(kind, ENDED, month, lock)
        if code in (1, STANDIN_APPROVED):
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

    # -- settlement
    def month(self, day):
        first, d = date(self.START_DAY), date(day)
        return (d.year - first.year) * 12 + d.month - first.month

    def tick(self, S):
        did = super().tick(S)
        if self.R >= 12 and did == 'tick':
            now = self.month(S // DAY_NS)
            for a in range(self.A):
                s = self.auth(a)
                for name in ('token_1', 'token_2', 'card_word'):
                    kind, state, month, merchant = parts(getattr(s, name))
                    if state == ACTIVE and month < now:
                        setattr(s, name, word(kind, ENDED, month, merchant))
        return did


def CREDENTIAL(acc, cls, t, kind=0, month=0, merchant=0, limit=MOST, seq=0, I=4):
    """An issue when a kind is given, else an end."""
    p = bytes([ISSUE if kind else FINISH, kind, month, 0]) + merchant.to_bytes(4, 'little')
    r = bytearray(data(12, acc, limit, t, p, seq))
    r[32:40] = number(acc - 1, cls, I).to_bytes(8, 'little')
    return seal(r)


def carrying(rec, cls, I=4):
    """An authorization leg with the number of that class for its account; the value has to be made afterwards."""
    return seal(rec[:32] + number(u(rec, 64, 4) - 1, cls, I).to_bytes(8, 'little') + rec[40:])
