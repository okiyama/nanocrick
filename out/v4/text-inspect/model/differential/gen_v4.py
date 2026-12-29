#!/usr/bin/env python3
"""Streams of rules version 4, and of versions 1 to 3 with any HOLD_DAYS.  gen_v4.py OUT_DIR VECTORS.json [N4 N123 SEED]
Writes in.bin and names.json in the format of gen.py.  Groups (first word of a name):
  example    the streams of L1 to L32 and X1 at their own R, and at R 1 to 4 with their term; X2 and other refused or bounding parameters
  vector     the 240 vectors     v3set  the fixed streams of gen.py (worked examples, payment cases, edges) at R = 4
  edge       hand-made: the second of the term, noon and 0.9 s steps, long ranges, term 1 and 3,660, year's end with fee and owed payment
  separate   random_v4 streams on which a planted misreading of the model gives another table, up to eight for each of the 34
  aimed      random_v4 streams (two accounts, clearings at the seconds around the expiry)
  joined     gen.rand with a term: version 3's payments out of turn, fees and closes together with expiries and late clearings
  low        versions 1 to 3 with arbitrary HOLD_DAYS, half of each kind"""
import sys, os, json, random, struct, dataclasses, collections
from multiprocessing import Pool
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import gen, stated_v4, random_v4, vectors_v4
from gen import at, H, DAY_NS
from cardrules import *
from cardrules.records import *
from cardrules.model import epoch_day, dom
from mutants_v4 import D as DOCS, names as MIS
ODD = (0, 1, 7, 3660, 3661, 0xFFFFFFFF, 2, 30)
T = lambda p, h: dataclasses.replace(p, HOLD_DAYS=h)
def examples():
    M0 = stated_v4.Model; R0 = stated_v4.resume
    for n, _, body in stated_v4.sections(DOCS):
        if n == 'X2': continue
        kept = []
        class Keep(M0):
            def apply(m, r): kept.append(bytes(r)); return super().apply(r)
        stated_v4.Model = Keep
        def resume(m): x = Keep(m.R, m.p, m.mutate); x.table = bytearray(m.table); x.last_epoch = m.last_epoch; x.clean = m.clean; return x
        stated_v4.resume = resume
        c, bad, v = stated_v4.run_example(n, body); assert not bad and not v; R, p, _ = stated_v4.params(next(l for l in body.split('\n') if l.startswith('Run')))
        for q in (1, 2, 3, 4): yield q, f'example {n}{"" if q == R else " at R = %d" % q}', p, kept + [eos(0)]
    stated_v4.Model = M0; stated_v4.resume = R0
def parameters():
    b = Params(2, 21184, 31, 4, 4, 1, 3000, 4100, 7)
    for h in (0, 1, 7, 3660, 3661, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF):
        for R in range(0, 7): yield R, f'example parameters R = {R}, HOLD_DAYS = {h}', T(b, h), []
    for n, p, r in gen.refused():
        for h in (7, 0): yield 4, f'example parameters {n}, HOLD_DAYS = {h}', T(p, h), r
class S:
    """A stream by hand: events at instants, a step at every instant of `ticks`, a barrier after every step named in `bars` (default: midnights)."""
    def __init__(s, p): s.p = p; s.e = []
    def open(s, a=0, limit=1_000_000, cyc=28, t=None): t = at(s.p.START_DAY) - H if t is None else t; s.e.append((t, 2, account_open(s.p, a, t, limit, cyc))); return s
    def ask(s, n, t, x, a=0, decide=True, record=None):
        if decide: s.e.append((t, 2, auth_decide(s.p, a, n, t, x)))
        q = t if record is None else record
        if q is not False: s.e.append((q, 2, auth_record(s.p, a, n, q, x)))
        return s
    def clear(s, n, t, x, a=0): s.e.append((t, 2, clearing(s.p, a, n, t, x))); return s
    def pay(s, k, t, x, a=0): s.e.append((t, 2, payment(s.p, a, k, t, x))); return s
    def out(s, ticks, bars=None):
        ev = s.e + [(t, 0, tick(t)) for t in ticks]; ep = 0; r = []
        ev += [(t, 1, None) for t in (bars if bars is not None else [t for t in ticks if t % DAY_NS == 0])]
        for t, k, b in sorted(ev, key=lambda e: e[:2]):
            if b is None: ep += 1; b = checkpoint(t, ep)
            r.append(b)
        return r
