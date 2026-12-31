#!/usr/bin/env python3
"""FRONT-038 with numbers: a stream and the same stream without its refused legs leave the same tables at every barrier and the same egress.  N SEED"""
import sys
from random_v12 import *
n, s0 = int(sys.argv[1]), int(sys.argv[2]); legs = num = bad = 0
for seed in range(s0, s0 + n):
    p, recs, _ = make(seed); a, b = Model(12, p), Model(12, p)
    for r in recs:
        o = a.apply(r); ref = o == ('dead', 11) and U(r, 20, 2) in (2, 3) and not front.malformed(r) and front.result(r) == 3 and 1 <= U(r, 64, 4) <= p.A and cred.class_of(U(r, 32, 8), U(r, 64, 4) - 1, p.I) is not None
        if ref: legs += 1; num += U(r, 32, 8) > 0
        else: b.apply(r)
        if o == 'checkpoint' and (bytes(a.table) != bytes(b.table) or a.egress != b.egress): bad += 1
    bad += bytes(a.table) != bytes(b.table) or a.egress != b.egress
print(n, 'streams,', legs, 'refused legs left out,', num, 'of them with a number,', bad, 'differences')
