#!/usr/bin/env python3
"""Do the text's invariants, and VQ9 (mine), notice a request approved through the wrong bank, or one that leaves its number free?  vq9.py N
Each wrong program is my model with one line changed; the checker is given the table and the ingress, as for VQ8."""
import sys, collections; sys.dont_write_bytecode = True
import cardrules.model as M, inspect
from random_v19 import make
from cardrules.invariants import Checker
from cardrules.records import CHECKPOINT
import orders19 as O
SRC = open(M.__file__, encoding='utf-8').read()
def wrong(a, b):
    assert SRC.count(a) == 1, (a, SRC.count(a)); ns = type(sys)('cardrules.wrong'); ns.__package__ = 'cardrules'; ns.__file__ = M.__file__; exec(compile(SRC.replace(a, b), 'wrong', 'exec'), ns.__dict__); return ns.Model
P = eval(open('vq9.plants').read())
if __name__ == '__main__':
    n = int(sys.argv[1])
    for what, a, b in P:
        W = wrong(a, b); old = collections.Counter(); hit9 = shown = first = 0
        for s in range(9000, 9000 + n):
            p, recs, _ = make(s); m, r0, ck, bad = W(19, p), M.Model(19, p), Checker(), set(); diff = False
            for r in recs:
                m.apply(r); r0.apply(r)
                if r[22] == CHECKPOINT: bad |= {x[0] for x in ck.check(m)}; diff |= m.table != r0.table
            shown += diff; hit9 += 'VQ9' in bad; old.update(bad - {'VQ9'})
        print(f'{what}: table differs on {shown} of {n} streams; the text\'s invariants {dict(old) or "silent"}; VQ9 on {hit9}')
