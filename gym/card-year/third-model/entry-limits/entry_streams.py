"""Seeded random record streams for rules version 20.  make(seed) -> (params, records); the same seed gives the same stream.

Of every five seeds three take the streams of version 12 (../tokens/tokens_streams.py: `numbered`, `busy`, `well_formed`), made anew
with the limits of version 20 in force.  The other two are `spent`: one or two accounts whose claimed requests lie around the ceilings
and use the points up, and whose virtual card is charged less, more, late, first or never, with legs that are missing, repeated,
overtaken or contradict each other, and some of whose numbers lie close to or beyond the reach of a request without a proof.
One in four of these is `stops` instead: cards with the greatest limit there is, charged below
the lowest value of the amount left, or given back what they never gave, and decisions that come a step after their own charge.
One seed in twenty is `rare`: shapes that random draws all but never meet.  Now and then a seed runs under a version below 20."""
import importlib.util
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, '..', 'tokens'), os.path.join(HERE, '..', 'front-of-path')]
import entry_a
from entry_a import (ADVICE, CARD, CHECKPOINT, CLEAR, CREDENTIAL, DAY_NS, DECIDE, END, ISSUE, LIMIT, MOST, NEVER, OPENACC, RECORD, TICK, carrying, seal, shown, u)

spec = importlib.util.spec_from_file_location('streams_under_the_limits', os.path.join(HERE, '..', 'tokens', 'tokens_streams.py'))
twelve = importlib.util.module_from_spec(spec)
spec.loader.exec_module(twelve)
H = twelve.H
LIMITS = {}                                                 # of the seed that is being made
twelve.Model = lambda **d: entry_a.Model(**{**d, **(LIMITS if d['R'] == 12 else {})})


def limits(g):
    ceilings = {k: g.choice((0, 100, 500, 1_000, 3_000, 20_000, v)) for k, v in
                (('ENTRY_MAX_SWIPED', 50_000), ('ENTRY_MAX_KEYED', 20_000), ('ENTRY_MAX_ON_FILE', 100_000), ('ENTRY_MAX_ONLINE', 50_000))}
    if g.random() < .4:
        ceilings = {}
    return dict(R=20, **ceilings, ENTRY_POINTS=g.choice((0, 1, 2, 4, 9, 30, 100, 255)))


