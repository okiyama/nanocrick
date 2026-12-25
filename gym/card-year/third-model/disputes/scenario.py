"""Runs a list of (time, kind, args...) against the model with TICKs on a grid. Times: ns, or 'MM-DD[ hh:mm[:ss]]' of a year.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import datetime
from model_a import *
def T(t, year=2028):
    if isinstance(t, int): return t
    d, _, h = t.partition(' ')
    f = [int(x) for x in d.split('-')]
    if len(f) == 2: f = [year] + f
    hh = [int(x) for x in h.split(':')] if h else [0]
    hh += [0] * (3 - len(hh))
    return (eday(*f) * 86400 + hh[0] * 3600 + hh[1] * 60 + hh[2]) * 10**9
class Run:
    """events: ('open',a,limit,cd) ('buy',a,n,x) ('clear',a,n,x) ('pay',a,x) ('claim',a,k,n,x[,reason]) ('verdict',a,k,v,x)
    each preceded by its time. gaps: list of (after, before): no TICK strictly between. A TICK stands before an event of its own second."""
    def __init__(s, p, events, step_h=24, gaps=(), check=True):
        s.p = p; s.m = Model(p); s.enc = Stream(p); s.results = []; s.check = check
        s.ev = sorted(((T(e[0]),) + tuple(e[1:]) for e in events), key=lambda e: e[0]); s.i = 0
        st = step_h * 3600 * 10**9; g = [(T(a), T(b)) for a, b in gaps]
        s.ticks = [t for t in range(p.START_NS, p.END_NS + 1, st) if not any(a < t < b for a, b in g)]; s.j = 0
    def feed(s, e):
        t, k, *a = e; q = s.enc
        if k == 'buy': r = [q.leg(2, t, *a), q.leg(3, t, *a), q.leg(4, t, *a)]
        else: r = [{'open': q.open, 'clear': lambda *z: q.leg(4, *z), 'dec': lambda *z: q.leg(2, *z), 'rec': lambda *z: q.leg(3, *z),
                    'pay': q.payment, 'claim': q.claim, 'verdict': q.verdict}[k](t, *a)]
        for x in r: s.results.append(s.m.push(x))
    def to(s, t):
        """apply everything up to and including the TICK at (or last before) t"""
        t = T(t)
        while s.j < len(s.ticks) and s.ticks[s.j] <= t:
            k = s.ticks[s.j]
            while s.i < len(s.ev) and s.ev[s.i][0] < k: s.feed(s.ev[s.i]); s.i += 1
            s.m.push(s.enc.tick(k)); s.j += 1
            if s.check:
                b = s.m.check(); assert not b, (date(k // DAY), b)
        return s.m
    def end(s): return s.to(s.p.END_NS)
