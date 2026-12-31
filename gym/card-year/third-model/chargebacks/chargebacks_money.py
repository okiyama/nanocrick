"""One purchase and every way its money comes back: refunds, credits of disputes, chargebacks, answers, silence, late parts.

The rules about one purchase (chargebacks-design.md section 8) without the year around them: no statement, no day. Refunds and the
positions of the banks are here, which models A and B do not have. Said twice, in ways that share nothing: `Moves` books what every
event moves; `Stands` keeps the list of events' amounts alone and works out from it, at every moment, where the money has to be.

python3 chargebacks_money.py          every order of a set of events, for some amounts: both ways equal, and nobody paid twice
python3 chargebacks_money.py orders   the orderings of the design, step by step
python3 chargebacks_money.py planted  wrong rules: each has to break one of the statements"""
import itertools
import sys

UPHELD, DENIED = 1, 2


class Moves:
    """What each event moves. bank: what the issuer owes the merchant's bank; owes: what the cardholder owes for the purchase."""
    def __init__(self, posted, wrong=()):
        self.posted, self.wrong = posted, wrong
        self.refunds = self.debits = self.standing = self.given_up = self.taken = 0
        self.bank, self.owes = posted, posted
        self.claims, self.cbs, self.back = {}, {}, 0        # back: given up and owed back to the bank already
        self.dispute_credit = 0
        self.refused = False

    left = property(lambda s: max(0, s.posted - s.refunds - s.standing))

    def post(self, x):
        self.posted += x
        self.bank += x
        self.owes += x
        self.settle()

    def claim(self, k, x):
        room = self.left - sum(self.claims.values())
        if room > 0 and k not in self.claims:
            self.claims[k] = min(x, room)
            self.settle()

    def verdict(self, k, x):
        if k not in self.claims:
            return
        d = self.claims.pop(k)
        x = min(x, d)
        if 'a dispute ends with its verdict alone' not in self.wrong:
            x = max(x, min(d, self.given_up - self.standing))
        if 'a dispute credits what it found, whatever is left' not in self.wrong:
            x = min(x, self.left)
        self.credit(x)
        self.dispute_credit += x
        self.settle()

    def credit(self, x):
        x = max(0, x)
        self.standing += x
        self.owes -= x

    def refund(self, x):
        self.refunds += x
        self.owes -= x
        self.bank -= x
        debit = min(self.standing, max(0, self.refunds + self.standing - self.posted))
        if 'no debit after a refund' not in self.wrong:
            self.standing -= debit
            self.owes += debit
            self.debits += debit
        self.settle()

    def charge_back(self, k, x, dispute=False):
        applied = sum(c[0] for c in self.cbs.values()) + self.taken_out()
        room = self.posted - self.refunds - applied
        if dispute:
            held = self.given_up - self.back + sum(c[0] for c in self.cbs.values())
            room = min(room, self.standing - held) if 'a dispute is recovered although the money is held' not in self.wrong else room
            room = min(room, self.dispute_credit)
        self.refused = x > room or x < 1
        if not self.refused:
            self.cbs[k] = [x, dispute]
            self.bank -= x

    def taken_out(self):
        return self.done if hasattr(self, 'done') else 0

    def end(self, k, answer):
        if k not in self.cbs:
            return
        x, _ = self.cbs.pop(k)
        answer = min(answer, x)
        self.done = self.taken_out() + x
        self.taken += answer
        self.bank += answer
        self.given_up += x - answer
        open_claims = 0 if 'claims are not left aside' in self.wrong else sum(self.claims.values())
        x = min(self.given_up - self.standing, self.left - open_claims)
        if 'credited again although a dispute credited it' in self.wrong:
            x = min(self.given_up, self.left + self.standing)
        self.credit(x)
        self.settle()

    def settle(self):
        """What the issuer holds from ended exchanges above the credits it stands for goes back."""
        if 'the issuer keeps what is above its credits' in self.wrong:
            return
        may = self.standing + min(sum(self.claims.values()), self.left)
        surplus = max(0, self.given_up - may) - self.back   # below 0 when a later part or claim gives the money a purpose again
        self.back += surplus
        self.bank += surplus

    def figures(self):
        return self.owes, self.standing, self.bank


