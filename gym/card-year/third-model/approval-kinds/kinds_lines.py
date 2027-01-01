"""Holds the requirement lines of earlier versions that are still in force at rules version 13 against the right tables.

A line of an earlier version that names no last version also holds at version 13. For each line in LINES this script has the line's
condition and outcome as a test of one record: the slots before it, the slots after it, egress and dead letters. Every worked example at
version 13 is played on model A, record by record. A line that a right table breaks must end below 13 in the specs file.

python3 kinds_lines.py [N]       the lines on the worked examples, and on N mixed streams
python3 kinds_lines.py list      the lines of earlier versions in force at 13 that have no test here: these can only be read

Lines about the table at a barrier are judged by kinds_invariants.py; IN_CHECK names them."""
import collections
import glob
import os
import re
import sys
import kinds_a as A
import kinds_check as check
import kinds_examples as ex
import kinds_invariants as inv
import kinds_streams
from kinds_a import DAY_NS, u
TREE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../docs/intent/gym/card-year')
NEW = {'LIFE': 131, 'ENGINE-OPS': 241, 'ENGINE-TICK': 141, 'ENGINE-SETTLE': 191, 'ENGINE-RUN': 361, 'WORLD': 1041, 'PROOF': 1881}    # version 13's own begin here
IN_CHECK = ['INV-%03d' % i for i in (1, 5, 6, 7, 10, 12, 14, 15, 16, 17, 29, 31, 32, 33, 34, 36, 37)] + \
           ['LIFE-%03d' % i for i in (31, 99, 100, 104, 106, 107, 108, 109, 110, 111)] + ['LIMIT-%03d' % i for i in range(43, 48)]


def in_force(text):
    """Does the condition of the line admit version 13?"""
    m = re.search(r'(?:`R`|rules version)(?: of [^,]{0,40}?)? is (\d+) (or lower|or higher|to (\d+))', text)
    if m:
        return m[2] == 'or higher' or m[2] == 'or lower' and int(m[1]) >= 13 or bool(m[3]) and int(m[3]) >= 13
    m = re.search(r'(?:`R`|rules version)(?: of [^,]{0,40}?)?(?: is|,? =) (\d+)(?:(?:, (?:\d+, )*\d+)? (?:or|and) (\d+))?', text) or re.search(r'`R = (\d+)`', text)
    return not m or 13 in [int(x) for x in m.groups() if x] or bool(re.search(r'\b13\b', text[:m.end() + 20]))


def older():
    """{id: (file, marker, text)} of every line that is not version 13's own."""
    out = {}
    for f in sorted(glob.glob(TREE + '/**/*-specs.md', recursive=True)):
        for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z0-9-]+)-(\d+)\*\* — (.*)$', open(f, encoding='utf-8').read(), re.M):
            area = m[2].replace('RULES-', '')
            if int(m[3]) < NEW.get(area, 10**6):
                out[f'{area}-{m[3]}'] = os.path.basename(f), m[1], m[4]
    return out


class V:
    """One slot as a dict of its fields; raw: its bytes."""
    def __init__(self, m, kind, b):
        self.raw = b
        for f, (o, n, s) in A.F[kind].items():
            setattr(self, f, int.from_bytes(b[o:o + n], 'little', signed=bool(s)))


class Seen:
    """What one record did: slots before and after."""
    def __init__(self, m, r, before, egress, dead):
        self.m, self.r, self.cat = m, r, u(r, 20, 2) if r[22] == 1 else 0
        self.tick, self.t0, self.S = r[22] == 0xFC, before, u(r, 8, 8)
        self.kept, self.rows = {}, None
        self.eg, self.dq = -egress, -dead                   # play() adds what stands there after the record

    def get(self, h, kind, late=True):
        if (h, late) not in self.kept:
            t = self.t1 if late else self.t0
            self.kept[h, late] = V(self.m, kind, t[64 * h:64 * h + 64])
        return self.kept[h, late]


