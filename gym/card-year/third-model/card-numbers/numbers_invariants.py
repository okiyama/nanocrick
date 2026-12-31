"""VN1 to VN6 as predicates over the committed part of numbers.bin, a table of model A, the ingress and the outputs at a barrier.

The invariants of the versions before are judged by ../tokens/tokens_check.py on the twin stream (numbers_check.py): what they say of
a request they say of the record behind the resolver, with version 12's number in the drawn one's place.  VN3 to VN5 are worked out
from the records alone, with an own loop over them and neither of the two lists of the models."""
import struct
import zlib
from numbers_a import ENTRY, crc, make_number, parts, u

WORDS = {1: 'token_1', 2: 'token_2', 3: 'card_word'}


def entries(disk):
    return [struct.unpack_from('<QIBBHQII', disk, i) for i in range(0, len(disk) // ENTRY * ENTRY, ENTRY)]


class History:
    """What the records before the barrier say: `came` the accepted records that settle a place, in order, `legs` each request leg with
    what became of it, `made` each opening and CREDENTIAL with the same."""
    def __init__(self):
        self.came, self.legs, self.made = [], [], []

    def feed(self, index, r, dead, ended, sound=False):
        """sound: whether version 12 accepts the record with the number that it computes, or none, in the place of the drawn one."""
        kind = u(r, 20, 2)
        if ended or r[22] != 1:
            return
        if kind in (1, 12):
            self.made.append((index, r, dead, sound))
        if kind in (1, 12) and not dead:
            v = u(r, 32, 8)
            self.came.append((index, u(r, 16, 4), v // 10**14 % 10, v, kind == 1 or r[64] == 1))
        elif kind in (2, 3):
            self.legs.append((index, r, dead))

    def owners(self):
        """The list by the ingress: [(index, slot, class, number, bound)], and {number: (slot, index)}."""
        out, places, of = [], set(), {}
        for index, slot, cls, v, gives in self.came:
            if (slot, cls) in places:
                continue
            places.add((slot, cls))
            gives = gives and v not in of
            if gives:
                of[v] = slot, index
            out.append((index, slot, cls, v, gives))
        return out, of


def check(m, disk, epoch_index, history=None, egress=None, earlier=None):
    """Names of violated lines. disk: the committed part of the file; epoch_index: the records before the barrier."""
    bad = []

    def need(ok, name, at=''):
        if not ok:
            bad.append('%s %s' % (name, at))
    got, places, bound, last = entries(disk), {}, {}, -1
    need(len(disk) % ENTRY == 0 and len(got) <= 4 * m.A, 'VN1', 'length')
    for k, (v, slot, cls, binds, zero, index, check_, tail) in enumerate(got):
        body = disk[ENTRY * k:ENTRY * k + 24]
        need(not zero and not tail and binds < 2 and check_ == zlib.crc32(struct.pack('<QQ', m.RUN_TAG, k) + body), 'VN1', k)
        need(1 <= slot <= m.A and cls < 4 and v == make_number(cls, 1 + (slot - 1) % m.I, v // 10 % 10**8), 'VN1', (k, 'number'))
        need(last < index < epoch_index, 'VN1', (k, 'index'))
        need((slot, cls) not in places and not (binds and v in bound), 'VN1', (k, 'twice'))
        last, places[slot, cls] = index, binds
        if binds:
            bound[v] = slot
    for a in range(m.A):
        s = m.auth(a)
        need((s.status == 1) == ((1 + a, 0) in places), 'VN2', (a, 0))
        for cls, name in WORDS.items():
            kind, state, *_ = parts(getattr(s, name))
            need((state != 0) == ((1 + a, cls) in places) and not (places.get((1 + a, cls)) and not kind), 'VN2', (a, cls))
    if history:
        want, of = history.owners()
        need([(i, s, c, v, bool(b)) for v, s, c, b, _, i, *_ in got] == want, 'VN3')
        for index, r, dead in history.legs:
            v, n = u(r, 32, 8), u(r, 68, 4)
            slot, since = of.get(v, (0, 0))
            good = bool(slot and since < index and not u(r, 16, 4) and not u(r, 64, 4) and n < m.N and r[44] & 1)
            if dead is None:
                need(good and not m.host(r), 'VN5', index)      # one that the host refuses is nobody's to answer
            elif u(dead, 46, 2) == 11 and m.host(r):
                need(False, 'VN5', index)                       # its reason is that of the host
            elif u(dead, 46, 2) == 11 and dead[20:40] + dead[44:45] + dead[48:64] + dead[72:] != r[20:40] + r[44:45] + r[48:64] + r[72:]:
                need(False, 'VN5', index)                       # the resolver writes four fields and no other
            elif u(dead, 46, 2) == 11 and r[44] & 1:
                need((u(dead, 16, 4) != 0) == good and u(dead, 32, 8) == v and u(dead, 40, 4) == crc(dead[:45] + bytes(3) + dead[48:]), 'VN5', index)
            elif u(dead, 46, 2) != 11:                      # the host refused it, so nobody resolved it
                need(dead[:45] + dead[48:] == r[:45] + r[48:], 'VN5', index)
        for index, r, dead, sound in history.made:
            v, slot, cls = u(r, 32, 8), u(r, 16, 4), u(r, 32, 8) // 10**14 % 10
            right = 1 <= slot <= m.A and (cls == 0 if u(r, 20, 2) == 1 else 0 < cls < 4) and v == make_number(cls, 1 + (slot - 1) % m.I, v // 10 % 10**8)
            if dead is None:
                need(right, 'VN5', index)
            elif u(dead, 46, 2) == 11:
                need(not (right and sound), 'VN5', index)
    for r in egress or ():
        need(bound.get(u(r, 32, 8)) == u(r, 64, 4) == u(r, 16, 4) and (u(r, 68, 4) - m.P0) // m.N == u(r, 64, 4) - 1, 'VN4', u(r, 68, 4))
    if earlier is not None:
        need(disk[:len(earlier)] == earlier, 'VN6')
    return bad
