"""Model B of rules version 21: version 12's model B (../tokens/tokens_b.py), which never hears of a drawn number.

It keeps no list.  It keeps the records that settled a place, and for each request it looks back through them for the account.
Then it hands version 12 the twin of the record: the same record with the number that version 12 would compute for that account
and class, 0 for the card's own, and with a value that is right or wrong as the value was.  What version 12 puts out, it puts out
with the real record in the twin's place.  The file is written down from the records at the end of each barrier, with a checksum
that is worked out bit by bit."""
import functools
import os
import sys
from dataclasses import dataclass, replace
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens')]
import tokens_b as tokens
import evidence_b
from tokens_b import EIGHT, Refused, crc_of, read  # noqa: F401


class Damaged(Exception):
    pass


@dataclass
class Params(tokens.Params):
    rules_version: int = 21


@functools.lru_cache(300_000)
def hashed(said):
    return evidence_b.value(bytes(24) + said[:16] + bytes(24) + said[16:28] + bytes(8) + said[28:])


def value(r):
    """The evidence value, worked out by hand once for each message."""
    return hashed(bytes(r[24:40]) + bytes(r[64:76]) + bytes(r[84:88]))


def le(b):
    return int.from_bytes(b, 'little')


def computed(a, cls, issuers):
    """Version 12's number for account a, found by its check digit."""
    v = 9 * 10**15 + cls * 10**14 + (1 + a % issuers) * 10**9 + a // issuers * 10
    return next(v + k for k in range(10) if tokens.digit_sum(v + k) % 10 == 0)


@functools.lru_cache(300_000)
def check(data):
    """CRC-32, one bit after the other."""
    c = 0xFFFFFFFF
    for b in data:
        c ^= b
        for _ in range(8):
            c = c >> 1 ^ (0xEDB88320 if c & 1 else 0)
    return c ^ 0xFFFFFFFF


def with_crc(r):
    return bytes(r[:40]) + crc_of(r).to_bytes(4, 'little') + bytes(r[44:])


class Card(tokens.Card):
    def __init__(self, p):
        self.resolving = p.rules_version == 21
        super().__init__(replace(p, rules_version=12) if self.resolving else p)
        self.past, self.at, self.disk, self.committed = [], 0, b'', 0

    # -- looking back
    def first(self, i):
        """Whether the i-th settling record found its place empty."""
        return all((q[1], q[2]) != (self.past[i][1], self.past[i][2]) for q in self.past[:i])

    def binds(self, i):
        """Whether it gave its number to its account."""
        return self.past[i][4] and self.first(i) and not any(q[3] == self.past[i][3] and self.binds(j) for j, q in enumerate(self.past[:i]))

    def owner(self, v):
        return next((q[1] for i, q in enumerate(self.past) if q[3] == v and self.binds(i)), 0)

    def file(self):
        out = b''
        for i, (at, slot, cls, v, _) in enumerate(self.past):
            if self.first(i):
                e = v.to_bytes(8, 'little') + slot.to_bytes(4, 'little') + bytes([cls, self.binds(i), 0, 0]) + at.to_bytes(8, 'little')
                k = len(out) // 32
                out += e + check(self.p.run_tag.to_bytes(8, 'little') + k.to_bytes(8, 'little') + e).to_bytes(4, 'little') + bytes(4)
        return out

    # -- the way in
    def passes_host(self, r):
        return not (r[44] & 1 and le(r[40:44]) != crc_of(r)) and r[22] == 1 and r[44] < 2 and r[23] == 0xA0 and not any(r[45:64]) and le(r[16:20]) < self.slots

    def push(self, rec):
        if not self.resolving or self.ended:
            return super().push(rec)
        rec = real = bytes(rec)
        cat, ours = le(rec[20:22]), self.passes_host(rec)
        if ours and cat in (2, 3) and rec[44] == 1:
            real = rec = self.found(rec)
        if ours and cat in (1, 2, 3, 12):
            rec = self.twin(rec, cat)
        said, died = len(self.egress), len(self.dlq)
        if rec[22] == 0xFF:
            self.disk = self.file()
        epoch = self.ckpt
        super().push(rec)
        if self.ckpt > epoch:
            self.committed = len(self.disk)
        if len(self.egress) > said:
            self.egress[-1] = with_crc(real[:22] + b'\2' + real[23:])
        if len(self.dlq) > died:
            self.dlq[-1] = real[:45] + self.dlq[-1][45:48] + real[48:]
        elif ours and cat in (1, 12):                       # it came through, so it settles its place unless that is settled
            v = le(real[32:40])
            self.past.append((self.at, le(real[16:20]), v // 10**14 % 10, v, cat == 1 or real[64] == 1))
        self.at += 1

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        """At version 21 a leg whose presentation is refused (3 in bits 5 and 6) goes no further than the first operator."""
        ok = super().app_ok(rec, ts, dom_id, cat, val, sec, flags)
        return ok and not (self.resolving and cat in (2, 3) and self.byte >> 5 == 3)

    def found(self, r):
        """The request with its account, or with none."""
        slot, n = self.owner(le(r[32:40])), le(r[68:72])
        if not slot or any(r[16:20]) or any(r[64:68]) or n >= self.p.n:
            return with_crc(r[:16] + bytes(4) + r[20:]) if any(r[16:20]) else r
        app = self.approval(slot - 1, n)
        return with_crc(r[:16] + (slot if r[20] == 2 else app).to_bytes(4, 'little') + r[20:64] + slot.to_bytes(4, 'little') + app.to_bytes(4, 'little') + r[72:])

    def twin(self, r, cat):
        """The record of version 12 that says the same, or one that version 12 rejects as well."""
        real, slot, got = r, le(r[16:20] if cat in (1, 12) else r[64:68]), read(le(r[32:40]))
        due = {1: (0,), 12: (1, 2, 3)}.get(cat, range(4))
        if not got or got[0] not in due or not 1 <= slot <= self.p.a or got[1] != 1 + (slot - 1) % self.p.issuers:
            r = r[:127] + b'\1'                             # malformed for its number
        else:
            r = r[:32] + (computed(slot - 1, got[0], self.p.issuers) if got[0] else 0).to_bytes(8, 'little') + r[40:]
        if cat in (2, 3) and r[85] & 1:                     # the value is as right as it was
            right = real[88:96] == value(real)
            v = value(r)
            r = r[:88] + (v if right else real[88:96] if real[88:96] != v else bytes([v[0] ^ 1]) + v[1:]) + r[96:]
        return with_crc(r) if r[44] & 1 else r

    def load(self, table, epoch, disk=b'', committed=0, index=0):
        super().load(table, epoch)
        if not self.resolving:
            return self
        self.at, self.committed = index, committed
        if committed % 32 or committed > 128 * self.p.a or disk is None or len(disk) < committed:
            raise Damaged('length')
        self.disk = disk[:committed]
        for k in range(0, committed, 32):
            e = self.disk[k:k + 32]
            if any(e[28:]) or le(e[24:28]) != check(self.p.run_tag.to_bytes(8, 'little') + (k // 32).to_bytes(8, 'little') + e[:24]):
                raise Damaged('entry')
            # an entry without a bound number stands for a record that gave it to nobody
            self.past.append((le(e[16:24]), le(e[8:12]), e[12], le(e[:8]), e[13] == 1))
        return self
