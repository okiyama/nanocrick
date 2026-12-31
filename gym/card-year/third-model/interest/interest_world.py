"""The world generator of world-design.md at rules version 8 (its section 16) in Python, with model A in place of the oracle, to
choose and check the values of the named set `interest` before any code is written.

    python3 -B interest_world.py          version 8 at a rate of 0 without lapses beside version 7 (the set `parts`); the interest
                                          floor of `interest`; property W25 on its stream
    python3 -B interest_world.py attacks  the mutation kinds 80 to 83 on it
    python3 -B interest_world.py years    how dear each rate band is: what an account that never pays owes after a year

It writes ingress bytes only, no manifest. What versions 1 to 7 bring is taken from ../approval-parts/parts_world.py, in which two
places are changed: the opening gets a rate, and an account that pays in full can lapse."""
import collections
import hashlib
import os
import sys
import interest_a as ia
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_world
from limit_world import DAY, Draw as D, day
from parts_a import seal, u

RATES = dict(rate_bands=((1, 0, 0), (4, 1_200, 1_999), (3, 2_000, 2_499), (2, 2_500, 3_000)), lapse=100, cent=20)
parts8 = {**parts_world.parts, **RATES, 'R': 8, 'rate_bands': ((1, 0, 0),), 'lapse': 0, 'cent': 0}
bearing = {**parts_world.w.limits, **parts_world.PARTS, **RATES, **dict(
    R=8, end=day('2029-02-28'), N=512, part_split=300, parts_max=4, open=200, reversal=50, limit_permille=200, limit_range=(8, 20),
    rate_bands=((1, 0, 0), (2, 1_200, 1_999), (2, 2_000, 2_499), (2, 2_500, 3_000)), lapse=250, cent=100,
    payers=(('full', 6), ('minimum', 2), ('part', 2), ('short', 1), ('late', 2), ('stop', 2), ('over', 1)))}


def rate(p, a):
    r = D(p['seed'], 19, a)
    _, lo, hi = p['rate_bands'][r.weighted([b[0] for b in p['rate_bands']])]
    return lo + r.below(hi - lo + 1)


def answer(p, a, closing, balance, minimum):
    """What an account that pays in full pays for the statement."""
    v = D(p['seed'], 20, a, closing).below(1000)
    return minimum if v < p['lapse'] else balance - 1 if v < p['lapse'] + p['cent'] else balance


def changed():
    src = open(parts_world.__file__, encoding='utf-8').read().split("if __name__ == '__main__':")[0]
    for old, new in (
            ("push(OPENACC(1 + a, limit, cycle[a], ", "push(OPENRATE(1 + a, limit, cycle[a], rate(p, a) if p['R'] >= 8 else 0, "),
            ("        if x <= 0:\n", "        if p['R'] >= 8 and how == 'full':\n            x = answer(p, a, closing, b, mi)\n        if x <= 0:\n"),
            ("    m = Model(A=A, START_DAY=p['start']", "    Model = Eight if p['R'] >= 8 else Seven\n    m = Model(A=A, START_DAY=p['start']")):
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    mod = type(sys)('world8')
    mod.__file__ = parts_world.__file__
    mod.__dict__.update(rate=rate, answer=answer, OPENRATE=ia.OPENRATE, Eight=ia.Model)
    exec(compile(src.replace("import limit_world as w\n", "import limit_world as w\nfrom parts_a import Model as Seven\n"), 'world8', 'exec'), mod.__dict__)
    return mod.generate


generate = changed()


def owed(p, recs):
    """Openings whose rate is in no band of the parameters: property W25."""
    return [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 1
            and not any(lo <= u(r, 66, 2) <= hi for _, lo, hi in p['rate_bands'])]


