"""Trial: the rulings 15-2 and 15-1 in joined model A, against the same stream without the payments that came back."""
import sys, random, collections
J = '/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined'
sys.path.insert(0, J)
import joined_a as ja, joined_cases as cases, joined_payouts as jp
from joined_a import DAY_NS
dr = ja.disputes_refunds
DISPUTED, WITHDRAWN, RETURNED, FROM_START, NOT_IN_FULL = ja.DISPUTED, ja.WITHDRAWN, ja.RETURNED, ja.FROM_START, ja.NOT_IN_FULL
NOT_CREDITED = ja.NOT_CREDITED


import joined_b as jb
M = jb.Model


def drawn(seed, fee):
    r = random.Random(seed)
    par = dict(R=15, A=1, START_DAY=21_184, DAYS=130, N=8, I=4, F=0, D=8, LATE_FEE_FIRST=fee and 3_000, LATE_FEE_REPEAT=fee and 4_100, PAYOUT_DAYS=0, PAYOUT_CYCLES=0)
    k, rows = cases.Records(par), []
    g = k.g
    add = lambda d, x: rows.append((g.START_NS + (d - 1) * DAY_NS + 11 * 3600 * 10**9 + len(rows), x))
    add(0, k.open(0, 99_999_999, 1, r.choice((2_400, 3_650, 7_300))))
    shown = lambda d: sum(d > c for c in (1, 32, 61, 92))    # cycle day 1: closes on 1 Jan, 1 Feb, 1 Mar, 1 Apr
    bounced, n, claims = [], 0, 0
    for _ in range(r.randint(1, 3)):
        x, d = r.choice((20, 50, 100)) * 1_000, r.choice((2, 5, 20, 28, 34, 40))
        for q in k.ask(0, n, x): add(d, q)
        add(d, k.clear(0, n, x, 0, 0))
        if r.random() < .6 or n == 0:
            q = d + r.randint(1, 30)
            add(q, k.claim(0, claims, n, r.choice((x, x // 2)), d, shown(d), 0))
            if r.random() < .8:
                add(q + r.randint(1, 50), k.verdict(0, claims, r.choice((x, x // 2)), r.choice((1, 1, 2, 3))))
            claims += 1
        n += 1
    for p in range(r.randint(1, 3)):
        d, x = r.randint(3, 80), r.choice((2_500, 10_000, 50_000, 100_000))
        add(d, k.pay(0, p, x))
        if p == 0 or r.random() < .4:
            at, back = rows[-1][0], d + r.choice((1, 5, 20, 40, 59))
            add(back, k.bounce(0, p, x, at))
            bounced.append((len(rows) - 2, rows[-1][0]))
    return par, rows, bounced, g


def events(rows, g, skip=()):
    from joined_payouts import tick, seal
    xs = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:])) for i, (t, x) in enumerate(rows) if i not in skip and g.OPEN_NS <= t < g.END_NS]
    return sorted(xs + [(g.START_NS + i * DAY_NS, tick(g.START_NS + i * DAY_NS)) for i in range(g.DAYS + 1)], key=lambda e: e[0])


def one(seed, fee=0, show=False):
    par, rows, bounced, g = drawn(seed, fee)
    m = M(**par)
    seen = []
    for t, x in events(rows, g):
        m.push(x)
        if x[22] == 0xFC:
            led = m.ledger(0)
            seen.append((t, led.posted_balance, led.interest_sum, led.grace, led.cycles_closed))
    if m.dlq: return 'dead', m.dlq[:1]
    came = sorted(y.returned_day for _, y in m.places(0) if y.state == RETURNED)
    if not came: return 'no return', None
    last = (came[-1] - 21_184) * DAY_NS + g.START_NS
    w = M(**par)                                            # without the payments that came back, compared after the last return
    bounced = [(i, t) for i, t in bounced if t < g.END_NS]
    gone = {i for i, t in bounced} | {i + 1 for i, t in bounced}
    for (t, x) in events(rows, g, gone):
        w.push(x)
        if x[22] == 0xFC:
            i = next(k for k, s in enumerate(seen) if s[0] == t)
            led = w.ledger(0)
            now = led.posted_balance, led.interest_sum, led.grace, led.cycles_closed
            if show and t > last and i % 5 == 0: print((t - g.START_NS) // DAY_NS, seen[i][1:], now)
            if t > last and seen[i][1:] != now:
                fees = [[z.book(0).fee(c) for c in range(z.ledger(0).cycles_closed)] for z in (m, w)] if t == g.START_NS + g.DAYS * DAY_NS else 0
                if fee and not fees: continue
                if fee and any(y.fee_charged for _, y in m.places(0)): return 'fee with the return', None
                if fee and fees[0] != fees[1]: return 'other fees', None
                return 'wrong', ('day %d' % ((t - g.START_NS) // DAY_NS), seen[i][1:], now, 'returned on', [c - 21_183 for c in came],
                                 'decided on', [d.credited_on + 1 for d in m.disputes(0) if d.credited])
    if any(a.fee_credited != b.fee_credited for a, b in zip(m.disputes(0), w.disputes(0))): return 'another fee given back', [[d.fee_credited for d in z.disputes(0)] for z in (m, w)]
    return ('right, disputed' if m.disputed(0) else 'right'), None


if __name__ == '__main__':
    if sys.argv[1] == 'show':
        s = int(sys.argv[2]); par, rows, bounced, g = drawn(s, int((sys.argv + [0] * 4)[3]))
        for t, x in sorted(rows, key=lambda e: e[0]): print((t - g.START_NS) // DAY_NS + 1, x[20], [int.from_bytes(x[i:i+4], 'little') for i in (24, 28, 32, 36, 40)])
        print(one(s, int((sys.argv + [0] * 4)[3]))); sys.exit()
    n, fee = int(sys.argv[1]), int(sys.argv[2])
    c, first = collections.Counter(), []
    for s in range(n):
        try: k, x = one(s, fee)
        except Exception as e: k, x = type(e).__name__ + str(e)[:60], None
        c[k] += 1
        if k in ('wrong', 'another fee given back') and len(first) < 6: first.append((s, x))
    print(dict(c)); print(*first, sep='\n')
