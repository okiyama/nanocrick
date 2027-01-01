"""Seeded random record streams in which every version meets the others.  make(seed) -> (parameters, records); regular(seed) likewise.

make      two accounts, 25 to 65 days, versions 6 to 21 in turn: late issuers with advices (soon, days later, never, with another amount)
          and late answers; purchases cleared in parts and taken back before the advice, after it and after the end; refunds, named and
          not, before and after the charge; payments, and from version 15 on some that come back, late fees and a
          rate, over due days and cycle closes; every entry mode, tokens
          and virtual cards issued, ended and never issued, wrong values; request numbers left out up to and past the reach; request
          limits; hours to days without a TICK; repeated and overtaken records.  Every ninth stream is a year changed from 5 to 6.
regular   every purchase as a well-formed stream has it, at version 7 and higher: parts and reversals follow both legs of an approved
          request, keep within its amount and the term, and end with the final part; an advice comes once, with the amount.
The records are made by joined_cases.Records.  A record's place is by the time it comes, its stamp may be earlier."""
import random
from joined_cases import CARD, NEVER, Records, seal

HOUR = 3_600 * 10**9
DAY = 24 * HOUR
VERSIONS = 6, 7, 8, 9, 10, 12, 17, 20, 21
MODES = (1, 1), (2, 1), (6, 5), (3, 0), (4, 0), (4, 0), (5, 0), (6, 0), (6, 2)              # entry_mode, evidence


def parameters(rng, R):
    p = dict(R=R, A=2, START_DAY=21_184 + rng.randrange(400), DAYS=rng.randrange(25, 66), N=rng.choice((12, 24, 40)), I=rng.choice((1, 4)),
             RUN_TAG=1 + rng.randrange(9), LATE_FEE_FIRST=rng.choice((0, 3_000)), LATE_FEE_REPEAT=rng.choice((0, 4_100)), HOLD_DAYS=rng.choice((1, 2, 4, 7)),
             STANDIN_MAX_AMOUNT=rng.choice((15_000, 20_000, 60_000)), STANDIN_DAY_SUM=rng.choice((20_000, 50_000)), STANDIN_DAY_COUNT=rng.choice((1, 2, 3, 5)))
    if R >= 9:
        p['F'] = 4
    if R >= 17:
        s, c = p['STANDIN_DAY_SUM'], p['STANDIN_DAY_COUNT']
        for d in 2, 3, 4:
            s, c = s + rng.choice((0, 10_000)), c + rng.choice((0, 0, 2))
            p['STANDIN_DAY%d_SUM' % d], p['STANDIN_DAY%d_COUNT' % d] = s, c
    if R >= 20:
        for m in 'SWIPED', 'KEYED', 'ON_FILE', 'ONLINE':
            p['ENTRY_MAX_' + m] = rng.choice((0, 12_000, 20_000, 50_000))
        p['ENTRY_POINTS'] = rng.choice((0, 3, 8, 30))
    return p


