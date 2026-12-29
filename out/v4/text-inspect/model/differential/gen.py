#!/usr/bin/env python3
"""Builds the streams: gen.py OUT_DIR [N3 N2 N1 SEED] [--random-only].  Writes in.bin and names.json."""
import sys, os, io, json, random, struct, contextlib
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import streams
from streams import *
from cardrules.records import seal, eos, pack
from cardrules.model import epoch_day, dom
def head(i, R, p, n): return struct.pack('<13I', i, p.A, p.START_DAY, p.DAYS, p.N, p.I, R, p.LATE_FEE_FIRST or 0, p.LATE_FEE_REPEAT or 0, n, p.RUN_TAG & 0xFFFFFFFF, p.RUN_TAG >> 32, (p.HOLD_DAYS or 0) & 0xFFFFFFFF)

def worked():
    """Streams of 10.3, 10.4 and of the requirement lines (those that stated.py builds), and of 10.1, 10.2 and the payment cases P0 to P21."""
    kept, init = {}, streams.Run.__init__
    def keep(s, R, p, recs, mutate=()):
        if R == 3: kept.setdefault((repr(p), b''.join(recs)), (p, recs))
        init(s, R, p, recs, mutate)
    streams.Run.__init__ = keep
    argv, sys.argv = sys.argv, sys.argv[:1]
    with contextlib.redirect_stdout(io.StringIO()):
        import stated
    streams.Run.__init__ = init; sys.argv = argv
    for i, (p, r) in enumerate(kept.values()): yield f'text {i}', p, r
    yield from (('10.1' if d == 31 else '10.2 and ' + n, p, r) for n, d, p, r in payment_cases())
