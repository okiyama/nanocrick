import collections, random
from run21 import *
for f in ['no cut','cut to entries not length','no cut at 0','read whole then cut','last entry not read','list empty after restart','unbound places forgotten','index restarts','length before the write','written with the next pull','places not looked at','nothing held back','never synced','short file taken']:
    n = b = pb = 0; how = collections.Counter()
    for s in range(120):
        p, src, _ = make(5000 + s, small=True)
        for pw in (False, True):
            try: r = whole(p, src, s, fault=(f,), power=pw)
            except Exception as e: r = ('stops', type(e).__name__)
            n += 1
            if r: b += 1; pb += pw; how[r[0] if isinstance(r, tuple) else r] += 1
    print(f'{f:32} {b:4} of {n} runs differ, {pb} of them with a power cut; {dict(how)}')
