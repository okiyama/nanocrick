"""Version 21 on versions 7, 10, 12, 17 and 20 in one model: the resolver of numbers_a hands the twin of each record (NUMBER-027) to the
model of version 20 in j20.py.  Interest and refunds are not in it.  Made to hold the examples and older lines; not a model of the tree."""
import os
import sys
T = (sys.argv[1] if len(sys.argv) > 1 else '.') + '/gym/card-year/third-model/'
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), T + 'card-numbers']
import j20
import evidence_a
import numbers_a as A
from numbers_a import u, seal, number, fits

LOW = {**{'STANDIN_DAY%d_SUM' % d: 75_000 for d in (2, 3, 4)}, **{'STANDIN_DAY%d_COUNT' % d: 8 for d in (2, 3, 4)}}
OFF = {k: 0 for k in ('ENTRY_MAX_SWIPED', 'ENTRY_MAX_KEYED', 'ENTRY_MAX_ON_FILE', 'ENTRY_MAX_ONLINE', 'ENTRY_POINTS')}


class N(j20.J):
    base = j20.J

    def __init__(self, R=21, **kw):
        names = {k: kw.get(k, v) for k, v in LOW.items()}
        super().__init__(R=20, **{**names, **OFF, **kw})
        self.judge = A.Model(R=21, **{k: v for k, v in kw.items() if k not in LOW and k not in OFF})
        self.at21 = R >= 21

    disk = property(lambda self: self.judge.disk)
    committed = property(lambda self: self.judge.committed)

    def twin(self, r, q):
        """q: the resolved record -> the record of version 20 that says the same, or None where the resolver or the edge refuses it."""
        k = u(q, 20, 2)
        put = lambda x, v: seal(x[:32] + v.to_bytes(8, 'little') + x[40:])
        if q[22] != 1 or self.judge.host(q):
            return q
        if k == 1:
            return put(q, 0) if fits(u(q, 32, 8), (0,), self.judge.issuer(q)) else None
        if k == 12:
            return put(q, number(u(q, 16, 4) - 1, self.cls(q), self.I)) if fits(u(q, 32, 8), (1, 2, 3), self.judge.issuer(q)) and 1 <= u(q, 16, 4) <= self.A else None
        if k in (2, 3):
            if not q[44] & 1:
                return q
            if not u(q, 16, 4):
                return None
            c = self.cls(q)
            t = put(q, number(u(q, 64, 4) - 1, c, self.I) if c else 0)
            if q[85] & 1:
                right = q[88:96] == evidence_a.value(q)
                v = evidence_a.value(t)
                t = seal(t[:88] + (v if right else bytes([v[0] ^ 1]) + v[1:]) + t[96:])
            return t
        return q if u(q, 32, 8) == 0 else None

    def push(self, rec):
        rec = bytes(rec)
        if not self.at21 or self.ended:
            return super().push(rec)
        g = self.judge
        q = g.resolve(rec)
        got = g.settles(q)
        if got:
            g.note(*got, g.index)
        if q[22] == 0xFF:
            g.disk, g.fresh = g.disk + g.fresh, b''
        g.index += 1
        t = self.twin(rec, q)
        if t is None:
            self.dead(q, 11, 0)
            return 'dead letter 11'
        e, d = len(self.egress), len(self.dlq)
        did = super().push(t)
        back = lambda x: seal(x[:32] + q[32:40] + x[40:88] + q[88:96] + x[96:])
        self.egress[e:] = [back(x) for x in self.egress[e:]]
        if len(self.dlq) > d:
            self.dlq[d:] = [q[:45] + x[45:48] + q[48:] for x in self.dlq[d:]]
        if did == 'checkpoint':
            g.committed = len(g.disk)
        return did

    def load(self, table, epoch, disk=b'', committed=0, index=0):
        empty = A.Model(R=21, **{k: getattr(self.judge, k, None) for k in ()}) if 0 else self.judge
        fresh = bytes(len(empty.table()))
        empty.load(fresh, epoch, disk, committed, index)
        super().load(table, epoch)
        return self


def make(p):
    return N(**p) if p.get('R', 21) >= 21 else A.Model(**p)


if __name__ == '__main__':
    import numbers_examples as ex
    n = bad = 0
    ex.COUNTS.clear()
    for s in ex.sections():
        try:
            c, e = ex.example(s, make)
        except Exception as z:
            import traceback; traceback.print_exc()
            c, e = 0, [repr(z)]
        n += c
        bad += len(e)
        for x in e:
            print(s.split('.')[0], x)
    print(n, 'values', bad, 'differ')