def approvals(e):
    """Of an effective TICK: (account, number, before with the response of the window close, after, state after the confirm rule)."""
    if e.rows is None:
        e.rows = list(look(e))
    return e.rows


def look(e):
    m = e.m
    for a in range(m.A):
        s = e.get(1 + a, 'AUTH', False)
        for n in range(m.N):
            h = m.P0 + a * m.N + n
            b, d = V(m, 'APPROVAL', e.t0[64 * h:64 * h + 64]), e.get(h, 'APPROVAL')
            i = n - s.window_base
            if s.window_base <= n < s.window_next:
                b.response = (s.decision_log >> 4 * i & 15 if i < 16 else 0) or 15
            state = b.state
            if b.state == 0 and b.legs & 1 and b.response:
                state = 1 if b.response == 1 else 3
            yield a, n, b, d, state


LINES = {}


def line(*ids):
    def put(f):
        for i in ids:
            LINES[i] = f
        return f
    return put


def step(f):
    """A test of each approval at an effective TICK."""
    def g(e):
        if e.effective:
            for x in approvals(e):
                ok = f(e, *x)
                if ok is not None:
                    yield ok
    return g


def account(f):
    """A test of each account at an effective TICK: (e, a, auth before, auth after, ledger before, ledger after)."""
    def g(e):
        if e.effective:
            for a in range(e.m.A):
                ok = f(e, a, e.get(1 + a, 'AUTH', False), e.get(1 + a, 'AUTH'), e.get(1 + e.m.A + a, 'LEDGER', False), e.get(1 + e.m.A + a, 'LEDGER'))
                if ok is not None:
                    yield ok
    return g


def leg(*cats):
    """A test of one accepted record: (e, slot before, slot after)."""
    def wrap(f):
        def g(e):
            if e.cat in cats and not e.dq:
                k = 'AUTH' if e.cat in (1, 2, 6) else 'LEDGER' if e.cat == 5 else 'APPROVAL'
                h = u(e.r, 16, 4)
                ok = f(e, e.get(h, k, False), e.get(h, k))
                if ok is not None:
                    yield ok
        return g
    return wrap


# -- every record
line('WIRE-112', 'SETTLE-011')(lambda e: [all(k == u(e.r, 16, 4) for k in e.changed)] if e.cat and not e.dq else [])
line('WIRE-114')(lambda e: [all(k <= e.m.A or k >= e.m.P0 and e.t0[64 * k + 48:64 * k + 64] == e.t1[64 * k + 48:64 * k + 64] or e.cat == 5 for k in e.changed)] if not e.tick else [])
line('WIRE-060', 'WIRE-061')(lambda e: [not e.changed] if e.r[22] in (0xFF, 0xFE) else [])
line('WIRE-062')(lambda e: [not e.eg and not e.dq] if e.r[22] in (0xFF, 0xFE, 0xFC) else [])
line('WIRE-086', 'WIRE-087')(lambda e: [not e.changed and not e.eg] if e.dq else [])
line('WIRE-088', 'WIRE-089', 'WIRE-090')(lambda e: [e.dq == 1 and e.m.dlq[-1] == e.r[:45] + bytes((0, 11, 0)) + e.r[48:]] if e.dq and e.m.dlq[-1][46] == 11 else [])
line('WIRE-092', 'WIRE-093')(lambda e: [e.eg == 1 and e.m.egress[-1][:40] == e.r[:22] + b'\2' + e.r[23:40] and e.m.egress[-1][44:] == e.r[44:]] if e.eg else [])
line('WIRE-096')(lambda e: [e.cat == 2] if e.eg else [])
line('WIRE-073')(lambda e: [bool(e.dq)] if e.cat and e.cat != 6 and not 1 <= u(e.r, 24, 8) <= A.MAX and not (e.r[97] == 2 and e.cat in (2, 3) and u(e.r, 24, 8) == 0) else [])
line('WIRE-024')(lambda e: [0 <= e.get(1 + a, 'AUTH').holds_window <= 16 * A.MAX for a in range(e.m.A)])
line('LIFE-058')(lambda e: [q.clearing_amount <= 3_199_999_968 and q.posted <= 3_199_999_968 and q.reversed_amount <= A.MAX for q in e.all_after()])
line('LIFE-059')(lambda e: [0 <= e.get(1 + e.m.A + a, 'LEDGER').confirmed_holds <= e.m.N * A.MAX for a in range(e.m.A)])
line('LIFE-093')(lambda e: [not b.flags & ~d.flags for b, d in zip(e.all_before(), e.all_after())])

