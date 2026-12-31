"""Ten more checks on a saved table of version 13, each cheap, looked for because wrong programs pass VK1 to VK10.
G, the guard: the amounts in the first records of the purchase add up to at most 99,999,999, so that a join is never refused for the sum."""
from cardrules.invariants import *
MAXA = 99_999_999; DAY = 86400
def cheap(m, prev=None, decides=None):
    """prev: {(a, n): fields} of an earlier barrier; decides: {approval offset: amount of its first accepted AUTH_DECIDE}. -> names"""
    bad = set()
    for a in range(m.p.A):
        for r, ns in m.purchases(a).items():
            q = {n: m.approval(a, n) for n in ns}; rec = [m.first_rec.get(x.o) for x in q.values()]
            for n, x in q.items():
                if x.state in (3, 4) and x.legs & 64 and x.request_amount > x.clearing_amount + x.reversed_amount: bad.add('C1')
                if x.state == 5 and (not x.reversed_amount or not x.legs & 64 and x.reversed_amount < x.request_amount): bad.add('C2')
                if decides and decides.get(x.o) == 0 and x.response == 2: bad.add('C10')
            if len(ns) == 1: continue
            op = [x for x in q.values() if x.state == 1]; ext = {n: x for n, x in q.items() if x.legs & 128}
            for n, x in ext.items():
                if m.first_rec[x.o][2] == 0 and x.state == 6 and not x.flags & 8 and not any(y.first_day for y in q.values()): bad.add('C7')
            if sum(f[2] for f in rec if f) > MAXA: continue
            if len(op) > 1: bad.add('C3')
            still = [x for x in ext.values() if x.state == 6 and not x.posted]
            for b in op:
                if b.legs & 64 and any(x.settled_s > b.settled_s for x in still if not x.flags & 8): bad.add('C4')
                if b.legs & 64 and any(x.settled_s >= b.settled_s for x in still if x.flags & 8): bad.add('C5')
                if b.legs & 128 and q[r].legs & 65 == 1 and q[r].state > 1 and q[r].settled_s <= b.settled_s and q[r].settled_s != b.settled_s: bad.add('C6')
            for n, e in q.items():
                if e.state != 4: continue
                o = prev and prev.get((a, n))
                if o and o['state'] == 1 and o['posted'] == e.posted and not op and any(x.settled_s == e.settled_s for x in still if not x.flags & 8 and x.o != e.o): bad.add('C8')
                if o and o['state'] == 1 and o['posted'] == e.posted and o['legs'] & 64 and e.settled_s < ((o['first_day'] or -(-o['settled_s'] // DAY)) + m.p.ESTIMATE_LIFE_DAYS) * DAY \
                        and any(x.o != e.o and x.settled_s == e.settled_s and (x.state == 1 or x.state == 6 and x.flags & 8 and not x.posted) for x in ext.values()): bad.add('C9')
    return bad
def snap(m): return {(a, n): m.approval(a, n).fields() for a in range(m.p.A) for n in range(m.p.N)}
