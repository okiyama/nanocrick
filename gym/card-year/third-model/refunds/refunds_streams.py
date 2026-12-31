"""Seeded random record streams for rules version 9.  make(seed) -> (params, records), regular(seed) -> (params, records)

make, by the last digit of the seed:
0     a version below 9, where kind 11 is unknown, with refunds in the stream;
1     a version 7 stream (../approval-parts/parts_streams.py) without a refund, at version 9;
2, 3  the same kind of stream with refunds between its records: early, late, repeated, malformed, at the bounds of time, for any
      approval or none;
4-9   `story`: written against the state of model A, so that amounts meet the edges: what a purchase had posted before the cut
      and after it, a cent more and less; what brings a statement to its minimum, a cent above and below; payments of what is
      required and a cent less; most of it around closing days and due days, with steps left out.
regular: every refund stands after the step that posted what it gives back, and gives back no more."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_streams
from refunds_a import CHECKPOINT, DAY_NS, DECIDE, END, NS, OPENACC, PART, PAY, RECORD, REFUND, REVERSE, TICK, Model, seal, u

HOUR = 3_600 * NS
SIZES = 2_000, 2_500, 6_000, 12_000, 18_000, 30_000, 60_000


def spoil(rng, m, r):
    r, k = bytearray(r), rng.randrange(8)
    if k == 0: r[16:20] = rng.randrange(m.slot_count + 2).to_bytes(4, 'little')
    elif k == 1: r[68:72] = rng.randrange(m.slot_count + 2).to_bytes(4, 'little')
    elif k == 2: r[rng.randrange(80, 128)] = 1
    elif k == 3: r[20:22] = rng.choice((0, 3, 4, 8, 9, 10, 12, 267)).to_bytes(2, 'little')
    elif k == 4: r[24:32] = rng.choice((0, -1, 99_999_999, 100_000_000)).to_bytes(8, 'little', signed=True)
    elif k == 5: r[64:68] = rng.randrange(m.A + 2).to_bytes(4, 'little')
    elif k == 6: r[32] = 1
    else:
        r[44] = 0
        return bytes(r)
    return seal(r)


def strewn(seed):
    rng = random.Random(17 * 10**9 + seed)
    par, recs = parts_streams.make(rng.randrange(10**6) * 10 + 2)
    par['R'], par['F'] = 9, rng.choice((0, 1, 2, 4, 9))
    m = Model(**par)
    slots = range(m.Q0, max(m.slot_count, m.Q0 + 1))        # with F = 0 one that does not exist
    put, last = [], len(recs) - 1
    for _ in range(rng.randrange(4, 16)):
        i, h = rng.randrange(last), rng.choice(slots)
        a = (h - m.Q0) // m.F if m.F else 0
        app = rng.choice((0, *[m.P0 + a * m.N + rng.randrange(m.N)] * 4))
        t = next((u(r, 8, 8) for r in recs[i:] if r[22] == 1 and m.OPEN_NS <= u(r, 8, 8) < m.END_NS), m.START_NS)
        r = REFUND(h, a + 1, app, rng.choice((1, 30, 3_000, 6_000, 10_000, 99_999_999)), t, merchant=rng.randrange(3))
        put.append((i, r))
        if rng.random() < .3:
            put.append((min(last, i + rng.randrange(40)), r))
        if rng.random() < .2:
            put.append((i, spoil(rng, m, r)))
    edge = random.Random(29 * 10**9 + seed)                 # the bounds of time, and an issuer that is not the account's
    for t, who in (m.END_NS, None), (m.OPEN_NS - 1, None), (m.OPEN_NS, None), (m.START_NS, m.I + 7):
        if edge.random() < .3:
            h = edge.choice(slots)
            put.append((edge.randrange(last), REFUND(h, 1 + ((h - m.Q0) // m.F if m.F else 0), 0, edge.choice((1, 6_000)), t, issuer=who)))
    put.sort(key=lambda e: e[0])
    out, j = [], 0
    for i, r in enumerate(recs):
        while j < len(put) and put[j][0] <= i:
            out.append(put[j][1])
            j += 1
        out.append(r)
    if seed % 10 == 0:
        par['R'] = rng.choice((1, 2, 3, 4, 5, 7, 7, 7))
        if rng.random() < .5:
            del par['F']
    return par, out


def story(seed, tidy=False):
    rng = random.Random(19 * 10**9 + seed)
    par = dict(A=2, START_DAY=rng.choice((21_184, 21_215, 21_519)), DAYS=rng.choice((45, 70, 100)), N=rng.choice((4, 7)), I=2, R=9,
               F=rng.choice((3, 6, 12)), RUN_TAG=5, LATE_FEE_FIRST=rng.choice((30, 3_000, 3_000)), LATE_FEE_REPEAT=4_100,
               HOLD_DAYS=rng.choice((3, 7, 30)))
    m, recs, epoch = Model(**par), [], 0

    def send(r):
        recs.append(r)
        return m.push(r)
    for a in range(2 if rng.random() < .9 else 1):
        send(OPENACC(a + 1, 1_000_000, rng.choice((1, 1, 2, 5, 14, 28)), m.START_NS - HOUR))
    step, t, asked, paid, back = 12 * HOUR if m.DAYS > 45 else 6 * HOUR, m.START_NS, [0, 0], [0, 0], [0, 0]
    send(TICK(t))
    while t < m.END_NS:
        nxt = t + step
        if not tidy and rng.random() < .05:                 # steps left out, up to four days
            nxt = min(m.END_NS, t + rng.randrange(1, 9) * step)
        for a in range(2):
            led, today = m.ledger(a), t // DAY_NS
            v = led.cycles_closed
            z = m.statement(a, v - 1) if v else None
            hot = z is not None and abs(z.due_day - today) <= 1 or (today - m.auth(a).cycle_day) % 30 in (12, 13, 14, 15) or t < m.START_NS + DAY_NS
            for _ in range(rng.choice((0, 1, 1, 2, 3)) if rng.random() < (.55 if hot else .12) else 0):
                q = t + rng.randrange(nxt - t)
                k = rng.random()
                mine = [m.approval(a, n) for n in range(m.N)]
                live = [n for n in range(asked[a]) if mine[n].state == 1 or not mine[n].legs & 2]
                old = sum(r.refund_amount - r.new_part for r in m.credited(a) if r.credited_cycle == v) if v else 0
                need = m.required(a, v - 1) - led.cycle_payments if v else 0
                if k < .3 and asked[a] < m.N:
                    app, x = m.P0 + a * m.N + asked[a], rng.choice(SIZES)
                    asked[a] += 1
                    send(DECIDE(a + 1, app, x, q)), send(RECORD(a + 1, app, x, q))
                    if rng.random() < .8:
                        whole = rng.random() < .5
                        send(PART(a + 1, app, x if whole else rng.choice((x // 5, x // 2, x * 2 // 5)), q, 0, int(not whole)))
                elif k < .42 and live:
                    n = rng.choice(live)
                    s = mine[n]
                    rest = max(1, s.request_amount - s.clearing_amount)
                    part = bin(s.parts).count('1')
                    send(PART(a + 1, m.P0 + a * m.N + n, rest if rng.random() < .7 else max(1, rest // 2), q, part, rng.randrange(2)))
                elif k < .45 and live and not tidy:
                    n = rng.choice(live)
                    send(REVERSE(a + 1, m.P0 + a * m.N + n, max(1, mine[n].request_amount // rng.choice((1, 2))), q))
                elif k < .82 and (back[a] < m.F or not tidy):
                    posted = [n for n in range(asked[a]) if mine[n].posted]
                    n = rng.choice(posted) if posted and (tidy or rng.random() < .85) else None if tidy else rng.randrange(m.N)
                    if n is None:
                        continue
                    s = mine[n]
                    app = m.P0 + a * m.N + n
                    given = sum(m.refund(a, i).refund_amount for i in range(m.F) if m.refund(a, i).approval_slot == app)
                    late = s.last_cycle_posted if s.last_cycle == v else 0
                    if tidy:
                        room = s.posted - given
                        if room < 1 or m.refund(a, back[a]).legs:
                            continue
                        x = rng.choice((room, rng.randint(1, room)))
                    else:
                        x = rng.choice((s.posted, s.posted - given, s.posted - late, late, late + 1, late - 1, s.posted - late - 1,
                                        s.posted - late + 1, s.posted - given + 1, rng.choice(SIZES)))
                        if v and rng.random() < .35:        # to the edge of the minimum
                            x = z.new_balance - old - z.minimum_due + rng.choice((-1, 0, 1, 1, z.minimum_due - 1, z.minimum_due))
                        if rng.random() < .15:
                            app = 0
                    k2 = back[a] if tidy or rng.random() < .9 and back[a] < m.F else rng.randrange(m.F)
                    back[a] = max(back[a], k2 + 1)
                    r = REFUND(m.Q0 + a * m.F + k2, a + 1, app, max(1, min(99_999_999, x)), q)
                    if not tidy and rng.random() < .06:
                        send(spoil(rng, m, r))
                    send(r)
                    if not tidy and rng.random() < .1:
                        send(r)
                elif led.payment_next < 20 and k > .82:
                    x = rng.choice((need, need, need - 1, need + 1, z.minimum_due, z.new_balance)) if v else 1_000
                    send(PAY(a + 1, 2, paid[a], max(1, min(99_999_999, x)), q))
                    paid[a] += 1 if tidy else rng.choice((1, 1, 1, 2, -1 if paid[a] else 1))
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
        rng = random.Random(23 * 10**9 + seed)
        par, recs = parts_streams.make(rng.randrange(10**6) * 10 + 2)
        return dict(par, R=9, F=rng.choice((0, 0, 1, 5))), recs
    return strewn(seed) if k in (0, 2, 3) else story(seed)


def regular(seed):
    return story(10**6 + seed, tidy=True)
