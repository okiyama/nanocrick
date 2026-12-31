"""loss.py: how often an honest account meets the drop.  Requests are the cardholder's own numbers in order; `lost` ones never arrive.  5.6 a day (2,048 a year), a share proven.
Counts per account and year: times that a claimed purchase is dropped as out of reach, and purchases without an answer more than under the old rule."""
import random, sys
from cardrules import *
from cardrules.records import *
import stated_v12 as v12
H = 3600 * 10 ** 9
def year(z, N, days, proven, lose, bound=True):
    """The numbers alone: network_next and the window, a TICK every hour."""
    nn = wb = wn = 0; hour = -1; drops = none = gaps = 0; shut = False
    times = sorted(z.random() * 24 * days for _ in range(N))
    for n, t in enumerate(times):
        if int(t) != hour: wb = wn; hour = int(t)
        if lose(t, z): continue
        p = z.random() < proven
        if bound and not p and n >= nn + 16: drops += 1; none += 1; gaps += not shut; shut = True; continue
        shut = False; nn = max(nn, n + 1); wn = max(wn, n + 1); none += not 0 <= n - wb < 16
    return gaps, drops, none
def table(name, lose_of, runs, proven=.61):
    z = random.Random(1); a = [0, 0, 0]; b = 0; hit = 0; worst = 0
    for k in range(runs):
        s = z.random(); f = lose_of(random.Random(s)); g = year(random.Random(s), 2048, 366, proven, f); f = lose_of(random.Random(s)); o = year(random.Random(s), 2048, 366, proven, f, False)
        a = [x + y for x, y in zip(a, g)]; b += o[2]; hit += g[0] > 0; worst = max(worst, g[1])
    print(f'{name:46} proven {proven:4.0%}  accounts {runs}: with a shut-out {hit}; purchases dropped {a[1]}, worst account {worst}; no answer {a[2]}, under the old rule {b}', flush=True)
def iid(p): return lambda z0: lambda t, z: z.random() < p
def outage(hours):
    def of(z0): s = z0.random() * 24 * 300; return lambda t, z: s <= t < s + hours
    return of
if __name__ == '__main__':
    for p in (.001, .01, .1, .3): table(f'each request lost by itself, {p:.1%}', iid(p), 200)
    for h in (6, 24, 48, 72, 96, 168):
        table(f'one outage of {h} hours', outage(h), 400)
    for q in (.9, .3, .1, .02, 0): table('one outage of 96 hours', outage(96), 400, q)
