"""Accounts that open during the year (version 18) on both joined models, beside what versions 8 to 17, 20 and 21 add.

python3 joined_openings.py [N [FIRST]]      N runs, a third each from joined_streams.py, joined_payouts.py and joined_rate.py, at versions 18, 20 and
                                            21, with every opening moved into the year: beside or on the account's cycle day, on the first
                                            or the last day, in a stretch without TICKs or not, at times twice, its message stating another
                                            day.  Both tables and outputs are equal after every record, a run goes on from its table, and
                                            VO1, VO2, VO5, VO6 and VO7, read from the records, hold at every TICK
python3 joined_openings.py below [N [FIRST]]  the same records at versions 17 and 18: where the premise of OPEN-015 holds, the tables after every
                                            TICK are equal but for the two days and the run tag; counted are those where it does not"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import joined_a
import joined_b
import joined_payouts
import joined_rate
import joined_streams
from joined_a import DAY_NS, date, seal

HOUR = 3_600 * 10**9
stamp = lambda r: int.from_bytes(r[8:16], 'little')
slot_of = lambda r: int.from_bytes(r[16:20], 'little')
is_open = lambda r: r[22] == 1 and r[20:22] == b'\1\0'
stamped = lambda r, t: seal(r[:8] + t.to_bytes(8, 'little') + r[16:])


def drawn(seed, R=0):
    """(parameters, records): the openings of a stream of another generator, moved"""
    rng, R = random.Random(31 * 10**9 + seed), R or (18, 18, 20, 21)[seed // 3 % 4]
    if seed % 3 == 0:                                       # its streams 6 to 8 of nine are of version 17, 20 and 21
        par, recs = joined_streams.make(next(s for s in range(9 * seed + {17: 6, 18: 6, 20: 7, 21: 8}[R], 10**9, 9) if s % 10))
    else:
        par, recs = (joined_payouts.drawn if seed % 3 == 1 else joined_rate.drawn)(seed, 17 if R == 18 else R)
    par = {**par, 'R': R}
    g, recs = joined_a.Model(**par), [bytes(r) for r in recs]
    opens = [r for r in recs if is_open(r)]
    recs, put, gaps = [r for r in recs if not is_open(r)], [], []
    for r in {slot_of(r): r for r in opens}.values():
        near = [d for d in range(g.START_DAY, g.START_DAY + g.DAYS // 2) if date(d).day == r[64]]
        d = rng.choice([*(rng.choice(near) + i for i in (0, 0, -1, 1) if near), g.START_DAY, g.START_DAY + rng.randrange(g.DAYS // 2), g.START_DAY + g.DAYS - 1][:6 + (rng.random() < .1)])
        t = min(g.END_NS - 1, max(g.START_NS, d * DAY_NS + rng.choice((0, 1, HOUR // 2, 23 * HOUR + HOUR // 2, DAY_NS - 1, rng.randrange(DAY_NS)))))
        says = t if rng.random() < .8 else max(g.OPEN_NS, min(g.END_NS - 1, t + rng.choice((-3, -1, 1)) * DAY_NS))
        put.append((t, stamped(r, says)))
        if rng.random() < .2:
            put.append((min(g.END_NS - 1, t + rng.choice((0, HOUR, 9 * DAY_NS))), stamped(r, t)))
        if rng.random() < .6:
            gaps.append((t - rng.choice((0, 30 * HOUR, 5 * DAY_NS, 33 * DAY_NS)), t + rng.choice((0, 30 * HOUR, 4 * DAY_NS, 20 * DAY_NS))))
    out, j, put = [], 0, sorted(put, key=lambda e: e[0])
    for r in recs:
        if r[22] == 0xFC:
            while j < len(put) and put[j][0] < stamp(r):
                out.append(put[j][1])
                j += 1
            if stamp(r) != g.END_NS and any(a < stamp(r) <= b for a, b in gaps):
                continue
        out.append(r)
    return par, out


class Days:
    """The stated day and the opening day of each account, from the records alone (OPEN-005, OPEN-027, OPEN-028)."""
    def __init__(self, g): self.g, self.stated, self.day, self.cycle, self.last, self.premise = g, {}, {}, {}, 0, True

    def tick(self, S):
        """-> whether the premise of OPEN-015 still holds"""
        g = self.g
        first = max(g.START_NS, self.last) // DAY_NS                  # the first day that this step closes
        closed = range(first, S // DAY_NS)
        for a, day in self.stated.items():
            if a not in self.day:
                day = self.day[a] = min(max(day, self.last // DAY_NS), (S - 1) // DAY_NS)
                self.premise &= not any(self.last // DAY_NS <= d < day for d in closed)
            self.premise &= not (self.day[a] in closed and date(self.day[a]).day == self.cycle[a])
        self.last = S
        return self.premise


def broken(m, days):
    g, bad, closed = days.g, [], (days.last // DAY_NS)
    for a in range(g.A):
        s, led, v = m.auth(a), m.ledger(a), days.day.get(a)
        if led.opening_day != (v - g.START_DAY + 2 if v else 0) or s.stated_day != (days.stated[a] - g.START_DAY + 2 if a in days.stated else 0):
            bad.append(('VO5' if s.stated_day else 'VO7', a))
        if (s.status == 1) != (s.stated_day > 0) or led.opening_day and not s.status:
            bad.append(('VO6', a))
        cuts = [d for d in range(v + 1, closed) if date(d).day == s.cycle_day] if v else []
        if led.cycles_closed != len(cuts) or [m.statement(a, c).closing_day for c in range(min(len(cuts), g.C))] != cuts[:g.C]:
            bad.append(('VO2', a))
    return bad


def one(seed, seen):
    par, recs = drawn(seed)
    a, b = joined_a.Model(**par), joined_b.Model(**par)
    days, stop = Days(a), random.Random(seed).randrange(len(recs))
    for n, r in enumerate(recs):
        a.push(r)
        b.push(r)
        at = seed, par['R'], n
        if bytes(a.t) != bytes(b.t) or a.egress[-2:] != b.egress[-2:] or len(a.egress) != len(b.egress) or len(a.dlq) != len(b.dlq):
            odd = [h for h in range(a.slot_count) if a.slot(h) != b.slot(h)]
            return *at, [(a.kind(h), h, [(f, getattr(a.at(h), f), getattr(joined_a.Slot(b.t, h, a.kind(h)), f)) for f in joined_a.F[a.kind(h)]
                                        if getattr(a.at(h), f) != getattr(joined_a.Slot(b.t, h, a.kind(h)), f)]) for h in odd[:3]]
        if is_open(r) and a.auth(slot_of(r) - 1).status and slot_of(r) - 1 not in days.stated:
            days.stated[slot_of(r) - 1], days.cycle[slot_of(r) - 1] = stamp(r) // DAY_NS, r[64]
            seen['found in the year' if stamp(r) >= a.START_NS else 'found before'] += 1
        if r[22] == 0xFC and a.slot(0) and a.at(0).last_settle_ns == stamp(r) != days.last:
            days.tick(stamp(r))
            if bad := broken(a, days):
                return *at, bad
        if n == stop and par['R'] < 21:
            for m in (0, 1):
                fresh = (joined_a, joined_b)[m].Model(**par)
                fresh.load(bytes((a, b)[m].t), 1)
                a, b = (fresh, b) if m == 0 else (a, fresh)
    seen['version %d' % par['R']] += 1
    for x in range(a.A):
        seen['statements'] += a.ledger(x).cycles_closed
        seen['opened on the cycle day'] += x in days.day and date(days.day[x]).day == days.cycle[x]
        seen['opening day is not the stated one'] += x in days.day and days.day[x] != days.stated[x]
    seen['a closed day before the opening in its step'] += not days.premise


def below(n=200, first=0):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        par, recs = drawn(seed, 18)
        new, old = joined_a.Model(**par), joined_a.Model(**{**par, 'R': 17})
        days, differs = Days(new), False
        for r in recs:
            new.push(r)
            old.push(r)
            if is_open(r) and new.auth(slot_of(r) - 1).status:
                days.stated.setdefault(slot_of(r) - 1, stamp(r) // DAY_NS)
                days.cycle.setdefault(slot_of(r) - 1, r[64])
            if r[22] == 0xFC and new.at(0).last_settle_ns == stamp(r) != days.last:
                days.tick(stamp(r))
                t = bytearray(new.t)
                for a in range(new.A):
                    t[64 * (1 + a) + 46:64 * (1 + a) + 48] = t[64 * (new.L0 + a) + 30:64 * (new.L0 + a) + 32] = bytes(2)
                differs |= bytes(t) != bytes(old.t)
                if differs and days.premise:
                    wrong.append((seed, stamp(r)))
                    break
        seen['premise holds' if days.premise else 'premise fails, differs' if differs else 'premise fails, equal'] += 1
    print('versions 17 and 18: %d runs, %d wrong' % (n, len(wrong)), *wrong[:4], dict(seen), sep='\n  ')
    return not wrong and seen['premise holds'] and seen['premise fails, differs']


def runs(n=200, first=0):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        got = one(seed, seen)
        if got:
            wrong.append(got)
    print('openings in the year: %d runs, %d wrong' % (n, len(wrong)), *wrong[:4], dict(seen), sep='\n  ')
    return not wrong


if __name__ == '__main__':
    rest = sys.argv[1:]
    sys.exit(not (below(*map(int, rest[1:])) if rest[:1] == ['below'] else runs(*map(int, rest))))
