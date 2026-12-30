import sys, json; sys.argv = sys.argv; from mine_rules_b import *
from pathlib import Path
vs = json.load(open(HERE + '/auth/gym/card-year/third-model/openings/vectors.json'))['vectors']; five = oc.five
for k in map(int, sys.argv[1:]):
    mod = oc.plant(W[k][1:]); make = lambda d: oc.new_b(d, mod); hit = []
    for v in vs:
        if v['params']['R'] < 18: continue
        recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]; run = oc.ex.five.play(make, v['params'], recs, [(v['params']['R'], None)])
        if {**v, **five.pack(run, recs, v['params'], v['name'])} != v: hit.append(v['name'])
    print(k, W[k][0], 'vectors that show it', len(hit), hit[:4], flush=True)