class Stands:
    """Nothing is booked: the history is read again from its start at every question."""
    def __init__(self, posted):
        self.log = [('post', posted)]

    def __getattr__(self, what):
        return lambda *x: self.log.append((what, *x))

    def figures(self):
        posted = refunds = 0
        credits, open_, ended, claims = [], {}, [], {}
        for what, *x in self.log:
            stood = sum(credits)
            if what == 'post':
                posted += x[0]
            elif what == 'claim':
                free = posted - refunds - stood - sum(claims.values())
                if free > 0 and x[0] not in claims:
                    claims[x[0]] = min(x[1], free)
            elif what == 'refund':
                refunds += x[0]
                if refunds + stood > posted:                # credits give way to refunds
                    credits = [max(0, posted - refunds)]
            elif what == 'charge_back':
                k, y, dispute = (*x, False)[:3]
                out = sum(open_.values()) + sum(a for a, _ in ended)
                kept = sum(a - b for a, b in ended)
                if dispute:
                    kept = min(kept, stood + min(sum(claims.values()), max(0, posted - refunds - stood)))
                    ok = y <= stood - kept - sum(open_.values()) and y <= self.by_disputes()
                else:
                    ok = True
                if ok and 0 < y <= posted - refunds - out:
                    open_[k] = y
            elif what == 'end' and x[0] in open_:
                y = open_.pop(x[0])
                ended.append((y, min(y, x[1])))
                gone = sum(a - b for a, b in ended)
                target = min(gone, posted - refunds - sum(claims.values()))
                credits.append(max(0, target - stood))
            elif what == 'verdict' and x[0] in claims:
                d = claims.pop(x[0])
                gone = sum(a - b for a, b in ended)
                credits.append(max(0, min(posted - refunds - stood, max(min(x[1], d), min(d, gone - stood)))))
        stood = sum(credits)
        gone = sum(a - b for a, b in ended)
        kept = min(gone, stood + min(sum(claims.values()), max(0, posted - refunds - stood)))
        return posted - refunds - stood, stood, posted - refunds - sum(open_.values()) - kept

    def by_disputes(self):
        """What the disputes credited so far, debits aside."""
        m = Moves(0)
        for what, *x in self.log[:-1] if self.log[-1][0] == 'charge_back' else self.log:
            getattr(m, what)(*x)
        return m.dispute_credit


def wrong_with(m, over):
    """What has to hold after every event."""
    out = []
    claims, open_ = sum(m.claims.values()), sum(c[0] for c in m.cbs.values())
    if m.standing + m.refunds - m.posted > max(0, m.refunds - m.posted):
        out.append('more came back than was posted')
    if m.owes != m.posted - m.refunds - m.standing:
        out.append('the balance')
    loss = m.bank - (m.posted - m.refunds - m.standing)
    if loss < -open_ - min(claims, m.left):
        out.append('the issuer has gained')
    if not m.cbs and not m.claims:
        if loss < 0:
            out.append('the issuer has gained at the end')
        if m.given_up - m.back > m.standing:
            out.append('the issuer holds what nobody was credited')
        if m.owes > 0 and m.given_up - m.back - m.standing > 0:
            out.append('the cardholder owes what the merchant gave up')
        if loss > m.taken + max(0, m.dispute_credit - over):
            out.append('a loss that nobody caused')
    if m.bank > m.posted - m.refunds:
        out.append('the bank is paid more than was posted')
    return out


SETS = [  # events that are put into every order; an order in which an event has nothing to act on is kept
    [('claim', 1, 60), ('verdict', 1, 60), ('charge_back', 1, 60), ('end', 1, 0), ('refund', 60)],
    [('claim', 1, 60), ('verdict', 1, 0), ('charge_back', 1, 60), ('end', 1, 25), ('refund', 20)],
    [('claim', 1, 30), ('verdict', 1, 30), ('charge_back', 1, 60), ('end', 1, 30), ('refund', 40), ('post', 20)],
    [('claim', 1, 40), ('verdict', 1, 40), ('claim', 2, 60), ('verdict', 2, 0), ('charge_back', 1, 60), ('end', 1, 25)],
    [('claim', 1, 60), ('verdict', 1, 60), ('charge_back', 1, 30, True), ('end', 1, 0), ('charge_back', 2, 30), ('end', 2, 0), ('refund', 10)],
    [('claim', 1, 20), ('verdict', 1, 0), ('charge_back', 1, 35), ('end', 1, 0), ('charge_back', 2, 25), ('end', 2, 10), ('refund', 61)],
    [('claim', 1, 30), ('verdict', 1, 30), ('charge_back', 1, 30), ('charge_back', 2, 30, True), ('end', 1, 0), ('end', 2, 20)],
    [('claim', 1, 60), ('verdict', 1, 45), ('charge_back', 1, 45, True), ('end', 1, 45), ('refund', 30), ('refund', 31), ('post', 5)],
]