# -- one accepted record
line('AUTH-009', 'AUTH-012', 'AUTH-014', 'LIMIT-035', 'LIMIT-036', 'AUTH-022')(leg(2)(lambda e, b, d:
     b.raw[:2] == d.raw[:2] and b.raw[2:4] == d.raw[2:4] and b.open_to_buy == d.open_to_buy and b.credit_limit == d.credit_limit
     and (not (n_of(e) < b.window_base or n_of(e) - b.window_base >= 16 or b.decision_log >> 4 * (n_of(e) - b.window_base) & 15)
          or not e.eg and b.decision_log == d.decision_log and b.holds_window == d.holds_window)))
line('AUTH-010', 'AUTH-017')(leg(2)(lambda e, b, d: d.window_next == max(b.window_next, n_of(e) + 1) if n_of(e) >= b.window_base else None))
line('AUTH-016', 'AUTH-018', 'AUTH-020', 'AUTH-030', 'LIMIT-032', 'LIMIT-033', 'LIMIT-034')(leg(2)(lambda e, b, d: fresh_decision(e, b, d)))
line('AUTH-025')(leg(2)(lambda e, b, d: code(e, b, d) == 4 if code(e, b, d) and u(e.r, 78, 2) != 1 + a_of(e) % e.m.I else None))
line('AUTH-026')(leg(2)(lambda e, b, d: code(e, b, d) == 3 if code(e, b, d) and u(e.r, 78, 2) == 1 + a_of(e) % e.m.I and not b.status else None))
line('LIMIT-030', 'LIMIT-031')(leg(2)(lambda e, b, d: (code(e, b, d) == 2) == (u(e.r, 24, 8) > b.open_to_buy - b.holds_window)
     if code(e, b, d) in (1, 2) and u(e.r, 24, 8) else None))
line('LIMIT-021')(leg(2)(lambda e, b, d: b.raw[40:48] == d.raw[40:48] if not u(b.raw, 40, 2) else None))
line('LIMIT-022', 'LIMIT-023', 'LIMIT-024')(leg(2)(lambda e, b, d: limited(e, b.raw, d.raw)))
line('AUTH-033')(leg(3)(lambda e, b, d: d.legs & 63 == b.legs & 63 | 1 if not b.legs & 1 else None))
line('AUTH-034', 'AUTH-035', 'AUTH-036', 'AUTH-037')(leg(3)(lambda e, b, d: (d.mcc, d.request_amount, d.request_s, d.merchant) ==
     (u(e.r, 76, 2), u(e.r, 24, 8), e.m.sec(e.S), u(e.r, 72, 4)) if not b.legs & 1 else None))
