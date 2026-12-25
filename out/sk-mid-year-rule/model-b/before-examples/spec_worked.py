"""The worked examples that stand as requirement lines in rules-specs.md."""
import datetime, model as m
from model import record, u, DAY_NS
H = 3600 * 10**9

def T(y, mo, d, h=0, mi=0, s=0):
    return (datetime.date(y, mo, d) - datetime.date(1970, 1, 1)).days * DAY_NS + (h*3600 + mi*60 + s) * 10**9

def appr_rec(P, cat, n, amt, ts, ap=None):
    c = m.Card(**P)
    ap = ap if ap is not None else n
    pl = b''.join(v.to_bytes(k, 'little') for v, k in ((1, 4), (ap, 4), (7, 4), (5411, 2), (1, 2)))
    return record(1, ts, 1 if cat == 2 else ap, cat, pv=amt, payload=pl)

def both(P, ap, amt, ts):
    return [appr_rec(P, 2, ap, amt, ts), appr_rec(P, 3, ap, amt, ts)]

def pay(amt, num, ts):
    return record(1, ts, 3, 5, pv=amt, payload=(1).to_bytes(4, 'little') + num.to_bytes(2, 'little'))

def run(P, data, stop, limit, cyc=1, open_ts=None, gap=None):
    start = P['START_DAY'] * DAY_NS
    items = [(start - H, 2, record(1, start - H, 1, 1, pv=limit, payload=bytes([cyc])))]
    items += [(u(r, 8, 8), 2, r) for r in data]
    t, e = start, 0
    while t <= stop:
        if not (gap and gap[0] < t < gap[1]):
            items.append((t, 0, record(0, t, status=0xFC, layout=0)))
            if t % DAY_NS == 0:
                e += 1
                items.append((t, 1, record(e, t, status=0xFF, layout=0)))
        t += H
    c = m.Card(**P)
    for ts, _, r in sorted(items, key=lambda x: (x[0], x[1])):
        if ts > stop:
            break
        out = c.push(r)
        assert out[0] != 'dlq', out
    return c

ok = bad = 0
def eq(name, got, want):
    global ok, bad
    if got == want: ok += 1
    else: bad += 1; print('DIFF', name, got, want)

def state(c):
    L = c.ledger(0)
    return (c.g(L, 56, 1), c.g(L, 58, 2), c.g(L, 0, 8, True), c.g(1, 8, 8, True))

P = dict(A=2, START_DAY=21184, DAYS=31, N=4, I=4, R=1)
d = both(P, 7, 30000, T(2028,1,1,9,30)) + both(P, 8, 25000, T(2028,1,1,9,40))
def h(c, s): return tuple(c.g(s, o, n) for o, n in ((48,1),(49,1),(52,4),(56,4),(60,4)))
c = run(P, d, T(2028,1,1,10), 50000)
eq('051', (h(c,7), h(c,8)), ((1,1,30000,0,122400), (3,2,0,0,122400)))
c = run(P, d, T(2028,1,1,9,45), 50000)
eq('052', (c.g(1,16,8), c.g(1,2,2), c.g(1,4,2), c.g(1,28,4), c.g(1,8,8)), (0x21,0,2,30000,50000))
c = run(P, d, T(2028,1,1,10), 50000)
eq('053', (c.g(3,8,8), c.g(3,0,8), c.g(1,16,8), c.g(1,2,2), c.g(1,4,2), c.g(1,28,4), c.g(1,8,8)), (30000,0,0,2,2,0,20000))
eq('054', len(c.egress), 1)
c = run(P, d + [appr_rec(P,4,7,30000,T(2028,1,1,15,15))], T(2028,1,1,16), 50000)
eq('055', (h(c,7), c.g(7,50,1), c.g(3,0,8), c.g(3,8,8), c.g(3,16,8), c.g(3,26,2), c.g(1,8,8)), ((2,1,0,30000,144000),0,30000,0,30000,1,20000))

def fee(days, ap, amt, pays=(), stop=None, start=21184, cyc=1, clear=True, gap=None):
    P = dict(A=2, START_DAY=start, DAYS=days, N=4, I=4, R=3)
    first = start * DAY_NS
    data = []
    if amt:
        data = both(P, ap, amt, first + 9*H + H//2) + [appr_rec(P,4,ap,amt,first + 15*H + H//4)]
    data += [pay(a, i, ts) for i, (a, ts) in enumerate(pays)]
    return state(run(P, data, stop, 1_000_000, cyc=cyc, gap=gap))

eq('077', fee(91,11,600000,stop=T(2028,1,25)), (1,3000,603000,397000))
eq('078', fee(91,11,600000,stop=T(2028,2,25)), (1,4100,607100,392900))
five = [(10000, T(2028,mo,20,12)) for mo in (2,3,4,5,6)]
eq('079', fee(274,23,600000,five,T(2028,7,25)), (1,4100,557100,442900))
eq('080', fee(274,23,600000,five+[(10000,T(2028,7,20,12))],T(2028,8,25)), (1,3000,546000,454000))
eq('081', fee(60,9,30000,stop=T(2028,1,25)), (1,2500,32500,967500))
eq('082', fee(60,9,30000,stop=T(2028,2,25)), (1,2825,35325,964675))
eq('083', fee(60,9,1500,stop=T(2028,1,25)), (1,1500,3000,997000))
eq('084', fee(60,9,30000,[(2499,T(2028,1,20,12))],T(2028,1,25)), (1,2500,30001,969999))
eq('085', fee(60,9,0,[(10000,T(2028,1,1,15,15))],T(2028,1,25)), (0,0,-10000,1010000))
eq('086', fee(60,9,30000,[(30000,T(2028,1,24,23,59,59))],T(2028,1,25)), (0,0,0,1000000))
eq('087', fee(60,9,30000,[(30000,T(2028,1,25,0,0,1))],T(2028,1,25,1)), (1,2500,2500,997500))
eq('088', fee(59,9,600000,stop=T(2027,3,1),start=20850,cyc=5), (1,3000,603000,397000))
eq('089', fee(60,9,600000,stop=T(2028,2,29),start=21215,cyc=5), (1,3000,603000,397000))
eq('090', fee(60,9,600000,stop=T(2028,2,2),gap=(T(2028,1,24,23),T(2028,2,2))), (0,0,603000,397000))

P = dict(A=2, START_DAY=21184, DAYS=60, N=4, I=4, R=2)
d = both(P,9,30000,T(2028,1,1,9,30)) + both(P,10,25000,T(2028,1,1,9,40)) + [appr_rec(P,4,9,30000,T(2028,1,1,15,15)), pay(10000,0,T(2028,1,24,18,30))]
c = run(P, d, T(2028,1,2), 50000)
eq('053s', (c.g(5,16,8), c.g(5,32,4), c.g(5,44,4), c.g(5,48,8), c.g(5,41,1)), (30000,21207,2500,0,0))
eq('054s', run(P, d, T(2028,1,25), 50000).g(3,56,1), 0)
c = run(P, d, T(2028,2,2), 50000)
eq('055s', tuple(c.g(6,o,n) for o,n in ((0,8),(8,8),(48,8),(16,8),(44,4),(24,4),(28,4),(32,4),(36,2),(38,2),(40,1),(41,1))) + (c.g(3,48,8), c.g(3,24,2)),
   (30000,0,10000,20000,2500,21215,21216,21238,0,1,1,0,0,2))
c = run(P, d, T(2028,2,25), 50000)
eq('056s', (c.g(3,56,1), c.g(3,0,8), c.g(3,48,8), c.g(1,8,8)), (1,20000,0,30000))
print(ok, 'equal,', bad, 'differ')
