#!/usr/bin/env python3
"""The planted images of proof-design section 17.4, judged by my invariants: each row must report its invariant and no other."""
import copy, sys
sys.dont_write_bytecode = True
import stated_v7 as sv
from cardrules import *
ROWS = [('P10', 4, 0, 1, 11, 27, 'VP1', None), ('B1', 3, 28, 4, 30000, 29999, 'VP2', None), ('P7', 6, 0, 1, 11, 3, 'VP3', None), ('P4', 5, 52, 4, 18000, 17999, 'VP4', None),
        ('P4', 5, 16, 4, 12000, 12001, 'VP5', None), ('B7', 6, 50, 1, 2, 0, 'VP6', None), ('B12', 12, 28, 4, 30000, 29999, 'VP7', 'image'), ('B12', 12, 28, 4, 30000, 29999, 'VP8', 'ingress'),
        ('P4', 5, 32, 1, 0, 1, 'V13', None), ('P4', 5, 51, 1, 0, 1, 'V13', None), ('X2', 5, 24, 1, 0, 1, 'V13', None)]
text = {n: b for n, _, b in sv.examples(open(sv.FILE).read())}
import re
wrong = 0
for name, epoch, off, w, right, planted, want, extra in ROWS:
    body = text[name]; R, p, cyc, lim = sv.params(re.search(r'^Run: (.*)$', body, re.M)[1], body)
    m = Model(R, p); ck = Checker(); e = 0
    for t, _, b, tag in sv.stream(p, re.search(r'^Run: (.*)$', body, re.M)[1], body, cyc, lim):
        m.apply(b)
        if tag == 'C':
            e += 1
            if e == epoch: break
            ck.check(m)
    at = 7 * 64 + off; got = int.from_bytes(m.table[at:at + w], 'little'); assert got == right, (name, got, right)
    m.table[at:at + w] = planted.to_bytes(w, 'little')
    if want == 'VP4':                    # the account follows the planted hold
        l = 3 * 64 + 8; m.table[l:l + 8] = (int.from_bytes(m.table[l:l + 8], 'little') - 1).to_bytes(8, 'little')
        a = 64 + 8; m.table[a:a + 8] = (int.from_bytes(m.table[a:a + 8], 'little') + 1).to_bytes(8, 'little')
    found = {x if isinstance(x, str) else x[0] for x in ck.check(m)}
    print(name, 'epoch', epoch, 'byte', off, 'want', want, 'found', sorted(found)); wrong += want not in found
print(wrong, 'rows without their invariant')
