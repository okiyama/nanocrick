"""Model B of a changed year: two cards of version 6's model B (../stand-in/standin_b.py) with a clerk between them.

The first card has the old rules and the old tag and gets the records up to the CHECKPOINT of E.  Then the clerk copies the table,
the epoch and both outputs to the second card, which has the new rules.  After a change from 5 to 6 the clerk keeps the network's
books himself until a TICK is accepted: he answers for the network from its seven bytes alone, lets the card do the account's
part, and writes the network's bytes over whatever the card made of them.  At the TICK he closes his books."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_b as standin
from standin_b import COUNT, NEXT, Refused  # noqa: F401


@dataclass
class Params(standin.Params):
    prior_version: int = 0                                  # 0: no change
    prior_tag: int = 1
    change_epoch: int = 1
    run_tag: int = 2


class Year:
    def __init__(self, p):
        own = {k: v for k, v in vars(p).items() if k not in ('prior_version', 'prior_tag', 'change_epoch')}
        self.p, self.now = p, standin.Card(standin.Params(**own))
        self.new, self.books = self.now, False              # books: the clerk answers for the network
        if p.prior_version:
            if p.rules_version - p.prior_version != 1 or p.prior_version not in (4, 5):
                raise Refused('the pair')
            if p.prior_tag == p.run_tag or not 0 < p.prior_tag < 2**64 or not 0 < p.change_epoch < 2**64:
                raise Refused('the change')
            self.now = standin.Card(replace(standin.Params(**own), rules_version=p.prior_version, run_tag=p.prior_tag))
        self.egress, self.dlq = [], []

    egress = property(lambda self: self.now.egress, lambda self, v: self.both('egress', v))
    dlq = property(lambda self: self.now.dlq, lambda self, v: self.both('dlq', v))
    t = property(lambda self: self.now.t)
    ckpt = property(lambda self: self.now.ckpt)

    def both(self, name, v):
        setattr(self.now, name, v)
        setattr(self.new, name, v)

    def g(self, *a): return self.now.g(*a)
    def slot(self, h): return self.now.slot(h)

    def load(self, table, epoch):
        if self.now is not self.new and epoch >= self.p.change_epoch:
            self.now = self.new
        self.now.load(table, epoch)
        self.books = self.p.prior_version == 5 and self.now is self.new and self.g(0, 0, 8) != self.p.run_tag
        return self

    def turn(self):
        self.new.load(bytes(self.now.t), self.now.ckpt)
        self.now = self.new
        self.books = self.p.prior_version == 5

    def push(self, rec):
        rec, c, dead = bytes(rec), self.now, len(self.dlq)
        if c is not self.new:
            before = c.ckpt
            c.push(rec)
            if before < c.ckpt == self.p.change_epoch:
                self.turn()
            return
        if not self.books or c.ended:
            return c.push(rec)
        if rec[22] == 1 and rec[20:22] == b'\2\0':
            h, word = self.network(rec)
            c.push(rec)
            if len(self.dlq) == dead:
                c.s(h, 32, 7, word)
            return
        c.push(rec)
        if rec[22] == 0xFC and len(self.dlq) == dead:
            self.level()

    def network(self, rec):
        """What the network's seven bytes are after this request, if it is accepted: (AUTH slot, number of 56 bits)."""
        c, p = self.new, self.p
        x, (h, app), issuer, ms = struct.unpack_from('<q', rec, 24)[0], struct.unpack_from('<II', rec, 64), *struct.unpack_from('<HI', rec, 78)
        if not 1 <= h <= p.a:
            return 1, 0                                     # a dead letter: the number is not used
        n, word = (app - c.ap0) % p.n, c.g(h, 32, 7)
        total, known, count = word % NEXT, word // NEXT % 65_536, word // COUNT
        asked = issuer == 1 + (h - 1) % p.issuers and ms > p.standin_timer_ms
        if asked and n >= known and x <= p.standin_max_amount and total + x <= p.standin_day_sum and count < p.standin_day_count:
            total, count = total + x, count + 1
        return h, total + max(known, n + 1) * NEXT + count * COUNT

    def level(self):
        self.books, c = False, self.new
        for a in range(self.p.a):
            c.s(c.auth(a), 36, 2, c.g(c.auth(a), 4, 2))