W = 'window'
def payment_cases():
    d10, H12 = 21193, 12
    due, cut = at(21207, 23, 30), at(21215, 23, 30)
    one = lambda x, t: [(x, 0, t, t, 0, 3)]
    many = [(99_999_999, i, at(d10, 12, 10), at(d10, 12, 10), 0, 3) for i in range(43)]
    C = {'P0': [], 'P1': one(2500, due), 'P2': [(2500, 0, due, at(21208), 1, 3)], 'P3': one(2499, due), 'P4': [(1250, 0, at(21207, 11, 30), at(21207, 11, 30), 0, 3), (1250, 1, due, due, 0, 3)],
         'P5': [(2500, 0, at(21208, 0, 30), due, 0, 3)], 'P6': one(2500, cut), 'P7': one(2500, at(21216, 0, 30)), 'P8': one(2500, at(21208, 12)), 'P8 twin': one(2499, at(21208, 12)), 'P9': one(40_000, at(d10, 12, 10)),
         'P10': one(2500, at(d10, 12, 10)) * 2 + one(2500, at(d10 + 1, 12, 10)), 'P11': [(x, n, at(d10, 12, m), at(d10, 12, m), 0, 3) for x, n, m in ((2500, 5, 10), (1000, 3, 20), (1000, 4, 30))],
         'P12': [(2500, 65534, at(d10, 12, 10), at(d10, 12, 10), 0, 3), (1000, 65534, at(d10, 12, 20), at(d10, 12, 20), 0, 3)], 'P13': [(1000, 0, at(d10, 12, 10), at(d10, 12, 10), 0, 4)], 'P14': many,
         'P15': one(2501, due), 'P16': one(2500, due), 'P17': one(1000, due), 'P18': one(999, due), 'P19': one(40_000, at(d10, 12, 10)), 'P20': [(1, 0, at(21183), at(d10, 12, 10), 0, 3), (1, 1, at(21244) - 1, at(d10, 12, 20), 0, 3)], 'P21': one(2500, at(21194, 12))}
    p = Params(2, 21184, 60, 4, 4, 1, 3000, 4100)
    base = {}
    def build(name, pays, p, extra=()):
        ev = []; days = p.DAYS; big = name in ('P15', 'P16'); small = name in ('P17', 'P18')
        ev.append((at(21183, 23), 2, account_open(p, 0, at(21183, 23), 500_000 if big else 50_000, 1)))
        x = 250_100 if big else 1000 if small else 30_000
        q = [(0, x, 21184, 30)] + ([] if big or small else [(1, 25_000, 21184, 40)]) + ([(2, 55_000, 21194, 30)] if name == 'P19' else [])
        for n, y, d, mi in q: ev += [(at(d, 9, mi), 2, auth_decide(p, 0, n, at(d, 9, mi), y)), (at(d, 9, mi), 2, auth_record(p, 0, n, at(d, 9, mi), y))]
        ev.append((at(21184, 15, 15), 2, clearing(p, 0, 0, at(21184, 15, 15), x)))
        gone = {'P8': (at(21208), at(21208, 23)), 'P8 twin': (at(21208), at(21208, 23)), 'P21': (at(d10, 1), at(d10 + 2))}.get(name, (1, 0)); ep = k = 0
        for h in range(days * 24 + 1):
            t = at(21184) + h * H
            if not gone[0] <= t <= gone[1]: k += 1; ev.append((t, 0, tick(t, k)))
            if h % 24 == 0: ep += 1; ev.append((t, 1, checkpoint(t, ep)))
        for x, n, stamp, place, side, slot in pays: ev.append((place, 2 if not side else .5, payment(p, slot - 3, n, stamp, x)))
        for t, b in extra: ev.append((t, 2, b))
        ev.sort(key=lambda e: e[:2]); return [e[2] for e in ev] + [checkpoint(at(21184 + days), 999), eos(at(21184 + days))]
    for name, pays in C.items(): yield name, 60, p, build(name, pays, p)
    yield 'P0', 31, Params(2, 21184, 31, 4, 4, 1, 3000, 4100), build('P0', [], Params(2, 21184, 31, 4, 4, 1, 3000, 4100))
    t = at(d10, 12, 10); P1 = C['P1']; good = lambda **k: struct.pack('<IH', k.get('acct', 1), k.get('num', 1))
    bad = {'number 65535': dict(payload=good(num=65535)), 'account 2': dict(payload=good(acct=2)), 'domain 1': dict(dom=1), 'domain 5': dict(dom=5, payload=good(acct=3)), 'domain 2': dict(dom=2, payload=good(acct=0)),
           'byte 70': dict(payload=good() + b'\1'), 'byte 127': dict(payload=good() + bytes(57) + b'\1'), 'amount 0': dict(prim=0), 'amount -1': dict(prim=-1), 'amount 100,000,000': dict(prim=100_000_000), 'secondary 1': dict(sec=1),
           'before OPEN_NS': dict(ts=at(21183) - 1), 'END_NS': dict(ts=at(21244)), 'no CRC': dict(flags=0)}
    for n, k in bad.items():
        a = dict(seq=0, ts=t, dom=3, cat=5, status=1, layout=0xA0, prim=2500, payload=good()); a.update(k); yield 'P1 with a rejected record: ' + n, 60, p, build('P1', P1, p, [(t, pack(**a))])

