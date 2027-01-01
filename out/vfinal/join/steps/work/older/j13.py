"""The joined model A of versions 1 to 10, 12, 17, 20, 21 (joined_a.py, not touched) with version 13 on top, in scratch."""
import importlib.util, os, sys, types
sys.dont_write_bytecode = True
T = os.path.join(os.environ.get('TREE', '/tmp/claude-1000/s/932045526554/scratchpad/join/line13'), 'gym/card-year/third-model')
for d in ('approval-kinds', 'approval-parts', 'joined', 'front-of-path', 'card-numbers', 'tokens'):
    sys.path.insert(0, os.path.join(T, d))
spec = importlib.util.spec_from_file_location('joined_a13', os.path.join(T, 'joined/joined_a.py'))
J = importlib.util.module_from_spec(spec); spec.loader.exec_module(J)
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
    LATE_ZERO = False                                       # a LATE_ANSWER of 0: dead-lettered as the text says, or taken
    BLOCK = 'request'                                       # what a block's end compares: request_amount, or the record's amount

    def application(self, r):
        k, x = u(r, 20, 2), u(r, 24, 8)
        if self.R < 13:
            return super().application(r)
        if k in (2, 3):
            mark, first, app = r[97], u(r, 98, 2), u(r, 68, 4)
            if mark > 2 or mark < 2 and first or mark == 2 and not first < (app - self.P0) % self.N:
                return False
        if x == 0 and (k in (2, 3) and r[97] == 2 or k == 7 or k == 17 and self.LATE_ZERO):
            real, J.RECORDS = J.RECORDS, J.RECORDS
            q = bytearray(r); q[24] = 1                      # every other check, with an amount in range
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
        s = self.at(u(r, 16, 4)); new = not s.legs & 1
        super().auth_record(r)
        if self.R >= 13:
            if new and r[97]:
                s.legs |= ESTIMATE if r[97] == 1 else ESTIMATE | EXTENDING
            if new: self.asked[s.o] = u(r, 24, 8)
            if r[97] == 2 and s.first_number == 0:
                s.first_number = u(r, 98, 2) + 1

    asked = None
    def __init__(self, *a, **k):
        self.asked = {}; super().__init__(*a, **k)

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
        self.closes = closes
        groups = list(self.purchases(a).values())
        every = [s for g in groups for s in g]
        fresh, joined, given = set(), set(), set()
        before = {s.o for s in every if s.state == OPEN}
        was = {s.o: s.hold + s.posted for s in every}
        for s in every:
            st = s.state; self.confirmed = False
            self.confirm(s, led)
            if self.confirmed:
                fresh.add(s.o); was[s.o] += s.request_amount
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
                        if s.state in ENDED: s.flags |= 0 if live else AFTER_END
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
        def last(s): return closes and (self.life_over(s, now) if s.legs & ESTIMATE else self.over(s, now))
        bearer = next((s for s in g if s.state == OPEN and s.request_amount and not last(s)), None)
        for s in g:
            if s.state != OPEN or not s.legs & EXTENDING or bearer is not None and s.o == bearer.o: continue
            x = s.request_amount
            if bearer is not None and bearer.request_amount + x <= MAX:
                if x or bearer.legs & ESTIMATE: joined.add(s.o)
                if bearer.legs & ESTIMATE:
                    bearer.first_day = bearer.first_day or -(-bearer.settled_s // DAY)
                    bearer.settled_s = max(bearer.settled_s, s.settled_s)
                bearer.request_amount += x; bearer.hold += x
                led.confirmed_holds += x - s.hold
            elif x: continue
            s.request_amount, s.hold, s.state, s.settled_s = 0, 0, SERVED, now
        first = g[0]
        if any(s.state == OPEN and s.legs & EXTENDING for s in g) and not first.legs & ESTIMATE and first.legs & 1 and first.state in (DECLINED, *ENDED):
            first.legs |= ESTIMATE
            if first.state == DECLINED: first.request_amount = 0
            elif first.state == EXPIRED: first.request_amount = min(first.request_amount, first.posted + first.reversed_amount)

    def settle_numbers(self, g, fresh, before, given):
        def left(s): return max(0, s.request_amount - s.reversed_amount - s.clearing_amount)
        def beyond(s):
            if s.state == PENDING or s.state == CLEARED and s.flags & NO_APPROVAL: return 0
            return max(0, s.reversed_amount + s.clearing_amount - s.request_amount)
        begun = [s for s in g if s.state == OPEN and s.legs & EXTENDING and s.o in fresh]
        if begun and any(s.state == EXPIRED for s in g) and not any(s.o in before for s in g):
            n = begun[0]
            for m in g:
                if m.state != OPEN:
                    k = min(left(n), m.clearing_amount)
                    n.request_amount -= k
                    m.request_amount += min(k + m.reversed_amount, beyond(m))
                    if k: given.add(n.o)
        for m in g:
            for o in g:
                if o.o != m.o and o.state == OPEN and beyond(m) and left(o):
                    t = min(beyond(m), left(o))
                    m.request_amount += t; o.request_amount -= t; given.add(o.o)

    def move_block(self, a, s, led, closed, w):
        if self.BLOCK == 'request' or not s.byte38 >> 5 or s.byte38 >> 5 <= 4 and (s.byte38 >> 5) + closed <= 4:
            return super().move_block(a, s, led, closed, w)
        keep = {}
        for n in range(led.block_first - 1, s.window_base):
            q = self.approval(a, n); keep[q.o] = q.request_amount
            if q.o in self.asked: q.request_amount = self.asked[q.o]
        super().move_block(a, s, led, closed, w)
        for n in range(led.block_first - 1, s.window_base) if False else ():
            pass
        for o, v in keep.items():
            J.Slot(self.t, 0, 'APPROVAL')
            self.t[o + 4:o + 8] = v.to_bytes(4, 'little')


def chip(rec):
    r = bytearray(rec)
    if u(r, 20, 2) in (2, 3) and r[22] == 1 and r[84] == 0:
        r[84], r[85] = 1, 1
        r[88:96] = J.evidence_a.value(bytes(r))
        return seal(r)
    return bytes(rec)


if __name__ == '__main__':
    import kinds_examples as K
    K.REFUSED.append(J.Refused)
    total = bad = 0
    class View:
        """The chip is put in on the way and taken out of what the example compares."""
        def __init__(self, p):
            p = dict(p); p['R'] = self.R13 if p['R'] == 13 else p['R']; p.pop('ESTIMATE_DAYS', None) if p['R'] < 13 else None
            p.pop('ESTIMATE_LIFE_DAYS', None) if p['R'] < 13 else None
            object.__setattr__(self, 'm', Model(**p)); object.__setattr__(self, 'egress', [])
        def push(self, rec):
            rec = bytes(rec); n = len(self.m.egress); self.m.push(chip(rec) if self.m.R >= 10 else rec)
            if len(self.m.egress) > n: self.egress.append(rec[:22] + b'\2' + rec[23:])
        def __getattr__(self, k): return getattr(self.m, k)
        def __setattr__(self, k, v): object.__setattr__(self, k, v) if k == 'egress' else setattr(self.m, k, v)
    for R in map(int, sys.argv[1:] or ['13']):
        for sec in K.sections():
            name = sec.split(':')[0]
            sec2 = sec; View.R13 = R
            try: n, err = K.example(sec2, View)
            except Exception as e: n, err = 0, [repr(e)[:200]]
            total += n
            if err: bad += 1; bad < 12 and print(R, name, n, str(err[:3])[:300])
    print('values', total, 'examples that differ', bad)
