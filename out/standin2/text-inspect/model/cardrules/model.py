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
    RUN_TAG: int = 1; LATE_FEE_FIRST: int = None; LATE_FEE_REPEAT: int = None; HOLD_DAYS: int = None
    STANDIN_TIMER_MS: int = None; STANDIN_MAX_AMOUNT: int = None; STANDIN_DAY_SUM: int = None; STANDIN_DAY_COUNT: int = None
    STANDIN_DAY2_SUM: int = None; STANDIN_DAY3_SUM: int = None; STANDIN_DAY4_SUM: int = None; STANDIN_DAY2_COUNT: int = None; STANDIN_DAY3_COUNT: int = None; STANDIN_DAY4_COUNT: int = None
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
 'WORLD': dict(run_tag=(0,'Q'), last_settle_ns=(8,'Q'), windows_settled=(16,'I'), days_closed=(20,'I'), ticks_ignored=(24,'I'), recon_breaks=(28,'I'), standin_breaks=(32,'I')),
 'AUTH': dict(status=(0,'B'), cycle_day=(1,'B'), window_base=(2,'H'), window_next=(4,'H'), open_to_buy=(8,'q'), decision_log=(16,'Q'), credit_limit=(24,'I'), holds_window=(28,'I'), request_limit=(40,'H'), cycle_requests=(42,'H'), limit_next=(44,'H'), standin_sum=(32,'I'), network_next=(36,'H'), standin_count=(38,'B')),
 'LEDGER': dict(posted_balance=(0,'q'), confirmed_holds=(8,'q'), cycle_purchases=(16,'q'), cycles_closed=(24,'H'), cycle_purchase_count=(26,'H'), block_first=(28,'H'), payment_next=(38,'H'), cycle_payments=(48,'q'), past_due=(56,'B'), cycle_late_fee=(58,'H')),
 'STATEMENT': dict(previous_balance=(0,'q'), purchases=(8,'q'), new_balance=(16,'q'), closing_day=(24,'I'), cut_day=(28,'I'), due_day=(32,'I'), purchase_count=(36,'H'), cycle_index=(38,'H'), status=(40,'B'), flags=(41,'B'), late_fee=(42,'H'), minimum_due=(44,'I'), payments=(48,'q')),
 'APPROVAL': dict(legs=(0,'B'), mcc=(2,'H'), request_amount=(4,'I'), request_s=(8,'I'), merchant=(12,'I'), clearing_amount=(16,'I'), clearing_s=(20,'I'), state=(48,'B'), response=(49,'B'), flags=(50,'B'), hold=(52,'I'), posted=(56,'I'), settled_s=(60,'I')),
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
        if s.k == 'AUTH' and f == 'standin_block': return s.t[s.o + 38] >> 5 if s.R >= 17 else 0
        o, c = LAYOUT[s.k][f]; v = struct.unpack_from('<' + c, s.t, s.o + o)[0]
        return v & 31 if f == 'standin_count' and s.R >= 17 else v
    def __setattr__(s, f, v):
        if s.k == 'LEDGER' and f in ('payments_window', 'payments_owed'):
            if s.R >= 3:
                w, b = s.payments_window, s.payments_owed
                if f == 'payments_window': w = v & (1 << 43) - 1
                else: b = v & 31
                v = w | b << 43
            s.t[s.o + 32:s.o + 38] = (v & (1 << 48) - 1).to_bytes(6, 'little'); return
        if s.k == 'AUTH' and s.R >= 17 and f in ('standin_block', 'standin_count'):          # STANDIN-113: a value that does not fit is a fault of the program
            if not 0 <= v <= (7 if f == 'standin_block' else 31): raise OverflowError(f, v)
            b = s.t[s.o + 38]; s.t[s.o + 38] = v << 5 | b & 31 if f == 'standin_block' else b & 0xE0 | v; return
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
        if R not in (1, 2, 3, 4, 5, 6, 17): raise Refused('R')
        if not (p.A >= 1 and 1 <= p.START_DAY <= 60000 and 1 <= p.DAYS <= 3660 and 1 <= p.N <= 65535 and 1 <= p.I <= 65535 and 0 < p.RUN_TAG < 1 << 64): raise Refused('range')
        if p.slot_count > 2 ** 32 - 1: raise Refused('id plan')
        if R >= 3:
            for x in (p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT):
                if x is None or not 0 <= x <= 65535: raise Refused('late fee')
        if R >= 4 and (p.HOLD_DAYS is None or not 1 <= p.HOLD_DAYS <= 3660): raise Refused('hold days')   # LIFE-001; below 4 it is not looked at (LIFE-005)
        if R >= 6:                                        # STANDIN-001 to 004, 008: below 6 the four are not looked at
            for v, hi in ((p.STANDIN_TIMER_MS, 2 ** 32 - 2), (p.STANDIN_MAX_AMOUNT, MAX_AMOUNT), (p.STANDIN_DAY_SUM, MAX_AMOUNT), (p.STANDIN_DAY_COUNT, 31 if R >= 17 else 255)):
                if v is None or not 0 <= v <= hi: raise Refused('stand-in')
        if R >= 17:                                       # STANDIN-092 to 095
            m.SUM = (None, p.STANDIN_DAY_SUM, p.STANDIN_DAY2_SUM, p.STANDIN_DAY3_SUM, p.STANDIN_DAY4_SUM); m.COUNT = (None, p.STANDIN_DAY_COUNT, p.STANDIN_DAY2_COUNT, p.STANDIN_DAY3_COUNT, p.STANDIN_DAY4_COUNT)
            if any(v is None or not 0 <= v <= MAX_AMOUNT for v in m.SUM[1:]) or any(v is None or not 0 <= v <= 31 for v in m.COUNT[1:]): raise Refused('days')
            if any(t[d + 1] < t[d] for t in (m.SUM, m.COUNT) for d in (1, 2, 3)): raise Refused('falling')
        m.notes17 = dict(log=[], beyond=set(), beyond_any=False)          # for VS5, VS9 and VS11 only: what the ingress and the egress say
        m.standin_seen = {}                               # for VS5 and VS6 only
        m.R, m.p, m.mutate = R, p, set(mutate)
        m.C = p.C
        m.table = bytearray(p.slot_count * 64)
        m.START_NS = p.START_DAY * DAY_NS; m.END_NS = (p.START_DAY + p.DAYS) * DAY_NS; m.OPEN_NS = m.START_NS - DAY_NS
        m.egress, m.dead, m.last_epoch, m.ended = [], [], 0, False
        m.payments_seen = {}                 # for V22 only: account -> [(number, amount)] accepted
        m.closes_seen = {}
        m.limit_seen = {}                    # for VL5 only: account -> [limit or None, [(number, closes seen before it)], cut days closed]
        m.day_steps = 0; m.clean = True; m.renewed = {}; m.confirmed_ns = {}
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
        ok = flags & 1 and m.OPEN_NS <= ts < m.END_NS and 1 <= prim <= (65535 if cat == 6 else MAX_AMOUNT) and sec == 0 and cat in ((1, 2, 3, 4) if m.R == 1 else (1, 2, 3, 4, 5) if m.R < 5 else (1, 2, 3, 4, 5, 6) if m.R == 5 else (1, 2, 3, 4, 5, 6, 7) if m.R == 6 else (1, 2, 3, 4, 5, 6, 7, 17))
        if ok:
            k = m.kind(domain)
            ok = k == {1: 'AUTH', 2: 'AUTH', 3: 'APPROVAL', 4: 'APPROVAL', 5: 'LEDGER', 6: 'AUTH', 7: 'APPROVAL', 17: 'AUTH'}[cat]
        if ok:
            acct, second = struct.unpack_from('<II', pl)
            if cat == 1: ok = 1 <= pl[0] <= 28 and not any(pl[1:])
            elif cat == 6: ok = not any(pl)                      # LIMIT-009
            elif cat == 5:
                number = second & 0xFFFF
                ok = acct + m.p.A == domain and number <= 65534 and not any(pl[6:])
            else:
                ok = 1 <= acct <= m.p.A and m.p.approval(0, 0) <= second < m.p.slot_count and not any(pl[20 if m.R >= 6 and cat in (2, 3, 17) else 16:])   # STANDIN-011, 012, 016, 017
                if ok:
                    a, n = divmod(second - m.p.approval(0, 0), m.p.N)
                    ok = a == acct - 1 and domain == (acct if cat in (2, 17) else second)
        if not ok: return dead(11, False)
        m.clean = False
        if cat == 1: m._open(domain - 1, prim, pl[0])
        elif cat == 5: m._payment(domain - 1 - m.p.A, number, prim)
        elif cat == 6: m._limit_set(domain - 1, prim)
        else:
            merchant, mcc, issuer, answer = struct.unpack_from('<IHHI', pl, 8)
            if cat == 2:
                if a in m.limit_seen and m.limit_seen[a][0] is not None: m.limit_seen[a][1].append((n, m.closes_seen.get(a, 0)))   # VL5's note
                e0, base = len(m.egress), m.auth(a).window_base; m._decide(a, n, prim, issuer, b, answer)
                if m.R >= 17:
                    late = answer > m.p.STANDIN_TIMER_MS; routed = issuer == 1 + a % m.p.I; hi = m.notes17.setdefault('hi', {})
                    m.notes17['log'].append(('decide', a, n, prim, routed, late, len(m.egress) > e0, n > hi.get(a, -1))); hi[a] = max(hi.get(a, -1), n)
                    if routed and late and n - base >= 16: m.notes17['beyond'].add(a)
                if m.R >= 6: m.standin_seen.setdefault(a, []).append((n, answer > m.p.STANDIN_TIMER_MS, prim, n - base, m.day_steps, len(m.egress) > e0))   # notes for VS5 and VS6
            elif cat == 17: m.notes17['log'].append(('answer', a, n)); m._late_answer(a, n, prim, issuer)
            else:
                s = m.approval(a, n)
                if cat == 7:                                       # STANDIN-054, 055; from 17 on STANDIN-135, 136
                    took = m.R < 17 or not s.legs & 1 or s.request_amount == prim or 'l-report of any amount' in m.mutate or ('l-report above' in m.mutate and prim > s.request_amount)
                    if took: s.legs |= 4
                    if took and 'l-report clears mark' in m.mutate: s.flags &= ~32
                    if m.R >= 17: m.notes17['log'].append(('report', a, n, took))
                elif cat == 3 and not s.legs & 1:
                    s.legs |= 1; s.mcc = mcc; s.request_amount = prim; s.request_s = m.stored(ts); s.merchant = merchant
                elif cat == 4 and not s.legs & 2:
                    s.legs |= 2; s.clearing_amount = prim; s.clearing_s = m.stored(ts)
        return 'accepted'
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
    def _network(m, s, n, x):
        """stand-in-design 5.1, rows 3 to 5, on a routed, late request: 6 or 7.  Written as the list of reasons to decline."""
        reasons = [n < s.network_next, x > m.p.STANDIN_MAX_AMOUNT, s.standin_sum + x > m.p.STANDIN_DAY_SUM, s.standin_count + 1 > m.p.STANDIN_DAY_COUNT]
        if any(reasons): return 7
        s.standin_sum += x; s.standin_count += 1
        return 6
    # ---- version 17: stand-in-complete-design 5 ----
    def _network17(m, s, n, x):
        d = (s.standin_block - 1) % 4 + 1 if s.standin_block else 1       # 1..4 -> itself, 5..7 -> 1..3
        ok = n >= s.network_next and x <= m.p.STANDIN_MAX_AMOUNT and s.standin_sum + x <= m.SUM[d] and s.standin_count + 1 <= m.COUNT[d]
        if not ok: return 7
        s.standin_sum += x; s.standin_count += 1
        if s.standin_block == 0: s.standin_block = 1
        return 6
    def _late_answer(m, a, n, y, issuer):
        '''5.3.  `mutate` names starting with l- are the wrong treatments planted by the inspector.'''
        s = m.auth(a); i = n - s.window_base; mu = m.mutate
        entry = s.decision_log >> 4 * i & 15 if 0 <= i <= 15 else None
        if 'l-counts as a request' in mu and entry == 6 and s.request_limit and s.cycle_requests < s.request_limit: s.cycle_requests += 1
        if 'l-marks the block' in mu and 1 <= s.standin_block <= 3 and entry == 6: s.standin_block += 4
        hits = [6] + ([7] if 'l-yes to a refusal' in mu else []) + ([12] if 'l-second copy reserves again' in mu else [])
        if entry not in hits: return
        if issuer != 1 + a % m.p.I and 'l-any issuer' not in mu: return
        no = []
        if 'l-not open' not in mu: no.append(s.status == 0)
        if 'l-limit ignored' not in mu: no.append(s.request_limit != 0 and s.cycle_requests >= s.request_limit + ('l-limit one more' in mu))
        left = s.open_to_buy - (0 if 'l-window holds ignored' in mu else s.holds_window)
        if 'l-credit ignored' not in mu: no.append(y > left or ('l-exact is too much' in mu and y == left))
        if 'l-negative credit is unsigned' in mu and left < 0: no = no[:-1]
        if any(no):
            if 'l-no is noted' in mu: s.decision_log = s.decision_log & ~(15 << 4 * i) | 13 << 4 * i
            if 'l-no refuses' in mu: s.decision_log = s.decision_log & ~(15 << 4 * i) | 7 << 4 * i
            if 'l-no gives the limit back' in mu: s.standin_sum = max(0, s.standin_sum - y); s.standin_count -= s.standin_count > 0
            return
        if 'l-yes gives the limit back' in mu: s.standin_sum = max(0, s.standin_sum - y); s.standin_count = max(0, s.standin_count - 1)
        if 'l-entry not written' not in mu: s.decision_log = s.decision_log & ~(15 << 4 * i) | (1 if 'l-entry becomes 1' in mu else 12) << 4 * i
        if 'l-nothing reserved' not in mu: s.holds_window += y
    def _decide(m, a, n, x, issuer, b, answer=0):
        within = m._within(a, n) if m.R >= 5 else True             # 5.1: before the cases, on every accepted leg
        s = m.auth(a); i = n - s.window_base
        routed = issuer == 1 + a % m.p.I
        late = m.R >= 6 and answer > m.p.STANDIN_TIMER_MS
        network = None
        if m.R >= 6:
            if m.R >= 17 and routed and not late and i >= 0 and not (i < 16 and s.decision_log >> 4 * i & 15) and n >= s.network_next and 1 <= s.standin_block <= 3: s.standin_block += 4   # STANDIN-124
            if routed and late: network = (m._network17 if m.R >= 17 else m._network)(s, n, x)      # before the cases: the network sees neither the base nor the log
            s.network_next = max(s.network_next, n + 1)
        if i < 0: return
        if i >= 16: s.window_next = max(s.window_next, n + 1); return
        if s.decision_log >> 4 * i & 15: return
        r = 4 if not routed else network if late else 3 if s.status == 0 else 5 if not within else 2 if x > s.open_to_buy - s.holds_window else 1
        s.decision_log |= r << 4 * i; s.window_next = max(s.window_next, n + 1)
        if r == 1: s.holds_window += x
        if r in (1, 6):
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
        for a in range(A):
            s, l = m.auth(a), m.ledger(a)
            B, X, log = s.window_base, s.window_next, s.decision_log
            for n in range(B, X): m.approval(a, n).response = (log >> 4 * (n - B) & 15 if n - B < 16 else 0) or 15
            T = 0
            for i in range(16):
                if log >> 4 * i & 15 in ((1, 12) if R >= 17 else (1,)) and B + i < N:
                    q = m.approval(a, B + i)
                    if q.legs & 1: T += q.request_amount
            if T != s.holds_window: w.recon_breaks += 1
            s.decision_log = 0; s.holds_window = 0; s.window_base = X
            if R >= 17 and s.standin_block and l.block_first == 0: l.block_first = B + 1            # STANDIN-139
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
        if R >= 17 and closes:                            # 6.3 and 10: after the approvals of the step
            for a in range(A): m._block(a, len(range(p // DAY_NS, S // DAY_NS)))
        if R >= 17: m.notes17['log'].append(('step', len(range(p // DAY_NS, S // DAY_NS)), {(a, n): m.approval(a, n).request_amount for a in range(A) for n in range(N) if m.approval(a, n).response in (6, 12)}))
        if 6 <= R < 17 and closes:                             # the reset, 6; its place in the order makes no difference
            for a in range(A): s = m.auth(a); s.standin_sum = 0; s.standin_count = 0
        if closes: m.day_steps += 1
        w.days_closed += len(days); w.last_settle_ns = S; w.windows_settled += 1
        m.clean = True
    def _block(m, a, k):
        s, l = m.auth(a), m.ledger(a); b = s.standin_block
        if b == 0: return
        if b <= 4 and b + k <= 4: s.standin_block = b + k; return
        known = [0, 0]
        for n in range(l.block_first - 1, s.window_base):
            q = m.approval(a, n)
            if q.response == 12 or (q.response == 6 and q.legs & 4): known[0] += 1; known[1] += q.request_amount
            elif q.response == 6: q.flags = 32 if 'l-mark overwrites' in m.mutate else q.flags | 32
        if known != [s.standin_count, s.standin_sum]: m.world.standin_breaks += 1
        s.standin_sum = 0; s.standin_count = 0; s.standin_block = 0; l.block_first = 0
    def _settle_approval(m, l, q, S, closes):
        """Confirm, post, expire (rules-design 6.3, approval-life-design 5).  Names in `mutate` starting with x- are wrong expiries."""
        did = False; mu = m.mutate; now = m.stored(S)
        if 'x-expire before post' in mu and m.R >= 4: m._expire(l, q, S, closes)
        waits = m.R >= 6 and (q.response == 6 or q.response == 12 and 'l-12 waits for the report' in mu) and not q.legs & 4                       # STANDIN-062
        if q.state == 0 and q.legs & 1 and q.response and not waits:
            did = True
            if q.response == 1 or (m.R >= 6 and q.response == 6) or (m.R >= 17 and q.response == 12 and not ('l-12 waits for the report' in mu and not q.legs & 4)): q.state = 1; q.hold = q.request_amount; l.confirmed_holds += q.hold; m.confirmed_ns[id_of(q)] = S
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
    q.egress, q.dead, q.payments_seen, q.limit_seen, q.closes_seen, q.clean = list(m.egress), list(m.dead), m.payments_seen, m.limit_seen, m.closes_seen, m.clean
    q.standin_seen, q.day_steps, q.notes17 = m.standin_seen, m.day_steps, m.notes17
    return q
