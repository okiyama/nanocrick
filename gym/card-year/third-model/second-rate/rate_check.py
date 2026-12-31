"""Compares rate_a and rate_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 rate_check.py compare [N [FIRST]]  N mixed, N // 4 regular, N // 4 late and N // 4 credit streams: the addressed slot after
                                 every data record, the table after every control record, the outputs at the end and the statements as text;
                                 the invariants at every CHECKPOINT; a restart after every barrier, and after 4 of them alone, from
                                 the bytes of the table; version 8 beside this version without offers (OFFER-003, OFFER-004)
python3 rate_check.py split      the division of the payments of a cycle: by the cents one by one, by both models, by the conditions
                                 of VA1, for every small case and at the edges; one cent moved is always seen
python3 rate_check.py misreadings [N [K M]]  wrong readings planted in rate_b.py (with K and M every M-th from the K-th on): in how
                                 many of N streams each shows, which invariants reject the wrong tables of the first 8, and which
                                 worked examples it breaks; fails when one shows on no stream or breaks no example
python3 rate_check.py examples   both models against ../../../../docs/intent/gym/card-year/rules/second-rate-examples.md
python3 rate_check.py raised     raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 rate_check.py planted    wrong values in the table of an example; one invariant has to name them, and no other
python3 rate_check.py write [N], vectors   writes vectors.json from N streams, the examples first and then six credit streams; both
                                 models against it
"""
import collections
import itertools
import json
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
import rate_a
import rate_b
import rate_examples as ex
import rate_invariants as inv
import rate_streams
from rate_a import RV, u
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_check as five                                  # the comparison tools of versions 4 and 5

life = five.life
life.NAMES['OFFERS'] = 'offers'
new_a = lambda d, mod=rate_a: mod.Model(**d)
new_b = lambda d, mod=rate_b: mod.Card(mod.Params(**{life.NAMES[k]: v for k, v in d.items()}))
table = five.table