line('AUTH-038')(leg(3)(lambda e, b, d: b.raw[16:24] == d.raw[16:24] and b.raw[48:] == d.raw[48:]))
line('AUTH-039')(leg(3)(lambda e, b, d: b.raw[:44] + b.raw[46:] == d.raw[:44] + d.raw[46:] if b.legs & 1 else None))
line('AUTH-040', 'AUTH-047', 'LIFE-069')(leg(3, 4, 8)(lambda e, b, d: not e.eg))
line('AUTH-045')(leg(4)(lambda e, b, d: b.raw[2:16] == d.raw[2:16] and b.raw[48:] == d.raw[48:]))
line('LIFE-060', 'LIFE-061', 'LIFE-062', 'LIFE-063', 'LIFE-064', 'LIFE-065', 'LIFE-066')(leg(4)(lambda e, b, d: part(e, b, d)))
line('LIFE-067', 'LIFE-068')(leg(8)(lambda e, b, d: d.reversed_amount == max(b.reversed_amount, u(e.r, 24, 8)) and d.legs == b.legs | 32))
line('LIFE-071')(leg(4, 8)(lambda e, b, d: not any(k <= e.m.A for k in e.changed)))
line('LIMIT-014')(lambda e: [e.t0[64 * k + 32:64 * k + (40 if k <= e.m.A else 44)] == e.t1[64 * k + 32:64 * k + (40 if k <= e.m.A else 44)]
     and e.t0[64 * k + 46:64 * k + 64] == e.t1[64 * k + 46:64 * k + 64] for k in e.changed if k <= e.m.A or k >= e.m.P0] if e.cat else [])

# -- the step, by account
line('SETTLE-019', 'SETTLE-020', 'SETTLE-021', 'SETTLE-022')(account(lambda e, a, s, t, l, k: (t.decision_log, t.holds_window, t.window_base) ==
     (0, 0, s.window_next) and (s.status, s.cycle_day, s.window_next, s.credit_limit) == (t.status, t.cycle_day, t.window_next, t.credit_limit)))
line('SETTLE-050', 'LIFE-020')(account(lambda e, a, s, t, l, k: t.open_to_buy == t.credit_limit - k.posted_balance - k.confirmed_holds))
line('SETTLE-066')(account(lambda e, a, s, t, l, k: t.open_to_buy > t.credit_limit - k.confirmed_holds if k.posted_balance < 0 else None))
line('SETTLE-033', 'LIFE-076', 'LIFE-090')(account(lambda e, a, s, t, l, k: k.posted_balance - l.posted_balance + u(l.raw, 32, 6) % 2**43
     - (k.cycle_late_fee if k.cycle_late_fee != l.cycle_late_fee else 0) == posted(e, a)[0] if not k.cycles_closed - l.cycles_closed else None))
line('SETTLE-034', 'LIFE-077')(account(lambda e, a, s, t, l, k: k.cycle_purchases - l.cycle_purchases == posted(e, a)[0] if k.cycles_closed == l.cycles_closed else None))
line('SETTLE-035', 'LIFE-078')(account(lambda e, a, s, t, l, k: k.cycle_purchase_count - l.cycle_purchase_count == posted(e, a)[1] if k.cycles_closed == l.cycles_closed else None))
line('SETTLE-062', 'SETTLE-063')(account(lambda e, a, s, t, l, k: u(k.raw, 32, 6) % 2**43 == 0 and l.payment_next == k.payment_next))
line('LIMIT-039', 'LIMIT-040', 'ENGINE-TICK-035')(account(lambda e, a, s, t, l, k: (s.raw[40:42], s.raw[44:46]) == (t.raw[40:42], t.raw[44:46])
     and t.raw[42:44] == (bytes(2) if k.cycles_closed != l.cycles_closed else s.raw[42:44])))
line('LIFE-096')(account(lambda e, a, s, t, l, k: l.raw == k.raw if quiet(e, a, l, k) else None))
line('LIFE-012', 'LIFE-085', 'SETTLE-025', 'LIFE-074')(account(lambda e, a, s, t, l, k: k.confirmed_holds == sum(d.hold for x, n, b, d, w in approvals(e) if x == a)))