def every_order(wrong=()):
    n, bad, seen = 0, {}, set()
    for events in SETS:
        for order in itertools.permutations(events):
            key = (tuple(events), order)
            if key in seen:
                continue
            seen.add(key)
            m, s, recovered = Moves(60, wrong), Stands(60), 0
            for e in order:
                getattr(m, e[0])(*e[1:])
                getattr(s, e[0])(*e[1:])
                if e[0] == 'charge_back' and len(e) > 3 and not m.refused:
                    recovered += e[2]
                n += 1
                faults = wrong_with(m, 0) + (['the two ways differ'] if m.figures() != s.figures() else [])
                for f in faults:
                    bad.setdefault(f, (order, e, m.figures(), s.figures()))
    return n, len(seen), bad


CB, D = ('charge_back', 1, 60), ('charge_back', 1, 60, True)
CLAIM, WON, LOST, SILENCE = ('claim', 1, 60), ('verdict', 1, 60), ('verdict', 1, 0), ('end', 1, 0)
ORDERS = {                                                  # thousands; the posting is 60
    'O1': [CLAIM, WON, D, SILENCE], 'O2': [CLAIM, WON, D, ('end', 1, 60)], 'O3': [CLAIM, WON, D, ('refund', 60), ('end', 1, 60)],
    'O4': [CLAIM, WON, D, ('refund', 60), SILENCE], 'O5': [CLAIM, WON, ('refund', 60), D], 'O6': [CB, CLAIM, SILENCE, WON],
    'O6b': [CB, CLAIM, SILENCE, LOST], 'O7': [CB, CLAIM, WON, SILENCE], 'O8': [CB, CLAIM, WON, ('end', 1, 60)],
    'O9': [CB, ('claim', 1, 30), ('verdict', 1, 30), ('end', 1, 30)], 'O10': [CB, ('claim', 1, 40), ('verdict', 1, 40), ('end', 1, 25)],
    'O11': [CB, ('refund', 20), SILENCE], 'O12': [CB, SILENCE, ('refund', 60)], 'O13': [('refund', 20), CLAIM, WON, ('charge_back', 1, 40, True), SILENCE],
    'O14': [CLAIM, ('refund', 60), WON], 'O15': [CB, CLAIM, ('refund', 20), WON, SILENCE], 'O16': [CLAIM, LOST, CB, SILENCE],
    'O17': [CB, CLAIM, LOST, ('end', 1, 25)], 'O18': [CB, ('claim', 1, 20), SILENCE, ('verdict', 1, 0)],
    'O19': [CB, CLAIM, ('end', 1, 25), LOST]}


def orders():
    """[(ordering, event, what the cardholder owes for it, what the issuer owes the bank, what the issuer has lost)]"""
    out = []
    for name, events in ORDERS.items():
        m = Moves(60)
        for e in events:
            getattr(m, e[0])(*e[1:])
            out.append((name, e, m.owes, m.bank, m.bank - m.owes))
    return out


WRONG = ('a dispute ends with its verdict alone', 'a dispute credits what it found, whatever is left', 'no debit after a refund',
         'a dispute is recovered although the money is held', 'claims are not left aside', 'credited again although a dispute credited it',
         'the issuer keeps what is above its credits')

if __name__ == '__main__':
    what = (sys.argv[1:] or ['all'])[0]
    ok = True
    if what == 'orders':
        for row in orders():
            print(*row)
    elif what == 'planted':
        for w in WRONG:
            _, _, bad = every_order((w,))
            faults = [f for f in bad if f != 'the two ways differ']
            ok &= bool(bad)
            print(w, '->', faults or list(bad) or 'NOT NOTICED')
    else:
        n, k, bad = every_order()
        ok = not bad
        print(k, 'orders,', n, 'events; faults:', bad or 'none')
    sys.exit(not ok)
