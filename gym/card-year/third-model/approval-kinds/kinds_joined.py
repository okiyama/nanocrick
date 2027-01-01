"""Version 13 beside every other version: the joined model A (../joined/joined_a.py, which has all but 11 and 13) with the rules
of approval-kinds-design.md on top.  Standard library only.

python3 kinds_joined.py     plays the 82 examples of approval-kinds-examples.md at versions 13, 17 and 20, each request with a chip,
                            J1 to J3 at their own version, and the examples of versions 12, 17, 20 and 21 with version 13 below them

It is one model, not two: what it shows beside the text is no agreement of two programs."""
import importlib.util
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
for d in ('approval-parts', 'joined', '', 'front-of-path'):
    sys.path.insert(0, os.path.join(HERE, '..', d) if d else HERE)
spec = importlib.util.spec_from_file_location('joined_a_and_13', os.path.join(HERE, '../joined/joined_a.py'))
J = importlib.util.module_from_spec(spec)                   # a copy of its own: the tables below are changed here alone
spec.loader.exec_module(J)
u, seal = J.u, J.seal
J.VERSIONS = (*range(1, 11), 12, 13, 17, 20, 21)
J.PARAMETERS += [('ESTIMATE_DAYS', 30, 1, 3_660, 13, 999), ('ESTIMATE_LIFE_DAYS', 90, 1, 3_660, 13, 999)]
J.F['APPROVAL'].update(first_number=(44, 2, 0), first_day=(46, 2, 0))
J.ZERO = [z for z in J.ZERO if not (z[0] in (2, 3) and z[1] == 10)] + [
    *((k, 10, 12, (86, 87, *range(96, 128))) for k in (2, 3)), *((k, 13, 999, (86, 87, 96, *range(100, 128))) for k in (2, 3))]
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)
ESTIMATE, EXTENDING, FINAL, MARK, DAY, MAX = 64, 128, 8, 128, 86_400, 99_999_999
NO_APPROVAL, OVER_CLEARED, AFTER_END, UNMATCHED = 1, 2, 4, 8
ENDED = CLEARED, EXPIRED, REVERSED, SERVED


