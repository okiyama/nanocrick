"""Call 45: the draw.  JOINED set; through light.sh.

python3 d45.py runs DRAW FIRST N R FEE CAND [OTHER ...]
    DRAW is ret (the draw of call 44) or tight (m45.tight).  A copy is named READING[.G|.G44|.GO][.F], e.g. R1.G.F, W, X.G.F.
    For each seed:
      - CAND on model A and on model B: equal tables after every TICK (not for X, which model B has not);
      - CAND on model A against the same records without the payments that came back (PAY-213), sorted as m45.judge sorts;
      - each OTHER on model A: the same, and whether its tables are those of CAND after every TICK.
    Prints every seed in which something is not 'same', and a line of counts.
python3 d45.py show DRAW SEED R FEE COPY [COPY ...]     the records of a seed and each copy's end
python3 d45.py small DRAW SEED R FEE COPY [KIND]        the records cut down as long as COPY keeps its kind (and the sign of its cents)
"""
import collections
import sys
sys.dont_write_bytecode = True
import m45


def spec(name):
    parts = name.split('.')
    g = next((p for p in parts[1:] if p in ('G', 'G44', 'GO')), '')
    return parts[0], g, 'F' in parts[1:]


def maker(name):
    r, g, f = spec(name)
    return m45.make_a(r, g, f)


def one(draw, seed, R, fee, names):
    par, recs, told = m45.DRAWS[draw](seed, R, fee)
    out, cache = {}, {}
    for n in names:
        r, g, f = spec(n)
        j = m45.judge(par, recs, m45.make_a(r, g, f), floor=f, cache=cache)
        out[n] = j
    return par, recs, told, out


if __name__ == '__main__':
    cmd, draw = sys.argv[1], sys.argv[2]
    if cmd == 'runs':
        first, n, R, fee = map(int, sys.argv[3:7])
        cand, others = sys.argv[7], sys.argv[8:]
        seen, odd, ab, cents = collections.Counter(), [], [], collections.Counter()
        tr = collections.Counter()
        for seed in range(first, first + n):
            par, recs, told, got = one(draw, seed, R, fee, [cand] + others)
            c = got[cand]
            r, g, f = spec(cand)
            if r != 'X' and not m45.equal(par, recs, m45.make_a(r, g, f), m45.make_b(r, g, f)):
                ab.append(seed)
                print('A AND B DIFFER seed', seed, flush=True)
            seen[cand + ' ' + c['kind']] += 1
            seen['returns on two days or more'] += c['days'] > 1
            seen['a fee charged again'] += c['again']
            tr.update(m45.truth(c['a']))
            line = []
            for o in others:
                j = got[o]
                seen[o + ' ' + j['kind']] += 1
                differs = bytes(j['a'].t) != bytes(c['a'].t)
                seen[o + ' ends with another table than ' + cand] += differs
                if differs:
                    cents[o] += abs(j['a'].ledger(0).posted_balance - c['a'].ledger(0).posted_balance)
                if differs or j['kind'] != c['kind']:
                    line.append('%s %s %d %s%s' % (o, j['kind'], j['cents'], j['marks'], ' TABLE' if differs else ''))
            if c['kind'] not in ('same', 'nothing came back') or line:
                print('seed %d | %s %s %d %s first %s late %s after %s | %s | returned %d on %d days' % (
                    seed, cand, c['kind'], c['cents'], c['marks'], c['first'], c['late'], c['after'], ' | '.join(line), c['gone'], c['days']), flush=True)
        print('d45 %s version %d fee %d seeds %d to %d: %d runs | A and B differ: %s | %s | claims: %s | cents apart from %s at the end: %s' % (
            draw, R, fee, first, first + n - 1, n, ab, dict(sorted(seen.items())), dict(tr), cand, dict(cents)), flush=True)
    elif cmd == 'show':
        seed, R, fee = map(int, sys.argv[3:6])
        par, recs, told, got = one(draw, seed, R, fee, sys.argv[6:])
        m45.tell(par, told)
        for n, j in got.items():
            print(n, j['kind'], j['cents'], 'marks (with, without):', j['marks'], 'balance', j['a'].ledger(0).posted_balance, 'first day apart', j['first'],
                  'late', j['late'], 'after', j['after'], 'returned', j['gone'], 'on', j['days'], 'days', dict(m45.truth(j['a'])))
            r, g, f = spec(n)
            if r != 'X':
                print('   A and B equal:', m45.equal(par, recs, m45.make_a(r, g, f), m45.make_b(r, g, f)))
    elif cmd == 'small':
        seed, R, fee = map(int, sys.argv[3:6])
        name = sys.argv[6]
        r, g, f = spec(name)
        par, recs, told = m45.DRAWS[draw](seed, R, fee)
        first = m45.judge(par, recs, m45.make_a(r, g, f), floor=f)

        def keep(rs):
            j = m45.judge(par, rs, m45.make_a(r, g, f), floor=f)
            return j['kind'] == first['kind'] and (j['cents'] != 0 or first['cents'] == 0) and (j['cents'] > 0) == (first['cents'] > 0)
        cur = m45.small(par, told, keep)
        print('seed', seed, 'cut down; whole run:', first['kind'], first['cents'])
        m45.tell(par, cur)
        j = m45.judge(par, [x for _, _, x in cur], m45.make_a(r, g, f), floor=f)
        print(' ', name, j['kind'], j['cents'], 'marks (with, without):', j['marks'], 'balance', j['a'].ledger(0).posted_balance, 'first day apart', j['first'])