def floor(p):
    recs, par, count = generate(p)
    out, found = dict(count, records=len(recs), W25=len(owed(p, recs))), collections.Counter()
    m, free = ia.Model(**par), ia.Model(**par)
    posted, moved = {}, collections.defaultdict(set)
    feb = day('2028-02-29')
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            n = len(m.egress), len(free.egress)
        old = bytearray(r)
        if kind == 1:
            old[66:68] = b'\0\0'
        if r[22] == 0xFC:
            was = [(m.ledger(a).cycles_closed, m.ledger(a).grace) for a in range(m.A)]
        m.push(r)
        free.push(seal(old))
        if kind == 2 and len(m.egress) == n[0] and len(free.egress) > n[1]:
            found['12 declined, approved with every rate at 0'] += 1
        if r[22] == 0xFC:
            for a in range(m.A):
                led = m.ledger(a)
                found['11 a credit balance in a charged cycle'] += led.grace > 0 and led.posted_balance < 0
                for k in range(m.auth(a).window_next):
                    q = m.approval(a, k)
                    if q.posted != posted.get((a, k), 0):
                        if posted.get((a, k), 0) and was[a][1]:
                            found['7 a further part posted in a charged cycle'] += 1
                        posted[a, k] = q.posted
                        moved[a, k].add(was[a][0])
    for a in range(m.A):
        st = [m.statement(a, c) for c in range(m.ledger(a).cycles_closed)]
        rt, lost = m.auth(a).rate, [bool(s.flags & 2) for s in st]
        for c, s in enumerate(st):
            i = ia.interest(s.interest_sum, rt)
            before = lost[c - 1] if c else False
            found['1 a free cycle with purchases'] += not lost[c] and not before and s.purchases > 0
            found['2 grace lost after a part payment'] += lost[c] and not before and 0 < s.payments < st[c - 1].new_balance
            found['3 grace lost by one cent'] += lost[c] and s.payments == st[c - 1].new_balance - 1
            found['4 grace regained, and the next cycle free'] += before and not lost[c] and c + 1 < len(st) and not lost[c + 1]
            found['5 a charged cycle with 29 February'] += before and st[c - 1].closing_day < feb <= s.closing_day
            found['6 interest and a late fee on one statement'] += i > 0 and s.late_fee > 0
            found['8 a minimum above 2,500 through interest'] += i > 0 and s.minimum_due > 2_500 >= s.new_balance // 100 + s.late_fee
            found['9 a charged sum at a rate of 0'] += rt == 0 and s.interest_sum > 0
            found['10 interest on statements of two years'] += i > 0 and c > 0 and st[c - 1].closing_day < day('2029-01-01') <= s.closing_day \
                and ia.interest(st[c - 1].interest_sum, rt) > 0
            found['statements'] += 1
            found['statements with interest'] += i > 0
    return out, found


def put(r, *edits):
    r = bytearray(r)
    for off, n, v in edits:
        r[off:off + n] = v.to_bytes(n, 'little')
    return seal(r)


def attacks(p):
    """The kinds 80 to 83 of world-design.md section 16.5, each over the openings of the first eight accounts."""
    recs, par, _ = generate(p)

    def played(recs):
        m, t = ia.Model(**par), []
        for r in recs:
            m.push(r)
            t += [m.table()] if r[22] == 0xFF else []
        return m, t
    m0, t0 = played(recs)
    first = next(i for i, r in enumerate(recs) if r[22] == 0xFC)
    for kind, edit in ((80, 'rate_out_of_range'), (81, 'opening_byte_nonzero'), (82, 'opening_repeated_other_rate'), (83, 'opening_with_rate_zero')):
        seen = collections.Counter()
        for i in range(8):
            v = u(recs[i], 66, 2)
            new = put(recs[i], *{80: [(66, 2, (10_001, 32_768, 65_535)[i % 3])], 81: [((65, 68, 127)[i % 3], 1, 1)], 82: [(66, 2, 10_000 - v)], 83: [(66, 2, 0)]}[kind])
            if kind == 83 and v == 0:
                continue
            out = recs[:i] + [new] + recs[i + 1:] if kind != 82 else recs[:first + 1] + [new] + recs[first + 1:]
            m, t = played(out)
            seen['targets'] += 1
            seen['every table as the base'] += t == t0
            seen['openings dead-lettered'] += any(u(d, 20, 2) == 1 for d in m.dlq)
            seen['W25 broken'] += bool(owed(p, out))
        print('kind', kind, edit, dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(bearing))
    if sys.argv[1:] == ['years']:
        for r in (0, 1_200, 1_999, 2_499, 3_000):
            b = 100_000
            for _ in range(12):
                b += ia.interest(b * 30, r)
            print(r, 'hundredths of a percent: 1,000.00 for twelve cycles of 30 days becomes', b)
        sys.exit()
    a, b = generate(parts8)[0], parts_world.generate(parts_world.parts)[0]
    print('parts at version 8 with rates of 0 as at version 7:', a == b, len(a), 'records')
    out, found = floor(bearing)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(bearing)[0])).hexdigest())