def edges():
    sec = 10 ** 9
    for term in (1, 2, 7):
        p = Params(1, 21184, 31, 6, 1, 1, 3000, 4100, term); mid = [at(21184 + d) for d in range(32)]; c = at(21186, 10)          # confirmed 3 January 10:00
        for off in (-sec, -1, 0, 1, sec - 1, sec, H):                                       # the closing step stands around the exact end of the term, not at midnight
            for conf in (0, sec - 1):
                e = c + term * DAY_NS + off; ticks = [t for t in mid if not at(21186 + term - 1, 23) < t < e] + [c + conf, e] + [at(21186, h) for h in (1, 11)]
                s = S(p).open().ask(0, at(21186, 9), 30_000).ask(1, at(21186, 9, 5), 10_000).ask(2, at(21186, 10, 30), 5_000).clear(1, e - 1, 10_001); s.clear(0, e + 1, 30_000).clear(0, e + 2 * DAY_NS, 30_000)
                yield f'end of the term {term} d {off:+} ns, confirmed at +{conf} ns', 4, p, s.out(sorted(set(ticks)), sorted(set([t for t in ticks if t % DAY_NS == 0] + [e])))
        for k in (1, 2, 5, 9, 29):                                                          # one step closes k days; all holds, some at their end
            t9 = at(21186 + k, 5); ticks = [t for t in mid if t <= at(21186) or t > t9] + [at(21186, 10), t9]; s = S(p).open()
            for n in range(6): s.ask(n, at(21185 + n % 2, 9, n), 1_000 * (n + 1))
            s.clear(3, at(21186, 12), 4_000).clear(4, t9 + 1, 9_000); yield f'a step closes {k} days, term {term}', 4, p, s.out(sorted(ticks))
        # holds with different ages, the later number older; one without a record leg, one declined, one unlogged
        s = S(p).open(limit=100_000).ask(0, at(21184, 9), 100, record=at(21189, 9)).ask(1, at(21184, 9), 200).ask(2, at(21184, 9), 99_999_999).ask(3, at(21184, 9), 300, record=False).ask(4, at(21184, 9), 0 + 1, decide=False).ask(5, at(21190, 9), 400).clear(3, at(21189, 1), 5).clear(4, at(21195, 1), 5)
        yield f'mixed legs, term {term}', 4, p, s.out([at(21184, h) for h in range(24)] + mid[1:])
        yield f'ticks at every full hour but midnight, term {term}', 4, p, S(p).open().ask(0, at(21184, 9), 30_000).ask(1, at(21185, 0, 30), 500).clear(1, at(21195, 0, 30), 501).out([at(21184 + d, h) for d in range(31) for h in (1, 13, 23)] + [at(21215)], [at(21184 + d, 1) for d in range(31)])
    # the year's end: late fee, owed payment, expiry and a close in one step, several cycles
    for start, cyc, term in ((epoch_day(2028, 10, 1), 1, 7), (epoch_day(2027, 11, 5), 31 - 3, 1), (epoch_day(2028, 11, 20), 5, 30), (epoch_day(2030, 12, 1), 6, 3)):
        for drop in (0, 1):
            p = Params(2, start, 120, 12, 3, 9, 3000, 4100, term); end = start + 120; ticks = [at(start + d) for d in range(121) if not (drop and d % 5)] + [at(start + d, 12) for d in range(120) if d % 3 == 0]; s = S(p).open(limit=5_000_000, cyc=cyc).open(1, 90_000, 28)
            for a in (0, 1):
                for n in range(12):
                    t = at(start + 1 + 9 * n, 9, n); s.ask(n, t, 7_000 + 100 * n, a)
                    close = next((d for d in range(start + 1 + 9 * n, end) if dom(d) == cyc), end - 1)
                    if n % 3 == 0: s.clear(n, t + H, 7_000, a)
                    elif n % 3 == 1: s.clear(n, min(at(end) - 1, at(close + 1) + (-1 if n % 2 else 1)), 9_000, a); s.clear(n, min(at(end) - 1, t + (term + 3) * DAY_NS), 1, a)
                for i, k in enumerate((2, 0, 1, 5, 9, 4, 3)): s.pay(k, at(start + 25 + 14 * i, 23, 30), 1_500 + i, a)
            yield f"across the year's end from {start}, cycle day {cyc}, term {term}, {'every fifth midnight' if drop else 'every midnight'}", 4, p, s.out(sorted(set(ticks)))
    # the longest range and terms at both ends
    for start in (1, 21184, 56_341):
        for term in (1, 3_659, 3_660):
            p = Params(1, start, 3_660, 4, 1, 1, 3000, 4100, term); o, e = at(start), at(start + 3_660)
            s = S(p).open(t=o - DAY_NS).ask(0, o - 1, 500).ask(1, o + 1, 600).ask(2, o, 700).clear(2, e - 1, 701); yield f'longest range from {start}, term {term}', 4, p, s.out([o, o + H, o + 2 * DAY_NS, e - DAY_NS, e - H, e], [o, e])
    p = Params(1, 21184, 31, 65_535, 1, 1, 0, 0, 1); s = S(p).open(limit=99_999_999)       # the greatest table of one account, sixteen holds ending in one step, twice
    for d in (0, 4):
        for n in range(16): s.ask(n + 4 * d, at(21184 + d, 9, n), 99)
    s.ask(65_534, at(21190, 9), 9, decide=False); yield 'sixteen holds end in one step, twice, N = 65,535', 4, p, s.out([at(21184 + d, h) for d in range(12) for h in (0, 10)])
KEPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'separating_seeds.json')   # what the search found; remove the file to search again
def separating(limit=8, seeds=900):
    if os.path.exists(KEPT):
        for x, l in sorted(json.load(open(KEPT)).items()):
            for s in l[:limit]: _, p, r = random_v4.make(s); yield 4, f'separate {x[2:]}, seed {s}', p, r
        return
    with Pool(6) as pool:
        got = collections.defaultdict(list)
        for name, seed, diff in pool.imap_unordered(_sep, [(x, s) for x in MIS for s in range(50_000, 50_000 + seeds, 1)], 32):
            if diff: got[name].append(seed)
    print('separating streams:', {k[2:]: min(limit, len(v)) for k, v in got.items()}, 'none for', [x for x in MIS if x not in got])
    json.dump({x: sorted(got[x])[:limit] for x in sorted(got)}, open(KEPT, 'w'), indent=1)
    for x in sorted(got):
        for s in sorted(got[x])[:limit]: _, p, r = random_v4.make(s); yield 4, f'separate {x[2:]}, seed {s}', p, r
_c = {}
def _sep(j):
    name, seed = j; k, p, r = random_v4.make(seed)
    if len(r) > 400: return name, seed, False
    a = random_v4.play(p, 4, r)[0]; b = random_v4.play(p, 4, r, (name,))[0]; return name, seed, a.table != b.table or a.egress != b.egress
def main(d, vectors, n4, n123, seed):
    items = list(examples()) + list(parameters())
    for v in json.load(open(vectors))['vectors']: items.append((v['params']['R'], 'vector ' + v['name'], vectors_v4.params(v['params']), [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]))
    for n, p, r in list(gen.worked()) + list(gen.edges()): items.append((4, 'v3set ' + n, T(p, random.Random(n).choice((1, 7, 3660))), r))
    items += [(R, 'edge ' + n, p, r) for n, R, p, r in edges()]
    items += list(separating())
    for i in range(n4):
        z = random.Random(f'{seed} aimed {i}')
        if i % 2: _, p, r = random_v4.make(1_000_000 * seed + i); items.append((4, f'aimed {seed} {i}', p, r))
        else: h = z.choice((1, 1, 2, 3, 7, 7, 14, 3660)); p, r = gen.rand(z, 4, h); items.append((4, f'joined {seed} {i}', T(p, h), r))
    for R in (1, 2, 3):
        for i in range(n123):
            z = random.Random(f'{seed} low {R} {i}'); h = z.choice(ODD + (z.randrange(1 << 32),))
            if i % 2: _, p, r = random_v4.make(2_000_000 * seed + 10_000 * R + i)
            else: p, r = gen.rand(z, R, z.choice((1, 7)))
            items.append((R, f'low {seed} {R} {i}', T(p, h), r))
    gen.write(d + '/in.bin', items); json.dump([x[1] for x in items], open(d + '/names.json', 'w')); print(len(items), 'streams,', sum(len(x[3]) for x in items), 'records')
if __name__ == '__main__':
    a = sys.argv; main(a[1], a[2], *(list(map(int, a[3:])) + [3000, 500, 1][len(a) - 3:]))