class Model(J.Model):
    def application(self, r):
        k, x = u(r, 20, 2), u(r, 24, 8)
        if self.R < 13:
            return super().application(r)
        if k in (2, 3):
            mark, first, app = r[97], u(r, 98, 2), u(r, 68, 4)
            if mark > 2 or mark < 2 and first or mark == 2 and not first < (app - self.P0) % self.N:
                return False
        if x == 0 and (k in (2, 3) and r[97] == 2 or k == 7):
            q = bytearray(r)                                # every other check, with an amount in range
            q[24] = 1
            if k in (2, 3) and r[84] in (1, 2, 6) and r[85] & 1:
                if J.result(r) != 1:
                    return False
                q[88:96] = J.evidence_a.value(bytes(q))
            return super().application(bytes(q))
        return super().application(r)

    def auth_decide(self, r):
        if self.R < 13 or u(r, 24, 8):
            return super().auth_decide(r)
        s = self.auth(self.place(r)[0])                     # an amount of 0 is not tested against the credit
        free = s.open_to_buy
        s.open_to_buy = max(free, s.holds_window)
        super().auth_decide(r)
        s.open_to_buy = free

    def auth_record(self, r):
        s = self.at(u(r, 16, 4))
        new = not s.legs & 1
        super().auth_record(r)
        if self.R >= 13:
            if new and r[97]:
                s.legs |= ESTIMATE if r[97] == 1 else ESTIMATE | EXTENDING
            if r[97] == 2 and s.first_number == 0:
                s.first_number = u(r, 98, 2) + 1

    def window_close(self, a, w, led):
        super().window_close(a, w, led)
        if self.R >= 13:
            self.settle_account(a, led)

    def settle_approval(self, a, s, led, rules):
        if self.R < 13:
            super().settle_approval(a, s, led, rules)

    def stands(self, s): return max(0, s.request_amount - s.reversed_amount)

    def purchases(self, a):
        out, root = {}, {}
        for n in range(self.N):
            s = self.approval(a, n)
            if any(self.t[s.o:s.o + 64]):
                m = s.first_number - 1 if s.legs & EXTENDING else n
                root[n] = root.get(m, m)
                out.setdefault(root[n], []).append(s)
        return out

    def settle_account(self, a, led):
        now, closes = self.now, self.last > self.first
        groups = list(self.purchases(a).values())
        every = [s for g in groups for s in g]                # every rule reads the slots of one purchase together
        fresh, joined, given = set(), set(), set()
        before = {s.o for s in every if s.state == OPEN}
        was = {s.o: s.hold + s.posted for s in every}
        for s in every:
            st, self.confirmed = s.state, False
            self.confirm(s, led)
            if self.confirmed:
                fresh.add(s.o)
                was[s.o] += s.request_amount
            elif st == PENDING and s.state == DECLINED and s.legs & ESTIMATE:
                s.request_amount = 0
        for g in groups:
            self.join(g, led, now, closes, fresh, joined)
            live = any(s.state == OPEN for s in g)
            quiet = {s.o for s in g if s.state == EXPIRED and s.legs & ESTIMATE and s.posted == s.clearing_amount}
            for s in g:
                d = s.clearing_amount - s.posted
                if d:
                    self.post(s, led, d)
                    if s.state != OPEN:
                        s.settled_s = now
                        if s.state in ENDED:
                            s.flags |= 0 if live else AFTER_END
                        else:
                            s.flags |= NO_APPROVAL
                            s.state = CLEARED if s.state == PENDING else s.state
            self.settle_numbers(g, fresh, before, given)
            shut = any(s.legs & FINAL or s.state == CLEARED and s.flags & NO_APPROVAL for s in g)
            for s in g:
                if s.state == OPEN:
                    own = 0 if s.legs & FINAL else max(0, self.stands(s) - s.posted)
                    rest = 0 if shut else own
                    led.confirmed_holds -= s.hold - rest
                    s.hold = rest
                    if rest == 0:
                        s.settled_s = now
                        s.state = SERVED if own else CLEARED if s.posted else SERVED if s.o in given else REVERSED
                if s.o in fresh - joined and s.state == SERVED and s.legs & EXTENDING:
                    s.flags |= UNMATCHED
                if s.state in ENDED and not s.flags & NO_APPROVAL and s.posted > self.stands(s) and s.o not in quiet:
                    s.flags |= OVER_CLEARED
            if closes:
                open_now = [s for s in g if s.state == OPEN]
                for s in open_now:
                    if self.over(s, now):
                        led.confirmed_holds -= s.hold
                        if s.legs & ESTIMATE or len(open_now) > 1:
                            s.legs |= ESTIMATE
                            s.request_amount = s.clearing_amount + s.reversed_amount
                        s.state, s.hold, s.settled_s = EXPIRED, 0, now
        if self.R >= 20:
            for s in every:
                if s.presentation & MARK:
                    self.give_back(self.auth(a), was[s.o] - s.hold - s.posted)

    def life_over(self, s, now):
        return now >= ((s.first_day or -(-s.settled_s // DAY)) + self.ESTIMATE_LIFE_DAYS) * DAY

    def over(self, s, now):
        if s.legs & ESTIMATE:
            return now - s.settled_s >= self.ESTIMATE_DAYS * DAY or self.life_over(s, now)
        return now - s.settled_s >= self.HOLD_DAYS * DAY

    def join(self, g, led, now, closes, fresh, joined):
        def last(s):
            return closes and (self.life_over(s, now) if s.legs & ESTIMATE else self.over(s, now))
        bearer = next((s for s in g if s.state == OPEN and s.request_amount and not last(s)), None)
        for s in g:
            if s.state != OPEN or not s.legs & EXTENDING or bearer is not None and s.o == bearer.o:
                continue
            x = s.request_amount
            if bearer is not None and bearer.request_amount + x <= MAX:
                if x or bearer.legs & ESTIMATE:
                    joined.add(s.o)
                if bearer.legs & ESTIMATE:
                    bearer.first_day = bearer.first_day or -(-bearer.settled_s // DAY)
                    bearer.settled_s = max(bearer.settled_s, s.settled_s)
                bearer.request_amount += x
                bearer.hold += x
                led.confirmed_holds += x - s.hold
            elif x:
                continue
            s.request_amount, s.hold, s.state, s.settled_s = 0, 0, SERVED, now
        first = g[0]
        if any(s.state == OPEN and s.legs & EXTENDING for s in g) and not first.legs & ESTIMATE and first.legs & 1 and first.state in (DECLINED, *ENDED):
            first.legs |= ESTIMATE
            if first.state == DECLINED:
                first.request_amount = 0
            elif first.state == EXPIRED:
                first.request_amount = min(first.request_amount, first.posted + first.reversed_amount)

    def settle_numbers(self, g, fresh, before, given):
        def left(s):
            return max(0, s.request_amount - s.reversed_amount - s.clearing_amount)
        def beyond(s):
            if s.state == PENDING or s.state == CLEARED and s.flags & NO_APPROVAL:
                return 0
            return max(0, s.reversed_amount + s.clearing_amount - s.request_amount)
        begun = [s for s in g if s.state == OPEN and s.legs & EXTENDING and s.o in fresh]
        if begun and any(s.state == EXPIRED for s in g) and not any(s.o in before for s in g):
            n = begun[0]
            for m in g:
                if m.state != OPEN:
                    k = min(left(n), m.clearing_amount)
                    n.request_amount -= k
                    m.request_amount += min(k + m.reversed_amount, beyond(m))
                    if k:
                        given.add(n.o)
        for m in g:
            for o in g:
                if o.o != m.o and o.state == OPEN and beyond(m) and left(o):
                    t = min(beyond(m), left(o))
                    m.request_amount += t
                    o.request_amount -= t
                    given.add(o.o)


def chip(rec):
    """A request without a presentation reads the chip."""
    r = bytearray(rec)
    if u(r, 20, 2) in (2, 3) and r[22] == 1 and r[84] == 0:
        r[84], r[85] = 1, 1
        r[88:96] = J.evidence_a.value(bytes(r))
        return seal(r)
    return bytes(rec)


class Played:
    """The model with the chip put into a request on its way, and taken out of what an example compares."""
    at = 13                                                 # the version that plays an example of version 13

    def __init__(self, par):
        par = {**par, 'R': self.at if par['R'] == 13 else par['R']}
        for name in ('ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS') if par['R'] < 13 else ():
            par.pop(name, None)
        object.__setattr__(self, 'm', Model(**par))
        object.__setattr__(self, 'egress', [])

    def push(self, rec):
        rec, n = bytes(rec), len(self.m.egress)
        self.m.push(chip(rec) if self.m.R >= 10 else rec)
        if len(self.m.egress) > n:
            self.egress.append(rec[:22] + b'\2' + rec[23:])

    def __getattr__(self, name):
        return getattr(self.m, name)

    def __setattr__(self, name, v):
        object.__setattr__(self, name, v) if name == 'egress' else setattr(self.m, name, v)


def beside(sec):
    """One of J1 to J3 -> (values compared, mismatches)"""
    import joined_cases as cases
    import kinds_examples as own
    cases.Geometry = Model
    head = re.search(r'^Run: (.*)$', sec, re.M)[1]
    par = {**own.BASE, 'F': 4, **{k: own.num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', head)}}
    if 'four ceilings' in head:
        par.update(cases.ENTRY_OFF)
    k, m, err, count = cases.Records(par), Model(**par), [], 0
    given, wanted = own.tables(sec)
    rows = [(k.g.START_NS - own.HOUR, k.open(0, 50_000, 28), 'dropped')]
    for at, what, out in given[1:]:
        slot, x = (int(own.num(v)) for v in re.search(r'slot (\d+), (?:issue.*limit )?([\d,]*\d)', what).groups())
        n = slot - k.g.P0
        if what.startswith('`CREDENTIAL`'):
            recs = [k.issue(0, 3, 4, 3, x)]
        elif what.startswith('`AUTH_'):
            card = 'virtual card' in what
            recs = [bytearray(r) for r in k.ask(0, n, x, cases.KEYED if card else cases.CHIP, 9_000 if 'answer_ms' in what else 0, 3 * card)]
            first = re.search(r'extending number (\d+)', what)
            for r in recs:
                r[97] = 2 if first else 1
                r[98:100] = int(first[1] if first else 0).to_bytes(2, 'little')
        else:
            recs = [k.advice(0, n, x) if what.startswith('`ADVICE`') else k.clear(0, n, x)]
        rows += [(own.when(at), r, out) for r in recs]
    want = {own.when(at): cell for at, cell in wanted[1:]}
    t, i = k.g.START_NS, 0
    while t <= max(want):
        while i < len(rows) and rows[i][0] < t:
            r = bytearray(rows[i][1])
            r[:16] = (1 + i).to_bytes(8, 'little') + rows[i][0].to_bytes(8, 'little')
            if u(r, 20, 2) in (2, 3) and r[85] & 1:
                r[88:96] = J.evidence_a.value(bytes(r))
            told = len(m.egress), len(m.dlq)
            m.push(seal(r))
            got = 'dead' if len(m.dlq) > told[1] else 'approved, emitted' if len(m.egress) > told[0] else 'dropped'
            count += 1
            if got != (rows[i][2] if u(r, 20, 2) != 3 else 'dropped'):
                err.append((i, got, rows[i][2]))
            i += 1
        m.push(own.A.TICK(t))
        for part in want.get(t, '').split('; '):
            for f, v in re.findall(r'`(\w+)` (−?[\d,]*\d)', part):
                h = int(part.split(':')[0].split()[1])
                kind = part.split()[0]
                o, w, s = J.F[kind]['byte38' if f == 'standin_count' else f]
                value = int.from_bytes(m.slot(h)[o:o + w], 'little', signed=bool(s))
                count += 1
                if value & (31 if f == 'standin_count' and m.R >= 17 else -1) != own.num(v):
                    err.append((t // own.HOUR % 24, h, f, value, v))
        t += own.HOUR
    return count, err


def later(par):
    """Version 13 below an example of version 12, 17, 20 or 21."""
    return Model(**{**par, 'R': 13 if par['R'] == 12 else par['R']})


def main():
    import kinds_examples as own
    import joined_examples as pages
    own.REFUSED.append(J.Refused)
    bad = 0
    for at in 13, 17, 20:
        Played.at, played = at, [(s.split(':')[0], *own.example(s, Played)) for s in own.sections()]
        bad += sum(bool(e) for *_, e in played)
        print('version %d: %d examples, %d values' % (at, len(played), sum(n for _, n, _ in played)), *[(s, e[:2]) for s, _, e in played if e])
    text = open(own.EXAMPLES, encoding='utf-8').read()
    for sec in re.findall(r'^## (J\d+:.*?)(?=^## |\Z)', text, re.M | re.S):
        n, err = beside(sec)
        bad += bool(err)
        print(sec.split(':')[0], n, 'values', *err)
    for page in ('tokens', 'stand-in-complete', 'entry-limits', 'card-numbers'):
        got = pages.play(page + '-examples.md', later)
        wrong = [g for g in got if g[2]]
        if page == 'stand-in-complete':                     # its page says so: an ADVICE of amount 0 is taken from version 13 on
            named = [g for g in wrong if len(g[2]) == 1 and g[2][0][:2] == ('S42', ('1 Jan 09:30', 'amount 0', 'other'))]
            bad += len(named) != 1
            wrong = [g for g in wrong if g not in named]
        bad += len(wrong)
        print('%s-examples.md: %d played, %d values' % (page, len(got), sum(g[1] for g in got)), *[(g[0], g[2][:2]) for g in wrong])
    return bad


if __name__ == '__main__':
    sys.exit(bool(main()))
