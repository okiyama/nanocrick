"""B-123: an offer, purchases and refunds, and few TICKs, so that one step often closes two or three cycles.  JOINED=<folder> python3 b123.py N FIRST
Models A and B after every TICK, at versions 16 to 21 in turn."""
import collections, os, random, sys
sys.path.insert(0, os.environ['JOINED'])
import joined_a, joined_b, joined_cases as jc
from joined_a import seal
DAY = 24 * jc.HOUR


def drawn(seed):
    r = random.Random(113 * 10**9 + seed)
    R = (16, 17, 18, 20, 21)[seed % 5] if os.environ.get('BEFORE19') else 16 + seed % 6
    par = dict(R=R, A=1, START_DAY=21_184 + r.randrange(30), DAYS=r.choice((95, 130, 190)), N=8, I=4, F=6, D=0, OFFERS=1, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0)
    if R >= 20: par.update(jc.ENTRY_OFF)
    k = jc.Records(par); g = k.g; out = []
    put = lambda t, x: out.append((t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:])))
    put(g.START_NS - jc.HOUR, k.open(0, 500_000, r.choice((1, 15, 28)), r.choice((2_400, 3_650))))
    put(g.START_NS - jc.HOUR // 2, k.offer(0, *r.choice(((1, 0), (1, 730), (2, 0))), 1, r.choice((1, 2)), 6))
    f = 0
    for n in range(r.randint(1, 5)):
        t = g.START_NS + r.randrange(0, par['DAYS'] - 10) * DAY + 11 * jc.HOUR
        x = 1_000 * r.choice((4, 20, 50))
        for y in k.buy(0, n, x): put(t, y); t += 10**9
        if r.random() < .75:
            z = r.choice((x, x, x // 2)); b = t + r.choice((0, 1, 1, 2, 9, 35)) * DAY + jc.HOUR
            put(b, k.refund(0, f, n, z))
            if r.random() < .25: put(b + DAY // 2, k.take_back(0, f, z, 2))
            f += 1
    for n in range(r.randint(0, 3)):
        put(g.START_NS + r.randrange(20, par['DAYS'] - 2) * DAY + 9 * jc.HOUR, k.pay(0, n, 1_000 * r.choice((3, 20, 40))))
    day = 0
    while day < par['DAYS']:
        day = min(par['DAYS'], day + r.choice((1, 1, 2, 30, 33, 62, 64)))
        t = g.START_NS + day * DAY + r.choice((0, 0, 12 * jc.HOUR)) * (day < par['DAYS'])
        out.append((t, seal(bytes(8) + t.to_bytes(8, 'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83))))
    out.sort(key=lambda z: z[0])
    return par, [x for _, x in out]


if __name__ == '__main__':
    n, first = map(int, sys.argv[1:3]); seen, wrong = collections.Counter(), []
    for s in range(first, first + n):
        par, recs = drawn(s); a, b = joined_a.Model(**par), joined_b.Model(**par)
        for i, r in enumerate(recs):
            c = a.ledger(0).cycles_closed
            a.push(r); b.push(r)
            seen['steps that close two cycles or more'] += a.ledger(0).cycles_closed > c + 1
            if a.t != b.t:
                wrong.append((s, par['R'], i, a.ledger(0).interest_sum, joined_a.Slot(b.t, a.L0, 'LEDGER').interest_sum)); break
        seen['offers run'] += a.offer(0).state in (1, 2)
        seen['dead letters'] += len(a.dlq)
        seen['refunds credited'] += sum(a.at(h).state > 0 for h in range(a.Q0, a.D0))
    print('b123: runs', n, 'from', first, 'differ', len(wrong), wrong[:8], dict(seen))
