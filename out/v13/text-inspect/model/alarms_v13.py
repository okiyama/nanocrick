#!/usr/bin/env python3
"""False alarms of the checks of cheap_v13.py on right tables of my streams, and the two misreadings about a second record, on streams that repeat a
request with another mark or another number.   alarms_v13.py AUTHOR_DIR STREAMS"""
import sys, collections, random
sys.dont_write_bytecode = True
from misread_v13 import *
from cardrules.records import seal
if __name__ == '__main__':
    c = collections.Counter(); where = {}; tabs = 0
    for s in range(1000, 1000 + n):
        p, recs, _ = make(s); b = judge(p, recs); tabs += 1
        for x in b: c[x] += 1; where.setdefault(x, s)
    print(tabs, 'streams, right tables; named by:', dict(c) or 'nothing', where, flush=True)
    for what in ('a second record marks the slot', "a second record's number replaces the first"):
        pairs = next(w[1:] for w in kc.W if w[0] == what); mod = kc.plant(pairs); mk = lambda d: kc.new_b(d, mod); hit = same = 0; found = collections.Counter()
        for s in range(3000, 3040):
            p, recs, _ = make(s); z = random.Random(s); out = []
            for r in recs:
                out.append(r)
                if r[22] == 1 and U(r, 20, 2) == 3 and z.random() < .5:
                    nn = (U(r, 68, 4) - p.approval(0, 0)) % p.N; b = bytearray(r); old = b[97]; b[97] = z.choice([k for k in (0, 1, 2) if (k, 0) != (old, 1) and (k < 2 or nn)])
                    b[98:100] = (z.randrange(nn) if b[97] == 2 else 0).to_bytes(2, 'little')
                    if b[97] == 0 and U(b, 24, 8) == 0 or b[97] == 1 and U(b, 24, 8) == 0: continue
                    seal(b); out.append(bytes(b))
            g = play(Model(13, p), out); t = play(kc.new_b(par(13, p)), out); same += g == t or (g[0] == t[0] and list(g[1]) == list(t[1]) and list(g[2]) == list(t[2]))
            try: x = play(mk(par(13, p)), out); h = x[0] != g[0]
            except kc.BROKEN: h = True
            if h:
                hit += 1
                if hit <= 12:
                    try: found.update(judge(p, out, mk))
                    except kc.BROKEN: found['crash'] += 1
        print(what, '| shown by', hit, 'of 40 streams | my model equals the unplanted one in', same, '| named by', dict(found) or 'SILENT', flush=True)