# -- the step, by approval: b before (with the response of the window close), d after, w the state after the confirm rule
line('SETTLE-012', 'SETTLE-013', 'SETTLE-014', 'SETTLE-015', 'SETTLE-016')(step(lambda e, a, n, b, d, w: d.response == b.response))
line('SETTLE-023', 'SETTLE-026')(step(lambda e, a, n, b, d, w: d.state != 0 and (w != 3 or d.state == 3) if b.state == 0 and w else None))
line('SETTLE-028', 'SETTLE-029', 'SETTLE-041', 'SETTLE-042', 'LIFE-080', 'LIFE-019')(step(lambda e, a, n, b, d, w:
     ((d.state, d.flags) == (2, 1) if b.legs & 2 else d.raw[48:] == b.raw[48:]) if w == 0 and b.response != 15 and not b.response else None))
line('SETTLE-032', 'LIFE-075', 'SETTLE-010', 'ENGINE-TICK-005')(step(lambda e, a, n, b, d, w: d.posted == b.clearing_amount))
line('SETTLE-039')(step(lambda e, a, n, b, d, w: d.flags == 2 if b.legs & 2 and not b.posted and w == 1 and b.clearing_amount > b.request_amount else None))
line('SETTLE-043', 'SETTLE-044', 'LIFE-081')(step(lambda e, a, n, b, d, w: d.state == 3 and (d.flags == 1 if b.clearing_amount else not d.flags) if w == 3 else None))
line('SETTLE-049')(step(lambda e, a, n, b, d, w: d.raw[:48] == b.raw[:48]))
line('LIMIT-042', 'ENGINE-TICK-036')(step(lambda e, a, n, b, d, w: d.raw[:48] == b.raw[:48]))
LINES['LIMIT-042'] = step(lambda e, a, n, b, d, w: d.raw[1:4] + d.raw[8:46] == b.raw[1:4] + b.raw[8:46] and not (d.legs ^ b.legs) & ~64)
line('LIFE-011', 'LIFE-013', 'LIFE-014', 'LIFE-015')(step(lambda e, a, n, b, d, w: (d.hold, d.settled_s) == (0, e.now) and not d.flags & 9 if d.state == 4 and b.state != 4 else None))
line('LIFE-016', 'LIFE-018', 'ENGINE-TICK-033')(step(lambda e, a, n, b, d, w: d.state != 4 or b.state == 4 if not e.closes or b.state != 1 else None))
line('ENGINE-TICK-032')(step(lambda e, a, n, b, d, w: not (d.state == 1 and e.closes and e.now - d.settled_s >= (e.m.ESTIMATE if d.legs & 64 else e.m.HOLD) * 86_400)))
line('LIFE-022', 'LIFE-024')(step(lambda e, a, n, b, d, w: (d.state, d.hold) == (4, 0) if b.state == 4 else None))
line('LIFE-079')(step(lambda e, a, n, b, d, w: not d.flags and (d.settled_s == b.settled_s or d.settled_s == e.now and d.first_day > 0 and d.legs & 64 > 0)
                      if b.state == d.state == 1 and d.posted > b.posted else None))            # the join rule of the same step may have renewed it
line('LIFE-083', 'LIFE-088')(step(lambda e, a, n, b, d, w: d.settled_s == e.now if d.posted > b.posted and w != 1 or w == 1 and d.state != 1 else None))
line('LIFE-086')(step(lambda e, a, n, b, d, w: d.settled_s == b.settled_s if b.state == d.state == 1 and not (d.first_day and d.settled_s > b.settled_s and d.legs & 64) else None))
line('LIFE-089')(step(lambda e, a, n, b, d, w: (d.state, d.legs >> 7) == (6, 1) if d.flags & 8 and not b.flags & 8 else None))
line('LIFE-091')(step(lambda e, a, n, b, d, w: bool(d.flags & 2) if d.state in (2, 4, 5) and not d.flags & 1 and d.posted > max(0, d.request_amount - d.reversed_amount) else None))
line('LIFE-084')(step(lambda e, a, n, b, d, w: d.posted == b.posted if b.clearing_amount == b.posted else None))
line('ENGINE-SETTLE-076')(lambda e: [due_seen(e)] if e.effective else [])

