"""Compares pay_a and pay_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 pay_check.py compare [N [FIRST]]  N streams and N // 2 aimed ones: the addressed slot after every data record, the table after
                                 every control record, the outputs at the end; the invariants at every fourth CHECKPOINT and the last;
                                 a restart after every barrier; equality (pay_equal.py) at every step from the first return on
python3 pay_check.py same [N]    version 8 beside this version on streams of version 8 without a return, their payments renumbered
                                 in order (PAY-006), and this directory's models at version 8 beside those of version 8
python3 pay_check.py bound [N]   hostile streams of approvals, payments and returns: what is owed never exceeds the limit times one
                                 plus the number of returned payments (PAY-078), and how near they come
python3 pay_check.py misreadings [N [K M]]  wrong readings planted in pay_b.py (with K and M every M-th from the K-th on): in how
                                 many of N streams each shows, which invariants reject the wrong tables of the first 6, and which
                                 worked examples it breaks; fails when one shows on no stream or breaks no example
python3 pay_check.py examples    both models against ../../../../docs/intent/gym/card-year/rules/payments-examples.md
python3 pay_check.py raised      raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 pay_check.py planted     wrong values in the table of an example; the invariant named has to see them
python3 pay_check.py write [N], vectors   writes vectors.json from the examples and N streams; both models against it
"""
import collections
import json
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
import pay_a
import pay_b
import pay_equal
import pay_examples as ex
import pay_invariants as inv
import pay_streams
from pay_a import CHECKPOINT, DAY_NS, DECIDE, END, NS, OPENRATE, PART, PAYMENT, R_PAYMENTS, RECORD, RETURN, TICK, u
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_check as five                                  # the comparison tools of versions 4 and 5

life = five.life
NAMES = {**life.NAMES, 'PLACES': 'places'}
new_a = lambda d, mod=pay_a: mod.Model(**d)
new_b = lambda d, mod=pay_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table = five.table


