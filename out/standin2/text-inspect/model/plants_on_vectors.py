#!/usr/bin/env python3
"""Which of my plants differ on the author's 100 vectors."""
import json; from cheap import *; import my_plants as mp
vs = [(v['params'], [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]) for v in json.load(open(os.path.join(AUTH, 'vectors.json')))['vectors']]
right = [c.state(c.played(c.new_a, d, r)[0]) for d, r in vs]
for what, *pairs in mp.P[int(sys.argv[1]) if len(sys.argv) > 1 else 0:]:
    mod = c.plant(pairs); k = 0
    for (d, r), y in zip(vs, right):
        try: k += c.state(c.played(lambda d: c.new_b(d, mod), d, r)[0]) != y
        except c.STOPS: k += 1
    print(k, 'of', len(vs), what, flush=True)
