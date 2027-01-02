"""Call 45, part B: whether two copies of model A have equal tables after every TICK of a drawn run, and whether the copy of
model A and the copy of model B of the first have.  JOINED set; through light.sh; run from this folder.

python3 same_tables.py DRAW R FEE COPY1 COPY2 SEED [SEED ...]        e.g.  ret 15 0 R4.G.F X.G.F 4412815"""
import os
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45
from d45 import spec

if __name__ == '__main__':
    draw, R, fee, one, two = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4], sys.argv[5]
    for seed in map(int, sys.argv[6:]):
        par, recs, told = m45.DRAWS[draw](seed, R, fee)
        t1, _ = m45.tables(par, recs, m45.make_a(*spec(one)))
        t2, _ = m45.tables(par, recs, m45.make_a(*spec(two)))
        first = next((i for i, (x, y) in enumerate(zip(t1, t2)) if x != y), None)
        ab = m45.equal(par, recs, m45.make_a(*spec(one)), m45.make_b(*spec(one))) if spec(one)[0] != 'X' else None
        print('seed %d version %d fee %d: tables of %s and %s after %d TICKs: %s | %s on models A and B: %s' % (
            seed, R, fee, one, two, len(t1), 'equal after every one' if first is None else 'differ from TICK %d on' % first, one,
            'equal after every TICK' if ab else 'DIFFER' if ab is False else 'not played'), flush=True)
