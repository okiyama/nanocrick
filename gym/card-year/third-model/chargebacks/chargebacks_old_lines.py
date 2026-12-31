"""Lines of the versions below 23 that name no version at which they end, each held to the letter against the right tables of model A
at version 23: the worked examples, seeded streams, and with `world` the named set `chargebacks`.

python3 -B chargebacks_old_lines.py [N]     the examples and N streams of each kind (default 20)
python3 -B chargebacks_old_lines.py world   the set `chargebacks` and the same set without irregular claims, tips and orders

It prints how many lines it held, for each how often it had something to say, and every line that a right table breaks. A line that is
broken here has to end at version 22 and to have a counterpart at version 23. A line that ends at 22 stands in ENDED, and shows here that
it had to: ENDED lines are expected to break, all others to hold."""
import collections
import os
import re
import sys
import chargebacks_a as A
import chargebacks_check as check
import chargebacks_examples as ex
import chargebacks_invariants as inv
import chargebacks_streams as streams
from chargebacks_a import DAY_NS, u

RULES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../docs/intent/gym/card-year')
# what the code of the lower versions calls a line, where that is not the line's own number
BY_NAME = {'V8': 'LIFE-099', 'V9': 'LIFE-100', 'V10': 'INV-010', 'V11': 'LIFE-101', 'V16': 'INV-016', 'V18': 'LIFE-102', 'V27': 'LIFE-103',
           'V28': 'LIFE-031', 'V29': 'LIFE-032', 'V30': 'LIFE-033', **{f'VP{i}': f'LIFE-{103 + i}' for i in range(1, 9)},
           **{f'VL{i}': f'LIMIT-{42 + i:03}' for i in range(1, 6)}, 'VI1': 'INTEREST-071', 'VI4': 'INTEREST-074', 'VI6': 'DISP-123',
           **{f'DV{i}': f'DISP-{123 + i}' for i in range(2, 10)}, 'flags': 'LIFE-008', 'INV-030': 'DISP-117', 'INV-013': 'DISP-036'}
SAME = 'INV-001', 'INV-005', 'INV-006', 'INV-007', 'INV-012', 'INV-014', 'INV-015', 'INV-017', 'INV-029', 'INV-032', 'INV-033', 'INV-034'
ENDED = {'LIFE-008', 'LIFE-054', 'LIFE-079', 'LIFE-105', 'LIFE-112', 'SETTLE-049', 'DISP-036', 'DISP-045', 'DISP-049', 'DISP-096', 'DISP-108', 'DISP-126', 'ENGINE-TICK-039', 'ENGINE-TICK-040',
         'WORLD-486', 'PROOF-186'}
INTAKE = {1: (0, 1, 6, 7, *range(8, 16), *range(24, 28)), 2: (4, 5, *range(16, 24), *range(28, 32), *range(42, 46)), 3: (0, *range(2, 16)),
          4: (0, *range(16, 28)), 5: tuple(range(32, 40)), 6: (40, 41), 8: (0, *range(28, 32)), 9: tuple(range(28)), 10: tuple(range(28)),
          18: tuple(range(32)), 19: tuple(range(32))}


class Slots:
    """The table of a model, read by field."""
    def __init__(self, g, t): self.g, self.t = g, t
    def raw(self, h): return self.t[64 * h:64 * h + 64]

    def __call__(self, h, f):
        o, n, s = A.F[self.g.kind(h)][f]
        return int.from_bytes(self.t[64 * h + o:64 * h + o + n], 'little', signed=bool(s))


