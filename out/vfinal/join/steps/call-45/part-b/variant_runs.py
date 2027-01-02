"""Call 45, part B: the side trial of variant.py over a range of drawn seeds.  JOINED set; through light.sh; run from this folder.

python3 variant_runs.py DRAW FIRST N R FEE

For each seed the kind and the cents of m45.judge for R4.G.F and for the copy N of variant.py; prints every seed in which the two
differ in kind, cents or marks, and a line of counts.  It says nothing about the examples and nothing about model B."""
import collections
import os
import sys
import time
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45
import variant

if __name__ == '__main__':
    draw, first, n, R, fee = sys.argv[1], *map(int, sys.argv[2:6])
    N, C = variant.make_n(), m45.make_a('R4', 'G', True)
    seen, t0 = collections.Counter(), time.monotonic()
    for seed in range(first, first + n):
        par, recs, told = m45.DRAWS[draw](seed, R, fee)
        cache = {}
        c = m45.judge(par, recs, C, floor=True, cache=cache)
        x = m45.judge(par, recs, N, floor=True, cache=cache)
        seen['R4.G.F ' + c['kind']] += 1
        seen['N ' + x['kind']] += 1
        if (c['kind'], c['cents'], c['marks']) != (x['kind'], x['cents'], x['marks']):
            seen['differ'] += 1
            print('seed %d | R4.G.F %s %d marks %s | N %s %d marks %s' % (seed, c['kind'], c['cents'], c['marks'], x['kind'], x['cents'], x['marks']), flush=True)
    print('variant_runs %s version %d fee %d seeds %d to %d: %d runs in %d s | %s' % (draw, R, fee, first, first + n - 1, n, time.monotonic() - t0, dict(sorted(seen.items()))), flush=True)
