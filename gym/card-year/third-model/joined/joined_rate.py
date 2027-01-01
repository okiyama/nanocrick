"""The offer of version 16 on the joined models, beside what versions 9 to 15 add.

python3 joined_rate.py lane [N [FIRST]]        the streams of ../second-rate/ on both joined models and on the models of that folder, which have
                                               versions 1 to 8 alone: equal slots, where no payment is held; at OFFERS = 0 those of version 15
python3 joined_rate.py runs [N [FIRST [R]]]    offers beside refunds, take-backs, estimates and payouts: equal tables of both joined models after
                                               every TICK, a run that goes on from its table, and VA1 to VA4 and VA6 read from the table"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'second-rate'))
import joined_a
import joined_b
import joined_cases as cases
import rate_a
import rate_streams
from joined_a import DAY_NS, seal
from joined_examples import at_its_place, chip

HOUR, IN_OFFER = cases.HOUR, 16
LATER = {'AUTH': (range(32, 40), range(48, 64)), 'LEDGER': (range(28, 40),), 'APPROVAL': (range(1, 2), range(32, 48), range(51, 52))}


class Lane:
    """A joined model by the slot numbers of ../second-rate/, whose version stands on version 8."""
    KEPT = {}                                               # a table as that folder numbers it: the whole table

    def __init__(self, make, par):
        par = {k: v for k, v in par.items() if k != 'OFFERS' or v is not None}
        R = par.get('R', 16)
        more = {n: 0 for n in ('F', 'D', 'PAYOUT_CYCLES')} if R >= 8 else {}
        self.par = {**more, **par, 'R': 15 if R == 8 else R}
        self.m, self.g = make(self.par), joined_a.Model(**self.par)
        self.old = self.g.Q0                                # the first slot that is not one of version 8
        self.slot_count = self.old + self.g.slot_count - self.g.O0

    dlq = property(lambda self: self.m.dlq, lambda self, v: setattr(self.m, 'dlq', v))
    egress = property(lambda self: self.m.egress, lambda self, v: setattr(self.m, 'egress', v))

    def there(self, rec):
        """The record as a joined model takes it: at the slot that version 16 gives it, and with a request that reads the chip."""
        rec, h = bytes(rec), int.from_bytes(rec[16:20], 'little')
        if rec[22] == 1 and h >= self.old and joined_a.crc(rec) == int.from_bytes(rec[40:44], 'little'):
            flags = rec[44]
            rec = seal(rec[:16] + (h + self.g.O0 - self.old).to_bytes(4, 'little') + rec[20:])
            rec = rec[:44] + bytes([flags]) + rec[45:] if flags == 1 else rec
        return at_its_place(self.g, chip(rec)) if self.g.R >= 15 else chip(rec) if self.g.R >= 10 else rec

    def push(self, rec):
        self.m.push(self.there(rec))

    @property
    def t(self):
        whole = bytes(self.m.t)
        seen = whole[:64 * self.old] + whole[64 * self.g.O0:]
        self.KEPT[seen] = whole
        return seen

    def load(self, t, epoch):
        self.m.load(self.KEPT[bytes(t)], epoch)
        return self

    def slot(self, h): return self.t[64 * h:64 * h + 64]
    def texts(self, a): return self.m.texts(a)


def lane_made(module): return lambda par: Lane(made(module), par)
def made(module): return lambda par: module.Model(**par)


def without(g, t):
    """The table without the bytes that versions after 8 give a meaning."""
    t = bytearray(t)
    for h in range(1, g.Q0):
        for span in LATER.get(g.kind(h), ()):
            for i in span:
                t[64 * h + i] = 0
    return bytes(t)


def lane(n=60, first=0):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        name, (par, recs) = (f'credit {seed}', rate_streams.credit(seed)) if seed % 4 == 3 else (f'seed {seed}', rate_streams.make(seed))
        if par['R'] != 16:
            continue
        own, a, b = rate_a.Model(**par), Lane(made(joined_a), par), Lane(made(joined_b), par)
        plain = Lane(made(joined_a), {**{k: v for k, v in par.items() if k != 'OFFERS'}, 'R': 15}) if not par['OFFERS'] else None
        held = False
        for r in recs:
            for m in (own, a, b, plain):
                if m:
                    m.push(r)
            if r[22] != 0xFC:
                continue
            ta = bytes(a.m.t)
            if ta != bytes(b.m.t) or a.egress != b.egress or a.dlq != b.dlq:
                wrong.append((name, 'A and B'))
                break
            if plain and (ta != bytes(plain.m.t) or a.egress != plain.egress):
                wrong.append((name, 'version 15'))
                break
            held = held or any(y.held for k in range(a.m.A) for _, y in a.m.places(k))
            if not held and without(a.m, a.t) != without(a.m, rate_a_table(own)):
                wrong.append((name, 'the folder', [(a.m.kind(h) if h < a.old else 'OFFER', h) for h in range(a.slot_count) if without(a.m, a.t)[64 * h:64 * h + 64] != without(a.m, rate_a_table(own))[64 * h:64 * h + 64]][:4]))
                break
        seen['held money, compared until then'] += held
        seen['never held'] += not held
        seen['offers run'] += sum(own.offer(k).state in (1, 2) for k in range(own.A)) if par['OFFERS'] else 0
        seen['OFFERS = 0'] += not par['OFFERS']
    print('streams of ../second-rate/:', n, 'of them wrong', len(wrong), *wrong[:5], dict(seen))
    return not wrong


def rate_a_table(m): return b''.join(bytes(m.slot(h).b) for h in range(m.slot_count))


def drawn(seed, R=16):
    """(parameters, records in stream order) of one account with an offer"""
    r = random.Random(seed)
    par = dict(R=R, OFFERS=1, A=1, START_DAY=21_184, DAYS=r.choice((250, 290, 320)), N=12, I=4, F=8, D=0, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100,
               PAYOUT_DAYS=r.choice((0, 2, 5)), PAYOUT_CYCLES=r.choice((0, 2, 3)))
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows = cases.Records(par), []
    g, kind = k.g, r.choice((1, 2, 2))
    day_of_month = r.choice((1, 1, 15))
    add = lambda d, x, h=None: rows.append((g.START_NS + (d - 1) * DAY_NS + (r.choice((2, 11, 12, 23)) if h is None else h) * HOUR + HOUR // 2 + len(rows), x))
    add(0, k.open(0, r.choice((1_000_000, 1_000_000, 200_000)), day_of_month, r.choice((2_400, 3_650, 9_999))), 20)
    add(0, k.rec(16, g.O0, r.choice((1, 10_000, 10_000)), (1).to_bytes(4, 'little') + bytes((kind, r.choice((1, 1, 2)))) + r.choice((0, 730) if kind == 1 else (0,)).to_bytes(2, 'little') + bytes((6,))), 21)
    refunds = 0
    for n in range(r.randint(2, 7)):
        x, d = r.choice((4, 9, 10, 20, 50, 60)) * 1_000, r.choice((3, 10, 31, 33, 35, 40, 50, 58, 62, 70, 90, 150, 200, 215, 230))
        estimate = r.random() < .2
        for q in k.ask(0, n, x, mark=(1, 0) if estimate else (0, 0)):
            add(d, q, 11)
        posted = [(d + r.choice((0, 0, 1, 5, 9)), x, 0)]
        if r.random() < .3:
            posted = [(d, x // 2, 0), (d + r.choice((3, 20, 33)), x - x // 2, 1)]
        for i, (day, y, part) in enumerate(posted):
            add(day, k.clear(0, n, y, part, int(len(posted) > i + 1)), 11)
        for _ in range(r.choice((0, 1, 1, 2))):
            if refunds == 8:
                break
            q, y = d + r.choice((0, 1, 2, 9, 20, 30, 45, 120)), r.choice((x, x, x // 2, x // 3, x + 500))
            add(q, k.refund(0, refunds, n if r.random() < .85 else -g.P0, y))
            if r.random() < .5:
                add(q + r.choice((0, 1, 1, 1, 2)), k.rec(15, g.Q0 + refunds, y, (1).to_bytes(4, 'little') + bytes((r.choice((1, 2, 3)),))))
            refunds += 1
    for p in range(r.randint(3, 14)):
        add(r.randint(5, par['DAYS'] - 2), k.pay(0, p, r.choice((1_000, 2_500, 2_500, 5_000, 10_000, 30_000, 60_000, 150_000))))
    for _ in range(r.choice((0, 0, 2))):
        add(r.randint(1, par['DAYS'] - 2), k.rec(14, g.Y0, 1, (1).to_bytes(4, 'little')))
    rows = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:])) for t, x in rows if g.OPEN_NS <= t < g.END_NS]
    hours, t, sparse = [], g.START_NS, r.random() < .4
    while t <= g.END_NS:
        if t % DAY_NS == 0 and (not sparse or r.random() < .7) or t % DAY_NS == 12 * HOUR and r.random() < .2 or t == g.END_NS:
            hours.append((t, seal(bytes(8) + t.to_bytes(8, 'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83))))
        t += 12 * HOUR
    return par, [x for _, x in sorted(rows + hours, key=lambda e: e[0])]


def olds(m, a, c, still=True):
    """The refunds that were credited in cycle c and not taken back, or taken back in a later cycle or not at all when `still` is False."""
    return [q for q in m.refunds(a) if q.credited_cycle == c and (q.state == 1 or not still and q.state == 2 and q.taken_back_cycle != c)]


def broken(m):
    """What VA1 to VA4 and VA6 say of a table of model A, with the refunds of the cycle read off both parts (OFFER-100 to -109, -111, -132)."""
    out, a, g = [], 0, m
    led, o, rate, v = m.ledger(a), m.offer(a), m.auth(a).rate, min(m.ledger(a).cycles_closed, m.C)
    st, os_ = [m.statement(a, c) for c in range(v)], [m.offer_statement(a, c) for c in range(v)]
    if o.state not in (1, 2):
        return out if not (o.offer_balance or any(z.status for z in os_)) else ['VA7']
    kind2, k = o.offer_kind == 2, m.auth(a).cycle_day
    gone = lambda c, mine: sum(q.refund_amount - q.new_part for q in olds(m, a, c) if (q.approval_slot and not q.marks & 2 and m.at(q.approval_slot).flags & IN_OFFER > 0) == mine)
    for c in range(1, v + 1):
        if c < v:
            left_, last = os_[c], st[c].closing_day == o.end_day
            ran, P = os_[c].status, st[c].payments
            q = left_.offer_paid
            closes = st[c].closing_day
        else:
            last, ran, P, q = False, o.state == 1 and os_[v - 1].status, led.cycle_payments, None
            closes = joined_a.closing(st[v - 1].closing_day + 1, k)
            if ran:
                q = os_[c - 1].offer_balance + o.offer_purchases - o.offer_balance
        if not ran:
            continue
        O, S, least = os_[c - 1].offer_balance, st[c - 1].new_balance - os_[c - 1].offer_balance, st[c - 1].minimum_due
        mixed = any(x.credited_cycle == c and x.new_part or x.state == 2 and c in (x.credited_cycle, x.taken_back_cycle) for x in m.refunds(a))
        credit = max(0, -S)
        S = max(0, S)
        S1, O1 = S - gone(c, False), O - gone(c, True)
        S1, O1 = max(0, S1 + min(0, O1)), max(0, O1 + min(0, S1))
        least = min(least, S1 + O1)
        turned = kind2 and o.end_day <= joined_a.later(closes, k, 1)
        if P + gone(c, False) + gone(c, True) <= S + O and not credit and not mixed:
            own = joined_a.split(P, S1, O1, least, turned)[0] + O - O1
            if q != own:
                out.append('VA1 c%d q %d for %d' % (c, q, own))
    for c, (t, z) in enumerate(zip(st, os_)):
        if not z.status:
            continue
        own = z.offer_interest_sum * o.rate // 3_650_000
        left = (os_[c - 1].offer_balance if c else 0) + z.offer_purchases + own - z.offer_paid
        if left < 0 or left != z.offer_balance and t.closing_day != o.end_day:
            out.append('VA3')
        if z.offer_balance and t.new_balance < z.offer_balance or z.offer_balance < 0:
            out.append('VA1 (d)')
        if c and os_[c - 1].status and z.accrued_sum < os_[c - 1].accrued_sum:
            out.append('VA6')
    inside = [m.approval(a, n) for n in range(m.N) if m.approval(a, n).flags & IN_OFFER]
    bought = sum(z.offer_purchases for z in os_) + o.offer_purchases
    if any(not x.posted for x in inside) or not (bought == sum(x.posted for x in inside) or o.state == 2 and bought < sum(x.posted for x in inside)):
        out.append('VA2')
    return out


def one(seed, R, seen, make=(joined_a.Model, joined_b.Model), judge=True):
    par, recs = drawn(seed, R)
    a, b = (m(**par) for m in make)
    stop = random.Random(seed).randrange(len(recs))
    for n, x in enumerate(recs):
        a.push(x)
        b.push(x)
        if x[22] == 0xFC:
            t = int.from_bytes(x[8:16], 'little')
            at = seed, 'day %.1f' % ((t - a.START_NS) / DAY_NS)
            if bytes(a.t) != bytes(b.t) or a.dlq or b.dlq:
                odd = [h for h in range(a.slot_count) if a.slot(h) != b.slot(h)]
                return *at, [(a.kind(h), h, [(f, getattr(a.at(h), f), getattr(joined_a.Slot(b.t, h, a.kind(h)), f)) for f in joined_a.F[a.kind(h)] if getattr(a.at(h), f) != getattr(joined_a.Slot(b.t, h, a.kind(h)), f)]) for h in odd][:4], len(a.dlq)
            if judge and (bad := broken(a)):
                return *at, sorted(set(bad))
        if n == stop and R < 21:
            for m in (0, 1):
                fresh = make[m](**par)
                fresh.load(bytes((a, b)[m].t), 1)
                a, b = (fresh, b) if m == 0 else (a, fresh)
    o = a.offer(0)
    seen['offer state %d' % o.state] += 1
    for q in a.refunds(0):
        mine = q.approval_slot and a.at(q.approval_slot).flags & IN_OFFER
        seen['refund of the offer' if mine else 'another refund'] += q.state > 0
        seen['taken back, of the offer' if mine else 'taken back, another'] += q.state == 2
        seen['with a new part, of the offer'] += bool(mine and q.new_part)
    for c in range(a.C):
        z, t = a.offer_statement(0, c), a.statement(0, c)
        seen['statements with both parts'] += z.offer_balance > 0 and t.new_balance > z.offer_balance
        seen['offer part lost grace'] += z.flags
    seen['accrued interest charged'] += any(x[6:7] == ('deferred',) and x[12] for x in a.texts(0))
    assert [tuple(map(str, x)) for x in a.texts(0)] == [tuple(map(str, x)) for x in b.texts(0)], (seed, a.texts(0), b.texts(0))
    return None


def runs(n=200, first=0, R=16):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        got = one(seed, R, seen)
        if got:
            wrong.append(got)
    print('offers beside refunds at version %d: %d runs, %d wrong' % (R, n, len(wrong)), *wrong[:4], dict(seen), sep='\n  ')
    return not wrong


if __name__ == '__main__':
    command, *rest = sys.argv[1:] or ['runs']
    sys.exit(not {'lane': lane, 'runs': runs}[command](*map(int, rest)))