def edges():
    P = lambda days: Params(2, 21184, days, 4, 4, 1, 3000, 4100); J = lambda d, h=12, mi=10, s=0: at(21183 + d, h, mi, s)
    E = {'E1': [(8, 1000, J(10)), (3, 2000, J(10, 12, 20)), (2, 4000, J(10, 12, 30))], 'E2': [(4, 1000, J(10)), (0, 2000, J(10, 12, 20))], 'E3': [(0, 6000, J(10)), (1, 6000, J(20)), (3, 6000, J(40)), (8, 6000, J(45)), (2, 9000, J(46)), (7, 500, J(47))],
         'E4': [(2, 6000, J(10)), (1, 1000, J(20)), (0, 2000, J(33))], 'E5': [(2, 6000, J(10)), (0, 2000, J(20)), (1, 1000, J(33))], 'E6': [(1, 1000, J(10)), (0, 6000, J(57))],
         'E7': [(0, 6000, J(10)), (9, 10, J(11)), (0, 77, J(12)), (3, 88, J(13)), (3, 88, J(14)), (9, 99, J(15))], 'E8': [(9, 10, J(10)), (3, 1, J(11)), (3, 2, J(12)), (4, 5, J(13)), (4, 5, J(14))],
         'E9': [(65_529, 99_999_999, J(10)), (65_534, 99_999_999, J(10, 12, 20)), (65_529, 1, J(10, 12, 30)), (65_530, 99_999_999, J(10, 12, 40))], 'E12': [(0, 6000, J(10)), (1, 1000, J(10, 12, 20))]}
    for n, y in E.items(): p = P(91); yield n, p, stream(p, [(0, at(21183, 23), 1_000_000, 1)], [(0, 0, 21184, 600_000)], [(0, q, x, t, 'after') for q, x, t in y])
    p = P(60); yield 'E10 not open', p, [payment(p, 1, n, at(21184), 500) for n in (3, 1)] + [tick(at(21184))]
    q = Params(1, 21184, 1, 1, 1, 1, 0, 0)
    order = [n for b in range(0, 65_535, 6) for n in range(min(b + 5, 65_534), b - 1, -1)]
    yield 'E11 all 65,535 numbers, blocks of six backwards', q, [payment(q, 0, n, at(21184), 99_999_999) for n in order] + [tick(at(21184)), tick(at(21185))]
    import itertools
    for i, c in enumerate(itertools.product(range(7), repeat=4)):               # every order with repeats of four of seven numbers, a step after the second
        if i % 3 == 0: yield f'four numbers {c}', q, [tick(at(21184), 1)] + [payment(q, 0, n, at(21184, 1), 10 ** k) for k, n in enumerate(c[:2])] + [tick(at(21184, 2), 2)] + [payment(q, 0, n, at(21184, 3), 100 * 10 ** k) for k, n in enumerate(c[2:])] + [tick(at(21184, 4), 3)]