def ticks(rng, k, lost):
    """The TICKs and a CHECKPOINT after each one at midnight; with `lost`, stretches without them."""
    g, out, at, epoch, quiet = k.g, [], k.g.START_NS, 0, 0
    while at <= g.END_NS:
        if at >= quiet:
            r = bytes(8) + at.to_bytes(8, 'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83)
            out.append((at, 0, seal(r)))
            if at % DAY == 0:
                epoch += 1
                out.append((at, 1, seal(epoch.to_bytes(8, 'little') + r[8:22] + b'\xFF' + r[23:])))
            if lost and rng.random() < .03:
                quiet = at + rng.choice((9 * HOUR, 30 * HOUR, rng.randrange(1, 7) * DAY))
        at += 6 * HOUR
    return out


def purchase(rng, k, a, n, t, put):
    """What the request n of account a at time t brings, well formed or not."""
    R, x = k.R, rng.choice((900, 4_000, 9_999, 10_000, 15_000, 24_000))
    late = rng.random() < .45
    cls = rng.choice((0, 0, 0, 1, 2, CARD, CARD)) if R >= 12 else 0
    shown = rng.choice(MODES)
    if cls and rng.random() < .7:
        shown = {1: (2, 1), 2: (5, 0), CARD: (4, 0)}[cls]
    legs = k.ask(a, n, x, shown, NEVER if late else 0, cls, rng.random() < .03, R >= 21 and rng.random() < .04)
    if rng.random() < .03:                                  # not routed
        legs = [seal(r[:78] + b'\x63\0' + r[80:]) for r in legs]
    put(t, legs[0])
    if rng.random() < .95:
        put(t + (rng.randrange(DAY) if rng.random() < .1 else rng.randrange(-HOUR, HOUR) if rng.random() < .2 else 0), legs[1])
    soon = lambda: t + rng.choice((rng.randrange(HOUR), rng.randrange(8 * HOUR), rng.randrange(3 * DAY), rng.randrange(9 * DAY)))
    if late and rng.random() < .8:
        put(soon(), k.advice(a, n, x if rng.random() < .9 else x + 1))
    if R >= 17 and late and rng.random() < .5:
        put(t + rng.randrange(7 * HOUR), k.late(a, n, x if rng.random() < .8 else rng.choice((x // 2, 2 * x))))
    if R >= 7:
        for part in range(rng.choice((0, 1, 1, 2, 3))):
            y = max(1, rng.choice((x, x // 2, x // 3, x // 5, x * 5 // 4)))
            put(soon() if rng.random() < .8 else t + rng.randrange(40 * DAY), k.clear(a, n, y, part, int(rng.random() < .55)))
        for _ in range(rng.choice((0, 0, 0, 1, 2))):
            put(soon(), k.reversal(a, n, rng.choice((x, x // 2, x // 4, x * 5 // 4))))
    elif rng.random() < .7:
        put(soon(), k.clear(a, n, rng.choice((x, x // 2, x * 5 // 4))))


def make(seed):
    rng = random.Random(17 * 10**9 + seed)
    R = VERSIONS[seed % 9] if seed % 10 else 6
    p = parameters(rng, R)
    if seed % 10 == 0:
        p.update(PRIOR_R=5, PRIOR_TAG=99, CHANGE_EPOCH=rng.randrange(1, p['DAYS']))
    k = Records(p)
    g, events, back = k.g, [], random.Random(seed)

    def put(t, r, stamp=None):
        if g.OPEN_NS <= t < g.END_NS:
            t0 = t if stamp is None else stamp
            r = seal(r[:8] + t0.to_bytes(8, 'little') + r[16:])
            events.append((t, 2 + rng.random(), r))
            if rng.random() < .03:                          # once more, later
                events.append((t + rng.randrange(3 * DAY), 2, r))
    for a in range(2):
        opens = g.OPEN_NS + 1 if rng.random() < .85 else g.START_NS + rng.randrange(6 * DAY)
        put(opens, k.open(a, rng.choice((20_000, 60_000, 300_000)), rng.randint(1, 28), rng.choice((0, 3_650, 2_499, 10_000)) if R >= 8 else 0))
        if rng.random() < .25:
            put(g.START_NS + rng.randrange(DAY), k.rec(6, 1 + a, rng.randrange(2, 9)))
        if R >= 12:
            for cls, kinds in (1, (1, 1, 3)), (2, (2, 2, 3)), (CARD, (4, 4, 5, 6, 7)):
                if rng.random() < .8:
                    kind = rng.choice(kinds)
                    at = g.OPEN_NS + 2 + rng.randrange(3 * DAY)
                    put(at, k.issue(a, cls, kind, rng.choice((0, 1, 9)), rng.choice((9_000, 30_000, 90_000)) if cls == CARD else 99_999_999,
                                    rng.choice((77, 77, 78)) if kind in (2, 6, 7) else 0))
                    if rng.random() < .25:
                        put(at + rng.randrange(-DAY, 20 * DAY), k.end(a, cls))
        t, n, asked = g.START_NS, 0, []
        while n < p['N'] and t < g.END_NS:
            t += rng.choice((rng.randrange(2 * HOUR), rng.randrange(2 * HOUR), rng.randrange(7 * DAY)))
            purchase(rng, k, a, n, t, put)
            asked.append((n, t))
            n += 1 if rng.random() < .93 else rng.choice((2, 3, 15, 16, 17, 18))
        for j in range(p.get('F', 0)):
            n, t = rng.choice(asked)
            r = k.refund(a, j, n, rng.choice((500, 3_000, 9_999, 15_000, 24_000)))
            if rng.random() < .15:
                r = r[:68] + bytes(4) + r[72:]
            put(t + rng.randrange(30 * DAY), r)
        for no in range(rng.randrange(7)):
            y = rng.choice((1, 2_500, 5_000, 20_000))
            paid = g.START_NS + rng.randrange(p['DAYS'] * DAY)
            put(paid, k.pay(a, no, y))
            if R >= 15 and back.random() < .4:              # it comes back, some before the payment itself and some with another amount
                put(paid + back.choice((-1, 1, 3, 20, 61)) * DAY, k.bounce(a, no, y if back.random() < .9 else y + 1, paid))
    return p, [e[2] for e in sorted(events + ticks(rng, k, seed % 3 != 0), key=lambda e: e[:2])]


def regular(seed):
    rng = random.Random(19 * 10**9 + seed)
    p = parameters(rng, VERSIONS[1:][seed % 8])
    p.update(N=40, HOLD_DAYS=rng.choice((4, 7)), ENTRY_POINTS=0) if p['R'] >= 20 else p.update(N=40, HOLD_DAYS=rng.choice((4, 7)))
    k = Records(p)
    g, events = k.g, []

    def put(t, r):
        if t < g.END_NS:
            events.append((t, 2 + len(events), seal(r[:8] + t.to_bytes(8, 'little') + r[16:])))
    for a in range(2):
        put(g.OPEN_NS + 1, k.open(a, 9_000_000, rng.randint(1, 28), rng.choice((0, 3_650, 2_499)) if p['R'] >= 8 else 0))
        day, n = 0, 0
        while n < 40 and day < p['DAYS'] - 1:
            t = g.START_NS + day * DAY + rng.randrange(HOUR)
            for _ in range(rng.choice((1, 2, 3, 4))):       # several of one day, so that the network's limits are met
                t += rng.randrange(1, 5 * HOUR)
                if n == 40:
                    break
                x, late = rng.choice((4_000, 9_999, 15_000)), rng.random() < .6
                for r in k.ask(a, n, x, ms=NEVER if late else 0):
                    put(t, r)
                told = t + rng.choice((1, rng.randrange(HOUR), rng.randrange(8 * HOUR), rng.randrange(3 * DAY)))
                if late:
                    put(told, k.advice(a, n, x))
                q, left, back, part = t, x, 0, 0
                for _ in range(rng.choice((0, 1, 1, 2, 3))):
                    q += rng.randrange(1, p['HOLD_DAYS'] * DAY // 4)
                    if left < 2:
                        break
                    if rng.random() < .3:
                        y = left if rng.random() < .3 else rng.randrange(1, left)
                        back, left = back + y, left - y
                        put(q, k.reversal(a, n, back))
                    else:
                        last = rng.random() < .5
                        y = left if rng.random() < .3 else rng.randrange(1, left)
                        put(q, k.clear(a, n, y, part, int(not last)))
                        part, left = part + 1, 0 if last else left - y
                n += 1
            day += rng.choice((1, 1, 1, 2, 5))
        for j in range(p.get('F', 0)):
            put(g.START_NS + rng.randrange(p['DAYS'] * DAY), k.refund(a, j, rng.randrange(max(n, 1)), rng.choice((500, 3_000, 15_000))))
        for no in range(rng.randrange(5)):
            put(g.START_NS + (no * 9 + rng.randrange(9)) * DAY, k.pay(a, no, rng.choice((2_500, 20_000))))
    return p, [e[2] for e in sorted(events + ticks(rng, k, False), key=lambda e: e[:2])]
