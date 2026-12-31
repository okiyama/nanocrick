#!/usr/bin/env python3
"""Four more relations, and the silent misreadings that X0 to X4 leave.   cheap2.py N
X5  at a CHECKPOINT directly behind an effective TICK: APPROVAL[49] = 12 and bit 0 of APPROVAL[0] imply APPROVAL[48] != 0
X6  at any barrier: APPROVAL[49] = 6, APPROVAL[48] = 2 and bit 2 of APPROVAL[0] clear imply bit 0 of APPROVAL[50]
X7  from one barrier to the next: bit 5 of APPROVAL[50] is never taken back
X8  with the input: bits 0 and 2 of APPROVAL[0] both set imply an accepted ADVICE that names APPROVAL[4..8], or one that came before the record leg"""
from cheap import *
def more(d, recs, make):
    x, base, bad = make(d), c.new_a(d), set(); P0 = base.P0; H = range(P0, P0 + d['A'] * d['N']); old = None; named = collections.defaultdict(set); leg = set(); early = set(); step = False
    for r in recs:
        got = base.push(r); x.push(r); k = u(r, 20, 2) if r[22] == 1 else 0; h = u(r, 68, 4) if k in (3, 7) else 0
        if k == 3 and not got.startswith('dead'): leg.add(h)
        if k == 7 and not got.startswith('dead'):
            h = u(r, 16, 4); named[h].add(u(r, 24, 8)); early |= {h} - leg
        if r[22] != 0xFF: step = got == 'tick'; continue
        if got == 'ignored': continue
        t = life.table(x); f = lambda h, o, n=1: int.from_bytes(t[64 * h + o:64 * h + o + n], 'little')
        for h in H:
            legs, st_, rs, fl = f(h, 0), f(h, 48), f(h, 49), f(h, 50)
            if step and rs == 12 and legs & 1 and not st_: bad.add('X5')
            if rs == 6 and st_ == 2 and not legs & 4 and not fl & 1: bad.add('X6')
            if old and old[64 * h + 50] & ~fl & 32: bad.add('X7')
            if legs & 5 == 5 and h not in early and f(h, 4, 4) not in named[h]: bad.add('X8')
        old = t; step = False
    return bad
if __name__ == '__main__':
    n = int(sys.argv[1]); cases = [c_ for c_ in (st.make(s) for k in range(n) for s in (4 * k + 3, st.AIMED + k, 4 * k)) if c_[0]['R'] == 17]
    print('right model:', dict(collections.Counter(b for d, r in cases for b in more(d, r, c.new_a))) or 'nothing', 'on', len(cases), flush=True)
    for i in (4, 17, 7, 10, 12, 46, 48, 51):
        what, *pairs = c.W[i]; mod = c.plant(pairs); make = lambda d: c.new_b(d, mod); got = collections.Counter(); diff = 0
        for d, r in cases:
            if c.state(c.played(make, d, r)[0]) == c.state(c.played(c.new_a, d, r)[0]): continue
            diff += 1; got.update(more(d, r, make))
        print(what, '| differs on', diff, '|', dict(got), flush=True)
    print('done')
