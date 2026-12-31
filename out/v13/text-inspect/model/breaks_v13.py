#!/usr/bin/env python3
"""The column "Breaks" of world section 16.5 for W3 to W6, W9, W10, W12: judged by this file's own reading of the properties, on every target
of each kind in the stream of `stays` (edits of the author's kinds_world.mutated).   breaks_v13.py AUTHOR_DIR [TARGETS]"""
import sys, collections, random
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import kinds_world as kw
u = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
DAY = 86_400 * 10 ** 9
LEGS = {1: (1,), 2: (2, 3), 4: (4,), 5: (5,), 6: (6,), 7: (7,), 8: (8,)}
def broken(recs, N, P0, P):
    bad = set(); last = 0; bound = None; first_tick = None
    for i, r in enumerate(recs):
        t = u(r, 8, 8)
        if t < last: bad.add('W4')
        last = max(last, t); c = r[22]
        if c == 0xFC:
            bound = t
            if t % DAY == 0 and (i + 1 == len(recs) or recs[i + 1][22] != 0xFF or u(recs[i + 1], 8, 8) != t): bad.add('W6')
        elif c == 1:
            if bound is not None and not bound <= t: bad.add('W5')
            k = u(r, 20, 2); n = (u(r, 68, 4) - P0) % N
            if k in (2, 3):
                kind, first = r[97], u(r, 98, 2)
                if any(r[80:97]) or any(r[100:128]) or kind > 2 or kind < 2 and first or kind == 2 and first >= n: bad.add('W3')
            x = u(r, 24, 8)
            if not (0 if k in (2, 3) and r[97] == 2 else 1) <= x <= 99_999_999: bad.add('W12')
    for i in range(len(recs) - 1):                                     # a TICK whose window ends too late: a record at or after the next boundary
        pass
    msgs = []; run = []
    for r in recs:
        if r[22] != 1: 
            if run: msgs.append(run); run = []
            continue
        if run and u(run[-1], 0, 8) != u(r, 0, 8): msgs.append(run); run = []
        run.append(r)
    want = collections.defaultdict(int); num = None
    for m in msgs:
        kinds = tuple(u(r, 20, 2) for r in m)
        if kinds not in ((2, 3),) and len(kinds) != 1 or kinds in ((2,), (3,)): bad.add('W9')
        if len(m) == 2 and (m[0][8:16] != m[1][8:16] or m[0][24:32] != m[1][24:32] or m[0][64:128] != m[1][64:128]): bad.add('W9')
        s = u(m[0], 0, 8)
        if num is not None and s <= num: bad.add('W10')                # the stream of one account: its message numbers rise with gaps
        num = max(num or 0, s)
        if kinds[0] == 2:
            a, n = divmod(u(m[0], 68, 4) - P0, N)
            if n != want[a]: bad.add('W10')
            want[a] = n + 1
    return bad
SAY = {69: 'W4 W10', 70: 'W4 W5 W6', 71: 'W4 W10', 72: 'W3', 73: '', 74: 'W3 W9', 75: '', 76: 'W3', 77: 'W12', 78: '', 79: 'W9'}
if __name__ == '__main__':
    most = int(sys.argv[2]) if len(sys.argv) > 2 else 60
    whole, par, _ = kw.generate(kw.stays); N, P0 = par['N'], kw.Model(**par).P0
    of = {}
    for r in whole:
        if r[22] == 1: of.setdefault(u(r, 16 if u(r, 20, 2) in (1, 6) else 64, 4), [])
    for a in of: of[a] = [r for r in whole if r[22] != 1 or u(r, 16 if u(r, 20, 2) in (1, 6) else 64, 4) == a]
    base = {a: broken(s, N, P0, 0) for a, s in of.items()}; print('base streams with a broken property:', sum(bool(b) for b in base.values()), 'of', len(base))
    z = random.Random(7); todo = [r for r in whole if r[22] == 1]; z.shuffle(todo)
    for kind, say in SAY.items():
        n = 0; miss = collections.Counter(); more = collections.Counter()
        for r in todo:
            a = u(r, 64, 4) if u(r, 20, 2) not in (1, 6) else None
            if a is None or u(r, 20, 2) != (4 if kind == 78 else 2): continue
            s = of[a]; out = kw.mutated(s, par, kind, s.index(r))
            if out is None: continue
            b = broken(out, N, P0, 0); n += 1
            for w in say.split(): miss[w] += w not in b
            for w in b - set(say.split()): more[w] += 1
            if n == most: break
        print(kind, n, 'targets; named and not broken:', {k: v for k, v in miss.items() if v} or 'none', '; broken beside the named:', dict(more))