# -- WORLD
line('SETTLE-001')(lambda e: [e.get(0, 'WORLD').run_tag == e.m.RUN_TAG] if e.tick else [])
line('SETTLE-004', 'SETTLE-005')(lambda e: [e.get(0, 'WORLD').ticks_ignored == e.get(0, 'WORLD', False).ticks_ignored + 1 and set(e.changed) <= {0}] if e.tick and not e.effective else [])
line('SETTLE-006', 'SETTLE-007', 'SETTLE-008')(lambda e: [(w.ticks_ignored, w.last_settle_ns, w.windows_settled) == (v.ticks_ignored, e.S, v.windows_settled + 1)
     for v, w in ((e.get(0, 'WORLD', False), e.get(0, 'WORLD')),)] if e.effective else [])
line('SETTLE-017', 'SETTLE-018')(lambda e: [e.get(0, 'WORLD').recon_breaks - e.get(0, 'WORLD', False).recon_breaks == breaks(e)] if e.effective else [])


def n_of(e): return (u(e.r, 68, 4) - e.m.P0) % e.m.N
def a_of(e): return (u(e.r, 68, 4) - e.m.P0) // e.m.N


def code(e, b, d):
    """The response code that the record was given, or 0 when no decision was taken."""
    i = n_of(e) - b.window_base
    return 0 if not 0 <= i < 16 or b.decision_log >> 4 * i & 15 else d.decision_log >> 4 * i & 15


def fresh_decision(e, b, d):
    c = code(e, b, d)
    if not c:
        return None
    i = n_of(e) - b.window_base
    return (d.decision_log == b.decision_log | c << 4 * i and e.eg == (c == 1)
            and d.holds_window == b.holds_window + (u(e.r, 24, 8) if c == 1 else 0))


def limited(e, b, d):
    limit, count, following, n = u(b, 40, 2), u(b, 42, 2), u(b, 44, 2), n_of(e)
    if not limit:
        return None
    want = (count, following) if n < following else (count + 1, n + 1) if count < limit else (count, n + 1)
    return (u(d, 42, 2), u(d, 44, 2)) == want


def part(e, b, d):
    k, more = e.r[80], e.r[81]
    if b.parts >> k & 1:
        return b.raw == d.raw
    legs = b.legs | 2 | (0 if more else 16 if b.legs & 8 else 8)
    return (d.parts, d.clearing_amount, d.clearing_s, d.legs) == (b.parts | 1 << k, b.clearing_amount + u(e.r, 24, 8), e.m.sec(e.S), legs)


def posted(e, a):
    gone = [d.posted - b.posted for x, n, b, d, w in approvals(e) if x == a and d.posted != b.posted]
    return sum(gone), len(gone)


def quiet(e, a, l, k):
    rows = [(b, d, w) for x, n, b, d, w in approvals(e) if x == a]
    return not e.closes and not u(l.raw, 32, 6) % 2**43 and all(b.state == w and b.posted == d.posted and d.hold >= b.hold for b, d, w in rows)


def breaks(e):
    n = 0
    for a in range(e.m.A):
        s = e.get(1 + a, 'AUTH', False)
        held = [b.request_amount for x, k, b, d, w in approvals(e) if x == a and 0 <= k - s.window_base < 16
                and s.decision_log >> 4 * (k - s.window_base) & 15 == 1 and b.legs & 1]
        n += sum(held) != s.holds_window
    return n


def due_seen(e):
    """The first check of ENGINE-SETTLE-076: an approval that a rule other than the expiry changed was in the window or noted."""
    if e.closes:
        return True                                         # the end of a term is no due approval, and the two cannot be told apart here
    for a, n, b, d, w in approvals(e):
        s = e.get(1 + a, 'AUTH', False)
        if b.raw[:49] + b.raw[50:] != d.raw[:49] + d.raw[50:] and not s.window_base <= n < s.window_next and e.m.P0 + a * e.m.N + n not in e.noted:
            return False
    return True


