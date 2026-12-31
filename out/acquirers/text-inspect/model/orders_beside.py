"""orders_beside.py AUTHORDIR   the 21 orders of orders19.py on my model and on both models of the author: table at every TICK and CHECKPOINT, egress, dead letters"""
import sys; sys.dont_write_bytecode = True
import orders19 as O, random_v19 as V, inspect
n = bad = 0; keep = {}
class Rec(O.Model):
    def apply(m, r, *a): keep.setdefault('r', []).append(bytes(r)); return super().apply(r, *a)
O.Model = Rec
for name, days in O.C:
    keep.clear(); O.run(days); p, recs = O.p, keep['r']; m, ctl, *_ = V.play(19, p, recs)
    mine = bytes(m.table), b''.join(m.egress), b''.join(m.dead)
    for who, c, out, inv in V.theirs(p, recs, sys.argv[1]):
        n += 1
        if (c, out) != (ctl, mine) or inv: bad += 1; print('DIFFERS', name, who, [a == b for a, b in zip(out, mine)], inv)
print(n, 'comparisons', bad, 'differ')
