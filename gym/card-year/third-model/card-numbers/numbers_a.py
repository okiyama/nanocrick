"""Model A of rules version 21: version 12's model A (../tokens/tokens_a.py) behind a resolver that keeps a list and a file, written
from card-numbers-specs.md alone, line by line: the form of a number, the record that settles a place, the swap, the entry, the
restart.

Model(R=21, ...).push(record).  `disk` is the file numbers.bin as the run has written it, `committed` its length at the last
accepted CHECKPOINT.  load(table, epoch, disk, committed, index) goes on from an image: it cuts the file and reads the list from
it.  It stands on the model of version 12: the parts, the interest, the refunds, the stand-in over days and the entry limits of the
versions 7 to 9, 17 and 20 are not in it, and it refuses those numbers."""
import os
import struct
import sys
import zlib
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens')]
import tokens_a as tokens
import evidence_a
import front_a
from tokens_a import *  # noqa: F401,F403  the builders and constants of the versions before
from tokens_a import u

ENTRY = 32
OWN = 0                                                     # the class of the card's own number


class Damaged(Exception):
    """A file that the start refuses."""


def make_number(cls, issuer, digits):
    """The number of that class and issuer with these eight drawn digits."""
    body = '9%d%05d%08d' % (cls, issuer, digits)
    total = sum(sum(map(int, str(int(c) * (2 - i % 2)))) for i, c in enumerate(body))
    return int(body + str(-total % 10))


def fits(v, classes, issuer):
    """Whether v is a number of one of these classes and of this issuer."""
    s = str(v)
    return len(s) == 16 and s[0] == '9' and int(s[1]) in classes and int(s[2:7]) == issuer and make_number(int(s[1]), issuer, int(s[7:15])) == v


def entry(run_tag, place, v, account, cls, bound, index):
    """The entry at that place of the file (0 for the first)."""
    head = struct.pack('<QIBBHQ', v, account, cls, bound, 0, index)
    return head + struct.pack('<II', zlib.crc32(struct.pack('<QQ', run_tag, place) + head), 0)


class Model(tokens.Model):
    def __init__(self, R=21, **kw):
        if R not in (1, 2, 3, 4, 5, 6, 10, 12, 21):
            raise Refused('R')
        super().__init__(R=min(R, 12), **kw)
        self.R = R
        self.bound, self.settled, self.disk, self.fresh, self.committed, self.index = {}, set(), b'', b'', 0, 0

    # -- the list
    def settles(self, r):
        """What a record settles: (account slot, class, number, binds), or None."""
        if r[22] != 1 or self.host(r) or u(r, 20, 2) not in (1, 12) or not (self.application(r) if u(r, 20, 2) == 1 else self.credential_ok(r)):
            return None
        return u(r, 16, 4), self.cls(r), u(r, 32, 8), u(r, 20, 2) == 1 or r[64] == ISSUE

    def note(self, account, cls, v, binds, index):
        if (account, cls) in self.settled:
            return
        binds = binds and v not in self.bound
        place = (len(self.disk) + len(self.fresh)) // ENTRY
        self.fresh += entry(self.RUN_TAG, place, v, account, cls, binds, index)
        self.settled.add((account, cls))
        if binds:
            self.bound[v] = account

    def resolve(self, r):
        if r[22] != 1 or u(r, 20, 2) not in (2, 3) or not r[44] & 1 or self.host(r):
            return r
        account, n = self.bound.get(u(r, 32, 8)), u(r, 68, 4)
        if account is None or u(r, 16, 4) or u(r, 64, 4) or n >= self.N:
            return seal(r[:16] + bytes(4) + r[20:]) if u(r, 16, 4) else r
        app = self.P0 + (account - 1) * self.N + n
        domain = account if u(r, 20, 2) == 2 else app
        return seal(r[:16] + domain.to_bytes(4, 'little') + r[20:64] + account.to_bytes(4, 'little') + app.to_bytes(4, 'little') + r[72:])

    # -- records
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 21 or self.ended:
            return super().push(rec)
        rec = self.resolve(rec)
        got = self.settles(rec)
        if got:
            self.note(*got, self.index)
        if rec[22] == 0xFF:                                 # before the pull returns
            self.disk, self.fresh = self.disk + self.fresh, b''
        self.index += 1
        did = super().push(rec)
        if did == 'checkpoint':
            self.committed = len(self.disk)
        return did

    def application(self, r):
        if self.R < 21 or u(r, 20, 2) > 3:
            return super().application(r)
        if u(r, 20, 2) == 1 and not fits(u(r, 32, 8), (OWN,), self.issuer(r)):
            return False
        asks = u(r, 20, 2) != 1
        if asks and front_a.result(r) == front_a.REFUSED:   # a refused leg is a dead letter
            return False
        r = r[:32] + bytes(8) + r[40:]                      # version 10 judges the rest, with the value that this leg would have
        return front_a.Model.application(self, r[:88] + evidence_a.value(r) + r[96:] if asks and r[85] & 1 else r)

    def issuer(self, r):
        return 1 + (u(r, 16, 4) - 1) % self.I

    def credential_ok(self, r):
        if self.R >= 21:
            if not fits(u(r, 32, 8), (FIRST, SECOND, CARD), self.issuer(r)) or self.kind(u(r, 16, 4)) != 'AUTH':
                return False
            r = r[:32] + number(u(r, 16, 4) - 1, self.cls(r), self.I).to_bytes(8, 'little') + r[40:]
        return super().credential_ok(r)

    # -- a restart
    def load(self, table, epoch, disk=b'', committed=0, index=0):
        super().load(table, epoch)
        if self.R < 21:
            return self
        self.index, self.committed = index, committed
        if committed % ENTRY or committed > 4 * self.A * ENTRY or disk is None or len(disk) < committed:
            raise Damaged('length')
        self.disk = disk[:committed]
        for k in range(committed // ENTRY):
            e = self.disk[ENTRY * k:ENTRY * k + ENTRY]
            v, account, cls, bound, _, at = struct.unpack_from('<QIBBHQ', e)
            if entry(self.RUN_TAG, k, v, account, cls, bound, at) != e:
                raise Damaged('entry %d' % k)
            self.settled.add((account, cls))
            if bound:
                self.bound[v] = account
        return self


# -- builders: what a sender writes at version 21 ---------------------------------------------------------------------------
def OPENED(acc, limit, cycle_day, t, v, seq=0):
    r = bytearray(OPENACC(acc, limit, cycle_day, t, seq))
    r[32:40] = v.to_bytes(8, 'little')
    return seal(r)


def CREDENTIALED(acc, v, t, kind=0, month=0, merchant=0, limit=MOST, seq=0):
    r = bytearray(CREDENTIAL(acc, 1, t, kind, month, merchant, limit, seq))
    r[32:40] = v.to_bytes(8, 'little')
    return seal(r)


def asked(resolved, P0, N):
    """The request leg as its sender writes it, from the leg as it stands behind the resolver."""
    app = u(resolved, 68, 4)
    return seal(resolved[:16] + bytes(4) + resolved[20:64] + bytes(4) + ((app - P0) % N).to_bytes(4, 'little') + resolved[72:])