def judged(d, recs, onto=None):
    """Violated lines at every barrier. onto: the table of this model is judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    for r in recs:
        h.feed(r, m.push(r))
        if other:
            other.push(r)
        if r[22] == 0xFF:
            keep, eg = None, m.egress
            if other:
                t, keep = table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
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


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *rate_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *rate_streams.regular(seed)
    for seed in range(first, first + n // 4):
        yield f'late {seed}', *rate_streams.late(seed)
    for seed in range(first, first + n // 4):
        yield f'credit {seed}', *rate_streams.credit(seed)


def texts(a, b):
    """The statements of both models as text."""
    return [[rate_a.shown(a, z, c) for c in range(min(a.C, a.ledger(z).cycles_closed))] for z in range(a.A)], [b.texts(z) for z in range(a.A)]


def differs(a, b, recs):
    at = life.differ(a, b, recs)
    if at is None and a.R >= 8:
        x, y = texts(a, b)
        return None if x == y else 'text'
    return at


def lives(make, d, recs, stops):
    """The run in lives that end after the CHECKPOINTs at the indices `stops`, each from the bytes of the last table."""
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def census(m, seen):
    """What happened to the offers of a run, from its statements."""
    for a in range(m.A):
        o, k = m.offer(a), min(m.C, m.ledger(a).cycles_closed)
        seen['offers ' + ('none', 'running', 'ended', 'refused, not open', 'refused, rate')[o.state]
             + (' promotional' if o.offer_kind == 1 else ' deferred' if o.offer_kind else '')] += 1
        for c in range(k):
            t, z = m.statement(a, c), m.offer_statement(a, c)
            if not z.status:
                continue
            seen['statements with an offer'] += 1
            seen['both balances on one statement'] += z.offer_balance > 0 and t.new_balance > z.offer_balance
            y, x = m.statement(a, c - 1) if c else None, m.offer_statement(a, c - 1) if c else None
            own = rate_a.charges(m, a, c)
            seen['offer interest charged'] += own[1] > 0
            seen['accrued interest charged'] += own[2] > 0
            seen['a minimum decided by accrued interest'] += own[2] > 0 and 2_500 < t.minimum_due < t.new_balance
            if y:
                S, O = max(0, y.new_balance - x.offer_balance), x.offer_balance
                seen['grace kept on the standard part with the offer part open'] += S > 0 and not t.flags & 2 and t.payments < S + O
                seen['grace lost on the standard part, kept on the offer part'] += bool(t.flags & 2) and O > 0 and o.offer_kind == 1 and not z.flags
                seen['grace lost on the offer part alone'] += bool(z.flags) and not t.flags & 2 and S > 0
                seen['a cycle in the turn with both parts'] += S > 0 and O > 0 and o.offer_kind == 2 and t.closing_day <= o.end_day <= rate_a.later(t.closing_day, m.auth(a).cycle_day, 1)
                seen['payments beyond the statement, with new debits of both'] += t.payments > S + O and z.offer_purchases > 0 and t.purchases > z.offer_purchases
        for q in (m.approval(a, n) for n in range(m.N)):
            seen['purchases of an offer'] += bool(q.flags & 16)
            seen['of them without a confirmed approval'] += bool(q.flags & 16) and not (q.legs & 1 and q.response == 1)


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = new_a(d), new_b(d)
        with rate_streams.Shared() as met:
            at = differs(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen['streams at R %d%s' % (d['R'], ', OFFERS %d' % d['OFFERS'] if d['R'] == RV else '')] += 1
        if d['R'] == RV:
            if a.OFFERS:
                census(a, seen)
                for what, k in zip(('in an ordinary cycle', 'in the last two cycles'), met):
                    seen['a credit too small for new debits of both, ' + what] += k
                    seen['streams with one, ' + what] += k > 0
            if name[0] == 'r':                              # a regular stream leaves no dead letter
                bad += [(name, 'dead letters')] * bool(a.dlq)
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in rng.sample(at, min(len(at), 4)):
                    seen['restarts alone'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                seen['restarts in a row'] += len(at)
                if lives(make, d, recs, at) != whole:
                    bad.append((name, 'restart after every barrier'))
            old = {k: v for k, v in d.items() if k != 'OFFERS'} | {'R': 8}
            first_offer = new_a(old).slot_count
            plain = [r for r in recs if r[22] != 1 or u(r, 20, 2) != 16 and u(r, 16, 4) < first_offer]
            for offers, stream in ((0, recs), (1, plain)):
                for make in (new_a, new_b):
                    x, y = make(old), make({**d, 'OFFERS': offers})
                    for i, r in enumerate(stream):
                        x.push(r), y.push(r)
                        if r[22] == 0xFF or i == len(stream) - 1:
                            seen[f'barriers of version 8 beside this version, OFFERS {offers}'] += 1
                            t = table(y)
                            if (table(x), x.egress, x.dlq) != (t[:64 * first_offer], y.egress, y.dlq) or any(t[64 * first_offer:]):
                                bad.append((name, 'like version 8', offers, i))
                                break
        if total % 25 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def cents(P, S, O, m, turned):
    """12 CFR 1026.53 cent by cent: a cent of the minimum goes to the offer while it has one, any other to the dearer balance or, in
    the turn, to the offer; to the other balance where the first has none."""
    left = {'S': S, 'O': O}
    for k in range(min(P, S + O)):
        order = 'OS' if k < m or turned else 'SO'
        left[order[0] if left[order[0]] else order[1]] -= 1
    return O - left['O'], S - left['S']


def split():
    tried = moved = 0
    small = itertools.product(range(12), range(6), range(6), range(6), (False, True))
    big = ((P, S, O, m, t) for S in (0, 1, 20_000, 2**57) for O in (0, 1, 1_500, 2_500, 50_000, 2**57) for m in (0, 1, 2_500, 99_999_999) if m <= S + O
           for P in sorted({max(0, x + e) for x in (0, m, S, O, S + m, O + m, S + O, S + min(m, O)) for e in (-1, 0, 1)}) for t in (False, True))
    for P, S, O, m, turned in itertools.chain(small, big):
        if m > S + O:
            continue
        P, tried = min(P, S + O), tried + 1
        got = rate_a.split(P, S, O, m, turned)
        lead = min(m, O)
        rest = {'O': O - lead, 'S': S - m + lead}
        row = [('O', lead), ('S', m - lead)] + [(w, rest[w]) for w in ('OS' if turned else 'SO')]
        left, _ = rate_b.lay(row, P)
        good = [q for q in (range(P + 1) if P < 100 else {got[0] + e for e in (-2, -1, 0, 1, 2)} | {0, lead, O, P, P - S}) if inv.ordered(q, P, S, O, m, turned)]
        assert got == (O - left['O'], S - left['S']) and good == [got[0]], (P, S, O, m, turned, got, left, good)
        assert P > 100 or got == cents(P, S, O, m, turned)
        moved += 1
    print(tried, 'divisions: the same by both models and cent by cent, and the only ones that the conditions of VA1 allow')
    return True


# -- the worked examples: rate_examples.py ---------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('rate_a', new_a), ('rate_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, *err[:12], sep='\n   ')
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one and rows taken out;', len(silent), 'not noticed', *silent[:20], sep='\n')
    return not silent


# -- misreadings -----------------------------------------------------------------------------------------------------
MEMBER = "x >= self.g(o, 4, 4) and self.g(o, 12, 2) <= self.p.start_day - 1 + s // 86_400 <= self.g(o, 14, 2)"
CLAIM = "                x, s = (asked, at) if legs & 1 and self.g(h, 49, 1) == 1 else (claimed, by)\n"
ONCE = "            if self.g(h, 56, 4):\n                self.side = self.g(h, 50, 1) >> 4\n"
TURN = "        turn = self.state(a) == RUNNING and self.g(o, 1, 1) == 2 and self.g(o, 16, 2) <= months(first, self.g(self.auth(a), 1, 1), 1)\n"
ORDER = "        order = 'OS' if turn else 'SO'\n"
LEAD = "        row = [('O', lead), ('S', least - lead)]\n        part['O'] -= lead\n        part['S'] -= least - lead\n"
THEN = "            then, _ = lay(row, had)\n            now, _ = lay(row, had + paid)\n"
OPEN = "            open_ = {'O': offer - then['O'] + mine, 'S': max(0, whole - offer) - then['S'] + others}\n"
REST = "            rest, _ = lay([(w, open_[w]) for w in order], over)\n"
OWN = "            q2, own = self.cost(o, 24, 11, self.g(o, 2, 2))\n"
CLIFF = "                if left and saved:\n"
CHARGE = "                    due = saved // YEAR * rate + saved % YEAR * rate // YEAR\n"
JOIN = "                    whole += due\n                    i += due\n"
BOTH = "            whole += own\n            i += own\n"
PARTS = "        for unpaid, h, mark, total in (left['S'], led, 57, 40), (left['O'], o, 11, 24):\n"
BACK = "                    self.add(h, total, 8, unpaid * (d + 1 - self.g(z, 28, 4)))\n"
NEXT = "            self.s(o, 11, 1, self.g(o, 11, 1) >> 1)\n"
FRESH = "        for days, late, late_mine in (n - ends_here, fresh, mine), (int(ends_here), 0, 0):\n"
ITS = "            its = min(all_, max(0, offer - late_mine))\n"
HOLD = "            self.add(led, 40, 8, days * (all_ - its if self.g(led, 57, 1) else max(0, bought)))\n"
GROWS = "                self.add(o, 56, 8, days * its)\n"
KEEP = "            struct.pack_into('<qqq', self.t, 64 * o + 40, offer, 0, saved)\n"
OVER = "                self.s(o, 10, 2, ENDED)\n                self.s(o, 56, 8, 0)\n                self.new[led] = 0\n"
DAYS = "                self.s(o, 12, 6, months(w, day, 0) + 1 | months(w, day, n) << 16 | months(w, day, n + f) << 32)\n"
FIRST = "                if not self.g(h, 0, 1):\n"
SPLIT = "            half, _ = lay([(w, open_[w]) for w in %r], max(0, offer - whole))\n            rest, _ = lay([(w, half[w]) for w in order], over - max(0, offer - whole))\n"
SHOWN = "            if d + 1 >= self.g(o, 12, 2):\n"
WRITE = "self.ostmt(a, c), offer, bought,"
METHOD = "\n    def run_to(self, a, d):\n"
FORGET = "    def load(self, table, epoch):\n        super().load(table, epoch)\n        for a in range(self.p.a):\n            self.s(self.o0 + a, %d, %d, 0)\n        return self\n"

W = [  # what is misread, then pairs of text of rate_b.py and text put in its place
    ("a purchase belongs by the day it is posted", (MEMBER, MEMBER.replace("self.p.start_day - 1 + s // 86_400", "(self.S - 1) // DAY_NS"))),
    ("a purchase belongs by the day of its clearing", (CLAIM, CLAIM.replace("(asked, at)", "(asked, by)"))),
    ("the least amount is asked of the clearing", (CLAIM, CLAIM.replace("(asked, at)", "(claimed, at)"))),
    ("a purchase of exactly the least amount does not belong", (MEMBER, MEMBER.replace("x >=", "x >"))),
    ("the window ends before its last day", (MEMBER, MEMBER[:-len("<= self.g(o, 14, 2)")] + "< self.g(o, 14, 2)")),
    ("the window begins when the offer is received", (MEMBER, MEMBER.replace("self.g(o, 12, 2) <=", "0 <="))),
    ("a purchase without an approval never belongs", (CLAIM, CLAIM.replace("(claimed, by)", "(0, 0)"))),
    ("a declined request decides like an approved one", (CLAIM, CLAIM.replace(" and self.g(h, 49, 1) == 1", ""))),
    ("the amount of a declined request decides", (CLAIM, CLAIM.replace("(claimed, by)", "(asked or claimed, by)"))),
    ("every part of a purchase is judged anew", (ONCE, "            if False:\n                pass\n")),
    ("a part posted after the window is standard", (ONCE, "            if self.g(h, 56, 4):\n                self.side = self.g(h, 50, 1) >> 4 and int((self.S - 1) // DAY_NS <= self.g(self.o0 + a, 14, 2))\n")),
    ("the minimum goes to the dearer balance", (LEAD, "        lead = least - min(least, part['S'])\n        row = [('S', least - lead), ('O', lead)]\n        part['O'] -= lead\n        part['S'] -= least - lead\n")),
    ("the whole payment goes to the dearer balance", ("        lead = min(least, part['O'])\n", "        lead = least = 0\n")),
    ("what is above the minimum goes to the offer first", (ORDER, "        order = 'OS'\n")),
    ("deferred interest has no turn", (TURN, "        turn = False\n")),
    ("the turn is the last cycle alone", (TURN, TURN.replace("1, 1), 1)", "1, 1), 0)"))),
    ("the turn is the last three cycles", (TURN, TURN.replace("1, 1), 1)", "1, 1), 2)"))),
    ("a promotional rate has the turn too", (TURN, TURN.replace(" and self.g(o, 1, 1) == 2", ""))),
    ("every payment is divided by itself", (THEN, "            then, _ = lay(row, 0)\n            now, _ = lay(row, paid)\n")),
    ("a payment is divided in proportion", (THEN, THEN + "            if paid <= sum(then.values()) and sum(then.values()):\n                x = paid * then['O'] // sum(then.values())\n                now = {'O': then['O'] - x, 'S': then['S'] - paid + x}\n")),
    ("what is over goes to the offer first", (REST, REST.replace("for w in order", "for w in 'OS'"))),
    ("a credit goes to the offer first", (REST, SPLIT % 'OS')),
    ("a credit goes to the standard debits first in the last two cycles", (REST, SPLIT % 'SO')),
    ("a debit of the offer is not lowered by what is over", (OPEN, OPEN.replace(" + mine, 'S'", ", 'S'")), ("            self.s(o, 40, 8, now['O'] + rest['O'])\n", "            self.s(o, 40, 8, now['O'] + rest['O'] + mine)\n")),
    ("the offer is charged at the standard rate", (OWN, OWN.replace("self.g(o, 2, 2)", "rate"))),
    ("both sums are divided at once", (OWN, OWN + "            own = (q * rate + q2 * self.g(o, 2, 2)) // YEAR - i\n")),
    ("the offer balance bears the standard rate as well", (HOLD, HOLD.replace("all_ - its", "all_"))),
    ("accrued interest is charged though nothing is left", (CLIFF, "                if saved:\n")),
    ("one cent left is forgiven", (CLIFF, "                if left > 1 and saved:\n")),
    ("the accrued interest is charged on what is left", (CHARGE, CHARGE + "                    due = min(due, left)\n")),
    ("the accrued interest is charged at the end of every cycle", (KEEP, KEEP.replace("0, saved)", "0, 0)"))),
    ("nothing accrues on the last day", (GROWS, "                self.add(o, 56, 8, (days - (days > 0 and d >= self.g(o, 16, 2) and ends_here == (late_mine == 0 and days == 1))) * its)\n")),
    ("nothing accrues while grace is kept", (GROWS, "                self.add(o, 56, 8, days * its * (self.g(led, 57, 1) > 0))\n")),
    ("the accrued interest is left out of the minimum", (JOIN, "                    whole += due\n")),
    ("the offer's interest is left out of the minimum", (BOTH, "            whole += own\n")),
    ("the offer's interest is charged in grace", (OWN, "            self.s(o, 11, 1, self.g(o, 11, 1) | 4)\n" + OWN + "            self.s(o, 11, 1, self.g(o, 11, 1) & 3)\n")),
    ("grace on the standard balance needs the whole statement", (PARTS, PARTS.replace("(left['S'], led", "(left['S'] + left['O'], led"))),
    ("grace on the offer goes with the standard balance", (PARTS, PARTS.replace("(left['O'], o", "(left['O'] * (left['S'] > 0), o"))),
    ("the offer's unpaid part costs nothing for the days before", (BACK, BACK.replace("unpaid *", "unpaid * (h == led) *"))),
    ("the offer's unpaid part counts at the standard rate", (BACK, BACK.replace("self.add(h, total", "self.add(led, 40"))),
    ("grace on the offer comes back with the next statement", (NEXT, "            self.s(o, 11, 1, 0)\n")),
    ("purchases of the offer cost from the day of the step", (FRESH, FRESH.replace("fresh, mine)", "fresh, 0)"))),
    ("one cent lies on the standard balance while a day is added", (ITS, "            its = max(0, min(all_, max(0, offer - late_mine)) - 1)\n")),
    ("each balance has its own floor", (ITS, "            its = max(0, offer - late_mine)\n"), (HOLD, HOLD.replace("all_ - its", "max(0, whole - offer - late + late_mine)"))),
    ("the offer ends a cycle early", (DAYS, DAYS.replace("n + f)", "n + f - 1)"))),
    ("the offer ends its cycles after its first day", (DAYS, DAYS.replace("n + f)", "f)"))),
    ("the window is one cycle longer", (DAYS, DAYS.replace("months(w, day, n) <<", "months(w, day, n + 1) <<"))),
    ("the offer is taken in on the day of the TICK", ("            au, w = self.auth(a), (self.S - 1) // DAY_NS\n", "            au, w = self.auth(a), self.S // DAY_NS\n")),
    ("an offer at the standard rate runs", ("            elif self.g(au, 6, 2) <= self.g(o, 2, 2):\n", "            elif self.g(au, 6, 2) < self.g(o, 2, 2):\n")),
    ("a second offer replaces the first", (FIRST, "                if True:\n")),
    ("an offer waits for its account", ("                self.s(o, 10, 1, NOT_OPEN)\n", "                pass\n")),
    ("five further cycles are accepted", ("range(6, 37)", "range(5, 37)")),
    ("a window of 13 cycles is accepted", ("range(1, 13)", "range(1, 14)")),
    ("byte 73 of an offer is not checked", ("rec[73:] == bytes(55)", "rec[74:] == bytes(54)")),
    ("the OFFER slot of another account is accepted", ("h == self.o0 + acc - 1", "self.o0 <= h < self.z0")),
    ("a deferred offer may name a rate", ("kind == 2 and rate == 0", "kind == 2 and rate <= 10_000")),
    ("what the step of the end posted costs from its first day", (OVER, OVER.replace("                self.new[led] = 0\n", "                self.fresh[led] = self.fresh.get(led, 0) - mine_\n                self.new[led] = 0\n")),
     (OWN, OWN + "            mine_ = self.new.get(led, 0)\n")),
    ("the statement of the end still shows the offer", (WRITE, "self.ostmt(a, c), left, bought,")),
    ("the first statement of an offer is that of its first day", (SHOWN, "            if d >= self.g(o, 12, 2):\n")),
    ("the accrued sum is kept beside the table", (METHOD, "\n" + FORGET % (56, 8) + METHOD)),
    ("the offer's grace is kept beside the table", (METHOD, "\n" + FORGET % (11, 1) + METHOD)),
    ("the text names the whole statement as the interest-free amount", ("                    need = b if ahead else b - offer + min(offer, self.g(z, 44, 4))\n", "                    need = b\n")),
    ("the text warns on the last statement alone", ("day < end <= months(day + 1, self.g(self.auth(a), 1, 1), 1)", "day < end <= months(day + 1, self.g(self.auth(a), 1, 1), 0)")),
    ("the text gives the last notice though nothing is left", ("bool(ahead and offer)", "bool(ahead)")),
    ("the text counts the interest of a year by the day of the cut", ("            if date(day).year != year:\n                year, total = date(day).year, 0\n", "            if date(self.g(z, 28, 4)).year != year:\n                year, total = date(self.g(z, 28, 4)).year, 0\n")),
    ("the text leaves the offer out of the year's total", ("            total += i + own + due_now\n", "            total += i\n")),
]


def plant(pairs):
    src = open(rate_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted16')
    mod.__file__ = rate_b.__file__
    sys.modules['planted16'] = mod
    exec(compile(src, 'planted16', 'exec'), mod.__dict__)
    return mod


def misreadings(n, part=0, of=1):
    cases = [c[1:] for c in pool(n) if c[1]['R'] == RV and c[1]['OFFERS']]
    good = [new_a(d) for d, _ in cases]                     # played once: a misreading is held against its tables
    kept = []
    for m, (d, recs) in zip(good, cases):
        at = []
        for r in recs:
            m.push(r)
            if r[22] == 0xFC:
                at.append(hash(table(m)))
        kept.append((at, m.egress, m.dlq))
    missed, silent = 0, []

    def shows(make, d, recs, m, right):
        x, i = make(d), 0
        for r in recs:
            x.push(r)
            if r[22] == 0xFC:
                if hash(table(x)) != right[0][i]:
                    return True
                i += 1
        return (x.egress, x.dlq) != right[1:] or len(set(map(str, texts(m, x)))) > 1
    for what, *pairs in W[part::of]:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit, tried = [], len(cases)
        for (d, recs), m, right in zip(cases, good, kept):
            if 'beside the table' in what:                  # shows only after a restart
                at = five.d_ok(recs)
                if lives(make, d, recs, at) != lives(new_b, d, recs, at):
                    hit.append((d, recs))
            elif shows(make, d, recs, m, right):
                hit.append((d, recs))
        if not hit:                                         # a rare one: further streams, up to the first that shows it
            for _, d, recs in itertools.islice(pool(8 * n), n, None):
                tried += 1
                if differs(new_a(d), make(d), recs) is not None:
                    hit.append((d, recs))
                    break
        found = collections.Counter(v for c in hit[:8] for v in judged(*c, onto=make))
        ex.RUNS.clear()
        shown = [s.split(':')[0] for s in ex.sections() if ex.example(s, make)[1]]
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):4} of {tried}  {what}  (invariants, first {min(8, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {len(shown)}, {' '.join(shown[:9]) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [  # example, barrier at 00:00 of the day, earlier barrier or None, with the ingress, what is added to which fields, what must be named
    ('T1', '2 Mar', None, False, {('O2', 'offer_paid'): 1, ('O2', 'offer_balance'): -1, ('offer', 'offer_balance'): -1}, 'VA1'),
    ('T1', '2 Mar', None, False, {('O2', 'offer_paid'): -1, ('O2', 'offer_balance'): 1, ('offer', 'offer_balance'): 1}, 'VA1'),
    ('T1', '26 Feb', None, False, {('offer', 'offer_balance'): -1}, 'VA1'),
    ('T23', '2 Jul', None, False, {('O6', 'offer_paid'): -1, ('O6', 'offer_balance'): 1, ('offer', 'offer_balance'): 1}, 'VA1'),
    ('T9', '2 Mar', None, True, {('O2', 'offer_paid'): 1, ('O2', 'offer_balance'): -1, ('offer', 'offer_balance'): -1}, 'VA5'),
    ('T9', '2 Mar', None, False, {('O2', 'offer_paid'): 1, ('O2', 'offer_balance'): -1, ('offer', 'offer_balance'): -1}, None),
    ('T15', '2 Mar', None, False, {('approval 0', 'flags'): 16}, 'VA2'),
    ('T15', '2 Mar', None, False, {('approval 1', 'flags'): -16}, 'VA2'),
    ('T15', '2 Mar', None, False, {('approval 8', 'flags'): -16}, 'VA2'),
    ('T3', '2 Mar', None, False, {('O2', 'offer_balance'): 1, ('offer', 'offer_balance'): 1}, 'VA3'),
    ('T5', '26 Feb', None, False, {('ledger', 'grace'): -2}, 'VA4'),
    ('T5', '26 Feb', None, False, {('offer', 'grace'): -2}, 'VA4'),
    ('T1', '26 Feb', None, True, {('offer', 'offer_interest_sum'): 1}, 'VA5'),
    ('T1', '26 Feb', None, False, {('offer', 'offer_interest_sum'): 1}, None),
    ('T28', '20 Jan', None, True, {('offer', 'accrued_sum'): -20_000}, 'VA5'),
    ('T28', '20 Jan', None, False, {('offer', 'accrued_sum'): -20_000}, None),
    ('T21', '2 Apr', None, False, {('O2', 'accrued_sum'): -3_000_000}, 'VA6'),
    ('T1', '26 Feb', None, False, {('offer', 'end_day'): 1}, 'VA7'),
    ('T1', '26 Feb', None, False, {('offer', 'accrued_sum'): 1}, 'VA7'),
    ('T29', '2 Feb', None, False, {('offer', 'least_amount'): 1}, 'VA7'),
    ('T17', '2 Aug', None, False, {('offer', 'grace'): 1}, 'VA7'),
    ('T1', '2 Mar', None, False, {('S2', 'minimum_due'): 1}, 'INV-030'),
]


def planted():
    ok = True
    for name, day, before, ingress, edits, want in PLANTED:
        d, recs, _ = ex.records(ex.named(name[1:]))
        m, old = new_a(d), []
        h = inv.History(m)
        at, early = (ex.when(x + ' 00:00', d) if x else None for x in (day, before))
        for r in recs:
            h.feed(r, m.push(r))
            if r[22] == 0xFF and u(r, 8, 8) == early:
                old = [inv.snap(m)]
            if r[22] == 0xFF and u(r, 8, 8) == at:
                break
        right = inv.check(m, old, h)
        for (slot, f), v in edits.items():
            s = ex.slot(m, slot)
            setattr(s, f, getattr(s, f) + v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        ok &= not right and got == ([want] if want else [])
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
        if d['R'] == RV and d['OFFERS']:
            census(m, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        if ex.is_run(sec):
            d, recs, _ = ex.records(sec)
            add(sec.split(':')[0], d, recs)
    for name, d, recs in itertools.chain(((f'credit {k}', *rate_streams.credit(k)) for k in range(6)), pool(20 * n)):
        if len(out) >= n:
            break
        if len(recs) <= 900:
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
            run = lives(make, d, recs, [])
            if {**v, **five.pack(run, recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [200])), 'split': split, 'misreadings': lambda: misreadings(*(arg or [60])), 'examples': examples,
          'raised': raised, 'planted': lambda: planted(), 'write': lambda: write(*(arg or [60])), 'vectors': lambda: vectors()}[cmd]()
    sys.exit(not ok)