def play(par, recs, on):
    """Feeds the records to model A at version 13 and calls on(id, ok) for each test of each line."""
    m, noted = check.new_a(par), set()
    t1 = bytes(m.table())
    for r in recs:
        e = Seen(m, r, t1, len(m.egress), len(m.dlq))
        w = V(m, 'WORLD', t1[:64])
        e.effective = e.tick and m.START_NS <= e.S <= m.END_NS and e.S > w.last_settle_ns
        before = w.last_settle_ns or m.START_NS
        if r[22] == 1 and e.cat in (3, 4, 8):
            noted.add(u(r, 16, 4))
        m.push(r)
        e.eg, e.dq = e.eg + len(m.egress), e.dq + len(m.dlq)
        t1 = bytes(m.table())
        e.t1, e.now, e.closes, e.noted = t1, m.sec(e.S), e.S // DAY_NS > before // DAY_NS, noted
        e.changed = [] if e.t0 == t1 else [k for k in range(m.slot_count) if e.t0[64 * k:64 * k + 64] != t1[64 * k:64 * k + 64]]
        e.all_before = lambda: [e.get(h, 'APPROVAL', False) for h in range(m.P0, m.slot_count)]
        e.all_after = lambda: [e.get(h, 'APPROVAL') for h in range(m.P0, m.slot_count)]
        for i, f in LINES.items():
            for ok in f(e):
                on(i, ok)
        if e.effective:
            noted = set()


def main(n=0):
    lines, count, bad = older(), collections.Counter(), collections.defaultdict(dict)
    where = None

    def on(i, ok):
        count[i] += 1
        if not ok:
            bad[i][where] = bad[i].get(where, 0) + 1
    cases = [(s.split(':')[0], ex.records(s)) for s in ex.sections()]
    cases = [(k, c[0], [e[0] for e in c[1]]) for k, c in cases if c and c[0]['R'] == 13 and len(c[2]) == 1]
    cases += [(f'mixed {k}', *kinds_streams.make(k)) for k in range(n) if kinds_streams.make(k)[0]['R'] == 13]
    for where, par, recs in cases:
        play(par, recs, on)
        for v in check.judged(par, recs):
            bad[v][where] = 1
    open_, fault = {i for i, (f, mark, t) in lines.items() if in_force(t)}, []
    for i in sorted(bad):
        state = 'not a line' if i not in lines else 'in force at 13' if i in open_ else 'ends below 13'
        print(f"{i}: broken in {len(bad[i])} of {len(cases)}, first {' '.join(list(bad[i])[:5])}; {state}")
        fault += [i] if state != 'ends below 13' else []
    tested = {i for i in LINES if count[i]}
    print(len(cases), 'streams;', sum(count.values()), 'tests;', len(tested), 'lines tested and', len(IN_CHECK), 'by the invariants;',
          'tests that no record reached:', *(sorted(set(LINES) - tested) or ['none']))
    print('unknown ids:', *(sorted((set(LINES) | set(IN_CHECK)) - set(lines)) or ['none']))
    print(len(lines), 'lines of earlier versions,', len(open_), 'in force at 13; broken and in force:', *(fault or ['none']))
    return not fault


def rest():
    lines, by = older(), collections.Counter()
    for i, (f, mark, t) in lines.items():
        if in_force(t) and i not in LINES and i not in IN_CHECK:
            by[f] += 1
            print(f, i, mark, t[:160], sep='\t')
    print(*by.items(), sum(by.values()), sep='\n')


if __name__ == '__main__':
    if sys.argv[1:] == ['list']:
        rest()
    else:
        sys.exit(not main(*map(int, sys.argv[1:])))
