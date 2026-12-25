"""WIRE-151: R 3 and R 4 with every rate 0 must differ only in the four interest fields."""
import random, copy
from model import *
exec(open('fuzz.py').read().split('for mode in')[0])
for seed in range(20):
    for mode in ("daily","gaps","offmid"):
        ev = gen(seed, mode)
        for e in ev:
            if e["k"] == "open": e["rate"] = 0
        x, y = (Card(R=R, A=4, N=32, DAYS=300).run(ev) for R in (3, 4))
        for l in y.ledger: l["interest_sum"] = 0; l["grace"] = 0
        for row in y.stmt:
            for s in row: s["interest_sum"] = 0; s["flags"] &= 1
        assert (x.world, x.auth, x.ledger, x.stmt, x.appr, x.egress, x.dlq) == (y.world, y.auth, y.ledger, y.stmt, y.appr, y.egress, y.dlq), (seed, mode)
print("WIRE-151 holds on 60 streams")
