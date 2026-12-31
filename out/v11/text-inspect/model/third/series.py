"""series.py N FIRST [--author]: streams in which the same money is claimed again and in the end credited in full, in seven stories; beside the year without the
purchase (none may owe more), beside the author's two models, and beside fix2 (what the text gives back too much)."""
import sys, random, collections; sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import cardrules.v11 as v
from hard import play, S0
TEXT = {k: v.Book.__dict__[k] for k in ('S', 'AJ', 'W')}
FIX = TEXT
def use(f):
    for k, x in f.items(): setattr(v.Book, k, x)
STORY = ('denied then upheld', 'withdrawn then upheld', 'two parts', 'three claims', 'another error', 'a part first, then the whole', 'two at once, then the whole')
def make(seed):
    r = random.Random(5_000_000 + seed); st = STORY[seed % 7]; days = r.choice((62, 95, 125, 160)); cyc = r.choice((1, 1, 6, 15, 28)); start = S0 + r.choice((0, 0, r.randrange(200)))
    p = Params(A=1, START_DAY=start, DAYS=days, N=8, I=1, RUN_TAG=5, LATE_FEE_FIRST=r.choice((800, 2500, 3000)), LATE_FEE_REPEAT=r.choice((3000, 4100)), HOLD_DAYS=7, D=8)
    T = lambda d, s: ((start + d) * 86400 + s) * 10 ** 9; ticks = [start + i for i in range(1, days + 1)]; ev = []; add = lambda d, s, b, t: ev.append((T(d, s), b, t))
    if r.random() < .3:
        g = r.randrange(3, days - 3); w = r.choice((1, 2, 3)); ticks = [d for d in ticks if not start + g <= d < start + g + w]
    add(0, 0, account_open(p, 0, T(0, 0), 99999999, cyc, rate=r.choice((0, 2499, 7300, 7300))), 'open')
    x, y = r.choice((60000, 100000, 160000)), r.choice((1500, 30000, 50000, 90000)); d0 = r.choice((0, 0, 3)); two = st == 'two parts'; x1 = x // 3 if two else 0
    add(d0, 43200, part(p, 0, 0, T(d0, 43200), x - x1, 0, int(two)), 'x')
    if two: add(d0, 43300, part(p, 0, 0, T(d0, 43300), x1, 1, 0), 'x')
    add(d0, 43400, part(p, 0, 1, T(d0, 43400), y, 0, 0), 'y')
    step = lambda d: next(t for t in ticks if T(d - 0, 43200) < t * DAY_NS) - 1
    q = step(d0); base = [e for e in ev if e[2] != 'x']; m, _ = play(p, ev, ticks, 8); L = m.ledger(0); g = next((c for c in range(L.cycles_closed) if m.statement(0, c).cut_day > q), L.cycles_closed)
    n = 0
    for _ in range(r.choice((0, 0, 1, 2))):
        d = r.randrange(d0 + 1, days); add(d, 40000 + n, payment(p, 0, n, T(d, 40000 + n), r.choice((y, y, y // 2 + 1, 2500, 1500))), 'pay'); n += 1
    k = 0; cl = []
    def put(reason, amount, pt, a, b, verd):
        nonlocal k
        add(a, 50000 + k, claim(p, 0, k, T(a, 50000 + k), amount, reason, 0, pt, g, q), 'claim')
        if b is not None: add(b, 60000 + k, verdict(p, 0, k, T(b, 60000 + k), amount, verd), 'verdict')
        cl.append((k, reason, amount, pt, a, b, verd)); k += 1
    t0 = step(d0) - start + 1; a = r.randrange(t0, t0 + 20); b = a + r.randrange(0, 40); c = b + 1 + r.choice((0, 3, 5, r.randrange(20))); e = c + r.randrange(0, 15)
    # whatever happens the last claims of a story credit the whole part
    if st == 'denied then upheld': put(3, x, 0, a, b, 2); put(1, x, 0, c, e, 1)
    elif st == 'withdrawn then upheld': z = r.choice((1, 3)); put(z, x, 0, a, b, 3); put(z, x, 0, c, e, 1)
    elif st == 'two parts': put(3, x - x1, 0, a, b, r.choice((2, 3))); put(3, x1, 1, a, b, r.choice((2, 3))); put(1, x - x1, 0, c, e, 1); put(1, x1, 1, c, e + r.randrange(4), 1)
    elif st == 'three claims': b1 = a + r.randrange(0, 12); a2 = b1 + 1 + r.randrange(4); put(3, x, 0, a, b1, 3); put(3, x, 0, a2, max(b, a2), 2); c = max(c, b + 1, a2 + 1); put(1, x, 0, c, max(e, c), 1)
    elif st == 'another error': put(1, x, 0, a, b, 2); put(3, x, 0, c, e, 1)
    elif st == 'a part first, then the whole': put(3, r.choice((x // 3, x // 2, x - 1)), 0, a, b, r.choice((2, 3))); put(1, x, 0, c, e, 1)
    else: z = r.choice((x // 3, x // 2)); put(3, z, 0, a, b, 3); put(1, z, 0, a + r.randrange(3), b + r.randrange(2), 2); c += 1; put(3, x, 0, c, max(e, c), 1)
    ev = [e_ for e_ in ev if e_[0] < T(days, 0)]; return p, ev, ticks, base, x, st
DUMP = {}
if __name__ == '__main__':
    N, F = int(sys.argv[1]), int(sys.argv[2]); auth = '--author' in sys.argv; C = collections.defaultdict(collections.Counter); diff = []; worse = []; over = []; fw = []
    if auth: import cmp_author as ca
    for seed in range(F, F + N):
        p, ev, ticks, base, x, st = make(seed); use(TEXT); m, out = play(p, ev, ticks); C[st]['streams'] += 1; e = ticks[-1]
        if auth:
            q = sorted(ev, key=lambda z: z[0]); recs = []; i = 0; n = 0
            for d in ticks:
                while i < len(q) and q[i][0] < d * DAY_NS: recs.append(q[i][1]); i += 1
                recs.append(tick(d * DAY_NS)); n += 1; recs.append(checkpoint(d * DAY_NS, n))
            d = dict(R=11, A=1, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=1, D=p.D, RUN_TAG=5, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=7); z = ca.run(d, recs); bad = ca.dc.judged(d, recs)
            if z: diff.append((seed, st, z[:4]))
            if bad: diff.append((seed, st, 'invariants', bad[:2]))
        got = sum(m.dispute(0, k).credited for k in range(p.D))
        if got != x: C[st]['not credited in full'] += 1; continue
        tw = play(p, [z for z in ev if z in base or z[2] == 'pay'], ticks, 8)[1]; fx = out
        DUMP[seed] = out[e][:2]
        a, b, t = out[e][0], fx[e][0], tw[e][0]; C[st]['twins'] += 1; C[st]['same' if a == t else 'less' if a < t else 'MORE'] += 1; C[st]['fixed: ' + ('same' if b == t else 'less' if b < t else 'MORE')] += 1
        if a > t or a == t and out[e][1] > tw[e][1]: worse.append((seed, st, a - t, out[e][1] - tw[e][1]))
        if b > t: fw.append((seed, st, b - t))
        if a != b or out[e][1] != fx[e][1]: over.append((b - a, seed, st))
    for st in STORY: print(st, dict(C[st]))
    print('author differs', len(diff), diff[:5]); print('owes more than the twin', len(worse), worse[:6]); print('with fix2 more than the twin', len(fw), fw[:6]); print('text and fix2 differ', len(over), collections.Counter(o[2] for o in over), sorted(over)[::-1][:6], sorted(over)[:3])

    import json; json.dump(DUMP, open(f'dump{F}.json', 'w'))