def fees(rnd): return rnd.choice(((0, 0), (0, 4100), (3000, 0), (3000, 3000), (3000, 4100), (4100, 3000), (1, 2), (65_535, 65_535), (65_535, 700), (700, 65_535), (2_000, 2_900), (rnd.randrange(65_536), rnd.randrange(65_536))))
def rand(rnd, R, term=None):
    """With `term` (days) clearings fall around the end of the hold, and many never come."""
    start = rnd.choice((epoch_day(rnd.choice((2027, 2028, 2031)), 11, rnd.randint(1, 30)), epoch_day(2028, 12, rnd.randint(1, 31)), 21184 + rnd.randrange(400), rnd.choice((1, 47_480, 50_000, 59_000)) + rnd.randrange(300)))
    days = rnd.choice((1, 35, 60, 91, 91, 140, 140, 260)); A = rnd.choice((1, 2, 3)); N = rnd.choice((1, 4, 4, 20)); f = fees(rnd)
    p = Params(A, start, days, N, rnd.randint(1, 4), rnd.randrange(1, 1 << 64), *f); t0, t1 = at(start), at(start + days); ev = []
    drop = rnd.choice((0, 0, 0, .3, .8)); hours = rnd.choice(((0,), (0, 12), (0, 8, 16))); marks = []
    for d in range(days + 1):
        for h in hours:
            if d == days and h: break
            if d not in (0, days) and rnd.random() < drop: continue
            t = at(start + d, h); marks.append(t); ev.append((t, 0, 'T'))
            if h == 0 and rnd.random() < .9: ev.append((t, 1, 'C'))
    for _ in range(rnd.randrange(4)): ev.append((rnd.randrange(t0, t1), rnd.choice((.5, 3)), rnd.choice('TC')))      # ticks between, barriers that are not clean
    if rnd.random() < .2: ev.append((rnd.randrange(t0, t1), 3, 'late tick'))
    for a in range(A):
        cyc = rnd.randint(1, 28); o = t0 - rnd.randrange(1, DAY_NS) if rnd.random() < .85 else rnd.randrange(t0, t1)
        if rnd.random() < .95: ev.append((max(o, t0 - DAY_NS), 2, account_open(p, a, o, rnd.choice((1_000_000, 50_000, 99_999_999)), cyc)))
        for n in range(N):
            t = (t0 + rnd.randrange(min(days, 30) * DAY_NS)) if rnd.random() < .6 else rnd.randrange(t0, t1); x = rnd.choice((100, 2_600, 30_000, 600_000, 9_000_000)); burst = N == 20 and rnd.random() < .7
            if burst: t = marks[len(marks) // 3] + 5 * n
            iss = None if rnd.random() < .97 else rnd.randint(0, 5); y = [(t, 2, auth_decide(p, a, n, t, x, iss)), (t, 2, auth_record(p, a, n, t, x, iss))]
            if rnd.random() < .1: y.reverse()
            if rnd.random() < .05: y.pop()
            ev += y
            if term is not None:
                if rnd.random() < .6:
                    t2 = min(t1 - 1, max(t0 - DAY_NS, t + term * DAY_NS + rnd.choice((0, DAY_NS, -DAY_NS)) + rnd.randrange(-DAY_NS, 2 * DAY_NS) if rnd.random() < .7 else rnd.randrange(t0, t1)))
                    ev.append((t2, 2, clearing(p, a, n, t2, rnd.choice((x, x, x + 5, x - 1, 3 * x)))))
                    if rnd.random() < .15: t3 = min(t1 - 1, t2 + rnd.randrange(9 * DAY_NS)); ev.append((t3, 2, clearing(p, a, n, t3, x)))
            elif rnd.random() < .85: t2 = min(t + rnd.randrange(DAY_NS), t1 - 1); ev.append((t2, 2, clearing(p, a, n, t2, rnd.choice((x, x, x + 5, x - 1)))))
        # payments: near due days and closing days, on both sides of steps, in and out of turn
        e = cyc + 23 if cyc <= 5 else cyc - 5
        near = [at(start + d + 1) + q for d in range(days) if dom(start + d) in (e, cyc) for q in (-1, 0, 1, -H, H, -DAY_NS)]
        times = []
        for _ in range(rnd.choice((0, 3, 8, 14, 25))): times.append(min(t1 - 1, max(t0 - DAY_NS, rnd.choice(near) if near and rnd.random() < .5 else rnd.randrange(t0, t1))))
        if times and rnd.random() < .4: times += [rnd.choice(times)] * rnd.randint(1, 6)            # several in one window
        times.sort(); hi = rnd.choice((-1, -1, -1, 0, 4, 250, 65_520)); mode = rnd.choice(('in order', 'mixed', 'mixed', 'blocks', 'gaps')); pend = []; seen = []
        for t in times:
            if mode == 'in order': n = max(hi, 0) if seen and rnd.random() < .15 else hi + 1
            elif mode == 'blocks':
                if not pend: k = rnd.randint(2, 8); pend = list(range(hi + 1, hi + 1 + k)); rnd.shuffle(pend); rnd.random() < .3 and pend.pop()
                n = pend.pop()
            elif mode == 'gaps': n = hi + rnd.choice((1, 2, 3, 6, 7)) if rnd.random() < .6 else hi - rnd.randint(1, 7)
            else: n = rnd.choice(seen) if seen and rnd.random() < .15 else hi + rnd.choice((1, 1, 2, 3, 5, 6, 7, 0, -1, -2, -3, -4, -5, -6))
            n = min(65_534, max(0, n)); hi = max(hi, n); seen.append(n)
            ev.append((t, rnd.choice((.5, 2, 2)), payment(p, a, n, t, rnd.choice((1, 1_000, 2_499, 2_500, 6_000, 30_000, 600_000, 99_999_999)))))
    ev.sort(key=lambda x: x[:2]); ep = k = 0; r = []
    for t, _, b in ev:
        if b == 'T': k += 1; b = tick(t, k)
        elif b == 'C': ep += 1; b = checkpoint(t, ep)
        elif b == 'late tick': b = tick(rnd.choice((0, t0 - 1, t0, t - 40 * DAY_NS if t > 40 * DAY_NS else 0, t1 + 1)))
        r.append(b)
    if rnd.random() < .25:                                                       # hostile: damaged, moved and repeated records
        for _ in range(rnd.randint(1, 8)):
            i = rnd.randrange(len(r)); w = rnd.randrange(6)
            if w == 0: r.insert(rnd.randrange(len(r)), r[i])
            elif w == 1: r.insert(rnd.randrange(len(r)), r.pop(i))
            elif w == 5 and rnd.random() < .1: r.insert(i, eos(t0))
            else:
                b = bytearray(r[i]); q = rnd.choice((0, 8, 16, 17, 20, 22, 23, 24, 32, 44, 45, 46, 48, 63, 64, 68, 69, 70, 72, 76, 78, 80, 127)); b[q] = rnd.choice((0, 1, 2, 5, 0xEE, 0xFF, 0xFC, b[q] ^ 1 << rnd.randrange(8)))
                if w > 2 and b[44] & 1: seal(b)
                r[i] = bytes(b)
    return p, r
def refused():
    b = dict(A=2, START_DAY=21184, DAYS=31, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100)
    for k, v in (('A', 0), ('START_DAY', 0), ('START_DAY', 60_001), ('START_DAY', 60_000), ('DAYS', 0), ('DAYS', 3661), ('N', 0), ('N', 65_536), ('I', 0), ('I', 65_536), ('RUN_TAG', 0), ('LATE_FEE_FIRST', 65_536), ('LATE_FEE_REPEAT', 65_536), ('LATE_FEE_FIRST', 65_535), ('LATE_FEE_REPEAT', 0)):
        p = Params(2, 21184, 31, 4, 4, 1, 3000, 4100); object.__setattr__(p, k, v); p._C = p.C if 1 <= p.DAYS <= 3660 else 0; yield f'{k} = {v}', p, []
def everything(n3, n2, n1, seed, fixed_too=True):
    fixed = [] if not fixed_too else [('worked ' + n, p, r) for n, p, r in worked()] + [('edge ' + n, p, r) for n, p, r in edges()] + [('parameters ' + n, p, r) for n, p, r in refused()]
    for n, p, r in fixed:
        for R in (1, 2, 3): yield R, n, p, r
    for n, p, r in fixed[-1:]: yield 4, 'parameters R = 4', p, r; yield 0, 'parameters R = 0', p, r
    for R, k in ((3, n3), (2, n2), (1, n1)):
        for i in range(k): p, r = rand(random.Random(f'{seed} {R} {i}'), R); yield R, f'random {seed} {R} {i}', p, r
def write(path, items):
    with open(path, 'wb') as f:
        f.write(struct.pack('<I', len(items)))
        for i, (R, n, p, r) in enumerate(items): f.write(head(i, R, p, len(r))); f.write(b''.join(r))
if __name__ == '__main__':
    fixed_too = '--random-only' not in sys.argv; sys.argv = [x for x in sys.argv if x != '--random-only']; d = sys.argv[1]; n3, n2, n1, seed = (list(map(int, sys.argv[2:])) + [3000, 800, 800, 1][len(sys.argv) - 2:])
    items = list(everything(n3, n2, n1, seed, fixed_too)); write(d + '/in.bin', items); json.dump([n for _, n, _, _ in items], open(d + '/names.json', 'w'))
    print(len(items), 'streams,', sum(len(r) for *_, r in items), 'records')
