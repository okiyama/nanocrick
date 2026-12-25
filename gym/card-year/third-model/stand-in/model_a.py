"""Card year rules, versions 1 to 4, written from rules-specs.md and stand-in-specs.md alone. Model A of two.

Model(Params(...)).push(record) applies one 128-byte record; .slots() is the table, .egress and .dlq the outputs.
Integers only, standard library only. `alt` turns on readings that the requirement lines rule out; check.py uses them to show that a comparison sees them.
"""
import struct, zlib
from dataclasses import dataclass
from datetime import date

DAY_NS = 86_400_000_000_000
EPOCH = date(1970, 1, 1).toordinal()
MAXV = 99_999_999
ALTS = {"BEYOND_FREE", "NEXT_ONLY_LATE", "NEXT_ROUTED", "GAP_OK", "HOLD_ADVICE", "ADVICE_REPAIRS",
        "ADVICE_IS_RECORD", "RESET_BY_STAMP", "RESET_AT_START", "LATE_BEFORE_ROUTE"}


def dom(d):
    return date.fromordinal(EPOCH + d).day


def cdiv(a, b):  # truncates toward zero; b > 0
    return a // b if a >= 0 else -((-a) // b)


class Refused(Exception):
    pass


@dataclass
class Params:
    A: int = 1000
    START_DAY: int = 21184
    DAYS: int = 31
    N: int = 256
    I: int = 4
    R: int = 1
    RUN_TAG: int = 1
    LATE_FEE_FIRST: int = 3000
    LATE_FEE_REPEAT: int = 4100
    STANDIN_TIMER_MS: int = 2000
    STANDIN_MAX_AMOUNT: int = 20000
    STANDIN_DAY_SUM: int = 50000
    STANDIN_DAY_COUNT: int = 5

    def check(p):
        def need(ok, what):
            if not ok:
                raise Refused(what)
        need(p.R in (1, 2, 3, 4), "R")
        need(p.A >= 1, "A")
        need(1 <= p.START_DAY <= 60000, "START_DAY")
        need(1 <= p.DAYS <= 3660, "DAYS")
        need(1 <= p.N <= 65535, "N")
        need(1 <= p.I <= 65535, "I")
        need(p.RUN_TAG != 0, "RUN_TAG")
        if p.R >= 3:
            need(0 <= p.LATE_FEE_FIRST <= 65535, "LATE_FEE_FIRST")
            need(0 <= p.LATE_FEE_REPEAT <= 65535, "LATE_FEE_REPEAT")
        if p.R == 4:
            need(0 <= p.STANDIN_TIMER_MS <= 4_294_967_294, "STANDIN_TIMER_MS")
            need(0 <= p.STANDIN_MAX_AMOUNT <= MAXV, "STANDIN_MAX_AMOUNT")
            need(0 <= p.STANDIN_DAY_SUM <= MAXV, "STANDIN_DAY_SUM")
            need(0 <= p.STANDIN_DAY_COUNT <= 255, "STANDIN_DAY_COUNT")
        need(p.slot_count <= 2**32 - 1, "slot_count")

    @property
    def C(p):
        a, b = (date.fromordinal(EPOCH + d) for d in (p.START_DAY, p.START_DAY + p.DAYS - 1))
        return (b.year - a.year) * 12 + b.month - a.month + 1

    @property
    def slot_count(p):
        return 1 + p.A * (2 + p.C + p.N)

    START_NS = property(lambda p: p.START_DAY * DAY_NS)
    END_NS = property(lambda p: (p.START_DAY + p.DAYS) * DAY_NS)
    OPEN_NS = property(lambda p: (p.START_DAY - 1) * DAY_NS)

    def auth(p, a): return 1 + a
    def ledger(p, a): return 1 + p.A + a
    def statement(p, a, c): return 1 + 2 * p.A + a * p.C + c
    def approval(p, a, n): return 1 + 2 * p.A + p.A * p.C + a * p.N + n


class Slot:
    """Fields by offset: name -> (offset, width, signed)."""
    F = {}

    def __init__(s):
        for k in s.F:
            setattr(s, k, 0)

    def raw(s):
        b = bytearray(64)
        for k, (o, w, sg) in s.F.items():
            v = getattr(s, k) & (256**w - 1)
            b[o:o + w] = v.to_bytes(w, "little")
        return bytes(b)

    @classmethod
    def parse(cls, b):
        s = cls()
        for k, (o, w, sg) in cls.F.items():
            setattr(s, k, int.from_bytes(b[o:o + w], "little", signed=sg))
        return s


