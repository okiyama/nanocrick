"""Wrong banks beside refunds that are taken back while a dispute of the same purchase is won, so that something stays (question 3).
JOINED=<folder joined> python3 stays.py N FIRST.   Judged as joined_acquirers.one does: equal tables after every record, VQ1 to VQ9 at every TICK."""
import collections, os, random, sys
sys.path.insert(0, os.environ['JOINED'])
import joined_acquirers as ja, joined_streams as js, joined_cases as jc
from joined_a import seal
HOUR = 3_600 * 10**9; DAY = 24 * HOUR


class Named(jc.Records):
    m = 77
    def body(self, a, n):                                   # the merchant is set before the evidence value is made
        b = super().body(a, n)
        return b[:8] + self.m.to_bytes(4, 'little') + b[12:]


def drawn(seed, R=0):
    r = random.Random(97 * 10**9 + seed)
    Q = r.choice((1, 2, 3, 3, 5))
    par = dict(R=R or 19 + seed % 3, Q=Q, A=2, START_DAY=21_184, DAYS=20, N=8, I=r.choice((1, 2, 4)), F=4, D=4, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0)
    if par['R'] >= 20: par.update(jc.ENTRY_OFF)
    k = Named(par); g = k.g
    out = js.ticks(r, k, r.random() < .3)
    at = lambda day, h: g.START_NS + (day - 1) * DAY + int(h * HOUR) + r.randrange(60) * 10**9
    def put(day, h, rec, wrong=.35):
        for x in rec if isinstance(rec, list) else [rec]:
            t = at(day, h)
            m = int.from_bytes(x[72:76], 'little')
            kind = int.from_bytes(x[20:22], 'little')
            def name(y, bank): return y[:100] + bank.to_bytes(2, 'little') + y[102:]
            bad = name(x, r.choice((0, Q + 1, 1 + (m + 1) % Q, 65_535)))
            copies = [x]
            if kind in (4, 11) and r.random() < wrong:
                copies = r.choice(([bad], [bad, x], [x, bad])) if kind == 11 else [bad, x]
            for i, y in enumerate(copies):
                out.append((t + i * 10**9, 2, seal(y[:8] + (t + i * 10**9).to_bytes(8, 'little') + y[16:])))
    def other(make, m):
        k.m = m
        return make()
    for a in range(2):
        out.append((g.START_NS - HOUR, -1, seal((lambda o: o[:8] + (g.START_NS - HOUR).to_bytes(8, 'little') + o[16:])(k.open(a, r.choice((500_000, 99_999_999)), 25)))))
        f = d = 0
        for n in range(r.randint(1, 3)):
            m, x, day = r.randrange(0, 90), 1_000 * r.choice((10, 20, 60)), r.randint(1, 4)
            legs = other(lambda: k.ask(a, n, x), m)
            if r.random() < .12: legs = legs[:1]            # its record never comes
            put(day, 9, legs); put(day, 10, other(lambda: k.clear(a, n, x), m))
            events = []
            part = r.choice((x, x, x // 2, x * 3 // 4))
            c = day + r.randint(1, 3)
            put(c, r.choice((7, 13)), k.claim(a, d, n, part, day, 0))
            back = c + r.randint(0, 3)
            size = r.choice((x, x, x // 2))
            put(back, 8, other(lambda: k.refund(a, f, n, size), r.choice((m, m, m + 1))))
            won = back + r.choice((-1, 0, 0, 0, 1))
            if won >= c: put(won, 14, k.verdict(a, d, r.choice((part, part, part // 2))))
            if r.random() < .85: put(back + r.choice((0, 1)), 20, k.take_back(a, f, size, r.choice((1, 2, 3))))
            if r.random() < .3 and f < 3:
                put(back + 1, 9, k.refund(a, f + 2, n, x // 4))
            f += 1; d += 1
    out.sort(key=lambda z: (z[0], z[1]))
    return par, [z[2] for z in out]


if __name__ == '__main__':
    if sys.argv[1] == 'count':                               # model A alone: what stays of refunds through the wrong bank, and the first seeds
        import joined_a
        n, first, runs, cents, seeds = *map(int, sys.argv[2:4]), 0, 0, []
        for s in range(first, first + n):
            par, recs = drawn(s); m = joined_a.Model(**par)
            for x in recs: m.push(x)
            got = [(m.at(h).refund_amount, m.at(h).debit, m.at(h).stays) for h in range(m.Q0, m.D0) if m.at(h).state == 2 and m.at(h).wrong_bank and m.at(h).stays]
            runs += bool(got); cents += sum(abs(z[2]) for z in got)
            if got and len(seeds) < 5: seeds.append((s, par['R'], got))
        print('taken back, marked and something stays:', runs, 'of', n, 'runs,', cents, 'cents', *seeds, sep='\n  '); sys.exit()
    n, first = map(int, sys.argv[1:3])
    ja.drawn = drawn
    seen, wrong = collections.Counter(), []
    both = collections.Counter()
    for s in range(first, first + n):
        got = ja.one(s, seen)
        if got: wrong.append(got)
    print('stays: runs', n, 'from', first, 'wrong', len(wrong), *wrong[:4], dict(sorted(seen.items())), sep='\n  ')