def spent(seed):
    g = random.Random(51 * 10**9 + seed)
    points = g.choice((0, 3, 6, 15, 40, 100, 255))
    d = dict(A=g.choice((1, 2)), START_DAY=g.choice((21_184, 21_242)), DAYS=g.choice((31, 45)), N=60, I=g.choice((1, 4)), HOLD_DAYS=g.choice((1, 1, 2, 7)),
             R=20, RUN_TAG=1 + seed, ENTRY_POINTS=points, ENTRY_MAX_SWIPED=g.choice((0, 30_000, 50_000)), ENTRY_MAX_KEYED=20_000,
             ENTRY_MAX_ON_FILE=g.choice((0, 100_000)), ENTRY_MAX_ONLINE=50_000)
    far = random.Random(54 * 10**9 + seed)                  # the leaps have draws of their own
    m = entry_a.Model(**d)
    out, nxt, limit, held = [], [0] * m.A, {}, []
    t = m.OPEN_NS + H
    huge = g.random() < .15
    for acc in range(1, m.A + 1):
        if g.random() < .93:
            out.append(OPENACC(acc, g.choice((30_000, 1_000_000, 99_999_999)), g.choice((1, 2, 3, 15)), t))
        if g.random() < .15:
            out.append(LIMIT(acc, g.choice((3, 12)), t))
        if g.random() < .93:
            limit[acc] = MOST if huge else g.choice((100, 10_000, 10_000, 60_000))
            out.append(CREDENTIAL(acc, CARD, t, g.choice((4, 4, 4, 4, 6, 5)), g.choice((0, 5, 5)), 0, limit[acc], I=m.I))
    out = [entry_a.CREDENTIAL(u(r, 16, 4), CARD, u(r, 8, 8), 6, r[66], 77, u(r, 24, 8), I=m.I) if u(r, 20, 2) == 12 and r[65] == 6 else r for r in out]
    for r in out:
        m.push(r)
    t = m.START_NS
    step = g.choice((1, 6, 24, 24))
    calm = g.random() < .3                                  # legs that agree, in order
    for _ in range(g.randint(6, 26)):
        todo = []
        for _ in range(g.choice((0, 1, 2, 4, 8, 20) if step > 1 else (0, 1, 2))):
            acc = g.randint(1, m.A)
            n = nxt[acc - 1]
            if n >= m.N:
                continue
            nxt[acc - 1] += 1 if g.random() < .93 else g.choice((2, 3))
            if far.random() < .05:                          # a stranger's number, or some of the cardholder's own were lost
                k = n + far.choice((1, 14, 15, 16, 17, 30))
                if k < m.N:
                    if far.random() < .4:
                        nxt[acc - 1] = k + 1
                    n = k
            app = m.P0 + (acc - 1) * m.N + n
            mode, online = g.choice(((1, 0), (3, 0), (4, 0), (4, 0), (5, 0), (5, 0), (5, 0), (6, 0), (6, 1), (6, 2)))
            card = mode > 3 and g.random() < .6 or g.random() < .04
            x = g.choice((1, 100, 4_000, 9_999, 10_000, 10_001, 19_999, 20_000, 20_001, 29_999, 30_001, 49_999, 50_000, 50_001, 99_999, 100_000, 100_001))
            if card and acc in limit:
                x = g.choice((x, limit[acc], limit[acc], max(1, limit[acc] // 2), max(1, limit[acc] // 3)))
            late = g.random() < .08
            args = dict(answer_ms=NEVER if late else 0, issuer=1 + (acc - 1) % m.I if g.random() < .97 else 9, merchant=77 if g.random() < .9 else 78)

            def leg(make, x, card, mode=mode, online=online):
                r = make(acc, app, x, t, **args)
                r = carrying(r, CARD, m.I) if card else r
                return shown(r, mode, online, 'good' if entry_a.natural(mode, online) else None)
            one, two = leg(DECIDE, x, card), leg(RECORD, x, card)
            if g.random() < .03:                            # a value where none belongs, or none where one does
                one, two = (seal(r[:85] + bytes([r[85] ^ 1]) + bytes(2) + (b'\7' * 8 if not r[85] & 1 else bytes(8)) + r[96:]) for r in (one, two))
            if not calm and g.random() < .1:
                k = g.randrange(4)
                two = leg(RECORD, g.choice((1, 9_000, 100, MOST)), card) if k == 0 else leg(RECORD, x, not card) if k == 1 else leg(RECORD, x, card, 5, 0) if k == 2 else None
            charge = None
            if g.random() < .7:
                charge = CLEAR(acc, app, g.choice((x, x, max(1, x // 2), max(1, x // 4), x + 1_500, MOST if huge else x)), t, issuer=args['issuer'])
            legs = [one] + [two] * (two is not None) + [ADVICE(acc, app, x, t, issuer=args['issuer'])] * late
            if not calm and g.random() < .15:
                g.shuffle(legs)
            when = [0, 0 if calm or g.random() < .8 else g.choice((1, 2)), 0]
            for r, w in zip(legs, when):
                todo.append((w, r))
            if charge:
                w = g.choice((0, 0, 1, 2, 3 if step > 6 else 30))
                todo.append((w, charge) if calm or g.random() < .9 else (-1, charge))
            if g.random() < .06:
                todo.append((g.choice((0, 1)), g.choice(legs)))
        ripe = [(r, False) for w, r in sorted(todo, key=lambda v: v[0]) if w <= 0]
        late = [(r, True) for w, r in held if w <= 1]
        held = [(w - 1, r) for w, r in held if w > 1] + [(w, r) for w, r in todo if w > 0]
        g.shuffle(late)
        for r, again in ripe + late:
            if again:
                r = seal(r[:8] + t.to_bytes(8, 'little') + r[16:])
            if u(r, 20, 2) == 4 and len(m.egress) and u(r, 16, 4) not in {u(e, 68, 4) for e in m.egress} and g.random() < .85:
                continue                                    # most charges are for something that was approved
            out.append(r)
            m.push(r)
        if g.random() < .05:
            out.append(CREDENTIAL(g.randint(1, m.A), CARD, t, I=m.I))
        if g.random() < .15:
            out.append(CHECKPOINT(len(out) + 1, t))
        t += step * H
        if t >= m.END_NS:
            break
        if g.random() < .95:
            out.append(TICK(t))
            m.push(out[-1])
        out.append(CHECKPOINT(len(out) + 1, t))
    out.append(END())
    return d, out


def stops(seed):
    """Account 1 is charged many times the limit of its card, account 2 has legs that contradict each other; both go on after that.
    On some days the last request of account 2 has its record leg and its charge in one step and its decision in the next."""
    g = random.Random(53 * 10**9 + seed)
    d = dict(A=2, START_DAY=21_184, DAYS=31, N=60, I=g.choice((1, 4)), HOLD_DAYS=g.choice((1, 2)), R=20, RUN_TAG=1 + seed, ENTRY_POINTS=0,
             ENTRY_MAX_SWIPED=0, ENTRY_MAX_KEYED=0, ENTRY_MAX_ON_FILE=0, ENTRY_MAX_ONLINE=0)
    m = entry_a.Model(**d)
    t = m.OPEN_NS + H
    out = [r for acc in (1, 2) for r in (OPENACC(acc, MOST, 15, t), CREDENTIAL(acc, CARD, t, 4, 0, 0, MOST, I=m.I))]
    nxt, owed = [0, 0], None
    t = m.START_NS

    def leg(make, acc, n, x):
        r = make(acc, m.P0 + (acc - 1) * m.N + n, x, t, merchant=77, issuer=1 + (acc - 1) % m.I)
        return shown(carrying(r, CARD, m.I), 6, 0, None)
    for day in range(12):
        if owed:
            out.append(leg(DECIDE, 2, *owed))
            owed = None
        for acc in (1, 2):
            for _ in range(g.randint(4, 9) if acc == 1 and day < 6 else g.randint(0, 2)):
                n, x = nxt[acc - 1], g.choice((MOST, MOST, MOST - 1, 50_000_000, 100))
                if n == m.N:
                    break
                nxt[acc - 1] += 1
                out += [leg(DECIDE, acc, n, x), leg(RECORD, acc, n, x if acc == 1 else g.choice((x, MOST)))]
                if g.random() < (.9 if acc == 1 else .2):
                    out.append(CLEAR(acc, m.P0 + (acc - 1) * m.N + n, g.choice((x, MOST)), t, issuer=1 + (acc - 1) % m.I))
        if g.random() < .4 and nxt[1] < m.N:
            owed = nxt[1], g.choice((100, 4_000))
            nxt[1] += 1
            out += [leg(RECORD, 2, *owed), CLEAR(2, m.P0 + m.N + owed[0], owed[1], t, issuer=1 + 1 % m.I)]
        t += 24 * H
        out += [CHECKPOINT(len(out) + 1, t), TICK(t), CHECKPOINT(len(out) + 3, t)]
    return d, out + [END()]


def rare(seed):
    """One account of each kind, each with its own shape over and over: numbers out of reach on an account with a request limit; a card at
    the highest value whose hold and whose charge end in one step; approvals by the network with a mark and a charge of another amount."""
    g = random.Random(55 * 10**9 + seed)
    d = dict(A=3, START_DAY=21_184, DAYS=31, N=200, I=1, HOLD_DAYS=g.choice((1, 2)), R=20, RUN_TAG=1 + seed, ENTRY_POINTS=g.choice((0, 100, 255)))
    m = entry_a.Model(**d)
    t = m.OPEN_NS + H
    out = [OPENACC(a, MOST, 15, t) for a in (1, 2, 3)] + [LIMIT(1, 40, t)] + [CREDENTIAL(a, CARD, t, 4, 0, 0, x, I=1) for a, x in ((2, MOST), (3, 1_000_000))]
    t, nxt = m.START_NS, [0, 0, 0]

    def leg(make, a, n, x, card=True, **k):
        r = make(a, m.P0 + (a - 1) * m.N + n, x, t, merchant=77, issuer=1, **k)
        return shown(carrying(r, CARD, 1) if card else r, 6, 0, None)
    for day in range(10):
        for _ in range(g.randint(1, 3)):
            n, far = nxt[0], g.choice((0, 0, 15, 16, 17, 40))
            out += [leg(f, 1, n + far, 100, False) for f in (DECIDE, RECORD)]
            nxt[0] += 1 + (far == 15) * far
        n, x = nxt[1], g.randint(2_000, 9_000)
        out += [leg(DECIDE, 2, n, 1), leg(RECORD, 2, n, x)]
        asked, k = nxt[2], g.randint(2_000, 9_000)
        out += [leg(DECIDE, 3, asked, k, False, answer_ms=NEVER), leg(RECORD, 3, asked, k, answer_ms=NEVER), ADVICE(3, m.P0 + 2 * m.N + asked, k, t, issuer=1)]
        t += H
        out += [CHECKPOINT(len(out) + 1, t), TICK(t), CHECKPOINT(len(out) + 3, t)]
        out += [leg(DECIDE, 2, n + 1, 100), CLEAR(2, m.P0 + m.N + n, x + g.randint(1_000, 5_000), t, issuer=1),
                CLEAR(3, m.P0 + 2 * m.N + asked, k + g.choice((-1_000, 1_000)), t, issuer=1)]
        nxt[1:] = n + 2, asked + 1
        t += 23 * H
        out += [CHECKPOINT(len(out) + 1, t), TICK(t), CHECKPOINT(len(out) + 3, t)]
    return d, out + [END()]


def make(seed):
    if seed % 20 == 17:
        return rare(seed)
    if seed % 20 == 14:
        return stops(seed)
    if seed % 5 in (2, 4):
        return spent(seed)
    g = random.Random(52 * 10**9 + seed)
    LIMITS.clear()
    LIMITS.update(limits(g))
    d, recs = {0: twelve.numbered, 1: twelve.busy, 3: twelve.well_formed}[seed % 5](seed)
    return {**d, **(LIMITS if d['R'] == 12 and seed % 40 != 10 else {})}, recs


def regular(seed):
    return seed % 5 == 3