class World(Slot):
    F = dict(run_tag=(0, 8, 0), last_settle_ns=(8, 8, 0), windows_settled=(16, 4, 0), days_closed=(20, 4, 0),
             ticks_ignored=(24, 4, 0), recon_breaks=(28, 4, 0))


class Auth(Slot):
    F = dict(status=(0, 1, 0), cycle_day=(1, 1, 0), window_base=(2, 2, 0), window_next=(4, 2, 0),
             open_to_buy=(8, 8, 1), decision_log=(16, 8, 0), credit_limit=(24, 4, 0), holds_window=(28, 4, 0),
             standin_sum=(32, 4, 0), network_next=(36, 2, 0), standin_count=(38, 1, 0))


class Ledger(Slot):
    F = dict(posted_balance=(0, 8, 1), confirmed_holds=(8, 8, 1), cycle_purchases=(16, 8, 1), cycles_closed=(24, 2, 0),
             cycle_purchase_count=(26, 2, 0), payments_window=(32, 6, 0), payment_next=(38, 2, 0),
             cycle_payments=(48, 8, 1), past_due=(56, 1, 0), cycle_late_fee=(58, 2, 0))


class Statement(Slot):
    F = dict(previous_balance=(0, 8, 1), purchases=(8, 8, 1), new_balance=(16, 8, 1), closing_day=(24, 4, 0),
             cut_day=(28, 4, 0), due_day=(32, 4, 0), purchase_count=(36, 2, 0), cycle_index=(38, 2, 0),
             status=(40, 1, 0), flags=(41, 1, 0), late_fee=(42, 2, 0), minimum_due=(44, 4, 0), payments=(48, 8, 1))


class Approval(Slot):
    F = dict(legs=(0, 1, 0), mcc=(2, 2, 0), request_amount=(4, 4, 0), request_s=(8, 4, 0), merchant=(12, 4, 0),
             clearing_amount=(16, 4, 0), clearing_s=(20, 4, 0), state=(48, 1, 0), response=(49, 1, 0), flags=(50, 1, 0),
             hold=(52, 4, 0), posted=(56, 4, 0), settled_s=(60, 4, 0))


def crc(rec):
    return zlib.crc32(bytes(rec[:40]) + b"\0\0\0\0" + bytes(rec[44:])) & 0xFFFFFFFF


def u(rec, o, w):
    return int.from_bytes(rec[o:o + w], "little")