def judged(d, recs, onto=None, each=4):
    """Violated lines at the barriers. onto: the table of this model is judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    marks = [i for i, r in enumerate(recs) if r[22] == 0xFF]
    marks = set(marks[::each]) | set(marks[-2:])
    for i, r in enumerate(recs):
        h.feed(r, m.push(r))
        if other:
            other.push(r)
        if i in marks:
            keep, eg = None, m.egress
            if other:
                t, keep = table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
                    if k in m.slots or any(t[64 * k:64 * k + 64]):
                        m.slot(k).b[:] = t[64 * k:64 * k + 64]
                m.egress = other.egress
            bad.update(v.split()[0] for v in inv.check(m, old[-2:], h))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
                if bad:                                     # the first barrier that shows it is enough
                    break
    return bad


class Reborn:
    """A model whose process ends after every accepted CHECKPOINT and goes on from the table."""
    def __init__(self, make, d):
        self.born, self.m, self.epoch = lambda: make(d), make(d), 0

    def __getattr__(self, name):
        return getattr(self.m, name)

    def push(self, r):
        did = self.m.push(r)
        if r[22] == 0xFF and u(r, 0, 8) > self.epoch:
            self.epoch, was, self.m = u(r, 0, 8), self.m, self.born()
            self.m.load(table(was), self.epoch)
            self.m.egress, self.m.dlq = was.egress, was.dlq
        return did


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *pay_streams.make(seed)
    for seed in range(first, first + n // 2):
        yield f'aimed {seed}', *pay_streams.aimed(seed)


def lives(make, d, recs, stops):
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def census(m, recs, seen):
    """What happened to the payments of a run, from its slots and its TICKs."""
    ticks = [u(r, 8, 8) for r in recs if r[22] == 0xFC]
    days = {S // DAY_NS for S in ticks}
    for a in range(m.A):
        v = m.ledger(a).cycles_closed
        got = [y for _, y in m.places(a) if y.state]
        for y in got:
            seen['payments credited'] += 1
            seen['a return refused because it is late'] += y.marks & 1
            if y.state != 2:
                continue
            p, f, k = y.credited_day, y.returned_day, y.returned_cycle - y.credited_cycle
            seen['returned'] += 1
            seen[f'returned after {k} closes'] += 1
            seen['returned on the 60th day'] += f - p == 60
            seen['interest added'] += y.interest_added > 0
            seen['a minimum missed by a return'] += y.marks >> 1
            seen['a fee charged by a return'] += y.fee_charged > 0
            z = [m.statement(a, c) for c in range(min(v, m.C))]
            seen['returned on a due day'] += any(t.due_day == f for t in z)
            seen['returned on a closing day'] += any(t.closing_day == f for t in z)
            seen['returned the day after a closing day'] += any(t.closing_day == f - 1 for t in z)
            seen['TICKs missing across a close between credit and return'] += any(p < t.cut_day <= f and t.cut_day > t.closing_day + 1 for t in z)
            seen['returned while another payment of its cycle stands'] += any(x.state == 1 and x.credited_cycle == y.credited_cycle for x in got)
            seen['another returned payment stood at the same time'] += any(x is not y and x.state == 2 and x.credited_day < f and p < x.returned_day for x in got)
            seen['held money of a returned payment'] += y.held > 0
        for n in range(m.PLACES + 1):
            y = m.slots.get(m.Y0 + a * (m.PLACES + 1) + n)
            if y:
                seen['payments refused'] += y.refused_count
                seen['returns refused at intake'] += y.returns_refused
                seen['a return that waits at the end'] += y.legs == 2


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        if d['R'] == R_PAYMENTS:
            bad += [(name, v) for v in judged(d, recs)]
            census(a, recs, seen)
            out, states, turns, gone, _ = pay_equal.compare(new_a, d, recs)
            seen['states compared with the stream without the returned payments'] += states
            seen['streams with a return'] += gone > 0
            bad += [(name, 'unequal', *x) for x in out[:2]]
            for make in (new_a, new_b):
                stops = five.d_ok(recs)
                seen['restarts'] += len(stops)
                if lives(make, d, recs, stops) != lives(make, d, recs, []):
                    bad.append((name, 'restart after every barrier'))
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def same(n):
    """PAY-006. The payments of a stream of version 8 that it credits, numbered 0, 1, 2, ... in stream order."""
    import interest_streams
    from interest_check import new_a as old_a, new_b as old_b
    seen, bad = collections.Counter(), []
    for seed in range(n):
        d, recs = interest_streams.make(seed)
        for x, y in ((old_a(d), new_a(d)), (old_b(d), new_b(d))):  # the older versions pass through untouched
            for r in recs:
                x.push(r), y.push(r)
            seen['streams of versions up to 8 in the models of this directory'] += 1
            if (table(x), x.egress, x.dlq) != (table(y), y.egress, y.dlq):
                bad.append((seed, 'an older version'))
        if d['R'] != 8:
            continue
        g, left, right, count = new_a({**d, 'R': R_PAYMENTS}), [], [], collections.Counter()
        probe = old_a(d)
        for r in recs:
            did = probe.push(r)
            if r[22] == 1 and u(r, 20, 2) == 5:
                acc = u(r, 64, 4)
                if did != 'applied' or count[acc] >= g.PLACES:
                    continue
                k, x, t = count[acc], u(r, 24, 8), u(r, 8, 8)
                count[acc] += 1
                left.append(pay_a.data(5, acc + g.A, x, t, acc.to_bytes(4, 'little') + k.to_bytes(2, 'little'), u(r, 0, 8)))
                right.append(PAYMENT(g, acc, k, x, t, u(r, 0, 8)))
            else:
                left.append(r), right.append(r)
        x, y, held = old_a(d), new_a({**d, 'R': R_PAYMENTS}), False
        for i, (r, q) in enumerate(zip(left, right)):
            x.push(r), y.push(q)
            if r[22] != 0xFC and i + 1 < len(left):
                continue
            held = held or any(s.held for a in range(y.A) for _, s in y.places(a))
            if held:                                        # paid more than was owed: the room differs, and what is decided by it
                seen['streams left at a payment beyond what was owed'] += 1
                break
            s, t = bytearray(table(x)), bytearray(table(y)[:64 * y.Y0])
            for a in range(y.A):
                h = 64 * (1 + y.A + a) + 32
                s[h:h + 8] = t[h:h + 8] = bytes(8)
            seen['tables compared'] += 1
            if (s, x.egress, [z[:8] + z[45:48] for z in x.dlq]) != (t, y.egress, [z[:8] + z[45:48] for z in y.dlq]):
                bad.append((seed, i))
                break
    print(dict(seen), len(bad), 'differences', bad[:5])
    return not bad


def bound(n):
    """The most that hostile use of returned payments takes out of the issuer. Rate and fees are 0, every purchase is requested."""
    worst, over = collections.Counter(), 0
    for seed in range(n):
        rng = random.Random(43 * 10**9 + seed)
        limit, bad_n = 50_000, rng.randint(1, 6)
        d = dict(A=1, START_DAY=21_184, DAYS=70, N=60, I=1, RUN_TAG=1, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0, HOLD_DAYS=rng.choice((1, 7)))
        m, k, late, back = new_a(d), 0, [], collections.defaultdict(list)
        m.push(OPENRATE(1, limit, rng.randint(1, 28), 0, m.START_NS - NS))
        greedy, days = rng.random() < .7, sorted(rng.sample(range(1, 65), bad_n))
        many = rng.random() < .3
        for t in range(m.START_NS, m.END_NS + 1, DAY_NS // 4):
            m.push(TICK(t))
            led, day, room = m.ledger(0), (t - m.START_NS) // DAY_NS, m.auth(0).open_to_buy
            owed = led.posted_balance + led.confirmed_holds
            back_n = sum(y.state == 2 for _, y in m.places(0))
            if owed > limit * (1 + back_n):
                over += 1
            worst[back_n] = max(worst[back_n], owed)
            if t == m.END_NS:
                break
            if t % DAY_NS == 0 and day in days:
                for _ in range(3 if many else 1):
                    x = rng.choice((max(1, owed), max(1, owed), 99_999_999, limit, max(1, owed + 7_000), max(1, led.confirmed_holds)))
                    x = min(99_999_999, x)
                    n_ = len([1 for _ in m.places(0)])
                    m.push(PAYMENT(m, 1, n_, x, t + n_))
                    back[min(69, day + rng.choice((0, 1, 3, 10, 40, 60)))].append((n_, x, t + n_))
            if t % DAY_NS == 0:
                for n_, x, at in back.pop(day, []):
                    m.push(RETURN(m, 1, n_, x, at, t + DAY_NS // 8))
            x = room if greedy else rng.randint(1, limit)
            if 0 < x <= 99_999_999 and k < 60 and rng.random() < .8:
                h = m.P0 + k
                k += 1
                m.push(DECIDE(1, h, x, t + 1))
                m.push(RECORD(1, h, x, t + 1))
                if m.slot(h) and rng.random() < .7:
                    late.append((h, x))
            for h, x in late:
                q = m.slot(h)
                if q.state == 1:                            # only what was approved is cleared
                    m.push(PART(1, h, x, t + 2))
            late = [(h, x) for h, x in late if m.slot(h).state < 2]
    print(n, 'streams; over the bound:', over, '; most owed on a limit of 50,000 by number of returned payments:', dict(sorted(worst.items())))
    return not over


# -- the worked examples: pay_examples.py ----------------------------------------------------------------------------
VALUES = 1_803  # what the examples state, counted by the reader: a line that is lost or no longer read lowers it


def examples():
    ok = True
    for name, make in (('pay_a', new_a), ('pay_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, *err[:12], sep='\n   ')
        values = sum(c for _, c, _ in res)
        ok &= values == VALUES
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', values, '' if values == VALUES else f'and not {VALUES}')
    states = 0
    for s in ex.sections():
        if 'Run: ' in s:
            par, recs, _ = ex.records(s)
            out, k, *_ = pay_equal.compare(new_a, par, recs)
            wrong = judged(par, recs, each=1)
            states += k
            if out or wrong:
                ok = False
                print(s.split(':')[0], 'unequal' if out else '', out[:1], wrong)
    print('states of the examples equal to those without the returned payments:', states)
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n')
    return not silent


# -- misreadings -----------------------------------------------------------------------------------------------------
STUCK = "            stuck = sum(self.g(h, 32, 4) for h in self.payments(a) if self.g(h, 48, 1) == 1 and today <= self.g(h, 52, 2) + 60)\n"
DEBT = "                debt = self.g(led, 0, 8, True) + self.g(led, 8, 8, True)\n"
FIRST = "        gone = self.back(places, led, v, f)                 # money that came back frees what it had paid before new money is weighed\n"
WAITED = "            if not took and kind == 5:                      # a return waited for another payment\n                sent_back, legs, took = min(sent_back + 1, 65_535), 0, True\n"
ELSE = "        else:\n            took = said == (amount, at)\n"
LIFT = "                owed += lifted + sum(x for _, x, _, day in gone if day <= d)\n"
SUM = "                total += max(0, owed if began or failed else bought)\n"
UNPAID = "                    total += bills[c - 1][0] * (d + 1 - statement[c - 1][1])\n"
MORE = "                lifted += more\n"
KEPT = "                for k in range(c, v):\n                    bills[k][0] += more\n"
TURN = "                began, failed, total, c = failed, 0, 0, c + 1\n"
COUNTED = "            b[0] += sum(x for _, x, cycle, day in gone if day <= statement[k][2] and cycle < k + 2)\n"
STOOD = "            stood = sum(self.g(h, 4, 4) for h in all_of if self.g(h, 48, 1) == 1 and self.g(h, 52, 2) <= due)\n"
TESTED = "            if not came or due >= f or not here and due > self.g(self.stmt(a, c), 24, 4):\n"
CAP = "                if self.g(after, 32, 4) < f:\n                    least = min(least, self.g(after, 44, 4))\n"
ONE = "            if not self.g(led, 58, 2):\n                self.fee(a, least)\n                self.s(came[0], 58, 2, self.g(led, 58, 2))\n"
CYCLES = "        for c in v - 1, v:                                  # the payments of the cycle before, then those of this one\n"
FIGURES = "                struct.pack_into('<qq', self.t, self.day_at(a, e), *((owed - u, max(0, bought - u)) if is_open else (SHUT, 0)))\n"
DUE = "        stood = sum(self.g(h, 4, 4) for h in self.payments(a) if self.g(h, 48, 1) == 1 and self.g(h, 50, 2) == v)\n"
CREDIT = "                if v and self.g(self.stmt(a, v - 1), 32, 4) >= f:\n"
CLOSE = "            self.set_bill(a, c, self.g(z, 16, 8, True), self.g(z, 56, 8) * self.g(self.auth(a), 6, 2) // YEAR, was // 2)\n"
BACK = "                if f > day + 60:\n"
OVER = "        if n >= self.last_place:\n            took = False\n"
LOAD = "    # ---- the slots of the version ----\n"
FORGET = """    def load(self, table, epoch):
        super().load(table, epoch)
        for h in range(self.old, self.slots if %d else self.days0):
            %s

