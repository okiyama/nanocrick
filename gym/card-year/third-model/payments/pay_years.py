"""Whole years with returned payments beside the same years without them, each side with the late fees of its own.

    python3 -B pay_years.py [N [FIRST]]   N years, under three minimum payments: the interest that returns added is *in* the minimum
                                          of the statement that first shows it, or *out* of it, or it and the fee are *both* out
    python3 -B pay_years.py ways          what it costs to carry 30,000 for a year in the ways that use returned payments

A year is dearer when the account owes more at its end than the one whose returned payments never came. The good payments are the
same on both sides. Their amounts are of three families: drawn; the minimum that the account with returned payments reads on its
statement; the minimum that the account without them reads."""
import collections
import datetime
import random
import sys
import pay_a
from interest_a import minimum8
from pay_a import DAY_NS, NS, OPENRATE, PART, PAYMENT, RETURN, TICK

DAY, HOUR = DAY_NS, 3_600 * NS
START, DAYS = 21_184, 366


class In(pay_a.Model):
    MINIMUM_HAS_ADDED = True


class Out(pay_a.Model):
    MINIMUM_HAS_ADDED = False


class Both(pay_a.Model):
    """The fee that a return charged is out as well."""
    def cycle_close(self, a, d, cut):
        led = self.ledger(a)
        c, i = led.cycles_closed, pay_a.interest(led.interest_sum if led.grace else 0, self.auth(a).rate)
        super().cycle_close(a, d, cut)
        if led.cycles_closed != c:
            t = self.statement(a, c)
            of_returns = sum(y.fee_charged for _, y in self.places(a) if y.state == 2 and y.returned_cycle == c)
            t.minimum_due = minimum8(t.new_balance, t.late_fee - of_returns, i)


def play(kind, rate, day, buys, pays, fees=(3_000, 4_100), without=False, days=DAYS, seen=None, every=False):
    """buys: {day: amount}. pays: [(day, amount or a function of (model), day of the return or None)]. Gives model and amounts."""
    par = dict(A=1, START_DAY=START, DAYS=days, N=max(1, len(buys)), I=1, RUN_TAG=1, LATE_FEE_FIRST=fees[0], LATE_FEE_REPEAT=fees[1])
    m = kind(**par)
    m.par = par
    m.push(OPENRATE(1, 99_999_999, day, rate, m.START_NS - HOUR))
    todo, back, paid, n = collections.defaultdict(list), collections.defaultdict(list), [], 0
    for q, x, r in pays:
        todo[q].append((x, r))
    items = {d: (i, x) for i, (d, x) in enumerate(sorted(buys.items()))}
    # a TICK around each day with a record and each close; other days close together, which gives the same table sooner
    busy = set(buys) | {d for q, _, r in pays for d in (q, r) if d is not None}
    for d in range(days):
        t = m.START_NS + d * DAY
        date = datetime.date(1970, 1, 1) + datetime.timedelta(START + d)
        if d and (every or d in busy or d - 1 in busy or abs(date.day - day) < 2 or date.day == 1):
            m.push(TICK(t))
        if d in items:
            i, x = items[d]
            m.push(PART(1, m.P0 + i, x, t + HOUR))
        for k, x, at in back.pop(d, []):
            m.push(RETURN(m, 1, k, x, at, t + HOUR))
        for x, r in todo.pop(d, []):
            x = min(99_999_999, x(m) if callable(x) else x)
            paid.append((d, max(0, x), r))
            if x > 0 and not (without and r is not None):
                m.push(PAYMENT(m, 1, n, x, t + 2 * HOUR))
                if r is not None:
                    back[r].append((n, x, t + 2 * HOUR))
                n += 1
        if seen:
            seen(m, d)
    m.push(TICK(m.END_NS))
    return m, paid


def owes(m):
    """The balance with the interest of the running cycle, so that a close just before or after the end makes no difference."""
    led = m.ledger(0)
    return led.posted_balance + (pay_a.interest(led.interest_sum, m.auth(0).rate) if led.grace else 0)


def costs(m):
    led, k = m.ledger(0), m.ledger(0).cycles_closed
    fees = sum(m.statement(0, c).late_fee for c in range(k)) + led.cycle_late_fee
    charged = sum(pay_a.interest(m.statement(0, c).interest_sum, m.auth(0).rate) for c in range(k)) + sum(y.interest_added for _, y in m.places(0))
    return fees, charged


def least(m):
    v = m.ledger(0).cycles_closed
    return m.statement(0, v - 1).minimum_due if v else 0


