"""Slots, acceptance, intake and settlement (rules-design 2 to 6)."""
import struct
from dataclasses import dataclass
from .records import DAY_NS, TICK, EOS, CHECKPOINT, crc
MAX_AMOUNT = 99_999_999

# ---- calendar (proleptic Gregorian, day 0 = 1970-01-01) ----
def civil(d):
    z = d + 719468; era = z // 146097; doe = z - era * 146097
    yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365
    doy = doe - (365 * yoe + yoe // 4 - yoe // 100); mp = (5 * doy + 2) // 153
    m = mp + 3 if mp < 10 else mp - 9
    return yoe + era * 400 + (m <= 2), m, doy - (153 * mp + 2) // 5 + 1
def dom(d): return civil(d)[2]
def year(d): return civil(d)[0]
def iso(d): return '%04d-%02d-%02d' % civil(d)
def epoch_day(y, m, d):
    y -= m <= 2; era = y // 400; yoe = y - era * 400
    doy = (153 * (m + (-3 if m > 2 else 9)) + 2) // 5 + d - 1
    return era * 146097 + yoe * 365 + yoe // 4 - yoe // 100 + doy - 719468

class Refused(Exception): pass
def id_of(q): return q.o

@dataclass
class Params:
    A: int = 1000; START_DAY: int = 21184; DAYS: int = 31; N: int = 256; I: int = 4
    RUN_TAG: int = 1; LATE_FEE_FIRST: int = None; LATE_FEE_REPEAT: int = None; HOLD_DAYS: int = None; ESTIMATE_DAYS: int = None; ESTIMATE_LIFE_DAYS: int = None
    @property
    def C(self): return len({civil(d)[:2] for d in range(self.START_DAY, self.START_DAY + self.DAYS)})
    def auth(self, a): return 1 + a
    def ledger(self, a): return 1 + self.A + a
    def statement(self, a, c): return 1 + 2 * self.A + a * self._C + c
    def approval(self, a, n): return 1 + 2 * self.A + self.A * self._C + a * self.N + n
    def __post_init__(self): self._C = self.C if self.DAYS >= 1 else 0
    @property
    def slot_count(self): return 1 + self.A * (2 + self._C + self.N)

LAYOUT = {
 'WORLD': dict(run_tag=(0,'Q'), last_settle_ns=(8,'Q'), windows_settled=(16,'I'), days_closed=(20,'I'), ticks_ignored=(24,'I'), recon_breaks=(28,'I')),
 'AUTH': dict(status=(0,'B'), cycle_day=(1,'B'), window_base=(2,'H'), window_next=(4,'H'), open_to_buy=(8,'q'), decision_log=(16,'Q'), credit_limit=(24,'I'), holds_window=(28,'I'), request_limit=(40,'H'), cycle_requests=(42,'H'), limit_next=(44,'H')),
 'LEDGER': dict(posted_balance=(0,'q'), confirmed_holds=(8,'q'), cycle_purchases=(16,'q'), cycles_closed=(24,'H'), cycle_purchase_count=(26,'H'), payment_next=(38,'H'), cycle_payments=(48,'q'), past_due=(56,'B'), cycle_late_fee=(58,'H')),
 'STATEMENT': dict(previous_balance=(0,'q'), purchases=(8,'q'), new_balance=(16,'q'), closing_day=(24,'I'), cut_day=(28,'I'), due_day=(32,'I'), purchase_count=(36,'H'), cycle_index=(38,'H'), status=(40,'B'), flags=(41,'B'), late_fee=(42,'H'), minimum_due=(44,'I'), payments=(48,'q')),
 'APPROVAL': dict(legs=(0,'B'), mcc=(2,'H'), request_amount=(4,'I'), request_s=(8,'I'), merchant=(12,'I'), clearing_amount=(16,'I'), clearing_s=(20,'I'), parts=(24,'I'), reversed_amount=(28,'I'), first_number=(44,'H'), first_day=(46,'H'), state=(48,'B'), response=(49,'B'), flags=(50,'B'), hold=(52,'I'), posted=(56,'I'), settled_s=(60,'I')),
}

class Slot:
    """Named access to the bytes of one slot of a table."""
    __slots__ = ('t', 'o', 'k', 'R')
    def __init__(s, table, idx, kind, R):
        object.__setattr__(s, 't', table); object.__setattr__(s, 'o', idx * 64); object.__setattr__(s, 'k', kind); object.__setattr__(s, 'R', R)
    def six(s): return int.from_bytes(s.t[s.o + 32:s.o + 38], 'little')
    def __getattr__(s, f):
        if s.k == 'LEDGER' and f in ('payments_window', 'payments_owed'):
            v = s.six()
            if s.R >= 3: return v & (1 << 43) - 1 if f == 'payments_window' else v >> 43
            if f == 'payments_owed': raise AttributeError('payments_owed exists from version 3 on')
            return v
        o, c = LAYOUT[s.k][f]
        return struct.unpack_from('<' + c, s.t, s.o + o)[0]
    def __setattr__(s, f, v):
        if s.k == 'LEDGER' and f in ('payments_window', 'payments_owed'):
            if s.R >= 3:
                w, b = s.payments_window, s.payments_owed
                if f == 'payments_window': w = v & (1 << 43) - 1
                else: b = v & 31
                v = w | b << 43
            s.t[s.o + 32:s.o + 38] = (v & (1 << 48) - 1).to_bytes(6, 'little'); return
        o, c = LAYOUT[s.k][f]
        n = struct.calcsize(c)
        s.t[s.o + o:s.o + o + n] = (v & (1 << 8 * n) - 1).to_bytes(n, 'little')
    def raw(s): return bytes(s.t[s.o:s.o + 64])
    def fields(s):
        d = {f: getattr(s, f) for f in LAYOUT[s.k]}
        if s.k == 'LEDGER':
            d['payments_window'] = s.payments_window
            if s.R >= 3: d['payments_owed'] = s.payments_owed
        return d

def minimum_due(b, f=0):
    if b <= 0: return 0
    return min(b, MAX_AMOUNT, max(2500, b // 100 + f))

class Model:
    """`mutate`: names of the wrong programs the text describes, to check what it says of them."""
    def __init__(m, R, p, mutate=()):
        if R not in (1, 2, 3, 4, 5, 7, 13): raise Refused('R')
        if not (p.A >= 1 and 1 <= p.START_DAY <= 60000 and 1 <= p.DAYS <= 3660 and 1 <= p.N <= 65535 and 1 <= p.I <= 65535 and 0 < p.RUN_TAG < 1 << 64): raise Refused('range')
        if R >= 7 and p.N > 2047: raise Refused('N')                          # LIFE-038
        if p.slot_count > 2 ** 32 - 1: raise Refused('id plan')
        if R >= 3:
            for x in (p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT):
                if x is None or not 0 <= x <= 65535: raise Refused('late fee')
        if R >= 4 and (p.HOLD_DAYS is None or not 1 <= p.HOLD_DAYS <= 3660): raise Refused('hold days')   # LIFE-001; below 4 it is not looked at (LIFE-005)
        if R >= 13:                                                                # LIFE-117, 118, 121
            for x in (p.ESTIMATE_DAYS, p.ESTIMATE_LIFE_DAYS):
                if x is None or not 1 <= x <= 3660: raise Refused('estimate days')
        m.R, m.p, m.mutate = R, p, set(mutate)
        m.first_rec = {}; m.first_two = {}                        # ghosts for VK9, VK10
        m.C = p.C
        m.table = bytearray(p.slot_count * 64)
        m.START_NS = p.START_DAY * DAY_NS; m.END_NS = (p.START_DAY + p.DAYS) * DAY_NS; m.OPEN_NS = m.START_NS - DAY_NS
        m.egress, m.dead, m.last_epoch, m.ended = [], [], 0, False
        m.payments_seen = {}                 # for V22 only: account -> [(number, amount)] accepted
        m.closes_seen = {}
        m.limit_seen = {}                    # for VL5 only: account -> [limit or None, [(number, closes seen before it)], cut days closed]
        m.closed_at = []; m.part_seen = {}; m.rev_seen = {}; m.posts = []; m.steps = 0      # ghosts for VP8 and LIFE-097/098
        m.clean = True; m.renewed = {}; m.confirmed_ns = {}
    def slot(m, i):
        p = m.p
        k = 'WORLD' if i == 0 else 'AUTH' if i <= p.A else 'LEDGER' if i <= 2 * p.A else 'STATEMENT' if i <= 2 * p.A + p.A * m.C else 'APPROVAL'
        return Slot(m.table, i, k, m.R)
    def kind(m, i): return m.slot(i).k
    world = property(lambda m: m.slot(0))
    def auth(m, a): return Slot(m.table, m.p.auth(a), 'AUTH', m.R)
    def ledger(m, a): return Slot(m.table, m.p.ledger(a), 'LEDGER', m.R)
    def statement(m, a, c): return Slot(m.table, m.p.statement(a, c), 'STATEMENT', m.R)
    def approval(m, a, n): return Slot(m.table, m.p.approval(a, n), 'APPROVAL', m.R)
    def stored(m, ts): return (ts - m.OPEN_NS) // 10 ** 9

    # ---- one record ----
    def apply(m, b):
        """Returns 'accepted', 'tick', 'checkpoint', 'end', 'ignored after end' or ('dead', reason)."""
        if m.ended: return 'ignored after end'
        assert len(b) == 128
        seq, ts, domain, cat, status, layout, prim, sec, c, flags, op, reason = struct.unpack_from('<QQIHBBqQIBBH', b)
        pl = b[64:]
        def dead(r, host=True):
            d = bytearray(b); d[45] = 0xFF if host else 0; d[46:48] = r.to_bytes(2, 'little'); m.dead.append(bytes(d)); return ('dead', r)
        if flags & 1 and c != crc(b): return dead(4)
        if status == 2: return dead(3)
        if status == 0xEE: return dead(1)
        if status not in (1, TICK, EOS, CHECKPOINT): return dead(2)
        if flags & 0xFE or op or reason or any(b[48:64]): return dead(5)
        if status != 1:
            if layout or domain or cat or prim or sec or any(pl): return dead(10)
            if status == CHECKPOINT:
                if seq <= m.last_epoch: return dead(9)
                m.last_epoch = seq; return 'checkpoint'
            if status == EOS: m.ended = True; return 'end'
            m.tick(ts); return 'tick'
        if not (1 <= layout <= 5 or layout == 0xA0): return dead(6)
        if layout != 0xA0: return dead(7)
        if domain >= m.p.slot_count: return dead(8)
        # application checks
        ok = flags & 1 and m.OPEN_NS <= ts < m.END_NS and (0 if m.R >= 13 and cat in (2, 3) and pl[33] == 2 else 1) <= prim <= (65535 if cat == 6 else MAX_AMOUNT) and sec == 0 and cat in ((1, 2, 3, 4) if m.R == 1 else (1, 2, 3, 4, 5) if m.R < 5 else (1, 2, 3, 4, 5, 6) if m.R < 7 else (1, 2, 3, 4, 5, 6, 8))
        if ok:
            k = m.kind(domain)
            ok = k == {1: 'AUTH', 2: 'AUTH', 3: 'APPROVAL', 4: 'APPROVAL', 5: 'LEDGER', 6: 'AUTH', 8: 'APPROVAL'}[cat]
        if ok:
            acct, second = struct.unpack_from('<II', pl)
            if cat == 1: ok = 1 <= pl[0] <= 28 and not any(pl[1:])
            elif cat == 6: ok = not any(pl)                      # LIMIT-009
            elif cat == 5:
                number = second & 0xFFFF
                ok = acct + m.p.A == domain and number <= 65534 and not any(pl[6:])
            else:
                ok = 1 <= acct <= m.p.A and m.p.approval(0, 0) <= second < m.p.slot_count
                if m.R >= 7 and cat == 4: ok = ok and pl[16] <= 31 and pl[17] <= 1 and not any(pl[18:])     # LIFE-045, 046
                elif m.R >= 13 and cat in (2, 3):                                                           # LIFE-125 to 131
                    knd, first = pl[33], pl[34] | pl[35] << 8
                    ok = ok and not any(pl[16:33]) and not any(pl[36:]) and knd <= 2 and (first == 0 or knd == 2)
                    if ok and knd == 2: ok = first < (second - m.p.approval(0, 0)) % m.p.N
                else: ok = ok and not any(pl[16:])                                                          # LIFE-047
                if ok:
                    a, n = divmod(second - m.p.approval(0, 0), m.p.N)
                    ok = a == acct - 1 and domain == (acct if cat == 2 else second)
        if not ok: return dead(11, False)
        m.clean = False
        if cat == 1: m._open(domain - 1, prim, pl[0])
        elif cat == 5: m._payment(domain - 1 - m.p.A, number, prim)
        elif cat == 6: m._limit_set(domain - 1, prim)
        else:
            merchant, mcc, issuer = struct.unpack_from('<IHH', pl, 8)
            if cat == 2:
                if a in m.limit_seen and m.limit_seen[a][0] is not None: m.limit_seen[a][1].append((n, m.closes_seen.get(a, 0)))   # VL5's note
                m._decide(a, n, prim, issuer, b)
            else:
                s = m.approval(a, n)
                if cat == 3 and m.R >= 13:                                    # 6, LIFE-142 to 146
                    knd, first = pl[33], pl[34] | pl[35] << 8
                    if not s.legs & 1: s.legs |= {0: 0, 1: 64, 2: 192}[knd]; m.first_rec[s.o] = (knd, first, prim)
                    if knd == 2 and s.first_number == 0: s.first_number = first + 1
                    if knd == 2: m.first_two.setdefault(s.o, first)
                if cat == 3 and not s.legs & 1:
                    s.legs |= 1; s.mcc = mcc; s.request_amount = prim; s.request_s = m.stored(ts); s.merchant = merchant
                elif cat == 8: m._reversal(s, prim)
                elif cat == 4 and m.R >= 7: m._part(s, pl[16], pl[17], prim, m.stored(ts))
                elif cat == 4 and not s.legs & 2:
                    s.legs |= 2; s.clearing_amount = prim; s.clearing_s = m.stored(ts)
        return 'accepted'
    # ---- version 7: approval-parts-design 6 (LIFE-060 to 069) ----
    def _reversal(m, s, x):
        m.rev_seen.setdefault(s.o, []).append(x)
        s.reversed_amount = max(s.reversed_amount, x); s.legs |= 32
    def _part(m, s, k, more, x, t):
        m.part_seen.setdefault(s.o, []).append((k, more, x, t))
        if s.parts >> k & 1: return                                   # a repeat, whatever it carries
        s.parts |= 1 << k; s.clearing_amount += x; s.clearing_s = t
        s.legs |= 2 | (0 if more else 16 if s.legs & 8 else 8)
    def _open(m, a, limit, cyc):
        s = m.auth(a)
        if s.status == 0: s.status = 1; s.cycle_day = cyc; s.credit_limit = limit; s.open_to_buy += limit
    # ---- version 5: mid-year-rule-design 4 and 5 ----
    def _limit_set(m, a, v):
        s = m.auth(a); m.limit_seen.setdefault(a, [None, []])
        if m.limit_seen[a][0] is None: m.limit_seen[a][0] = v
        if s.request_limit == 0: s.request_limit = v
    def _within(m, a, n):
        """The limit test, 5.2: True when the request is within the limit."""
        s = m.auth(a)
        if s.request_limit == 0: return True
        if n < s.limit_next: return False
        s.limit_next = n + 1
        if s.cycle_requests < s.request_limit: s.cycle_requests += 1; return True
        return False
    def _decide(m, a, n, x, issuer, b):
        within = m._within(a, n) if m.R >= 5 else True             # 5.1: before the cases, on every accepted leg
        s = m.auth(a); i = n - s.window_base
        if i < 0: return
        if i >= 16: s.window_next = max(s.window_next, n + 1); return
        if s.decision_log >> 4 * i & 15: return
        r = 4 if issuer != 1 + a % m.p.I else 3 if s.status == 0 else 5 if not within else 1 if x == 0 else 2 if x > s.open_to_buy - s.holds_window else 1
        s.decision_log |= r << 4 * i; s.window_next = max(s.window_next, n + 1)
        if r == 1:
            s.holds_window += x
            e = bytearray(b); e[22] = 2; e[40:44] = crc(e).to_bytes(4, 'little'); m.egress.append(bytes(e))

    # ---- 5.6 ----
    def _payment(m, a, num, x):
        l = m.ledger(a); nxt = l.payment_next
        m.payments_seen.setdefault(a, []).append((num, x))
        if num >= nxt:                                   # taken
            if m.R >= 3:
                old, new = l.payments_owed, 0
                for k in range(5):
                    q = num - 1 - k                      # number that bit k stands for from now on
                    if q < 0: owed = False
                    elif q >= nxt: owed = True           # just passed over
                    elif q == nxt - 1: owed = False      # the highest until now: taken
                    else: owed = bool(old >> (nxt - 2 - q) & 1) if nxt - 2 - q <= 4 else False
                    new |= owed << k
                l.payments_owed = new
            l.payments_window += x; l.payment_next = num + 1
        elif m.R >= 3:
            k = nxt - 2 - num                            # -1 for the highest itself
            if 0 <= k <= 4 and l.payments_owed >> k & 1:  # taken out of turn
                l.payments_window += x; l.payments_owed &= ~(1 << k)

    # ---- 6 ----
    def tick(m, S):
        w = m.world; w.run_tag = m.p.RUN_TAG
        if not (m.START_NS <= S <= m.END_NS and S > w.last_settle_ns): w.ticks_ignored += 1; return
        A, C, N, R = m.p.A, m.C, m.p.N, m.R; m.released = {}; m.stopped = set()
        p = w.last_settle_ns or m.START_NS; closes = S // DAY_NS > p // DAY_NS
        m.steps += 1
        for a in range(A):
            s, l = m.auth(a), m.ledger(a)
            B, X, log = s.window_base, s.window_next, s.decision_log
            for n in range(B, X): m.approval(a, n).response = (log >> 4 * (n - B) & 15 if n - B < 16 else 0) or 15
            T = 0
            for i in range(16):
                if log >> 4 * i & 15 == 1 and B + i < N:
                    q = m.approval(a, B + i)
                    if q.legs & 1: T += q.request_amount
            if T != s.holds_window: w.recon_breaks += 1
            s.decision_log = 0; s.holds_window = 0; s.window_base = X
            if R >= 13: m._settle13(a, l, S, closes)
            else:
                for n in range(N): m._settle_approval(l, m.approval(a, n), S, closes)
            if R >= 2:
                k = l.payments_window
                l.posted_balance -= k; l.cycle_payments += k; l.payments_window = 0
        days = range(p // DAY_NS, S // DAY_NS)
        tested = [set() for _ in days]
        if 'tests before closes' in m.mutate:
            for d in days:
                for a in range(A): m._due_test(a, d)
        for d in days:
            if R >= 2 and 'tests before closes' not in m.mutate:
                for a in range(A): m._due_test(a, d)
            for a in range(A): m._close(a, d, S // DAY_NS)
        if 'fee cleared at end of step' in m.mutate and len(days):
            for a in range(A):
                l = m.ledger(a)
                if l.cycles_closed and m.statement(a, l.cycles_closed - 1).cut_day == S // DAY_NS: l.cycle_late_fee = 0
        for a in range(A):
            s, l = m.auth(a), m.ledger(a); s.open_to_buy = s.credit_limit - l.posted_balance - l.confirmed_holds
            if 'x-open_to_buy before the expiry' in m.mutate: s.open_to_buy -= m.released.get(a, 0)
        w.days_closed += len(days); w.last_settle_ns = S; w.windows_settled += 1
        m.clean = True
    def _settle_approval(m, l, q, S, closes):
        """Confirm, post, expire (rules-design 6.3, approval-life-design 5).  Names in `mutate` starting with x- are wrong expiries."""
        if m.R >= 7: return m._settle7(l, q, S, closes)
        did = False; mu = m.mutate; now = m.stored(S)
        if 'x-expire before post' in mu and m.R >= 4: m._expire(l, q, S, closes)
        if q.state == 0 and q.legs & 1 and q.response:
            did = True
            if q.response == 1: q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold; m.confirmed_ns[id_of(q)] = S
            else: q.state = 3
        if q.legs & 2 and q.posted == 0 and not ('x-late clearing not posted' in mu and q.state == 4):
            did = True; k = q.clearing_amount; late = q.state == 4
            if q.state == 1:
                l.confirmed_holds -= q.hold; q.hold = 0
                if k > q.request_amount: q.flags |= 2
                q.state = 2
            elif q.state == 0: q.flags |= 1; q.state = 2
            elif q.state == 4:                                # the fourth case: no hold, state stays, AFTER_END
                q.flags |= 4
                if k > q.request_amount: q.flags |= 2
                m._late(l, q, mu)
            else: q.flags |= 1
            if late and 'x-late clearing capped' in mu: k = min(k, q.request_amount)
            q.posted = k; l.posted_balance += k; l.cycle_purchases += k
            if not (late and 'x-late not counted' in mu): l.cycle_purchase_count += 1
            if late and 'x-late keeps settled_s' in mu: did = False
        if did: q.settled_s = now
        if m.R >= 4 and 'x-expire before post' not in mu: m._expire(l, q, S, closes)
    def _settle7(m, l, q, S, closes):
        """approval-parts-design 7: confirm, post, release, over-clearing, expire."""
        now = m.stored(S)
        if q.state == 0 and q.legs & 1 and q.response:                # confirm, 6.3
            q.settled_s = now
            if q.response == 1: q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold
            else: q.state = 3
        d = q.clearing_amount - q.posted                              # post, LIFE-075 to 084
        if d > 0:
            q.posted += d; l.posted_balance += d; l.cycle_purchases += d; l.cycle_purchase_count += 1
            m.posts.append((m.steps, (q.o // 64 - m.p.approval(0, 0)) // m.p.N, q.o, d))
            if q.state == 0: q.state = 2; q.flags |= 1
            elif q.state == 3: q.flags |= 1
            elif q.state != 1: q.flags |= 4
            else: now = q.settled_s
            q.settled_s = now; now = m.stored(S)
        stands = max(0, q.request_amount - q.reversed_amount)
        if q.state == 1:                                              # release, LIFE-085 to 089
            rest = 0 if q.legs & 8 else max(0, stands - q.posted)
            l.confirmed_holds -= q.hold - rest; q.hold = rest
            if rest == 0: q.state = 2 if q.posted else 5; q.settled_s = now
        if q.state in (2, 4, 5) and not q.flags & 1 and q.posted > stands: q.flags |= 2     # LIFE-091
        if closes and q.state == 1 and now - q.settled_s >= m.p.HOLD_DAYS * 86400:          # expiry
            l.confirmed_holds -= q.hold; q.hold = 0; q.state = 4; q.settled_s = now
    # ---- version 13: approval-kinds-design 7 (LIFE-149 to 176) ----
    def root(m, a, n):
        """Request number of the first approval."""
        for _ in range(m.p.N + 1):                                  # a wrong table can name in a circle; the callers of misread_v13.py count that as named
            q = m.approval(a, n)
            if not q.legs & 128: return n
            n = q.first_number - 1
        raise ValueError('first_number names in a circle')
    def purchases(m, a):
        g = {}
        for n in range(m.p.N): g.setdefault(m.root(a, n), []).append(n)
        return g
    def closed(m, a, ns):
        return any(q.legs & 8 or (q.state == 2 and q.flags & 1) for q in (m.approval(a, n) for n in ns))
    @staticmethod
    def excess(q): return 0 if q.state == 0 or (q.state == 2 and q.flags & 1) else max(0, q.clearing_amount + q.reversed_amount - q.request_amount)
    @staticmethod
    def left(q): return max(0, q.request_amount - q.reversed_amount - q.clearing_amount)
    def life_end(m, q): return ((q.first_day or -(-q.settled_s // 86400)) + m.p.ESTIMATE_LIFE_DAYS) * 86400
    def _settle13(m, a, l, S, closes):
        now = m.stored(S); DAY = 86400; ap = [m.approval(a, n) for n in range(m.p.N)]; N = m.p.N
        opened = {n for n in range(N) if ap[n].state == 1}                       # open before the step
        new = set()                                                              # confirmed by this step
        for n, q in enumerate(ap):                                               # confirm
            if q.state == 0 and q.legs & 1 and q.response:
                q.settled_s = now; new.add(n)
                if q.response == 1: q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold
                else:
                    q.state = 3
                    if q.legs & 64: q.request_amount = 0
        g = m.purchases(a); of = {n: r for r, ns in g.items() for n in ns}
        useful = set()                                                           # joined with an amount, or an estimate: no UNMATCHED
        for r, ns in g.items():                                                  # join, 7.1
            if len(ns) == 1: continue
            b = None
            for n in ns:
                q = ap[n]
                if q.state != 1 or q.request_amount == 0: continue
                if closes and (now >= m.life_end(q) if q.legs & 64 else now - q.settled_s >= m.p.HOLD_DAYS * DAY): continue
                b = n; break
            for n in ns:
                x = ap[n]
                if not x.legs & 128 or x.state != 1 or n == b: continue
                if b is not None and x.request_amount + ap[b].request_amount <= MAX_AMOUNT:
                    q = ap[b]; k = x.request_amount
                    if k or q.legs & 64: useful.add(n)
                    l.confirmed_holds += k - x.hold; q.request_amount += k; q.hold += k
                    if q.legs & 64:
                        if q.first_day == 0: q.first_day = -(-q.settled_s // DAY)
                        q.settled_s = max(q.settled_s, x.settled_s)
                elif not (x.request_amount == 0 and b is None): continue
                x.request_amount = 0; x.hold = 0; x.state = 6; x.settled_s = now
        for r, ns in g.items():                                                  # convert, 7.2
            q = ap[r]
            if q.legs & 1 and not q.legs & 64 and q.state not in (0, 1) and any(ap[n].legs & 128 and ap[n].state == 1 for n in ns):
                q.legs |= 64
                if q.state == 3: q.request_amount = 0
                elif q.state == 4: q.request_amount = min(q.request_amount, q.posted + q.reversed_amount)
        hit = set()
        for n, q in enumerate(ap):                                               # post, 7.3
            d = q.clearing_amount - q.posted
            if d <= 0: continue
            q.posted += d; l.posted_balance += d; l.cycle_purchases += d; l.cycle_purchase_count += 1
            m.posts.append((m.steps, a, q.o, d)); hit.add(q.o)
            if q.state == 1: continue
            q.settled_s = now
            if q.state == 0: q.state = 2; q.flags |= 1
            elif q.state == 3: q.flags |= 1
            elif not any(ap[k].state == 1 for k in g[of[n]]): q.flags |= 4
        lowered = set()
        for r, ns in g.items():                                                  # settle, 7.4
            if len(ns) == 1: continue
            fresh = [n for n in ns if n in new and ap[n].state == 1 and ap[n].legs & 128]
            if fresh and any(ap[n].state == 4 for n in ns) and not any(n in opened for n in ns):
                q = ap[fresh[0]]
                for n in ns:
                    o = ap[n]
                    if o.state == 1: continue
                    k = min(m.left(q), o.clearing_amount)
                    if k: lowered.add(fresh[0])
                    e = min(k + o.reversed_amount, m.excess(o)); q.request_amount -= k; o.request_amount += e
            for n in ns:
                for k in ns:
                    if k == n or ap[k].state != 1: continue
                    t = min(m.excess(ap[n]), m.left(ap[k]))
                    if t: ap[n].request_amount += t; ap[k].request_amount -= t; lowered.add(k)
        for r, ns in g.items():                                                  # release, 7.5
            shut = m.closed(a, ns)
            for n in ns:
                q = ap[n]
                if q.state == 1:
                    rest = 0 if shut else max(0, q.request_amount - q.reversed_amount - q.posted)
                    l.confirmed_holds -= q.hold - rest; q.hold = rest
                    if rest == 0:
                        q.settled_s = now
                        q.state = 6 if not q.legs & 8 and q.request_amount > q.reversed_amount + q.posted else 2 if q.posted else 6 if n in lowered else 5
                if n in new and q.legs & 128 and q.state == 6 and n not in useful: q.flags |= 8
        for q in ap:                                                             # over-clearing
            if q.state == 4 and q.legs & 64 and q.o not in hit: continue
            if q.state in (2, 4, 5, 6) and not q.flags & 1 and q.posted > max(0, q.request_amount - q.reversed_amount): q.flags |= 2
        if closes:                                                               # expire
            still = {n for n in range(N) if ap[n].state == 1}
            for n in sorted(still):
                q = ap[n]; age = now - q.settled_s
                if not ((age >= m.p.ESTIMATE_DAYS * DAY or now >= m.life_end(q)) if q.legs & 64 else age >= m.p.HOLD_DAYS * DAY): continue
                l.confirmed_holds -= q.hold; q.hold = 0; q.state = 4; q.settled_s = now
                if q.legs & 64 or any(k in still and k != n for k in g[of[n]]): q.legs |= 64; q.request_amount = q.clearing_amount + q.reversed_amount
    def _late(m, l, q, mu):
        if 'x-late becomes CLEARED' in mu: q.state = 2
        if 'x-late without AFTER_END' in mu: q.flags &= ~4
        if 'x-late without OVER_CLEARED' in mu: q.flags &= ~2
        if 'x-late with NO_APPROVAL' in mu: q.flags |= 1
        if 'x-late releases again' in mu: l.confirmed_holds -= q.request_amount
    def _expire(m, l, q, S, closes):
        mu = m.mutate; now = m.stored(S); term = m.p.HOLD_DAYS * 86400
        if 'x-any step' in mu: closes = True
        if 'x-expires undecided legs too' in mu and closes and q.state == 0 and q.response == 1 and m.world.days_closed > term // 86400: q.state = 4; q.settled_s = now; return
        if 'x-never' in mu or not closes or q.state != 1: return
        age = now - q.settled_s
        if 'x-from the request' in mu: age = now - q.request_s
        if 'x-day numbers' in mu: age = (now // 86400 - q.settled_s // 86400) * 86400
        if 'x-real nanoseconds' in mu: age = (S - m.confirmed_ns.get(id_of(q), 0)) / 10 ** 9
        if 'x-as of the day end' in mu: age = now // 86400 * 86400 - q.settled_s
        if 'x-one step a day late' in mu: term += 86400
        if 'x-a day early' in mu: term -= 86400
        if 'x-seven always' in mu: term = 7 * 86400
        acct = (q.o // 64 - m.p.approval(0, 0)) // m.p.N
        if 'x-stops at the first hold within its term' in mu and acct in m.stopped: return
        if not (age > term if 'x-equality stands' in mu else age >= term): m.stopped.add(acct); return
        if 'x-renew once' in mu and q.settled_s < now - 1 and not m.renewed.get(id_of(q)): m.renewed[id_of(q)] = 1; q.settled_s = now; return
        a = (q.o // 64 - m.p.approval(0, 0)) // m.p.N
        if 'x-one a step' in mu and a in m.released: return
        if 'x-one a step in the table' in mu and m.released: return
        if 'x-expiry counts as a purchase' in mu: l.cycle_purchase_count += 1
        m.released[a] = m.released.get(a, 0) + q.hold
        if 'x-hold not released from ledger' not in mu: l.confirmed_holds -= q.hold
        if 'x-released twice' in mu: l.confirmed_holds -= q.hold
        end = q.settled_s + term
        if 'x-hold kept in slot' not in mu: q.hold = 0
        q.state = 3 if 'x-becomes DECLINED' in mu else 4
        if 'x-expiry keeps settled_s' in mu: return
        q.settled_s = end if 'x-settled_s is the end of the term' in mu else now // 86400 * 86400 if 'x-settled_s is midnight' in mu else now
    def fee(m, a, v):
        """The late fee for the failed statement v - 1 (6.6)."""
        z = m.statement(a, v - 1)
        lo = max(0, v - 6)
        fees = [m.statement(a, j).late_fee for j in range(lo, v)]
        if 'marks not fees' in m.mutate: fees = [m.statement(a, j).flags & 1 for j in range(lo, v)]
        if 'only uncapped fees' in m.mutate: fees = [m.statement(a, j).late_fee == m.p.LATE_FEE_FIRST for j in range(lo, v)]
        if 'same calendar year' in m.mutate: fees = [m.statement(a, j).late_fee for j in range(lo, v) if year(m.statement(a, j).closing_day) == year(z.due_day)]
        if 'no bound at 0' in m.mutate:
            fees = [Slot(m.table, m.p.statement(a, 0) + j, 'STATEMENT', m.R).late_fee for j in range(v - 6, v) if m.p.statement(a, 0) + j >= m.p.statement(0, 0)]
        return min(m.p.LATE_FEE_REPEAT if any(fees) else m.p.LATE_FEE_FIRST, z.minimum_due)
    def _due_test(m, a, d):
        l = m.ledger(a); v = l.cycles_closed
        if v < 1: return
        z = m.statement(a, v - 1)
        if z.due_day == d and l.cycle_payments < z.minimum_due:
            l.past_due = 1
            if m.R >= 3:
                f = m.fee(a, v); l.cycle_late_fee = f; l.posted_balance += f
    def _close(m, a, d, cut):
        s, l = m.auth(a), m.ledger(a); c = l.cycles_closed
        if not (s.status == 1 and s.cycle_day == dom(d) and c < m.C): return
        t = m.statement(a, c)
        t.previous_balance = m.statement(a, c - 1).new_balance if c else 0
        t.purchases = l.cycle_purchases; t.purchase_count = l.cycle_purchase_count
        t.new_balance = l.posted_balance; t.closing_day = d; t.cut_day = cut
        e = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
        u = cut + 21
        while dom(u) != e: u += 1
        t.due_day = u; t.cycle_index = c; t.status = 1
        l.cycle_purchases = 0; l.cycle_purchase_count = 0; l.cycles_closed = c + 1
        if m.R >= 2:
            t.payments = l.cycle_payments; t.flags = 1 if l.past_due == 1 else 0
            f = 0
            if m.R >= 3:
                f = t.late_fee = l.cycle_late_fee
                if 'fee cleared at end of step' not in m.mutate: l.cycle_late_fee = 0
            t.minimum_due = minimum_due(t.new_balance, f)
            l.cycle_payments = 0; l.past_due = 0
        if m.R >= 5: s.cycle_requests = 0
        m.closes_seen[a] = m.closes_seen.get(a, 0) + 1
        m.closed_at.append((a, c, m.steps, t.purchases, t.purchase_count))

    # ---- views ----
    def year_to_date(m, a, c, by='closing_day'):
        y = year(getattr(m.statement(a, c), by))
        return sum(m.statement(a, j).late_fee for j in range(c + 1) if year(getattr(m.statement(a, j), by)) == y)
    def account(m, a):
        return dict(auth=m.auth(a).fields(), ledger=m.ledger(a).fields(),
                    statements=[m.statement(a, c).fields() for c in range(m.ledger(a).cycles_closed)],
                    approvals=[m.approval(a, n).fields() for n in range(m.p.N)])

def statement_line(m, a, c):
    """proof-design 2."""
    s = m.statement(a, c)
    t = f'statement account {a} cycle {c} closed {iso(s.closing_day)} due {iso(s.due_day)} previous {s.previous_balance} purchases {s.purchases} in {s.purchase_count} postings, new balance {s.new_balance}'
    if m.R >= 2: t += f', payments {s.payments}, minimum due {s.minimum_due}'
    if m.R >= 3: t += f', late fee {s.late_fee}, fees this year {m.year_to_date(a, c)}, late fee up to {max(m.p.LATE_FEE_FIRST, m.p.LATE_FEE_REPEAT)}'
    if m.R >= 2 and s.flags & 1: t += ' PAST_DUE'
    return t

def replay(version, params, records, account=0):
    """The account's fields after each record of `records` (128-byte records)."""
    m = Model(version, params); out = []
    for r in records: m.apply(r); out.append(m.account(account))
    return out

def resume(m, R=None, table=None):
    """Another process that applies version R (the same one by default): the table and the reader's epoch, nothing else.  What it carries besides
    (outputs, the notes of V22 and VL5) is kept for the comparison and the checker and read by no rule."""
    q = Model(R or m.R, m.p, m.mutate); q.table = bytearray(m.table if table is None else table); q.last_epoch = m.last_epoch
    q.first_rec, q.first_two = m.first_rec, m.first_two
    q.part_seen, q.rev_seen, q.posts, q.steps, q.closed_at = m.part_seen, m.rev_seen, m.posts, m.steps, m.closed_at
    q.egress, q.dead, q.payments_seen, q.limit_seen, q.closes_seen, q.clean = list(m.egress), list(m.dead), m.payments_seen, m.limit_seen, m.closes_seen, m.clean
    return q