"""

W = [  # what is misread, then pairs of text of pay_b.py and text put in its place
    ('a return on the 61st day is accepted', (BACK, BACK.replace('60', '61'))),
    ('a return on the 60th day is refused', (BACK, BACK.replace('f > day + 60', 'f >= day + 60'))),
    ('the 60 days count from the time stamp of the payment', (BACK, BACK.replace('day + 60', 'self.g(h, 24, 8) // DAY_NS + 60'))),
    ('a return that is too late leaves no mark', ("                    self.s(h, 49, 1, marks | 1)\n", "                    pass\n")),
    ('a return only raises the balance', ("            self.live_again(a, f, gone)\n", "")),
    ('a return lifts the days from the return on', (LIFT, "                owed += lifted\n")),
    ('a return lifts the days after the credit, not the day itself', (LIFT, LIFT.replace('day <= d)', 'day < d)'))),
    ('the added interest is not in the balance of the later days', (MORE, ""), ("                due = total * rate // YEAR if began or failed else 0\n", "                due = total * rate // YEAR if began or failed else 0\n                extra = extra + due - bills[c][1]\n"), ("        failed = total = lifted = 0\n", "        failed = total = lifted = extra = 0\n"), ("        self.s(led, 40, 8, total)\n", "        lifted = extra\n        self.s(led, 40, 8, total)\n")),
    ('the added interest is not missing on the statements cut since', (KEPT, "")),
    ('the closed cycles are divided together', ("                due = total * rate // YEAR if began or failed else 0\n", "                pool_ = pool_ + (total if began or failed else 0)\n                due = pool_ * rate // YEAR - sum(b[1] for k, b in bills.items() if first_ <= k < c)\n"), ("        failed = total = lifted = 0\n", "        failed = total = lifted = pool_ = 0\n        first_ = c\n")),
    ('only the cycle of the credit is judged again', (TURN, TURN.replace('began, failed, total, c = failed,', 'began, failed, total, c = bills[c][2] * 0,'))),
    ('a cycle that began charged is judged by its own statement', (SUM, SUM.replace('began or failed', 'failed')), (UNPAID, UNPAID)),
    ('only the returned payment is missing on a statement', (UNPAID, UNPAID.replace('bills[c - 1][0]', 'min(bills[c - 1][0], sum(x for _, x, _, _ in gone))'))),
    ('new purchases bear nothing before the due day', (SUM, SUM.replace('else bought', 'else 0'))),
    ('a payment after the due day is missing on the statement too', (COUNTED, COUNTED.replace("day <= statement[k][2] and ", ""))),
    ('the interest of a closed cycle is charged again in full', ("                more = due - bills[c][1]\n", "                more = due\n")),
    ('the marks of grace stay as they were', ("        self.s(led, 57, 1, began + 2 * failed)\n", "")),
    ('the test of the minimum is never made again', ("            self.fees_again(a, f, gone)\n", "")),
    ('the test is made again in the cycle of the credit alone', (CYCLES, "        for c in (v,):\n")),
    ('a payment after the due day helps the remade test', (STOOD, STOOD.replace(" and self.g(h, 52, 2) <= due", ""))),
    ('exactly the minimum is not enough', ("known or stood >= least or", "known or stood > least or")),
    ('a test that was never made is made at the return', (TESTED, "            if not came or here and due >= f:\n")),
    ('the fee of the month before is capped by its own minimum alone', (CAP, "                pass\n")),
    ('the cap is the last minimum, due or not', (CAP, "                least = min(least, self.g(after, 44, 4))\n")),
    ('a second fee in one cycle', (ONE, "            if True:\n                had_ = self.g(led, 58, 2)\n                self.fee(a, least)\n                self.s(came[0], 58, 2, self.g(led, 58, 2))\n                self.s(led, 58, 2, min(65_535, had_ + self.g(led, 58, 2)))\n")),
    ('the fee is owed and stands on no slot', ("                self.s(came[0], 58, 2, self.g(led, 58, 2))\n", "")),
    ('the highest number carries the mark', ("            self.s(came[0], 49, 1, self.g(came[0], 49, 1) | 2)\n", "            came.reverse()\n            self.s(came[0], 49, 1, self.g(came[0], 49, 1) | 2)\n")),
    ('the due test counts payments that came back', (DUE, DUE.replace("self.g(h, 48, 1) == 1 and ", "self.g(h, 48, 1) and "))),
    ('what came back leaves the payments of the cycle', ("        self.add(led, 0, 8, sum(x for _, x, _, _ in gone))\n        return gone\n", "        self.add(led, 0, 8, sum(x for _, x, _, _ in gone))\n        self.add(led, 48, 8, -sum(x for _, x, cycle, _ in gone if cycle == v))\n        return gone\n")),
    ('nothing is held', (STUCK, "            stuck = 0\n")),
    ('the whole payment is held', (DEBT, "                debt = 0\n")),
    ('an open hold is not owed', (DEBT, "                debt = self.g(led, 0, 8, True)\n")),
    ('held money is released a day early', (STUCK, STUCK.replace('today <=', 'today <'))),
    ('money is still held when its payment has come back', (STUCK, STUCK.replace('self.g(h, 48, 1) == 1', 'self.g(h, 48, 1) > 0'))),
    ('the room is capped at the limit instead', (STUCK, "            stuck = max(0, -self.g(led, 0, 8, True) - self.g(led, 8, 8, True)) if any(self.g(h, 48, 1) == 1 and today <= self.g(h, 52, 2) + 60 for h in self.payments(a)) else 0\n")),
    ('new money is credited before the old is taken back', (FIRST, "        gone = []\n")),
    ('a used number with another amount is dropped', ("            count, total = count + 1, total + x\n", "            pass\n")),
    ('a used number with the same amount is a copy', ("            took = kind == 5 and said == (amount, at)\n", "            took = kind == 5 and x == amount\n            said = amount, at\n")),
    ('a second payment under a number takes the place', ("            took = kind == 5 and said == (amount, at)\n", "            took = kind == 5\n")),
    ('a return is matched by its amount alone', (ELSE, "        else:\n            took = x == amount\n            said = said if kind == 5 else (amount, at)\n")),
    ('a return is matched by its number alone', (ELSE, "        else:\n            took = kind == 20 or said == (amount, at)\n            said = said if kind == 5 else (amount, at)\n")),
    ('a return that waits for another payment keeps the place', (WAITED, "            if not took and kind == 5:\n                count, total = count + 1, total + x\n                kind = 0\n                sent_back -= 1\n")),
    ('a payment in the last place is credited', (OVER, "        if n > self.last_place:\n            took = False\n"), ("for h in range(base, base + self.last_place) if", "for h in range(base, base + self.last_place + 1) if")),
    ('a number behind the last place is a dead letter', ("self.old + (account - 1) * (self.last_place + 1) + min(n, self.last_place) and", "self.old + (account - 1) * (self.last_place + 1) + min(n, self.last_place) and n < self.last_place and")),
    ('the day figure is lifted to 0 before it is kept', (FIGURES, FIGURES.replace('(owed - u,', '(max(0, owed - u),'))),
    ('the day figure holds what the step itself posted', (FIGURES, FIGURES.replace('(owed - u,', '(owed,'))),
    ('a payment lowers what is missing only before the due day', (CREDIT, CREDIT.replace('>= f', '> f'))),
    ('the interest added is not in the minimum', (" + added\n", "\n")),
    ('the interest added is not on the slot', ("            self.s(h, 40, 8, lifted)\n", "            pass\n")),
    ('the interest added stands on the lowest number, whenever it was credited', ('if cycle < v][:1]:', '][:1]:')),
    ('the interest added stands on the payment credited first', ('for h in [h for h, _, cycle, _ in gone if cycle < v][:1]:', 'for h in [h for h, _, cycle, _ in sorted(gone, key=lambda g: g[3]) if cycle < v][:1]:')),
    ('the interest of a second return takes the place of the first', ("        self.add(led, 32, 8, lifted)\n", "        self.s(led, 32, 8, lifted or self.g(led, 32, 8))\n")),
    ('a return lifts the days from the time stamp on', (LIFT, LIFT.replace('for _, x, _, day in gone if day <= d', 'for h, x, _, day in gone if min(day, self.g(h, 24, 8) // DAY_NS) <= d'))),
    ('a long first cycle is read beyond the kept days', ("        d = max(statement[c - 1][0] + 1 if c else self.p.start_day, f - 92)\n", "        d = statement[c - 1][0] + 1 if c else self.p.start_day\n")),
    ('a late fee counts for the higher amount for five statements', ("[-6:]", "[-5:]")),
    ('a late fee counts for the higher amount for seven statements', ("[-6:]", "[-7:]")),
    ('the sum of refused payments has 32 bits', ("            count, total = count + 1, total + x\n", "            count, total = count + 1, (total + x) % 2**32\n")),
    ('the interest added is kept over the close', ("            self.s(led, 32, 8, 0)\n", "")),
    ('a return that waits is forgotten at a restart', (LOAD, FORGET % (0, "self.t[64 * h:64 * h + 32] = bytes(32) if self.g(h, 0, 1) == 2 else self.t[64 * h:64 * h + 32]") + LOAD)),
    ('the kept figures are forgotten at a restart', (LOAD, FORGET % (1, "self.t[64 * h:64 * h + 64] = bytes(64) if h >= self.days0 else self.t[64 * h:64 * h + 64]") + LOAD)),
]


def plant(pairs):
    src = open(pay_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted_pay')
    mod.__file__ = pay_b.__file__
    sys.modules['planted_pay'] = mod
    exec(compile(src, 'planted_pay', 'exec'), mod.__dict__)
    return mod


def misreadings(n, part=0, of=1):
    cases = [c[1:] for c in pool(n) if c[1]['R'] == R_PAYMENTS]
    kept = []
    for d, recs in cases:                                   # played once: a misreading is held against these tables
        m, at = new_a(d), []
        for r in recs:
            m.push(r)
            if r[22] == 0xFC:
                at.append(hash(table(m)))
        kept.append((at, m.egress, m.dlq))

    def shows(make, d, recs, right):
        x, i = make(d), 0
        for r in recs:
            try:
                x.push(r)
            except Exception:                               # a wrong reading may leave the range of a field
                return True
            if r[22] == 0xFC:
                if hash(table(x)) != right[0][i]:
                    return True
                i += 1
        return (x.egress, x.dlq) != right[1:]
    missed, silent = 0, []
    for what, *pairs in W[part::of]:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = []
        for (d, recs), right in zip(cases, kept):
            if 'at a restart' in what:
                stops = five.d_ok(recs)
                if lives(make, d, recs, stops) != lives(new_b, d, recs, stops):
                    hit.append((d, recs))
            elif shows(make, d, recs, right):
                hit.append((d, recs))
        found = collections.Counter()
        for c in hit[:6]:
            try:
                found.update(judged(*c, onto=(lambda d: Reborn(make, d)) if 'at a restart' in what else make))
            except Exception as e:
                found[type(e).__name__] += 1
        ex.RUNS.clear()
        shown = []
        for s in ex.sections():
            try:
                wrong = ex.example(s, make)[1]
            except Exception:
                wrong = True
            if wrong:
                shown.append(s.split(':')[0])
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):4} of {len(cases)}  {what}  (invariants, first {min(6, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [  # example, barrier at 00:00 of the day, earlier barrier or None, with the ingress, what is added to which fields, all that is named
    ('P35', '14 Jan', None, True, {('payment 0', 'refused_count'): -1, ('payment 0', 'refused_sum'): -4_000}, 'VY1 VY8'),
    ('P35', '14 Jan', None, False, {('payment 0', 'refused_count'): -1, ('payment 0', 'refused_sum'): -4_000}, None),
    ('P7', '22 Mar', None, False, {('payment 0', 'marks'): -1}, 'VY2'),
    ('P1', '23 Jan', None, False, {('payment 0', 'returned_day'): 61}, 'VY2'),
    ('P17', '28 Jan', None, False, {('LEDGER', 'cycle_payments'): -1}, 'INV-002 INV-004 VY3'),
    ('P1', '23 Jan', None, False, {('LEDGER', 'posted_balance'): -1, ('AUTH', 'open_to_buy'): 1}, 'INV-002 INV-004'),
    ('P29', '4 Jan', None, False, {('AUTH', 'open_to_buy'): 80_000}, 'VY4'),
    ('P18', '28 Jan', None, False, {('LEDGER', 'past_due'): 1}, 'VY5'),
    ('P22', '27 Feb', None, False, {('payment 0', 'fee_charged'): 400, ('LEDGER', 'cycle_late_fee'): 400, ('LEDGER', 'posted_balance'): 400, ('AUTH', 'open_to_buy'): -400}, 'VY5'),
    ('P3', '6 Feb', None, False, {('LEDGER', 'returned_interest'): 1}, 'VY6'),
    ('P3', '6 Feb', None, False, {('LEDGER', 'returned_interest'): 1, ('payment 0', 'interest_added'): 1, ('LEDGER', 'posted_balance'): 1, ('AUTH', 'open_to_buy'): -1}, None),
    ('P3', '6 Feb', None, True, {('LEDGER', 'returned_interest'): 1, ('payment 0', 'interest_added'): 1, ('LEDGER', 'posted_balance'): 1, ('AUTH', 'open_to_buy'): -1}, 'VY8 VY9'),
    ('P56', '6 Mar', None, True, {('payment 0', 'interest_added'): -637, ('payment 1', 'interest_added'): 637}, 'VY8'),
    ('P56', '6 Mar', None, False, {('payment 0', 'interest_added'): -637, ('payment 1', 'interest_added'): 637}, None),
    ('P20', '28 Jan', None, True, {('payment 0', 'marks'): -2, ('payment 1', 'marks'): 2, ('payment 0', 'fee_charged'): -2_500, ('payment 1', 'fee_charged'): 2_500}, 'VY8'),
    ('P3', '26 Jan', None, True, {('history 8', 'balance0'): 1}, 'VY7'),
    ('P3', '26 Jan', None, False, {('history 8', 'balance0'): 1}, None),
    ('P36', '13 Jan', None, True, {('payment 0', 'paid_ns'): 1}, 'VY8'),
    ('P3', '6 Feb', None, True, {('LEDGER', 'interest_sum'): 309_300}, 'VY9'),
    ('P3', '6 Feb', None, False, {('LEDGER', 'interest_sum'): 309_300}, None),
    ('P1', '25 Jan', '23 Jan', False, {('payment 0', 'returned_day'): 1}, 'VY10'),
]


def planted():
    ok = True
    for name, day, before, ingress, edits, want in PLANTED:
        r = ex.Run(new_a, ex.named(int(name[1:])))
        m, old = new_a(r.par), []
        h = inv.History(m)
        at, early = (ex.when(x + ' 00:00', r.par) if x else None for x in (day, before))
        for q in r.recs:
            h.feed(q, m.push(q))
            if q[22] == 0xFF and u(q, 8, 8) == early:
                old = [inv.snap(m)]
            if q[22] == 0xFF and u(q, 8, 8) == at:
                break
        right = inv.check(m, old, h)
        for (slot, f), v in edits.items():
            s = m.slot(m.H0 + int(slot.split()[1])) if slot.startswith('history') else m.slot(r.slot(slot))
            setattr(s, f, getattr(s, f) + v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        ok &= not right and got == (want or '').split()
        print(name, day, edits, 'with' if ingress else 'without', 'ingress; right:', right or 'silent', 'planted:', *(got or ['silent']))
    return ok


# -- vectors ---------------------------------------------------------------------------------------------------------
def write(n):
    out, seen = [], collections.Counter()

    def add(name, d, recs):
        runs = [lives(make, d, recs, []) for make in (new_a, new_b)]
        assert runs[0][1:] == runs[1][1:], name
        m = new_a(d)
        m.load(runs[0][1], 0)
        census(m, recs, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for s in ex.sections():
        if 'Run: ' in s:
            d, recs, _ = ex.records(s)
            if len(recs) < 300:
                add(s.split(':')[0], d, recs)
    for name, d, recs in pool(20 * n):
        if sum(v['name'][0] in 'ma' for v in out) >= n:
            break
        if d['R'] == R_PAYMENTS and len(recs) <= 500:
            add(name, d, recs)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records;', os.path.getsize(os.path.join(HERE, 'vectors.json')), 'bytes', dict(seen))
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            if {**v, **five.pack(lives(make, d, recs, []), recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [200])), 'same': lambda: same(*(arg or [100])), 'bound': lambda: bound(*(arg or [300])),
          'misreadings': lambda: misreadings(*(arg or [40])), 'examples': examples, 'raised': raised, 'planted': lambda: planted(),
          'write': lambda: write(*(arg or [20])), 'vectors': lambda: vectors()}[cmd]()
    sys.exit(not ok)