class Lines:
    """Holds the lines against one run."""
    def __init__(self): self.said, self.broken, self.where = collections.Counter(), collections.Counter(), {}

    def hold(self, line, ok, where=''):
        self.said[line] += 1
        if not ok:
            self.broken[line] += 1
            self.where.setdefault(line, where)

    def record(self, g, r, did, was, now, name):
        """An accepted, ignored or rejected record that is no effective TICK."""
        h, kind = u(r, 16, 4), u(r, 20, 2)
        same = was == now
        if r[22] == 0xFF and did == 'checkpoint' or r[22] == 0xFE:
            self.hold('WIRE-060' if r[22] == 0xFF else 'WIRE-061', same, name)
        elif did == 'dead':
            self.hold('WIRE-056', same, name), self.hold('WIRE-086', same, name)
        elif r[22] == 0xFC:
            only = was[:0] + was[64:] == now[64:]
            self.hold('SETTLE-005', only, name), self.hold('ENGINE-TICK-003', only, name)
        elif r[22] == 1:
            self.hold('WIRE-112', was[:64 * h] == now[:64 * h] and was[64 * h + 64:] == now[64 * h + 64:], name)
            b, n = was[64 * h:64 * h + 64], now[64 * h:64 * h + 64]
            moved = [i for i in range(64) if b[i] != n[i]]
            if kind not in (9, 10):
                self.hold('INTEREST-012', all(i in INTAKE.get(kind, ()) for i in moved), (name, kind, moved))
            if 1 <= h <= g.A or g.P0 <= h < g.Q0:
                self.hold('LIMIT-014', all(i < 32 or h <= g.A and 40 <= i <= 45 for i in moved), name)
            if g.P0 <= h < g.Q0:
                self.hold('ENGINE-OPS-026', b[32:] == n[32:], name)
            if kind == 4 and b[24 + r[80] // 8] >> r[80] % 8 & 1:
                self.hold('LIFE-066', same, name)
            if kind in (4, 8):
                self.hold('LIFE-071', was[64:64 + 64 * g.A] == now[64:64 + 64 * g.A], name)
            if kind == 1 and b[0]:
                self.hold('AUTH-006', same, name)
            if kind == 5:
                self.hold('SETTLE-065', b[:8] == n[:8] and b[48:56] == n[48:56] and was[64:64 + 64 * g.A] == now[64:64 + 64 * g.A], name)
            if kind == 6 and b[40:42] != b'\0\0':
                self.hold('LIMIT-018', same, name)

    def step(self, g, p, S, was, now, claims, name):
        """An effective TICK that settles from p to S."""
        o, n = Slots(g, was), Slots(g, now)
        closes, days = S // DAY_NS - p // DAY_NS, range(p // DAY_NS, S // DAY_NS)
        for a in range(g.A):
            s, led = 1 + a, 1 + g.A + a
            self.hold('SETTLE-022', all(o(s, f) == n(s, f) for f in ('status', 'cycle_day', 'window_next', 'credit_limit')), name)
            self.hold('INTEREST-011', o(s, 'rate') == n(s, 'rate'), name)
            self.hold('LIMIT-040', o(s, 'request_limit') == n(s, 'request_limit') and o(s, 'limit_next') == n(s, 'limit_next'), name)
            v, new_v = o(led, 'cycles_closed'), n(led, 'cycles_closed')
            quiet = not closes and n.raw(led)[32:40] == o.raw(led)[32:40] and not int.from_bytes(o.raw(led)[32:40], 'little') & (1 << 43) - 1
            posted = held = 0
            for h in range(g.P0 + a * g.N, g.P0 + (a + 1) * g.N):
                b, x = o.raw(h), n.raw(h)
                if not any(x):
                    continue
                more = n(h, 'posted') - o(h, 'posted')
                posted, held = posted + more, held + n(h, 'hold') - o(h, 'hold')
                quiet &= not more and n(h, 'hold') == o(h, 'hold') and n(h, 'state') == o(h, 'state')
                self.hold('SETTLE-049', b[:48] == x[:48], (name, h)), self.hold('ENGINE-TICK-040', b[:48] == x[:48], (name, h))
                self.hold('LIFE-054', x[1:2] + x[32:48] + x[51:52] == bytes(18), (name, h))
                if more and o(h, 'state') == A.OPEN:        # the post rule by itself; a later one may set OVER_CLEARED
                    self.hold('LIFE-079', b[50] | 2 == x[50] | 2, (name, h))
                if more and n(h, 'state') == A.DECLINED:
                    self.hold('LIFE-081', x[50] & 1 and not x[50] & 4, (name, h))
                if more and o(h, 'state') in (A.CLEARED, A.EXPIRED, A.REVERSED):
                    self.hold('LIFE-082', x[50] & 4 and o(h, 'state') == n(h, 'state'), (name, h))
                if not more and o(h, 'state') == n(h, 'state') == A.OPEN:
                    self.hold('LIFE-086', o(h, 'settled_s') == n(h, 'settled_s'), (name, h))
                if not more and o(h, 'state') == n(h, 'state') and n(h, 'state') != A.OPEN:
                    self.hold('LIFE-095', o(h, 'settled_s') == n(h, 'settled_s'), (name, h))
                if o(h, 'clearing_amount') == o(h, 'posted') and o(h, 'state') not in (A.PENDING, A.OPEN):
                    same = b[48] == x[48] and b[52:] == x[52:] and (b[50] | 2) == (x[50] | 2)     # another rule sets OVER_CLEARED after a reversal
                    self.hold('LIFE-084', same, (name, h)), self.hold('LIFE-089', same, (name, h))
            mine = range(g.Q0 + a * g.D, g.Q0 + (a + 1) * g.D)
            for h in mine:
                b, x = o.raw(h), n.raw(h)
                if b[48] > A.OPENED:                        # ended or refused
                    self.hold('DISP-069', b[28:40] + b[48:56] + b[60:] == x[28:40] + x[48:56] + x[60:] and x[27] & ~A.TAKEN_UP == b[27] & ~A.TAKEN_UP, (name, h))
                    quiet &= b[27:] == x[27:]
                if n(h, 'credited') and not o(h, 'credited') and not closes:
                    self.hold('DISP-068', all(o(led, f) == n(led, f) for f in ('cycle_late_fee', 'past_due')), (name, h))
                quiet &= not (n(h, 'state') > A.OPENED and o(h, 'state') <= A.OPENED)
            if quiet:
                self.hold('DISP-045', o.raw(led) == n.raw(led), (name, S // DAY_NS - g.START_DAY))
            if not closes and not any(o.raw(h)[27:] != n.raw(h)[27:] for h in mine):
                paid = n(led, 'cycle_payments') - o(led, 'cycle_payments')
                self.hold('ENGINE-TICK-039', n(led, 'posted_balance') - o(led, 'posted_balance') == posted - paid
                          and n(led, 'confirmed_holds') - o(led, 'confirmed_holds') == held and n(led, 'cycle_purchases') - o(led, 'cycle_purchases') == posted, (name, a))
            if v == new_v:
                due = v and g.statement(a, v - 1) and n(g.S0 + a * g.C + v - 1, 'due_day') in days
                self.hold('SETTLE-075', n(led, 'cycle_late_fee') == o(led, 'cycle_late_fee') or due, (name, a))
                quiet_disputes = not any(n(h, 'credited') + n(h, 'fee_credited') + n(h, 'interest_credited') != o(h, 'credited') + o(h, 'fee_credited') + o(h, 'interest_credited') for h in mine)
                if quiet_disputes and not due:
                    self.hold('DISP-094', o.raw(led)[57] & 2 == n.raw(led)[57] & 2, (name, a))
            cut = range(g.S0 + a * g.C, g.S0 + a * g.C + min(v, g.C))
            self.hold('DISP-095', all(o.raw(h) == n.raw(h) for h in cut), (name, a))
            for c in range(min(new_v, g.C)):
                h = g.S0 + a * g.C + c
                f = lambda k: n(h, k)
                gap = f('previous_balance') + f('purchases') - f('payments') + f('late_fee') + A.interest(f('interest_sum'), n(s, 'rate')) - f('new_balance')
                by_disputes = sum(n(x, 'credited') + n(x, 'fee_credited') + n(x, 'interest_credited') for x in mine if n(x, 'closed_cycle') == c and n(x, 'state') > A.OPENED)
                if gap and c == v:                          # right after the cut nothing can have been added to an ended dispute
                    self.hold('DISP-108', gap == by_disputes, (name, h, gap, by_disputes))
            x = n.raw(led)
            self.hold('INTEREST-014', not any(x[28:32]) and not any(x[60:]), name), self.hold('INTEREST-016', x[57] < 4, name)
            self.hold('DISP-035', all(n.raw(h)[41] < 8 for h in range(g.S0 + a * g.C, g.S0 + (a + 1) * g.C)), name)
        self.hold('LIFE-008', all(now[64 * h + 50] < 8 for h in range(g.P0, g.Q0)), name)

    def barrier(self, m, old, h, name, plain, well):
        for x in (*SAME, *BY_NAME.values()):
            self.said[x] += 1
        for x in inv.old_check(m, old[-3:], h, lambda: inv.eleven.check(m, [e[0] for e in old[-3:]], h)):
            line = x.split()[0]
            line = line if line in SAME else BY_NAME.get(line)
            if line:
                self.broken[line] += 1
                self.where.setdefault(line, (name, x))
        for s in range(m.P0, m.Q0):
            if s in m.slots and m.slots[s].posted:
                q = m.slots[s]
                if well:
                    self.hold('PROOF-186', not q.flags, (name, s))
                if plain:
                    self.hold('WORLD-486', not q.flags, (name, s))
                if q.legs & 1 and not q.flags & 7 and q.response == 1:
                    self.hold('LIFE-112', not q.flags, (name, s))


def run(lines, name, d, recs, plain=False, well=False, every=1):
    m, old = check.new_a(d), []
    h, p = inv.History(m), 0
    was = bytes(m.table())
    for i, r in enumerate(recs):
        if not isinstance(r, bytes):                        # the report of a stand-in approval
            m.slot(r).legs |= A.STAND_IN
            was = bytes(m.table())
            continue
        if every != 1 and r[22] == 0xFC:
            was = bytes(m.table())
        p = m.slot(0).last_settle_ns or m.START_NS
        dead = len(m.dlq)
        did = m.push(r)
        h.feed(r, did)
        now = bytes(m.table()) if every == 1 or r[22] != 1 else was
        if did == 'tick' and m.slot(0).last_settle_ns == u(r, 8, 8):
            lines.step(m, p, u(r, 8, 8), was, now, h, name)
        elif every == 1:
            lines.record(m, r, 'dead' if len(m.dlq) > dead else did, was, now, name)
        was = now
        if r[22] == 0xFF and (every == 1 or i > len(recs) - 3):
            lines.barrier(m, old, h, name, plain, well)
            old.append(inv.snap(m))


def main(what):
    lines, total = Lines(), 0
    if what == ['world']:
        import chargebacks_world as w
        for name, p in (('without irregular claims, tips and orders', w.quiet), ('the set chargebacks', w.contested)):
            recs, par, _ = w.generate(p)
            run(lines, name, par, recs, plain=p is w.quiet, well=True, every=0)
            total += 1
    else:
        for s in ex.sections():
            if re.search(r'^Run: ', s, re.M):
                par, recs, _ = ex.records(s)
                run(lines, s.split(':')[0], par, recs)
                total += 1
        for name, d, recs in check.pool(int(what[0]) if what else 20):
            if d['R'] >= 23:
                run(lines, name, d, recs, well=name.startswith('regular'))
                total += 1
    print(total, 'streams;', len(lines.said), 'lines held;', len(lines.broken), 'of them broken')
    for x, n in sorted(lines.said.items()):
        print(f'{x}: {n}', f'BROKEN {lines.broken[x]}, first at {lines.where[x]}' if lines.broken[x] else '', '(ends at 22)' if x in ENDED else '')
    wrong = [x for x in lines.broken if x not in ENDED]
    print('broken and without an end at version 22:', wrong)
    return not wrong


if __name__ == '__main__':
    sys.exit(not main(sys.argv[1:]))
