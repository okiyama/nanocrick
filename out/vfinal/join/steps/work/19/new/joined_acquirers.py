"""The banks on the merchants' side (version 19) on both joined models, beside what versions 6 to 18, 20 and 21 add.

python3 joined_acquirers.py [N [FIRST]]     N runs, a quarter each from joined_streams.py, joined_payouts.py, joined_rate.py and joined_openings.py, at
                                            versions 19, 20 and 21.  Records go astray: a wrong bank on any kind that names one, alone or before,
                                            after and between the right ones, a charge that names another merchant, an AUTH_RECORD that comes late
                                            or never.  Both tables and outputs are equal after every record, a run goes on from its table, and
                                            VQ1 to VQ9 hold at every TICK, VQ8 and VQ9 from the records alone
python3 joined_acquirers.py below [N [FIRST]]  the runs without a record astray at version 19 beside the same records without the banks at version 18:
                                            equal outputs, and equal tables below PARTIES but for `acquirer` and the run tag (ACQUIRER-006)"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import joined_a
import joined_b
import joined_openings
import joined_payouts
import joined_rate
import joined_streams
from joined_a import DAY_NS, NAMES_A_BANK, crc, number, seal, u

KINDS = {2: 'requests', 3: 'records of a request', 4: 'charges', 8: 'reversals', 11: 'refunds'}
YES = 1, 6, 12                                              # the codes of a request that was approved
bank = lambda r: u(r, 100, 2)
carries = lambda r: r[22] == 1 and u(r, 20, 2) in NAMES_A_BANK and r[44] == 1 and crc(r) == u(r, 40, 4)
named = lambda r, q: seal(r[:100] + q.to_bytes(2, 'little') + r[102:])


def plain(seed, R=0):
    """(parameters, records) of another generator at version 19 or higher, every record from the right bank"""
    rng = random.Random(41 * 10**9 + seed)
    R = R or rng.choice((19, 19, 20, 21))
    par, recs = [joined_streams.make, joined_payouts.drawn, joined_rate.drawn, joined_openings.drawn][seed % 4](seed // 4, R)
    Q = rng.choice((1, 2, 3, 3, 5))
    return {**par, 'R': R, 'Q': Q}, [named(r, 1 + u(r, 72, 4) % Q) if carries(r) else r for r in map(bytes, recs)]


def drawn(seed, R=0):
    """The same with records astray"""
    par, recs = plain(seed, R)
    rng, Q = random.Random(37 * 10**9 + seed), par['Q']
    stray, out, later = rng.choice((0, .03, .1, .3)), [], []
    for r in recs:
        while later and rng.random() < .1:
            out.append(later.pop(0))
        if not carries(r):
            out.append(r)
            continue
        m, kind, k = u(r, 72, 4), u(r, 20, 2), rng.random()
        if rng.random() >= stray:
            out.append(r)
            continue
        wrong = named(r, rng.choice([w for w in (0, Q + 1, 65_535, 1 + (m + 1) % Q, 1 + (m + 1) % Q, (1 + m % Q) ^ 256) if w != 1 + m % Q]))
        if kind == 3 and k < .5:
            later += [r] * (k < .3)                         # late, or never
        elif kind in (4, 11) and k < .3:
            other = m + rng.choice((1, 2, Q))
            out.append(named(r[:72] + other.to_bytes(4, 'little') + r[76:], 1 + other % Q))
        else:
            out += [[wrong], [wrong, r], [r, wrong], [wrong, r, wrong]][rng.randrange(4)]
    return par, out + later


class Told:
    """What the records say of the banks, without a look at the model but for the codes and for what was posted by when."""

    def __init__(self, g):
        self.g, self.merchant, self.mark, self.route, self.bank = g, {}, {}, {}, {}
        self.owner = {number(c, 1 + a % g.I, 777 + a): a for a in range(g.A) for c in range(4)} if g.R >= 21 else None

    def slot(self, r):
        """The approval of a leg of a request."""
        return u(r, 68, 4) if self.g.R < 21 else self.g.P0 + self.owner[u(r, 32, 8)] * self.g.N + u(r, 68, 4)

    def feed(self, r, changed):
        g, kind, m = self.g, u(r, 20, 2), u(r, 72, 4)
        if kind == 2 and changed:
            a = (self.slot(r) - g.P0) // g.N
            self.route.setdefault(self.slot(r), u(r, 78, 2) == 1 + a % g.I and bank(r) == 1 + m % g.Q)
        elif kind == 3:
            self.merchant.setdefault(self.slot(r), m)
        elif kind == 11:
            self.mark.setdefault(u(r, 16, 4), int(bank(r) != 1 + m % g.Q))

    def step(self, m):
        for h in range(self.g.P0, self.g.Q0):
            if h not in self.bank and m.at(h).posted:
                self.bank[h] = 1 + self.merchant[h] % self.g.Q if h in self.merchant else self.g.Q + 1


def broken(m, told, before):
    """(names of VQ1 to VQ9 that do not hold after a step, what the next step is compared with)"""
    g, bad = told.g, []

    def need(ok, *what):
        if not ok:
            bad.append(what)
    owed, closed = [0] * (g.I + g.Q + 1), m.at(0).days_closed
    for h in range(g.P0, g.Q0):
        s, a = m.at(h), (h - g.P0) // g.N
        need((s.acquirer > 0) == (s.posted > 0) and s.acquirer <= g.Q + 1 and not any(m.slot(h)[42:44]), 'VQ1', h)
        need(not s.acquirer or (s.flags & 1 if s.acquirer == g.Q + 1 else s.legs & 1 and s.acquirer == 1 + s.merchant % g.Q), 'VQ2', h)
        need(s.acquirer == told.bank.get(h, 0), 'VQ8', h)
        if s.acquirer:
            owed[a % g.I] -= s.posted
            owed[g.I + s.acquirer - 1] += s.posted
        auth = m.auth(a)
        n = (h - g.P0) % g.N - auth.window_base
        if s.response in YES or 0 <= n < 16 and auth.decision_log >> 4 * n & 15 in YES:
            need(told.route.get(h), 'VQ9', h)
    for h in range(g.Q0, g.D0):
        r = m.at(h)
        need(r.wrong_bank == told.mark.get(h, 0) and not m.slot(h)[3], 'VQ8', h)
        if r.state == 1:
            owed[(h - g.Q0) // g.F % g.I] += r.refund_amount
            owed[g.I + r.merchant % g.Q] -= r.refund_amount
    now = [(p.position, p.day_net, p.last_net) for p in map(m.party, range(g.I + g.Q + 1))]
    need([p[0] for p in now] == owed, 'VQ3' if [p[0] for p in now[g.I:]] != owed[g.I:] else 'VQ4', now, owed)
    need(not any(map(sum, zip(*now))), 'VQ5', now)
    for k, (position, day_net, last_net) in enumerate(now):
        p = m.party(k)
        need(p.last_day == (g.START_DAY + closed - 1 if closed else 0) and not any(m.slot(g.PARTIES + k)[28:]), 'VQ6', k)
        need(closed > 1 or position == day_net + last_net, 'VQ6', k)
        if before:
            days, (was, net, last) = closed - before[0], before[1][k]
            need(days > 1 or position - was == (last_net - net + day_net if days else day_net - net) and (days or last == last_net), 'VQ7', k)
            need(not days or day_net == 0, 'VQ6', k)          # a step closes its days after all postings
    return bad, (closed, now)


def one(seed, seen):
    par, recs = drawn(seed)
    a, b = joined_a.Model(**par), joined_b.Model(**par)
    told, before, stop = Told(a), None, random.Random(seed).randrange(len(recs))
    for n, r in enumerate(recs):
        last, dead, at = a.at(0).last_settle_ns, len(a.dlq), (seed, par['R'], n)
        was = bytes(a.t) if r[22] == 1 and r[20] == 2 else b''
        a.push(r)
        b.push(r)
        if bytes(a.t) != bytes(b.t) or a.egress[-2:] != b.egress[-2:] or len(a.egress) != len(b.egress) or a.dlq[-2:] != b.dlq[-2:] or len(a.dlq) != len(b.dlq):
            odd = [h for h in range(a.slot_count) if a.slot(h) != b.slot(h)]
            return *at, [(a.kind(h), h, [(f, getattr(a.at(h), f), getattr(joined_a.Slot(b.t, h, a.kind(h)), f)) for f in joined_a.F[a.kind(h)]
                                        if getattr(a.at(h), f) != getattr(joined_a.Slot(b.t, h, a.kind(h)), f)]) for h in odd[:3]]
        if carries(r):
            astray = bank(r) != 1 + u(r, 72, 4) % a.Q
            seen['%s from the wrong bank' % KINDS[u(r, 20, 2)]] += astray
            if len(a.dlq) == dead:
                told.feed(r, was != bytes(a.t))
                if astray and u(r, 20, 2) == 4:
                    return *at, 'a charge from the wrong bank was taken'
        if r[22] == 0xFC and a.at(0).last_settle_ns != last:
            told.step(a)
            bad, before = broken(a, told, before)
            if bad:
                return *at, bad[:3]
        if n == stop and par['R'] < 21:
            for m in (0, 1):
                fresh = (joined_a, joined_b)[m].Model(**par)
                fresh.load(bytes((a, b)[m].t), 1)
                a, b = (fresh, b) if m == 0 else (a, fresh)
            told.g = a
    seen['version %d' % par['R']] += 1
    for h in range(a.P0, a.D0):
        s = a.at(h)
        if h < a.Q0:
            seen['approvals posted'] += s.posted > 0
            seen['approvals owed to the unassigned bank'] += s.acquirer == a.Q + 1
            seen['charged, approved by the network'] += s.posted > 0 and s.response == 6
        else:
            seen['refunds marked wrong_bank'] += s.wrong_bank
            seen['refunds taken back'] += s.state == 2
            seen['taken back, marked wrong_bank'] += s.state == 2 and s.wrong_bank
            seen['taken back, with an amount that stays'] += s.state == 2 and s.stays != 0
    seen['disputes credited'] += sum(a.at(h).credited > 0 for h in range(a.D0, a.Y0))
    return None


def runs(n=200, first=0):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        got = one(seed, seen)
        if got:
            wrong.append(got)
    print('banks: %d runs, %d wrong' % (n, len(wrong)), *wrong[:4], dict(sorted(seen.items())), sep='\n  ')
    return not wrong


def below(n=200, first=0):
    wrong, posted = [], 0
    bare = lambda r: seal(r[:100] + bytes(2) + r[102:]) if carries(r) else r
    sent = lambda e: e[:40] + e[44:100] + e[102:]           # an output record without its bank and its checksum
    for seed in range(first, first + n):
        par, recs = plain(seed, 19)
        new, old = joined_a.Model(**par), joined_a.Model(**{**{k: v for k, v in par.items() if k != 'Q'}, 'R': 18})
        for i, r in enumerate(recs):
            new.push(r)
            old.push(bare(r))
            if r[22] not in (0xFC, 0xFF) and i + 1 < len(recs):
                continue
            t = bytearray(new.t[:64 * new.PARTIES])
            for h in range(new.P0, new.Q0):
                t[64 * h + 40:64 * h + 42] = bytes(2)
            if t != old.t or list(map(sent, new.egress)) != list(map(sent, old.egress)) or [d[45:48] for d in new.dlq] != [d[45:48] for d in old.dlq]:
                wrong.append((seed, i))
                break
        posted += sum(new.at(h).posted > 0 for h in range(new.P0, new.Q0))
    print('versions 18 and 19: %d runs with %d approvals posted, %d differ' % (n, posted, len(wrong)), *wrong[:4])
    return not wrong


if __name__ == '__main__':
    rest = sys.argv[1:]
    sys.exit(not (below(*map(int, rest[1:])) if rest[:1] == ['below'] else runs(*map(int, rest))))
