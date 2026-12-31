"""VS1, VS5 and VS7 to VS15, and V1 to V30, VL1 to VL5 at version 17, as predicates over a table of model A at a barrier.

The older invariants judge a view of the table in which stand-in is translated back, as standin_invariants.py does: an approval
that the issuer knows of by its late yes (12) is one of the issuer's (1), and the block, the breaks and the marks are 0.  VS9 and
VS11 are computed from the records and the steps: a block is played again from egress, the answers in time and the TICKs.  The table
adds to VS11 which approvals a late yes has confirmed.  VS12, VS15 and INV-023 need the records for the amounts and the issuers they
name, VS13 and VS14 the table alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_invariants as six
from complete_a import STANDIN_CONFIRMED, UNREPORTED, V, day_of, u

five = six.five


class History(six.History):
    def __init__(self, m, changed=None):
        """changed: the table at which a run came to this version, for each account its window_base there."""
        super().__init__(m)
        self.sums, self.blocks, self.seen, self.unsure = {}, {}, {}, set()
        self.recorded, self.told, self.ended, self.days, self.answers = {}, set(), [], 0, set()
        self.named, self.owned = {}, set()                  # VS12: the amounts that an approval's legs and late answers name; VS15
        self.sound, self.sent_out, self.had = True, {}, set()   # INV-023: its condition so far; emitted requests without a record leg yet
        self.count = 0
        self.since = changed or {}

    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if m.R < V or did == 'after-end' or did.startswith('dead'):
            return
        more, self.count = len(m.egress) > self.count, len(m.egress)
        kind = u(r, 20, 2) if r[22] == 1 else 0
        app, x = u(r, 68, 4), u(r, 24, 8)
        self.reconciled(kind, app, x, more, did)
        if kind == 2 and did != 'ignored':
            a, n = divmod(app - m.P0, m.N)
            fresh, late = n >= self.seen.get(a, 0), u(r, 80, 4) > m.TIMER
            routed = u(r, 78, 2) == 1 + a % m.I
            self.seen[a] = max(self.seen.get(a, 0), n + 1)
            if late and routed and did == 'unlogged':
                self.unsure.add(a)
            if late and more:
                block = self.blocks.setdefault(a, dict(day=1, answered=False, given=[]))
                block['given'].append((app, x))
            elif routed and not late and fresh and a in self.blocks:
                self.blocks[a]['answered'] = True
        elif kind == 3:
            self.recorded.setdefault(app, x)
        elif kind == 7 and self.recorded.get(u(r, 16, 4), x) == x:
            self.told.add(u(r, 16, 4))
        elif kind == V:
            self.answers.add(app)
            if u(r, 78, 2) == 1 + (app - m.P0) // m.N % m.I:
                self.owned.add(app)
        closed = m.slot(0).days_closed
        if closed != self.days:
            for a, block in list(self.blocks.items()):
                block['day'] += closed - self.days
                if block['answered'] and block['day'] - closed + self.days < 4 or block['day'] > 4:
                    self.ended.append([(k, x, k in self.told, self.recorded.get(k, 0)) for k, x in block['given']])
                    del self.blocks[a]
            self.days = closed

    def reconciled(self, kind, app, x, more, did):
        """The amounts named, and the condition of INV-023: no late answer names another amount than its request, and each emitted
        request has its one record leg, with its amount, before the next step."""
        if kind in (2, 3, V):
            self.named.setdefault(app, set()).add((kind, x))
            if kind != 3 and any(k == V for k, _ in self.named[app]):
                self.sound &= len({y for k, y in self.named[app] if k != 3}) == 1
        if kind == 2 and more:
            self.sound &= app not in self.had
            self.sent_out[app] = x
        elif kind == 3:
            self.sound &= app not in self.had and self.sent_out.pop(app, x) == x
            self.had.add(app)
        elif did == 'tick':
            self.sound &= not self.sent_out

    def breaks(self, m, now=False):
        """The ended blocks with a difference. Which late answers were a yes is read from the table: the records do not say it.
        The amounts are those recorded when the step was applied; now: those of the barrier, a wrong reading of STANDIN-162."""
        n = 0
        for given in self.ended:
            known = [m.slot(k).request_amount if now else y for k, _, told, y in given if told or m.slot(k).response == STANDIN_CONFIRMED]
            n += (len(known), sum(known)) != (len(given), sum(x for _, x, *_ in given))
        return n


def view(m):
    """Puts the view of version 5 into the table and returns what has to be put back."""
    keep = {}

    def change(h, off, b):
        keep.setdefault(h, bytes(m.slot(h).b))
        m.slot(h).b[off:off + len(b)] = b
    change(0, 32, bytes(4))
    for a in range(m.A):
        change(1 + a, 16, sum((1 if e == STANDIN_CONFIRMED else e) << 4 * i for i in range(16)
                              for e in (m.auth(a).decision_log >> 4 * i & 15,)).to_bytes(8, 'little'))
        change(1 + m.A + a, 28, bytes(2))
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            if q.flags & UNREPORTED:
                change(h, 50, bytes([q.flags & ~UNREPORTED]))
            if q.response == STANDIN_CONFIRMED:
                change(h, 49, b'\1')
    for h, b in six.view(m).items():
        keep.setdefault(h, b)
    return keep


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines. regular: the stream is well formed, so VS5 is judged too, and the flags (STANDIN-169) where its
    clearings are in order as well: History.tidy."""
    if m.R < V:
        return six.check(m, earlier, history, regular)
    bad = []
    w = m.slot(0)

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    for a in range(m.A):
        s, led = m.auth(a), m.ledger(a)
        block, count, total, first = m.block(s), m.count(s), s.standin_sum, led.block_first
        day = day_of(block)
        need(s.network_next == s.window_next, 'VS1', a)
        need((block > 0) == (count > 0) == (total > 0) and (not block or total <= m.SUMS[day - 1] and count <= m.COUNTS[day - 1])
             and total <= count * m.MAX and count <= total
             and sum(s.decision_log >> 4 * i & 15 in (6, STANDIN_CONFIRMED) for i in range(16)) <= count, 'VS7', a)
        need(first <= s.window_base and (not first or block > 0) and (not m.clean or (first > 0) == (block > 0)), 'VS8', a)
        need(not s.b[39] and not any(led.b[30:32]), 'INV-013', a)
        if history and a not in history.unsure:
            b = history.blocks.get(a)
            want = (b['day'] + 4 * (b['answered'] and b['day'] < 4), len(b['given']), sum(x for _, x in b['given'])) if b else (0, 0, 0)
            need((block, count, total) == want, 'VS9', a)
        granted = [m.P0 + a * m.N + s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 in (1, STANDIN_CONFIRMED)]
        if history and all(m.slot(h).legs & 1 and len({x for _, x in history.named.get(h, ())}) == 1 for h in granted):
            need(s.holds_window == sum(m.slot(h).request_amount for h in granted), 'VS12', a)
        need(not s.holds_window or s.holds_window <= s.open_to_buy, 'VS13', a)
        need(s.status or not s.holds_window and not granted, 'VS14', a)
        if history:
            both = {m.P0 + a * m.N + s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 == STANDIN_CONFIRMED}
            both |= {h for h in range(m.P0 + a * m.N, m.P0 + a * m.N + m.N) if m.slot(h).response == STANDIN_CONFIRMED}
            need(both <= history.owned, 'VS15', a)
        ended = first - 1 if first else s.window_base       # the requests below belong to blocks that have ended
        since = history.since.get(a, 0) if history else 0
        for n in range(m.N):
            q = m.approval(a, n)
            need(q.legs < 8, 'WIRE-110', (a, n))
            open_mark = q.response == 6 and not q.legs & 4 and since <= n < ended
            need(not open_mark or q.flags & UNREPORTED, 'VS10', (a, n))
            need(not q.flags & UNREPORTED or q.response == 6 and n < ended, 'VS10', (a, n))
            old = q.flags & ~UNREPORTED
            if q.response == 6:
                need(q.state != 1 and q.state != 4 or q.legs & 5 == 5, 'V8' if q.state == 1 else 'V29', (a, n))
                need(q.state != 3, 'V10', (a, n))
                need(not old & 2 or q.legs & 5 == 5, 'V11', (a, n))
                need(q.state or not m.clean or q.legs & 5 != 5, 'V16', (a, n))
            if regular and history and history.tidy:
                need(not q.flags or q.response == 6 and old < 2, 'STANDIN-169', (a, n))
            if regular and q.response not in (0, 4, 15) and history:
                need((q.response in (6, 7, 12)) == history.asked.get((a, n), False)
                     and (q.response != 12 or m.P0 + a * m.N + n in history.answers), 'VS5', (a, n))
    if history and not history.unsure:
        need(w.standin_breaks == history.breaks(m), 'VS11', '')
    if history and history.sound:
        need(not w.recon_breaks, 'INV-023', '')
    need(not any(w.b[36:64]), 'INV-013', 0)
    keep = view(m)
    bad += five.check(m, [e[1] for e in earlier], history)
    restore(m, keep)
    return bad


def restore(m, keep):
    for h, b in keep.items():
        m.slot(h).b[:] = b


def snap(m):
    if m.R < V:
        return six.snap(m)
    keep = view(m)
    got = five.snap(m)
    restore(m, keep)
    return None, got
