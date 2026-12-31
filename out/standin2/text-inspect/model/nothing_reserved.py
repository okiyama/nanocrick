#!/usr/bin/env python3
"""The author's misreading "a late yes reserves nothing" on the well-formed stream standin-days: recon_breaks, which INV-023 and PROOF-186 want to be 0 there."""
from cheap import *; import complete_world as w
recs, par, _ = w.generate(w.standin_days); print('INV-023 applies to the stream:', clean023(par, recs), flush=True)
for name, make in (('reserves nothing', lambda d, mod=c.plant(c.W[3][1:]): c.new_b(d, mod)),):
    x = make(par); first = None
    for i, r in enumerate(recs):
        x.push(r)
        if r[22] == 0xFF and first is None and u(life.table(x), 28, 4): first = i
    print(name, 'recon_breaks at the end', u(life.table(x), 28, 4), 'first barrier with one: record', first, flush=True)