def year(seed):
    rng = random.Random(37 * 10**9 + seed)
    family = seed % 3
    rate, day = rng.choice((1_500, 2_000, 2_400, 2_999, 5_000, 10_000)), rng.randint(1, 28)
    big = rng.choice((10_000, 30_000, 200_000, 1_000_000))
    buys = {rng.randrange(DAYS - 30): rng.randint(1, big) for _ in range(rng.randint(1, 8))}
    pays = []
    for _ in range(rng.randint(1, 12)):                     # the bad ones
        q = rng.randrange(DAYS - 62)
        pays.append((q, rng.choice((lambda m: m.ledger(0).posted_balance, least, rng.randint(1, big))), q + rng.choice((1, 2, 3, 5, 12, 20, 31, 45, 60))))
    for k in range(12):                                     # the good ones, one a month, most of them in time
        if rng.random() < .8:
            q = min(DAYS - 1, max(0, k * 30 + rng.randint(2, 28)))
            pays.append((q, rng.randint(1, max(2, big // 8)) if family == 0 else least, None))
    pays.sort(key=lambda p: p[0])
    return family, rate, day, buys, pays


def years(n, first=0):
    out = collections.defaultdict(collections.Counter)
    worst, best, worst_name = collections.Counter(), collections.Counter(), {}
    for seed in range(first, first + n):
        family, rate, day, buys, pays = year(seed)
        for kind in (In, Out, Both):
            if family == 2:                                 # what the account without returned payments reads
                bare, paid = play(kind, rate, day, buys, [p if p[2] is None else (p[0], 0, None) for p in pays])
                good = iter([x for x, p in zip(paid, pays) if p[2] is None])
                fixed = [next(good) if p[2] is None else p for p in pays]
            else:
                fixed = pays
            m, paid = play(kind, rate, day, buys, fixed)
            w, _ = play(kind, rate, day, buys, paid, without=True)
            more = owes(m) - owes(w)
            name = kind.__name__
            c = out[name, family]
            c['years'] += 1
            c['returned'] += sum(y.state == 2 for _, y in m.places(0))
            c['added interest'] += sum(y.interest_added > 0 for _, y in m.places(0))
            c['dearer'] += more > 0
            c['cheaper'] += more < 0
            c['equal'] += more == 0
            if more > worst[name]:
                worst[name], worst_name[name] = more, (seed, costs(m), costs(w))
            best[name] = min(best[name], more)
    for k, c in sorted(out.items()):
        print(*k, dict(c))
    print('most dearer', dict(worst), worst_name, 'most cheaper', dict(best))


def ways():
    """30,000 bought on 1 January, 24%, cycle day 1; up to the TICK of 2 January of the next year."""
    d = lambda month, dom: (datetime.date(2028, month, dom) - datetime.date(2028, 1, 1)).days
    def whole(m):                                           # what is owed once the returns of the day are settled
        t, m = m.table(), type(m)(**m.par)
        m.load(t, 0)
        m.push(TICK(m.slot(0).last_settle_ns + 2 * HOUR))
        return m.ledger(0).posted_balance
    chain = {
        'never pays': [],
        'the whole balance on the 3rd, back on the 3rd of the next month': [(d(k, 3), whole, d(k + 1, 3)) for k in range(1, 12)],
        'the same, every second month': [(d(k, 3), whole, d(k + 1, 3)) for k in range(1, 12, 2)],
        'on the 20th, back on the 2nd two closes later': [(d(k, 20), whole, d(k + 2, 2)) for k in range(1, 11)],
        'on the 20th, back on the 3rd': [(d(k, 20), whole, d(k + 1, 3)) for k in range(1, 12)],
    }
    chain['pays each minimum on the 20th with good money'] = [(d(k, 20), least, None) for k in range(1, 13)]
    chain['the same, and a bad cheque for the rest on the 3rd'] = sorted(
        [(d(k, 20), least, None) for k in range(1, 13)] + [(d(k, 3), whole, d(k + 1, 3)) for k in range(1, 12)], key=lambda p: p[0])
    chain['the same, each second month'] = sorted(
        [(d(k, 20), least, None) for k in range(1, 13)] + [(d(k, 3), whole, d(k + 1, 3)) for k in range(1, 12, 2)], key=lambda p: p[0])
    for fees in ((0, 0), (3_000, 4_100)):
        for name, pays in chain.items():
            got = []
            for kind in (In, Out, Both):
                m, paid = play(kind, 2_400, 1, {0: 30_000}, pays, fees)
                fee, charged = costs(m)
                got.append((kind.__name__, 'fees', fee, 'interest', charged, 'good money', sum(x for _, x, r in paid if r is None), 'owes', owes(m)))
            print(fees, name, *(got if got[0][1:] != got[1][1:] or got[1][1:] != got[2][1:] else got[:1]), sep=' | ')


if __name__ == '__main__':
    sys.exit(ways() if sys.argv[1:] == ['ways'] else years(*map(int, sys.argv[1:] or ['300'])))
