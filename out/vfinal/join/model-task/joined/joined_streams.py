"""Seeded streams of rules version 7 in which approvals by the network meet parts and reversals.  make(seed) -> (params, records)

Of every four seeds two take a stream of ../approval-parts/parts_streams.py (parts and reversals close to the term, before their
request, after the end, repeated, above the approval) and are given answer times and advices as ../stand-in/standin_streams.py gives
them to a stream of version 5; one is that file's `hostile`, whose clearings are parts and reversals here; one is `well_formed`:
every property of approval-parts-design.md section 10. The limits of the network are wide in most streams, so that it approves."""
import heapq
import itertools
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('approval-parts', 'stand-in')]
import parts_streams
import standin_streams
from joined_a import (ADVICE, CHECKPOINT, CLEARED, DAY_NS, DECIDE, END, EXPIRED, LIMIT, NEVER, OPENACC, PART, PAY, RECORD, REVERSE, REVERSED, TICK,
                      Model)

H, is_, answer = standin_streams.H, standin_streams.is_, standin_streams.answer
PARTS = 0, 0, 0, 1, 1, 2, 3, 31


def limits(g):
    d = standin_streams.limits(g)
    if g.random() < .75:
        d.update(STANDIN_TIMER_MS=g.choice((0, 2_000)), STANDIN_MAX_AMOUNT=g.choice((20_000, 40_000, 99_999_999)),
                 STANDIN_DAY_SUM=g.choice((50_000, 99_999_999, 99_999_999)), STANDIN_DAY_COUNT=g.choice((3, 5, 255)))
    return d


def claims(g):
    """In place of a clearing: a part of some number, or a reversal."""
    def one(acc, app, x, t, **kw):
        y = max(1, min(99_999_999, g.choice((x // 3, x // 2, x // 2 + 1, x, x, x * 12 // 10))))
        return REVERSE(acc, app, y, t, **kw) if g.random() < .4 else PART(acc, app, y, t, g.choice(PARTS), int(g.random() < .6), **kw)
    return one


class Versions5:
    """What standin_streams.py takes for a stream of version 5."""
    make = wide = staticmethod(lambda seed: parts_streams.make(seed + (seed % 10 == 1)))    # of every ten the second has no parts


def tools(g):
    """standin_streams.py once more, over the streams, the limits and the clearings of this file."""
    mod = type(sys)('standin_streams_joined')
    mod.__file__ = standin_streams.__file__
    exec(compile(open(mod.__file__, encoding='utf-8').read(), mod.__file__, 'exec'), mod.__dict__)
    mod.limit_streams, mod.limits, mod.version, mod.CLEAR = Versions5, limits, lambda seed, g: 7, claims(g)
    return mod


def well_formed(seed):
    """TICKs every P hours, a CHECKPOINT after each at midnight. A model says which approvals exist and which a step has ended."""
    g = random.Random(19 * 10**9 + seed)
    d = {**standin_streams.base(seed, g), **limits(g), 'R': 7, 'DAYS': g.choice((5, 12, 35)), 'N': 40, 'STANDIN_TIMER_MS': g.choice((0, 2_000))}
    m, P = Model(**d), g.choice((1, 6, 24)) * H
    out, due, nxt, pay, order, epoch = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0

    def push(r):
        out.append(r)
        m.push(r)

    def later(ts, what, wait):
        heapq.heappush(due, (ts + 1 + g.randrange(wait * H), next(order), what))
    for a in range(m.A):
        push(OPENACC(a + 1, g.choice((5_000, 100_000, 99_999_999)), g.randint(1, 28), m.OPEN_NS + 3 * H))
        if g.random() < .3:
            push(LIMIT(a + 1, g.choice((3, 9, 40)), m.OPEN_NS + 3 * H))
    lo, silent = m.OPEN_NS + 4 * H, 0
    for w in range((m.END_NS - m.START_NS) // P + 1):
        hi = m.START_NS + w * P
        for _ in range(g.choice((0, 0, 1, 2, 3) if P < 24 * H else (0, 2, 6, 9))):
            heapq.heappush(due, (g.choice((lo, hi - 1, g.randrange(lo, hi))), next(order), None))
        while due and due[0][0] < hi:
            ts, _, what = heapq.heappop(due)
            if what and what[0] == 'advice':
                push(ADVICE(*what[1], ts, issuer=what[2]))
            elif what:                                      # the merchant: what he has claimed, taken back and sent
                _, (acc, app, x), iss, (done, back, sent) = what
                q, left = m.slot(app), x - done - back
                if left < 1 or q.state in (CLEARED, EXPIRED, REVERSED) and not q.flags & 1:
                    continue
                if g.random() < .35:
                    back += left if g.random() < .5 else g.randint(1, left)
                    push(REVERSE(acc, app, back, ts, issuer=iss))
                else:
                    y, final = left if g.random() < .2 else g.randint(1, left), g.random() < .3
                    push(PART(acc, app, y, ts, sent, int(not final), issuer=iss))
                    done, sent = done + y, sent + 1
                    if final:
                        continue
                if g.random() < .8:
                    later(ts, ('merchant', (acc, app, x), iss, (done, back, sent)), 40)
            else:
                a = g.randrange(m.A)
                if nxt[a] == m.N:
                    continue
                silent = g.choice((silent, silent, silent, 0, 1))
                args = a + 1, m.P0 + a * m.N + nxt[a], g.choice((100, 299, 5_000, 20_000, standin_streams.amount(g, d)))
                iss = 1 + a % m.I if g.random() < .97 else 9
                nxt[a] += 1
                ms, before = NEVER if silent else answer(g, d), len(m.egress)
                push(DECIDE(*args, ts, answer_ms=ms, issuer=iss))
                push(RECORD(*args, ts, answer_ms=ms, issuer=iss))
                if len(m.egress) > before:
                    if ms > d['STANDIN_TIMER_MS'] and g.random() < .8:
                        later(ts, ('advice', args, iss), 60)
                    if g.random() < .9:
                        later(ts, ('merchant', args, iss, (0, 0, 0)), g.choice((2, 40)))
                elif g.random() < .3:
                    push(PAY(a + 1, m.A, pay[a], 700, ts))
                    pay[a] += 1
        push(TICK(hi))
        if hi % DAY_NS == 0:
            epoch += 1
            push(CHECKPOINT(epoch, hi))
        lo = hi
    push(END())
    return d, out


def is_regular(seed):
    return seed % 4 == 3


def make(seed):
    if is_regular(seed):
        return well_formed(seed)
    mod = tools(random.Random(18 * 10**9 + seed))
    return mod.hostile(seed) if seed % 4 == 1 else mod.dressed(seed)