def min_due(R, b, f):
    if b <= 0:
        return 0
    return min(b, MAXV, max(2500, b // 100 + (f if R >= 3 else 0)))


class Model:
    def __init__(m, params, alt=()):
        params.check()
        assert set(alt) <= ALTS
        m.p, m.alt = params, frozenset(alt)
        p = params
        m.world = World()
        m.auths = [Auth() for _ in range(p.A)]
        m.ledgers = [Ledger() for _ in range(p.A)]
        m.stmts = [[Statement() for _ in range(p.C)] for _ in range(p.A)]
        m.apprs = [[Approval() for _ in range(p.N)] for _ in range(p.A)]
        m.egress, m.dlq = [], []
        m.ended, m.last_cp = False, 0
        m.clean = True          # no accepted data record since the last effective TICK
        m.accepted = []         # accepted data records, for the invariants
        m.at_barrier = None     # hook, called with the model at each accepted CHECKPOINT
        m._adv = {}             # only for the alternative readings
        m._late = {}

    # ---- table
    def slot(m, h):
        p = m.p
        if h == 0:
            return m.world
        if h <= p.A:
            return m.auths[h - 1]
        if h <= 2 * p.A:
            return m.ledgers[h - 1 - p.A]
        h -= 1 + 2 * p.A
        if h < p.A * p.C:
            return m.stmts[h // p.C][h % p.C]
        h -= p.A * p.C
        return m.apprs[h // p.N][h % p.N]

    def slots(m):
        return b"".join(m.slot(h).raw() for h in range(m.p.slot_count))

    # ---- records
    def push(m, rec):
        """'data', 'tick', 'tick_ignored', 'checkpoint', 'end', 'after_end', or ('dlq', reason, op)."""
        rec = bytes(rec)
        assert len(rec) == 128
        if m.ended:
            return "after_end"
        why = m.host(rec)
        if why:
            return m.dead(rec, why, 0xFF)
        st = rec[22]
        if st == 0xFC:
            return m.tick(u(rec, 8, 8))
        if st == 0xFE:
            m.ended = True
            return "end"
        if st == 0xFF:
            m.last_cp = u(rec, 0, 8)
            if m.at_barrier:
                m.at_barrier(m)
            return "checkpoint"
        if not m.app_ok(rec):
            return m.dead(rec, 11, 0)
        m.clean = False
        m.accepted.append(rec)
        m.data(rec)
        return "data"

    def dead(m, rec, reason, op):
        m.dlq.append(rec[:45] + bytes([op]) + struct.pack("<H", reason) + rec[48:])
        return ("dlq", reason, op)

    def host(m, r):
        if r[44] & 1 and u(r, 40, 4) != crc(r):
            return 4
        st = r[22]
        if st == 0x02:
            return 3
        if st == 0xEE:
            return 1
        if st not in (0x01, 0xFC, 0xFE, 0xFF):
            return 2
        if r[44] & 0xFE or any(r[45:48]) or any(r[48:64]):
            return 5
        if st != 0x01:
            if any(r[16:22]) or r[23] or any(r[24:40]) or any(r[64:128]):
                return 10
            if st == 0xFF and u(r, 0, 8) <= m.last_cp:
                return 9
            return 0
        if r[23] != 0xA0:
            return 7 if 1 <= r[23] <= 5 else 6
        return 8 if u(r, 16, 4) >= m.p.slot_count else 0

    def app_ok(m, r):
        p = m.p
        if not r[44] & 1 or not p.OPEN_NS <= u(r, 8, 8) < p.END_NS:
            return False
        cat, h = u(r, 20, 2), u(r, 16, 4)
        if not 1 <= int.from_bytes(r[24:32], "little", signed=True) <= MAXV or any(r[32:40]):
            return False
        is_auth = lambda s: 1 <= s <= p.A
        first = 1 + 2 * p.A + p.A * p.C
        is_appr = lambda s: first <= s < p.slot_count
        if cat == 1:
            return is_auth(h) and 1 <= r[64] <= 28 and not any(r[65:128])
        if cat == 5:
            return (p.R >= 2 and 1 + p.A <= h <= 2 * p.A and u(r, 64, 4) + p.A == h
                    and u(r, 68, 2) != 65535 and not any(r[70:128]))
        if cat not in (2, 3, 4) and not (cat == 6 and p.R == 4):
            return False
        acc, ap = u(r, 64, 4), u(r, 68, 4)
        if not is_auth(acc) or not is_appr(ap) or (ap - first) // p.N != acc - 1:
            return False
        if h != (acc if cat == 2 else ap):
            return False
        return not any(r[84 if p.R == 4 and cat in (2, 3) else 80:128])

    # ---- intake
    def data(m, r):
        p, cat, x = m.p, u(r, 20, 2), u(r, 24, 8)
        sec = (u(r, 8, 8) - p.OPEN_NS) // 1_000_000_000
        if cat == 1:
            A = m.auths[u(r, 16, 4) - 1]
            if A.status == 0:
                A.status, A.cycle_day, A.credit_limit = 1, r[64], x
                A.open_to_buy += x
            return
        if cat == 5:
            L, k = m.ledgers[u(r, 16, 4) - 1 - p.A], u(r, 68, 2)
            if k >= L.payment_next:
                L.payments_window = (L.payments_window + x) % 2**48
                L.payment_next = k + 1
            return
        a, n = divmod(u(r, 68, 4) - p.approval(0, 0), p.N)
        if cat == 2:
            return m.decide(r, a, n, x)
        P = m.apprs[a][n]
        if cat == 3 and not P.legs & 1:
            P.legs |= 1
            P.mcc, P.request_amount, P.request_s, P.merchant = u(r, 76, 2), x, sec, u(r, 72, 4)
        elif cat == 4 and not P.legs & 2:
            P.legs |= 2
            P.clearing_amount, P.clearing_s = x, sec
        elif cat == 6 and not P.legs & 4:
            P.legs |= 4
            m._adv[a, n] = x

    def decide(m, r, a, n, x):
        p, A = m.p, m.auths[a]
        v4 = p.R == 4
        i = n - A.window_base
        entry = (A.decision_log >> 4 * i) & 15 if 0 <= i <= 15 else 0
        if i < 0 or entry:                                          # AUTH-008, AUTH-013, STANDIN-051
            return
        routed = u(r, 78, 2) == 1 + a % p.I
        late = v4 and u(r, 80, 4) > p.STANDIN_TIMER_MS
        m._late[a, n] = late
        standin = late and (routed or "LATE_BEFORE_ROUTE" in m.alt)
        if "RESET_BY_STAMP" in m.alt and v4 and u(r, 8, 8) // DAY_NS != m._adv.get(("day", a), -1):
            m._adv["day", a] = u(r, 8, 8) // DAY_NS
            A.standin_sum = A.standin_count = 0
        if standin:                                                 # STANDIN-037 to -041
            ok = ((n >= A.network_next or "GAP_OK" in m.alt) and x <= p.STANDIN_MAX_AMOUNT
                  and A.standin_sum + x <= p.STANDIN_DAY_SUM and A.standin_count + 1 <= p.STANDIN_DAY_COUNT)
            code = 5 if ok else 6
        elif not routed:
            code = 4
        elif A.status == 0:
            code = 3
        elif x > A.open_to_buy - A.holds_window:
            code = 2
        else:
            code = 1
        if code == 5 and not (i > 15 and "BEYOND_FREE" in m.alt):
            A.standin_sum += x
            A.standin_count += 1
        if v4 and (late or "NEXT_ONLY_LATE" not in m.alt) and (routed or "NEXT_ROUTED" not in m.alt):
            A.network_next = max(A.network_next, n + 1)
        A.window_next = max(A.window_next, n + 1)
        if i > 15:
            return
        A.decision_log |= code << 4 * i
        if code == 1:
            A.holds_window += x
        if code in (1, 5):
            e = bytearray(r)
            e[22] = 2
            e[40:44] = struct.pack("<I", crc(e))
            m.egress.append(bytes(e))

    # ---- settlement
    def tick(m, S):
        p, W = m.p, m.world
        W.run_tag = p.RUN_TAG
        if not (p.START_NS <= S <= p.END_NS and S > W.last_settle_ns):
            W.ticks_ignored = (W.ticks_ignored + 1) % 2**32
            return "tick_ignored"
        prev = W.last_settle_ns or p.START_NS
        sec = (S - p.OPEN_NS) // 1_000_000_000
        for a in range(p.A):
            m.settle_account(a, sec)
        days = range(prev // DAY_NS, S // DAY_NS)
        for d in days:
            if p.R >= 2:
                for a in range(p.A):
                    m.due_test(a, d)
            for a in range(p.A):
                if m.auths[a].status == 1 and m.auths[a].cycle_day == dom(d) and m.ledgers[a].cycles_closed < p.C:
                    m.close_cycle(a, d, S // DAY_NS)
        for A, L in zip(m.auths, m.ledgers):
            A.open_to_buy = A.credit_limit - L.posted_balance - L.confirmed_holds
            if p.R == 4 and "RESET_BY_STAMP" not in m.alt and (len(days) or "RESET_AT_START" in m.alt and S == p.START_NS):
                A.standin_sum = A.standin_count = 0                 # STANDIN-068
        W.last_settle_ns = S
        W.windows_settled = (W.windows_settled + 1) % 2**32
        W.days_closed += len(days)
        m.clean = True
        return "tick"

    def settle_account(m, a, sec):
        p, A, L, ap = m.p, m.auths[a], m.ledgers[a], m.apprs[a]
        B = A.window_base
        total = 0
        for i in range(16):
            if B + i < p.N and (A.decision_log >> 4 * i) & 15 == 1 and ap[B + i].legs & 1:
                total += ap[B + i].request_amount
        if total != A.holds_window:
            m.world.recon_breaks += 1
        for n in range(B, A.window_next):
            ap[n].response = ((A.decision_log >> 4 * (n - B)) & 15 if n - B <= 15 else 0) or 15
        A.decision_log = A.holds_window = 0
        A.window_base = A.window_next
        for n, P in enumerate(ap):
            moved = False
            rec = P.legs & 1 or ("ADVICE_IS_RECORD" in m.alt and P.legs & 4)
            if P.state == 0 and rec and P.response:
                if P.response == 1 or P.response == 5 and P.legs & 4:
                    P.state, moved = 1, True
                    P.hold = P.request_amount
                    if P.response == 5 and "HOLD_ADVICE" in m.alt:
                        P.hold = m._adv[a, n]
                    L.confirmed_holds += P.hold
                elif P.response != 5:
                    P.state, moved = 3, True
            if P.legs & 2 and P.posted == 0:
                moved = True
                x = P.clearing_amount
                P.posted = x
                L.posted_balance += x
                L.cycle_purchases += x
                L.cycle_purchase_count = (L.cycle_purchase_count + 1) % 65536
                if P.state == 1:
                    L.confirmed_holds -= P.hold
                    P.hold, P.state = 0, 2
                    P.flags = 2 if x > P.request_amount else 0
                else:
                    P.flags = 1
                    if P.state == 0:
                        P.state = 2
            if "ADVICE_REPAIRS" in m.alt and P.state == 2 and P.flags == 1 and P.response == 5 and P.legs & 5 == 5:
                P.flags = 0
            if moved:
                P.settled_s = sec
        if p.R >= 2:
            L.posted_balance -= L.payments_window
            L.cycle_payments += L.payments_window
            L.payments_window = 0

    def due_test(m, a, d):
        p, L = m.p, m.ledgers[a]
        v = L.cycles_closed
        if not 1 <= v <= p.C:
            return
        z = m.stmts[a][v - 1]
        if z.due_day != d or z.minimum_due <= L.cycle_payments:
            return
        L.past_due = 1
        if p.R >= 3:
            again = any(m.stmts[a][j].late_fee for j in range(max(0, v - 6), v))
            fee = min(p.LATE_FEE_REPEAT if again else p.LATE_FEE_FIRST, z.minimum_due)
            L.cycle_late_fee = fee
            L.posted_balance += fee

    def close_cycle(m, a, d, cut):
        p, L, A = m.p, m.ledgers[a], m.auths[a]
        c = L.cycles_closed
        s = m.stmts[a][c]
        s.previous_balance = m.stmts[a][c - 1].new_balance if c else 0
        s.purchases, s.purchase_count, s.new_balance = L.cycle_purchases, L.cycle_purchase_count, L.posted_balance
        s.closing_day, s.cut_day, s.cycle_index, s.status = d, cut, c, 1
        e = A.cycle_day + 23 if A.cycle_day <= 5 else A.cycle_day - 5
        s.due_day = cut + 21
        while dom(s.due_day) != e:
            s.due_day += 1
        L.cycle_purchases = L.cycle_purchase_count = 0
        L.cycles_closed = c + 1
        if p.R >= 2:
            s.payments, s.flags = L.cycle_payments, L.past_due
            L.cycle_payments = L.past_due = 0
            if p.R >= 3:
                s.late_fee, L.cycle_late_fee = L.cycle_late_fee, 0
            s.minimum_due = min_due(p.R, s.new_balance, s.late_fee)


# ---- records, for tests and examples
def record(p, cat, *, seq=0, ts=0, a=0, n=0, x=1, merchant=77, mcc=5411, issuer=None, answer_ms=0, cycle_day=1):
    r = bytearray(128)
    acc, ap = p.auth(a), p.approval(a, n)
    dom_id = {1: acc, 2: acc, 5: p.ledger(a)}.get(cat, ap)
    r[0:8], r[8:16], r[16:20], r[20:22] = (v.to_bytes(w, "little") for v, w in ((seq, 8), (ts, 8), (dom_id, 4), (cat, 2)))
    r[22], r[23], r[44] = 1, 0xA0, 1
    r[24:32] = x.to_bytes(8, "little", signed=True)
    if cat == 1:
        r[64] = cycle_day
    elif cat == 5:
        r[64:70] = struct.pack("<IH", acc, n)
    else:
        r[64:84] = struct.pack("<IIIHHI", acc, ap, merchant, mcc, 1 + a % p.I if issuer is None else issuer, answer_ms)
    return seal(r)


def control(status, ts=0, seq=0):
    r = bytearray(128)
    r[0:8], r[8:16], r[22], r[44] = seq.to_bytes(8, "little"), ts.to_bytes(8, "little"), status, 1
    return seal(r)


def seal(r):
    r = bytearray(r)
    r[40:44] = struct.pack("<I", crc(r))
    return bytes(r)


def patch(r, o, b):
    r = bytearray(r)
    r[o:o + len(b)] = b
    return seal(r)
