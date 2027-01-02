"""Call 45, part B: a side trial, not a proposal that was played on the examples.  JOINED set; through light.sh; run from this folder.

python3 variant.py DRAW R FEE SEED [SEED ...]

R4.G.F judges again every claim of a cycle whose beginning or whose test the step changes.  A test that turns at the due day can
change what a claim found only if the due day lies before the claim's opened_on: a claim of the due day or of a day before it
found interest running exactly when the cycle began charged.  The copy N here is R4.G.F with that one clause more:
    judged again when the step changes whether the cycle began charged, or when it turns the test AND due_day < opened_on.
For each seed the judgment of m45.judge (against the built model A without the payments that came back) for R4.G.F and for N,
and whether the tables of N are those of R4.G.F after every TICK."""
import os
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45

HEAD = 'if (bool(began) != had_begun[k] or turned) and'
NARROW = 'if (bool(began) != had_begun[k] or turned and z.due_day < r) and'


def make_n():
    plain = 'if (other or turned) and'
    edits = list(m45.A_G)
    edits.append((m45.A_COND.replace(plain, HEAD), m45.A_READ['R4'].replace(plain, NARROW)))
    edits += m45.A_F + m45.A_EARLY
    return m45.watched(m45.copy('a', edits))


if __name__ == '__main__':
    draw, R, fee = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    N, C = make_n(), m45.make_a('R4', 'G', True)
    for seed in map(int, sys.argv[4:]):
        par, recs, told = m45.DRAWS[draw](seed, R, fee)
        cache = {}
        c = m45.judge(par, recs, C, floor=True, cache=cache)
        n = m45.judge(par, recs, N, floor=True, cache=cache)
        tc, _ = m45.tables(par, recs, C)
        tn, _ = m45.tables(par, recs, N)
        first = next((i for i, (x, y) in enumerate(zip(tc, tn)) if x != y), None)
        print('seed %d version %d fee %d | R4.G.F %s %d marks %s | N %s %d marks %s | tables of N and R4.G.F %s' % (
            seed, R, fee, c['kind'], c['cents'], c['marks'], n['kind'], n['cents'], n['marks'],
            'equal after every TICK' if first is None else 'differ from TICK %d on' % first), flush=True)
