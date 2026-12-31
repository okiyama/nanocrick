"""Seeded random record streams for rules version 14.  make(seed) -> (params, records), regular(seed) -> (params, records)

make, by the last digit of the seed:
0     a version below 14, where the kinds 14 and 15 are unknown, with requests and take-backs in the stream;
1     a version 9 stream (../refunds/refunds_streams.py) at version 14 without either, one in two of them without aged payouts;
2, 3  the same kind of stream with requests and take-backs between its records: early, late, repeated, malformed;
4-9   `story`: written against the state of model A, on accounts with a small limit, so that amounts meet the edges: credit that
      open approvals claim to the cent and a cent beyond, approvals whose hold has ended, take-backs that end on the limit and a
      cent over it, on day zero, one and two, after a payout; runs of two or three statements in credit, and holds around the
      limit at the close that would pay them; a statement refunded and taken back before its due day; a credit that four bytes do
      not hold; steps left out, also between a pay day and a later refund.
regular: a request stands behind the ACCOUNT_OPEN, a take-back within the day after its refund, whole and with a reason."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_streams
from credit_a import (CHECKPOINT, DAY_NS, DECIDE, END, NS, OPENACC, PART, PAY, PAYOUT_REQUEST, RECORD, REFUND, REVERSE, TAKE_BACK,
                      TICK, Model, dom, seal, u)

HOUR = 3_600 * NS
MAX = 99_999_999


def spoil(rng, m, r):
    r, k = bytearray(r), rng.randrange(8)
    if k == 0: r[16:20] = rng.randrange(m.slot_count + 2).to_bytes(4, 'little')
    elif k == 1: r[rng.randrange(69, 128)] = 1
    elif k == 2: r[20:22] = rng.choice((0, 5, 11, 12, 13, 14, 15, 16, 270)).to_bytes(2, 'little')
    elif k == 3: r[24:32] = rng.choice((0, -1, 2, 99_999_999, 100_000_000)).to_bytes(8, 'little', signed=True)
    elif k == 4: r[64:68] = rng.randrange(m.A + 2).to_bytes(4, 'little')
    elif k == 5: r[32] = 1
    elif k == 6: r[8:16] = rng.choice((0, m.OPEN_NS - 1, m.END_NS)).to_bytes(8, 'little')
    else:
        r[44] = 0
        return bytes(r)
    return seal(r)


def base(seed):
    """A version 9 stream and its parameters, at version 14."""
    rng = random.Random(29 * 10**9 + seed)
    par, recs = refunds_streams.make(rng.randrange(10**6) * 10 + rng.choice((1, 2, 3, 4, 5, 6, 7, 8, 9)))
    return rng, dict(par, R=14, PAYOUT_DAYS=rng.randrange(7), PAYOUT_CYCLES=rng.choice((0, 2, 2, 3, 6))), recs


def strewn(seed):
    rng, par, recs = base(seed)
    m = Model(**par)
    put, last = [], len(recs) - 1
    back = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 11 and m.Q0 <= u(r, 16, 4) < m.Y0]
    for _ in range(rng.randrange(6, 20)):
        i, a = rng.randrange(last), rng.randrange(m.A)
        t = next((u(r, 8, 8) for r in recs[i:] if r[22] == 1 and m.OPEN_NS <= u(r, 8, 8) < m.END_NS), m.START_NS)
        if back and rng.random() < .6:
            r = rng.choice(back)
            if rng.random() < .7:                           # close to its refund
                i = max(0, min(last, recs.index(r) + rng.randrange(-3, 25)))
            r = TAKE_BACK(u(r, 16, 4), u(r, 64, 4), max(1, min(MAX, u(r, 24, 8) + rng.choice((0, 0, 0, 0, 1, -1)))), t, rng.choice((1, 2, 3, 3, 0, 4)))
        else:
            r = PAYOUT_REQUEST(m.Y0 + a * m.Y + (rng.random() < .05), 1 + a, t)
        put.append((i, r))
        if rng.random() < .3:
            put.append((min(last, i + rng.randrange(40)), r))
        if rng.random() < .2:
            put.append((i, spoil(rng, m, r)))
    put.sort(key=lambda e: e[0])
    out, j = [], 0
    for i, r in enumerate(recs):
        while j < len(put) and put[j][0] <= i:
            out.append(put[j][1])
            j += 1
        out.append(r)
    if seed % 10 == 0:
        par['R'] = rng.choice((1, 2, 3, 4, 5, 7, 9, 9, 9))
        if rng.random() < .5:
            del par['PAYOUT_DAYS'], par['PAYOUT_CYCLES']
    return par, out


def story(seed, tidy=False):
    rng, edge = random.Random(31 * 10**9 + seed), random.Random(37 * 10**9 + seed)
    par = dict(A=2, START_DAY=rng.choice((21_184, 21_215, 21_519)), DAYS=rng.choice((45, 100, 130)), N=rng.choice((8, 12)), I=2, R=14,
               F=48 if seed % 40 == 14 and not tidy else rng.choice((5, 8, 14)), RUN_TAG=5, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=rng.choice((1, 3, 7, 30)),
               PAYOUT_DAYS=rng.choice((0, 1, 3, 5, 5, 6)), PAYOUT_CYCLES=rng.choice((0, 2, 2, 2, 3)))
    m, recs, epoch = Model(**par), [], 0
    limit = rng.choice((20_000, 100_000, 100_000))

    def send(r):
        recs.append(r)
        return m.push(r)
    for a in range(2 if rng.random() < .9 else 1):
        send(OPENACC(a + 1, limit, rng.choice((1, 1, 2, 5, 14, 28)), m.START_NS - HOUR))
    step, t, asked, paid, back = 12 * HOUR if m.DAYS > 45 else 6 * HOUR, m.START_NS, [0, 0], [0, 0], [0, 0]
    if (rng.random() < .15 or m.WAIT == 0) and not tidy:    # received on the day before the range; with 0 days its pay day lies there
        send(PAYOUT_REQUEST(m.Y0, 1, m.START_NS - HOUR // 2))
        if m.WAIT == 0:
            send(REFUND(m.Q0, 1, 0, 30_000, m.START_NS - HOUR // 2))
            back[0] = 1
    send(TICK(t))
    if m.F == 48:                                           # a credit that four bytes do not hold, and a request
        for k in range(44):
            send(REFUND(m.Q0 + k, 1, 0, MAX, t))
        back[0] = 44
        send(PAYOUT_REQUEST(m.Y0, 1, t))
    while t < m.END_NS:
        nxt = t + step
        if not tidy and rng.random() < .05:                 # steps left out, up to eight
            nxt = min(m.END_NS, t + rng.randrange(1, 9) * step)
        for a in range(2 if not tidy else 0):               # one step that pays for a day and credits a refund of a later one
            q = m.payout(a, 0)
            if q.state == 1 and q.received_day + m.WAIT <= t // DAY_NS and back[a] < m.F and edge.random() < .15:
                nxt = min(m.END_NS, max(nxt, t + 3 * DAY_NS))
                send(REFUND(m.Q0 + a * m.F + back[a], a + 1, 0, 30_000, nxt - 1))
                back[a] += 1
        for a in range(2):
            led, q = m.ledger(a), t
            clear = [n for n in range(asked[a]) if m.approval(a, n).state in (1, 4) and not m.approval(a, n).posted]
            recent = [r for r in m.refunds(a) if r.state == 1 and t // DAY_NS - r.credited_day <= 2]
            waits = m.payout(a, 0).legs & 1
            for _ in range(rng.choice((1, 1, 2, 3)) if rng.random() < (.5 if recent or waits else .22) else 0):
                q, k = t + rng.randrange(nxt - t), rng.random()
                credit, room = -led.posted_balance, m.room(a)
                if k < .22 and asked[a] < m.N - 2:              # up to the room there is, or a part of it
                    x = rng.choice((room, room, room - limit, room - limit + 1, room // 2, 3_000, 12_000))
                    x = max(1, min(MAX, x))
                    app = m.P0 + a * m.N + asked[a]
                    asked[a] += 1
                    send(DECIDE(a + 1, app, x, q)), send(RECORD(a + 1, app, x, q))
                    if rng.random() < .35:
                        send(PART(a + 1, app, x, q))
                elif k < .30 and clear:
                    n = rng.choice(clear)
                    x = m.approval(a, n).request_amount
                    send(PART(a + 1, m.P0 + a * m.N + n, x if tidy else min(MAX, x + rng.choice((0, 0, 0, 500))), q, 0, int(rng.random() < .2)))
                elif k < .33 and clear and not tidy:
                    n = rng.choice(clear)
                    send(REVERSE(a + 1, m.P0 + a * m.N + n, m.approval(a, n).request_amount, q))
                elif k < .55 and back[a] < m.F - 2:             # a refund, for a purchase, for nothing, or a great one
                    posted = [n for n in range(asked[a]) if m.approval(a, n).posted]
                    n = rng.choice(posted) if posted and rng.random() < .7 else None
                    s = m.approval(a, n) if n is not None else None
                    x = s.posted if s else rng.choice((2_000, 30_000, limit, 5_000_000, MAX))
                    r = REFUND(m.Q0 + a * m.F + back[a], a + 1, m.P0 + a * m.N + n if s else 0, max(1, min(MAX, x)), q)
                    back[a] += 1
                    send(r)
                    if rng.random() < .15:                  # taken back in the same window
                        send(TAKE_BACK(u(r, 16, 4), a + 1, u(r, 24, 8), q, rng.randrange(1, 4)))
                elif k < .75 and back[a] and not (tidy and not recent):
                    r = rng.choice(recent) if recent and (tidy or rng.random() < .9) else m.refund(a, rng.randrange(m.F))
                    h = next(h for h, s in m.slots.items() if s is r)
                    x = max(1, min(MAX, r.refund_amount + (0 if tidy else rng.choice((0, 0, 0, 0, 0, 1, -1)))))
                    rec = TAKE_BACK(h, a + 1, x, q, rng.randrange(1, 4) if tidy or rng.random() < .93 else rng.choice((0, 4, 255)))
                    if not tidy and rng.random() < .06:
                        send(spoil(rng, m, rec))
                    if tidy and t // DAY_NS > r.credited_day:
                        continue
                    send(rec)
                    if not tidy and rng.random() < .1:
                        send(rec)
                    if not tidy and room - x >= 0 and rng.random() < .3 and asked[a] < m.N - 2:      # to the edge of the limit
                        app, y = m.P0 + a * m.N + asked[a], min(MAX, max(1, room - x + rng.choice((0, 1))))
                        asked[a] += 1
                        send(DECIDE(a + 1, app, y, q)), send(RECORD(a + 1, app, y, q))
                elif k < .88:
                    if credit > 0 or rng.random() < .3:
                        rec = PAYOUT_REQUEST(m.Y0 + a * m.Y, a + 1, q)
                        if not tidy and rng.random() < .06:
                            send(spoil(rng, m, rec))
                        send(rec)
                        if not tidy and rng.random() < .1:
                            send(rec)
                elif paid[a] < 60:
                    x = rng.choice((-credit, -credit, 1 - credit, -credit + 30_000, 2_500, 5_000_000))
                    send(PAY(a + 1, 2, paid[a], max(1, min(MAX, x)), q))
                    paid[a] += 1
            c, room, credit = led.cycles_closed, m.room(a), -led.posted_balance
            z = m.statement(a, c - 1) if c else None
            if (z and z.minimum_due > led.cycle_payments and nxt // DAY_NS <= z.due_day + 1 <= nxt // DAY_NS + 1 and z.new_balance <= MAX
                    and back[a] < m.F and edge.random() < .6):  # nothing is left of the statement, and the refund is taken back
                h = m.Q0 + a * m.F + back[a]
                back[a] += 1
                send(REFUND(h, a + 1, 0, z.new_balance, nxt - 1)), send(TAKE_BACK(h, a + 1, z.new_balance, nxt - 1, 2))
            if (m.K and c >= m.K - 1 and all(m.statement(a, c - 1 - i).new_balance < 0 for i in range(m.K - 1)) and asked[a] < m.N
                    and any(dom(d) == m.auth(a).cycle_day for d in range(t // DAY_NS, nxt // DAY_NS)) and 1 < credit and 1 < room <= MAX
                    and edge.random() < .5):                # before the close of an aged payout: holds of the limit, a cent more, or all
                app, x = m.P0 + a * m.N + asked[a], max(1, room - credit + edge.choice((0, 1, credit // 2, credit)))
                asked[a] += 1
                send(DECIDE(a + 1, app, x, nxt - 1)), send(RECORD(a + 1, app, x, nxt - 1))
            if not tidy and rng.random() < .04:             # a barrier with something waiting
                epoch += 1
                send(CHECKPOINT(epoch))
        t = nxt
        send(TICK(t))
        if rng.random() < .4 or t == m.END_NS:
            epoch += 1
            send(CHECKPOINT(epoch))
    send(END())
    return par, recs


def make(seed):
    k = seed % 10
    if k == 1:
        rng, par, recs = base(seed)
        return dict(par, PAYOUT_CYCLES=0) if rng.random() < .5 else par, recs
    return strewn(seed) if k in (0, 2, 3) else story(seed)


def regular(seed):
    return story(10**6 + seed, tidy=True)
