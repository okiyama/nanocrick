"""sameday.py: DISP-138 read by its first sentence (marks and days: `days`) and by its last (two that were open at one time never take over: `open`).
What was open at one time is watched from outside, step by step, since no slot holds it. sameday.py search N: random short streams of four claims on one part."""
import sys, random; sys.dont_write_bytecode = True
import story as st, cardrules.v11 as v
from cardrules import *
from cardrules.records import *
OLD = v.Book.over; SEEN = {}; MODE = ['days']; HITS = []
def over(b, e, d):
    r = OLD(b, e, d)
    if r and (e.k, d.k) in SEEN.get(id(b.m), set()):
        HITS.append((e.k, d.k)); return r and MODE[0] != 'open'
    return r
v.Book.over = over
oc = v.Book.__init__
import inspect
def together(claims):
    """Pairs (e, d) of which d was still open when a step took e in: d's verdict in the step of e or later (042: claims before verdicts)."""
    return {(e['k'], d['k']) for e in claims for d in claims if e is not d and d['cs'] <= e['cs'] and (d['vs'] is None or d['vs'] >= e['cs']) and (d['cs'], d['k']) < (e['cs'], e['k'])}
def play(rate, days, rows, mode, fees=(3000, 4100)):
    import stated_v11 as sv, re
    cl = {}
    for t, w in rows:
        z = -(-sv.when(t if ':' in t else t + ' 12:00') // DAY_NS)
        if w.startswith('claim'): k = int(w[6]); cl[k] = dict(k=k, cs=z, vs=None)
        if w.startswith('verdict'): cl[int(w[8])]['vs'] = z
    tg = together(list(cl.values())); MODE[0] = mode; HITS.clear()
    class Any(dict):
        def get(s, k, d=None): return tg
    global SEEN; SEEN = Any(); m = st.run(rate, days, rows, fees=fees); return m, sorted(set(HITS))
P = 'purchase 0, {}, {}, posted 1 Jan, statement 0'
def case(z, vs, days=60, rate=7300, x=160000, y=50000, pays=()):
    """z: amounts; vs: days (open, end, verdict word) of claims 0..3; reasons a, u, a, then the last."""
    rows = [('1 Jan', f'purchase 0 of {x}'), ('1 Jan', f'purchase 1 of {y}')] + list(pays)
    for k, (a, (r, o, e, w, cr)) in enumerate(zip(z, vs)): rows += [(o, f'claim {k}: ' + P.format(a, r)), (e, f'verdict {k}: {w} {cr}')]
    return rows, days, rate
A, U = 'not as agreed', 'unauthorized'
def both(name, rows, days, rate, say=True):
    r = []
    for mode in ('days', 'open'):
        m, h = play(rate, days, rows, mode); l = m.ledger(0); r.append((l.posted_balance, l.interest_sum))
        if say: st.show(m, f'{name}, read by {mode}; pairs where the readings part: {h}')
    return r
if __name__ == '__main__' and len(sys.argv) == 1:
    rows, d, q = case((60000,) * 4, ((A, '5 Jan', '8 Jan', 'withdrawn', 60000), (U, '10 Jan', '5 Feb', 'denied', 60000), (A, '5 Feb', '8 Feb', 'withdrawn', 60000), (A, '10 Feb', '15 Feb', 'upheld', 60000)))
    print(both('four claims', rows, d, q))
if __name__ == '__main__' and sys.argv[1:2] == ['search']:
    r = random.Random(11); mon = lambda n: next(f'{n - s} {m}' for m, s, l in (('Jan', 0, 31), ('Feb', 31, 29), ('Mar', 60, 31), ('Apr', 91, 30)) if n - s <= l); best = []; tried = parted = 0
    for i in range(int(sys.argv[2])):
        a = r.randrange(2, 12); b = a + r.randrange(0, 15); c = b + 1 + r.randrange(0, 15); same = c + r.randrange(0, 30); e = same + r.randrange(0, 20); f = max(e, same) + 1 + r.randrange(0, 12); g = f + r.randrange(0, 10)
        if g > 88: continue
        z = [r.choice((40000, 60000, 80000)) for _ in range(3)] + [r.choice((60000, 100000, 160000))]; cr = lambda n: r.choice((n, n // 2))
        ends = [('withdrawn', z[0]), r.choice((('denied', z[1]), ('withdrawn', z[1]))), ('withdrawn', z[2]), ('upheld', cr(z[3]))]
        vs = [(A, mon(a), mon(b)) + ends[0], (U, mon(c), mon(same)) + ends[1], (A, mon(same), mon(e)) + ends[2], (A, mon(f), mon(g)) + ends[3]]
        rows, d, q = case(z, vs, days=95); tried += 1; w = both('', rows, d, q, False)
        if w[0] != w[1]: parted += 1; best.append((w[0][0] - w[1][0], w, rows[2:]))
    print(tried, 'tried', parted, 'end at another balance or sum;', sum(1 for x in best if x[0]), 'at another balance'); best.sort(key=lambda t: t[0])
    for x in best[:2] + best[-2:]: print(x)
