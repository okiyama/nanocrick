#!/usr/bin/env python3
"""The set `standin` from the author's generator (DIR = third-model/stand-in) through my model, and the three world and proof lines that speak of it.
world_v6.py DIR"""
import sys, struct, collections
sys.path.insert(0, sys.argv[1])
import standin_world as w
from cardrules import *
from cardrules.records import *
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
recs, par, *rest = w.generate(w.standin)
p = Params(**{k: v for k, v in par.items() if k != 'R'}); print('records', len(recs), 'slot count', p.slot_count)
m = Model(6, p); ck = Checker(); ck.well_formed = True; bad = set(); flagged = []; above = 0
for r in recs:
    if m.apply(r) == 'checkpoint':
        bad |= {x[0] for x in ck.check(m)}; aps = [m.approval(a, n) for a in range(p.A) for n in range(p.N)]
        flagged.append(sum(q.flags != 0 for q in aps)); above += any(m.auth(a).standin_count for a in range(p.A))
print('barriers', len(flagged), 'violated', sorted(bad) or 'none', '; dead letters', len(m.dead), '; barriers with a counter above 0:', above)
print('PROOF-186: barriers of this well-formed stream at which an approval has a flag:', sum(f > 0 for f in flagged), 'of', len(flagged), '; flagged at the end:', flagged[-1])
c = collections.Counter(q.response for a in range(p.A) for q in [m.approval(a, n) for n in range(p.N)]); print('responses', dict(sorted(c.items())))
# WORLD-059 as it is worded: a CLEARING has the 64 payload bytes of its request
req = {}; out = []; n = diff = 0
for r in recs:
    if r[22] == 1 and U(r, 20, 2) == 2: req.setdefault(U(r, 68, 4), r)
    if r[22] == 1 and U(r, 20, 2) == 4:
        n += 1; diff += r[64:] != req[U(r, 68, 4)][64:]; b = bytearray(r); b[64:] = req[U(r, 68, 4)][64:]; seal(b); r = bytes(b)
    out.append(r)
m = Model(6, p)
for r in out: m.apply(r)
print('WORLD-127 (W14): clearings that differ from their request in the payload:', diff, 'of', n)
print('WORLD-059 as worded: dead letters', len(m.dead), 'of', n, 'clearings, reasons', collections.Counter(r[46] | r[47] << 8 for r in m.dead))
