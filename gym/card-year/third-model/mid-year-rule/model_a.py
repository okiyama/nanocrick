"""Model of the card-year rules, versions 1 to 4, written from the EARS lines alone.

Integers only, standard library only. The table is one bytearray of 64-byte slots.
`push(record)` applies one 128-byte record; `run` applies a stream; `changed_run`
applies a stream with several versions. Line ids are those of rules-specs.md and
mid-year-rule-specs.md without the NC-GYM-CARD-RULES- prefix.
"""
import copy
import datetime
import zlib

DAY_NS = 86_400_000_000_000
SEC = 1_000_000_000
EPOCH_ORD = datetime.date(1970, 1, 1).toordinal()
TICK, EOS, CHECKPOINT, DATA = 0xFC, 0xFE, 0xFF, 0x01
MAXAMT = 99_999_999

# field name -> (offset, size, signed)
AUTH = dict(status=(0, 1, 0), cycle_day=(1, 1, 0), window_base=(2, 2, 0), window_next=(4, 2, 0),
            open_to_buy=(8, 8, 1), decision_log=(16, 8, 0), credit_limit=(24, 4, 0),
            holds_window=(28, 4, 0), request_limit=(40, 2, 0), cycle_requests=(42, 2, 0),
            limit_next=(44, 2, 0))
LEDGER = dict(posted_balance=(0, 8, 1), confirmed_holds=(8, 8, 1), cycle_purchases=(16, 8, 1),
              cycles_closed=(24, 2, 0), cycle_purchase_count=(26, 2, 0), payments_window=(32, 6, 0),
              payment_next=(38, 2, 0), cycle_payments=(48, 8, 1), past_due=(56, 1, 0),
              cycle_late_fee=(58, 2, 0))
STATEMENT = dict(previous_balance=(0, 8, 1), purchases=(8, 8, 1), new_balance=(16, 8, 1),
                 closing_day=(24, 4, 0), cut_day=(28, 4, 0), due_day=(32, 4, 0),
                 purchase_count=(36, 2, 0), cycle_index=(38, 2, 0), status=(40, 1, 0),
                 flags=(41, 1, 0), late_fee=(42, 2, 0), minimum_due=(44, 4, 0), payments=(48, 8, 1))
APPROVAL = dict(legs=(0, 1, 0), mcc=(2, 2, 0), request_amount=(4, 4, 0), request_s=(8, 4, 0),
                merchant=(12, 4, 0), clearing_amount=(16, 4, 0), clearing_s=(20, 4, 0),
                state=(48, 1, 0), response=(49, 1, 0), flags=(50, 1, 0), hold=(52, 4, 0),
                posted=(56, 4, 0), settled_s=(60, 4, 0))
WORLD = dict(run_tag=(0, 8, 0), last_settle_ns=(8, 8, 0), windows_settled=(16, 4, 0),
             days_closed=(20, 4, 0), ticks_ignored=(24, 4, 0), recon_breaks=(28, 4, 0))


class Refused(Exception):
    """The run is refused (WIRE-009) or a program refuses a change (SWITCH-009 to -011, -037, -038)."""


def dom(d):
    return datetime.date.fromordinal(EPOCH_ORD + d).day


def crc(rec):
    return zlib.crc32(bytes(rec[:40]) + b"\0\0\0\0" + bytes(rec[44:])) & 0xFFFFFFFF


def u(rec, at, size, signed=False):
    return int.from_bytes(rec[at:at + size], "little", signed=signed)


class Params:
    def __init__(self, A=1000, START_DAY=21184, DAYS=31, N=256, I=4, R=1, RUN_TAG=1,
                 LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100):
        self.A, self.START_DAY, self.DAYS, self.N, self.I = A, START_DAY, DAYS, N, I
        self.R, self.RUN_TAG = R, RUN_TAG
        self.F1, self.F2 = LATE_FEE_FIRST, LATE_FEE_REPEAT
        if not (A >= 1 and 1 <= START_DAY <= 60000 and 1 <= DAYS <= 3660 and 1 <= N <= 65535
                and 1 <= I <= 65535 and R in (1, 2, 3, 4) and 1 <= RUN_TAG < 1 << 64):
            raise Refused("parameters")
        if R >= 3 and not (0 <= self.F1 <= 65535 and 0 <= self.F2 <= 65535):
            raise Refused("late fees")
        months = set()
        for d in range(START_DAY, START_DAY + DAYS):
            x = datetime.date.fromordinal(EPOCH_ORD + d)
            months.add((x.year, x.month))
        self.C = len(months)
        self.slots = 1 + A * (2 + self.C + N)
        if self.slots > (1 << 32) - 1:
            raise Refused("slot count")
        self.START_NS = START_DAY * DAY_NS
        self.END_NS = (START_DAY + DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.ap0 = 1 + 2 * A + A * self.C

    def with_r(self, r):
        q = copy.copy(self)
        q.R = r
        return q

    def auth(self, a): return 1 + a
    def ledger(self, a): return 1 + self.A + a
    def statement(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def approval(self, a, n): return self.ap0 + a * self.N + n


class Model:
    def __init__(self, p):
        self.p = p
        self.t = bytearray(64 * p.slots)
        self.egress, self.dlq = bytearray(), bytearray()
        self.epoch, self.ended = 0, False
        self.barriers = []          # (epoch, table bytes, len(egress), len(dlq), records applied)
        self.count = 0              # records applied

    # --- slot fields -------------------------------------------------------
    def g(self, kind, s, f):
        o, n, sg = kind[f]
        return int.from_bytes(self.t[64 * s + o:64 * s + o + n], "little", signed=bool(sg))

    def w(self, kind, s, f, v):
        o, n, sg = kind[f]
        v &= (1 << (8 * n)) - 1     # WIRE-021
        self.t[64 * s + o:64 * s + o + n] = v.to_bytes(n, "little")

    def add(self, kind, s, f, v):
        self.w(kind, s, f, self.g(kind, s, f) + v)

    def slot(self, s): return bytes(self.t[64 * s:64 * s + 64])

    # --- records -----------------------------------------------------------
    def push(self, rec):
        """Returns ('dead', reason, op), ('data', emitted) or ('tick'|'eos'|'checkpoint', x)."""
        assert len(rec) == 128
        if self.ended:              # WIRE-063
            return ("after-end", None)
        self.count += 1
        bad = self.host_check(rec)
        if bad:
            return self.dead(rec, bad, 0xFF)
        st = rec[22]
        if st == TICK:
            return ("tick", self.tick(u(rec, 8, 8)))
        if st == EOS:
            self.ended = True
            return ("eos", None)
        if st == CHECKPOINT:
            self.epoch = u(rec, 0, 8)
            self.barriers.append((self.epoch, bytes(self.t), len(self.egress), len(self.dlq), self.count))
            return ("checkpoint", self.epoch)
        if not self.app_check(rec):
            return self.dead(rec, 11, 0)
        return ("data", self.data(rec))

    def dead(self, rec, reason, op):
        self.dlq += bytes(rec[:45]) + bytes([op]) + reason.to_bytes(2, "little") + bytes(rec[48:])
        return ("dead", reason, op)

    def host_check(self, r):        # WIRE-041
        if r[44] & 1 and u(r, 40, 4) != crc(r):
            return 4
        st = r[22]
        if st == 0x02:
            return 3
        if st == 0xEE:
            return 1
        if st not in (DATA, TICK, EOS, CHECKPOINT):
            return 2
        if r[44] & 0xFE or r[45] or u(r, 46, 2) or any(r[48:64]):
            return 5
        if st != DATA:
            if any(r[16:22]) or r[23] or any(r[24:40]) or any(r[64:128]):
                return 10
            if st == CHECKPOINT and u(r, 0, 8) <= self.epoch:
                return 9
            return 0
        lay = r[23]
        if lay != 0xA0:
            return 7 if 1 <= lay <= 5 else 6
        if u(r, 16, 4) >= self.p.slots:
            return 8
        return 0

    def app_check(self, r):
        p = self.p
        ts, dm, cat, val = u(r, 8, 8), u(r, 16, 4), u(r, 20, 2), u(r, 24, 8, True)
        if not r[44] & 1 or not p.OPEN_NS <= ts < p.END_NS or u(r, 32, 8):
            return False
        if not 1 <= val <= MAXAMT:
            return False
        is_auth = 1 <= dm <= p.A
        if cat == 1:
            return is_auth and 1 <= r[64] <= 28 and not any(r[65:128])
        if cat in (2, 3, 4):
            acc, ap = u(r, 64, 4), u(r, 68, 4)
            if not 1 <= acc <= p.A or not p.ap0 <= ap < p.slots or any(r[80:128]):
                return False
            if (ap - p.ap0) // p.N != acc - 1:
                return False
            return dm == (acc if cat == 2 else ap)
        if cat == 5 and p.R >= 2:
            return (1 + p.A <= dm <= 2 * p.A and u(r, 64, 4) + p.A == dm
                    and u(r, 68, 2) != 65535 and not any(r[70:128]))
        if cat == 6 and p.R >= 4:   # WIRE-151 to -156
            return is_auth and val <= 65535 and not any(r[64:128])
        return False                # WIRE-070, -129, -157

    def data(self, r):
        p = self.p
        cat, s, x = u(r, 20, 2), u(r, 16, 4), u(r, 24, 8, True)
        sec = (u(r, 8, 8) - p.OPEN_NS) // SEC
        if cat == 1:
            if self.g(AUTH, s, "status") == 0:
                self.w(AUTH, s, "status", 1)
                self.w(AUTH, s, "cycle_day", r[64])
                self.w(AUTH, s, "credit_limit", x)
                self.add(AUTH, s, "open_to_buy", x)
        elif cat == 2:
            return self.decide(r, s, (u(r, 68, 4) - p.ap0) % p.N, x)
        elif cat == 3:
            if not self.g(APPROVAL, s, "legs") & 1:
                self.w(APPROVAL, s, "legs", self.g(APPROVAL, s, "legs") | 1)
                self.w(APPROVAL, s, "mcc", u(r, 76, 2))
                self.w(APPROVAL, s, "request_amount", x)
                self.w(APPROVAL, s, "request_s", sec)
                self.w(APPROVAL, s, "merchant", u(r, 72, 4))
        elif cat == 4:
            if not self.g(APPROVAL, s, "legs") & 2:
                self.w(APPROVAL, s, "legs", self.g(APPROVAL, s, "legs") | 2)
                self.w(APPROVAL, s, "clearing_amount", x)
                self.w(APPROVAL, s, "clearing_s", sec)
        elif cat == 5:
            m = u(r, 68, 2)
            if m >= self.g(LEDGER, s, "payment_next"):
                self.add(LEDGER, s, "payments_window", x)
                self.w(LEDGER, s, "payment_next", m + 1)
        elif cat == 6:              # AUTH-055 to -058
            if self.g(AUTH, s, "request_limit") == 0:
                self.w(AUTH, s, "request_limit", x)
        return False

    def limit_test(self, s, n):     # AUTH-059 to -063; True: within the limit
        lim = self.g(AUTH, s, "request_limit")
        if lim == 0:
            return True
        if n < self.g(AUTH, s, "limit_next"):
            return False
        cnt = self.g(AUTH, s, "cycle_requests")
        if cnt > lim:
            raise RuntimeError("cycle_requests above request_limit: no line covers it")
        self.w(AUTH, s, "limit_next", n + 1)
        if cnt == lim:
            return False
        self.w(AUTH, s, "cycle_requests", cnt + 1)
        return True

    def decide(self, r, s, n, x):
        p = self.p
        within = self.limit_test(s, n) if p.R >= 4 else True
        i = n - self.g(AUTH, s, "window_base")
        if i < 0:
            return False
        nxt = max(self.g(AUTH, s, "window_next"), n + 1)
        if i >= 16:
            self.w(AUTH, s, "window_next", nxt)
            return False
        log = self.g(AUTH, s, "decision_log")
        if log >> (4 * i) & 15:
            return False
        if u(r, 78, 2) != 1 + (s - 1) % p.I:
            code = 4
        elif self.g(AUTH, s, "status") == 0:
            code = 3
        elif not within:
            code = 5
        elif x > self.g(AUTH, s, "open_to_buy") - self.g(AUTH, s, "holds_window"):
            code = 2
        else:
            code = 1
        self.w(AUTH, s, "decision_log", log | code << (4 * i))
        self.w(AUTH, s, "window_next", nxt)
        if code != 1:
            return False
        self.add(AUTH, s, "holds_window", x)
        out = bytearray(r)
        out[22] = 2
        out[40:44] = crc(out).to_bytes(4, "little")
        self.egress += out
        return True

    # --- the settlement step -----------------------------------------------
    def tick(self, S):
        p = self.p
        self.w(WORLD, 0, "run_tag", p.RUN_TAG)
        last = self.g(WORLD, 0, "last_settle_ns")
        if not (p.START_NS <= S <= p.END_NS and S > last):
            self.add(WORLD, 0, "ticks_ignored", 1)
            return False
        for a in range(p.A):
            self.close_window(a)
            self.approvals(a, (S - p.OPEN_NS) // SEC)
            if p.R >= 2:
                led = p.ledger(a)
                pw = self.g(LEDGER, led, "payments_window")
                self.add(LEDGER, led, "posted_balance", -pw)
                self.add(LEDGER, led, "cycle_payments", pw)
                self.w(LEDGER, led, "payments_window", 0)
        first = (last or p.START_NS) // DAY_NS
        for d in range(first, S // DAY_NS):
            if p.R >= 2:
                for a in range(p.A):
                    self.due_test(a, d)
            for a in range(p.A):
                self.cycle_close(a, d, S // DAY_NS)
        for a in range(p.A):
            s, led = p.auth(a), p.ledger(a)
            self.w(AUTH, s, "open_to_buy", self.g(AUTH, s, "credit_limit")
                   - self.g(LEDGER, led, "posted_balance") - self.g(LEDGER, led, "confirmed_holds"))
        self.w(WORLD, 0, "last_settle_ns", S)
        self.add(WORLD, 0, "windows_settled", 1)
        self.add(WORLD, 0, "days_closed", S // DAY_NS - first)
        return True

    def close_window(self, a):
        p = self.p
        s = p.auth(a)
        b, x = self.g(AUTH, s, "window_base"), self.g(AUTH, s, "window_next")
        log = self.g(AUTH, s, "decision_log")
        total = 0
        for i in range(16):         # SETTLE-017: not limited by window_next
            if b + i < p.N and log >> (4 * i) & 15 == 1:
                h = p.approval(a, b + i)
                if self.g(APPROVAL, h, "legs") & 1:
                    total += self.g(APPROVAL, h, "request_amount")
        if total != self.g(AUTH, s, "holds_window"):
            self.add(WORLD, 0, "recon_breaks", 1)
        for n in range(b, min(x, p.N)):
            e = log >> (4 * (n - b)) & 15 if n - b <= 15 else 0
            self.w(APPROVAL, p.approval(a, n), "response", e or 15)
        self.w(AUTH, s, "decision_log", 0)
        self.w(AUTH, s, "holds_window", 0)
        self.w(AUTH, s, "window_base", x)

    def approvals(self, a, sec):
        p, led = self.p, self.p.ledger(a)
        for n in range(p.N):
            h = p.approval(a, n)
            if not any(self.t[64 * h:64 * h + 64]):
                continue            # no leg and no code: neither rule can apply
            legs, state = self.g(APPROVAL, h, "legs"), self.g(APPROVAL, h, "state")
            resp, req = self.g(APPROVAL, h, "response"), self.g(APPROVAL, h, "request_amount")
            hit = False
            if state == 0 and legs & 1 and resp:
                hit = True
                state = 1 if resp == 1 else 3
                self.w(APPROVAL, h, "state", state)
                if state == 1:
                    self.w(APPROVAL, h, "hold", req)
                    self.add(LEDGER, led, "confirmed_holds", req)
            if legs & 2 and self.g(APPROVAL, h, "posted") == 0:
                hit = True
                c = self.g(APPROVAL, h, "clearing_amount")
                self.w(APPROVAL, h, "posted", c)
                self.add(LEDGER, led, "posted_balance", c)
                self.add(LEDGER, led, "cycle_purchases", c)
                self.add(LEDGER, led, "cycle_purchase_count", 1)
                if state == 1:
                    self.add(LEDGER, led, "confirmed_holds", -self.g(APPROVAL, h, "hold"))
                    self.w(APPROVAL, h, "hold", 0)
                    self.w(APPROVAL, h, "state", 2)
                    if c > req:
                        self.w(APPROVAL, h, "flags", 2)
                else:
                    self.w(APPROVAL, h, "flags", 1)
                    if state == 0:
                        self.w(APPROVAL, h, "state", 2)
            if hit:
                self.w(APPROVAL, h, "settled_s", sec)

    def due_test(self, a, d):
        p, led = self.p, self.p.ledger(a)
        v = self.g(LEDGER, led, "cycles_closed")
        if not 1 <= v <= p.C:
            return
        z = p.statement(a, v - 1)
        md = self.g(STATEMENT, z, "minimum_due")
        if self.g(STATEMENT, z, "due_day") != d or md <= self.g(LEDGER, led, "cycle_payments"):
            return
        self.w(LEDGER, led, "past_due", 1)
        if p.R >= 3:
            again = any(self.g(STATEMENT, p.statement(a, j), "late_fee")
                        for j in range(max(0, v - 6), v))
            fee = min(p.F2 if again else p.F1, md)
            self.w(LEDGER, led, "cycle_late_fee", fee)
            self.add(LEDGER, led, "posted_balance", fee)

    def cycle_close(self, a, d, cut):
        p, s, led = self.p, self.p.auth(a), self.p.ledger(a)
        c, cd = self.g(LEDGER, led, "cycles_closed"), self.g(AUTH, s, "cycle_day")
        if self.g(AUTH, s, "status") != 1 or cd != dom(d) or c >= p.C:
            return
        z = p.statement(a, c)
        b = self.g(LEDGER, led, "posted_balance")
        W = lambda f, v: self.w(STATEMENT, z, f, v)
        W("previous_balance", self.g(STATEMENT, p.statement(a, c - 1), "new_balance") if c else 0)
        W("purchases", self.g(LEDGER, led, "cycle_purchases"))
        W("purchase_count", self.g(LEDGER, led, "cycle_purchase_count"))
        W("new_balance", b)
        W("closing_day", d)
        W("cut_day", cut)
        W("cycle_index", c)
        W("status", 1)
        e = cd + 23 if cd <= 5 else cd - 5
        due = cut + 21
        while dom(due) != e:
            due += 1
        W("due_day", due)
        self.w(LEDGER, led, "cycle_purchases", 0)
        self.w(LEDGER, led, "cycle_purchase_count", 0)
        self.w(LEDGER, led, "cycles_closed", c + 1)
        if p.R >= 2:
            fee = 0
            if p.R >= 3:
                fee = self.g(LEDGER, led, "cycle_late_fee")
                W("late_fee", fee)
                self.w(LEDGER, led, "cycle_late_fee", 0)
            W("payments", self.g(LEDGER, led, "cycle_payments"))
            W("flags", 1 if self.g(LEDGER, led, "past_due") == 1 else 0)
            W("minimum_due", 0 if b <= 0 else min(b, MAXAMT, max(2500, b // 100 + fee)))
            self.w(LEDGER, led, "cycle_payments", 0)
            self.w(LEDGER, led, "past_due", 0)
        if p.R >= 4:                # STMT-102, -103
            self.w(AUTH, s, "cycle_requests", 0)


# --- runs -------------------------------------------------------------------
def run(p, records):
    m = Model(p)
    for r in records:
        m.push(r)
    return m


def resume(p, whole, k):
    """A new life with parameters `p` from barrier number k of the run `whole`."""
    ep, table, ne, nd, cnt = whole.barriers[k]
    m = Model(p)
    m.t = bytearray(table)
    m.egress, m.dlq = whole.egress[:ne], whole.dlq[:nd]
    m.epoch, m.count, m.barriers = ep, cnt, whole.barriers[:k + 1]
    return m


def offer(p, records, version, stop, committed=0):
    """The line under which a program refuses to apply `version` up to the epoch `stop`
    (None: none given) to a run whose last committed epoch is `committed`; None when it does not refuse."""
    if version != p.R and (p.R, version) != (4, 3):
        return "SWITCH-037"
    if version == p.R:
        return None
    if stop is None:
        return "SWITCH-009"
    probe, six = Model(p), False
    for r in records:
        if probe.push(r) == ("checkpoint", stop):
            break
        six = six or (r[22] == DATA and u(r, 20, 2) == 6)      # the raw bytes, whatever the checks say
    else:
        return "SWITCH-010"
    if six:
        return "SWITCH-011"
    return "SWITCH-038" if committed > stop else None


def changed_run(p4, records, epoch):
    why = offer(p4, records, 3, epoch)
    if why:
        raise Refused(why)
    probe = Model(p4)
    at = next(i for i, r in enumerate(records) if probe.push(r) == ("checkpoint", epoch))
    return switched(p4, records, [(at + 1, 3), (len(records), 4)])


def switched(p, records, parts):
    """parts: [(end index, R), ...]; each part starts at the barrier that ends the one before."""
    m, i = Model(p.with_r(parts[0][1])), 0
    for end, r in parts:
        if i:
            assert m.barriers and m.barriers[-1][4] == i, "a change stands at a barrier"
        m.p = p.with_r(r)           # SWITCH-008: no byte changes here
        for rec in records[i:end]:
            m.push(rec)
        i = end
    return m


# --- invariants V26 to V30, and the older ones the count could disturb ------
def check(m, k, records):
    """Names of violated invariants at barrier number k; needs m.p.R."""
    p, bad = m.p, []
    v = Model(p)
    v.t = bytearray(m.barriers[k][1])
    cnt = m.barriers[k][4]
    clean = True
    for r in records[:cnt]:
        q = probe_kind(p, r)
        clean = True if q == "tick" and eff(p, r) else False if q == "data" else clean
    for a in range(p.A):
        s, led = p.auth(a), p.ledger(a)
        A = lambda f: v.g(AUTH, s, f)
        L = lambda f: v.g(LEDGER, led, f)
        ap = [p.approval(a, n) for n in range(p.N)]
        G = lambda h, f: v.g(APPROVAL, h, f)
        cc = min(L("cycles_closed"), p.C)
        st = [p.statement(a, c) for c in range(cc)]
        if L("confirmed_holds") != sum(G(h, "hold") for h in ap):
            bad.append("V1")
        if L("posted_balance") != (sum(G(h, "posted") for h in ap) - L("cycle_payments") + L("cycle_late_fee")
                                   + sum(v.g(STATEMENT, z, "late_fee") - v.g(STATEMENT, z, "payments") for z in st)):
            bad.append("V2")
        for n, h in enumerate(ap):
            if (G(h, "response") != 0) != (n < A("window_base")):
                bad.append("V7")
            if G(h, "state") == 3 and (not G(h, "legs") & 1 or G(h, "response") in (0, 1)):
                bad.append("V10")
        raw = v.slot(s)
        if any(raw[6:8]) or any(raw[32:40]) or any(raw[46 if p.R >= 4 else 40:64]):
            bad.append("V13")
        if clean and A("open_to_buy") != A("credit_limit") - L("posted_balance") - L("confirmed_holds"):
            bad.append("V14")
        if p.R < 4:
            continue
        lim, cr, ln = A("request_limit"), A("cycle_requests"), A("limit_next")
        if lim == 0 and (cr or ln):
            bad.append("V26")
        if not (cr <= lim and cr <= ln <= A("window_next")):
            bad.append("V27")
        fives = [n for n, h in enumerate(ap) if G(h, "response") == 5]
        fives += [A("window_base") + i for i in range(16) if A("decision_log") >> (4 * i) & 15 == 5]
        if any(lim == 0 or A("status") != 1 or n >= ln for n in fives):
            bad.append("V28")
        for j in range(k):
            e = Model(p)
            e.t = m.barriers[j][1]
            el = e.g(AUTH, s, "request_limit")
            if (el and el != lim) or e.g(AUTH, s, "limit_next") > ln or (
                    e.g(LEDGER, led, "cycles_closed") == L("cycles_closed")
                    and e.g(AUTH, s, "cycle_requests") > cr):
                bad.append("V29")
        if v30(p, records[:cnt], a) != (lim, cr, ln):
            bad.append("V30")
    return bad


def probe_kind(p, r):
    """Accepted kind of a record, from its bytes alone (epochs aside)."""
    m = Model.__new__(Model)
    m.p, m.epoch = p, -1
    if m.host_check(r):
        return "dead"
    if r[22] == DATA:
        return "data" if m.app_check(r) else "dead"
    return {TICK: "tick", EOS: "eos", CHECKPOINT: "checkpoint"}[r[22]]


def eff(p, r): return p.START_NS <= u(r, 8, 8) <= p.END_NS


def v30(p, recs, a):
    """INV-043 straight from the ingress: (request_limit, cycle_requests, limit_next)."""
    m = Model(p)
    lim, top, counting = 0, 0, 0
    for r in recs:
        before = m.g(LEDGER, p.ledger(a), "cycles_closed")
        kind = m.push(r)[0]
        if kind == "tick" and m.g(LEDGER, p.ledger(a), "cycles_closed") != before:
            counting = 0
        if kind != "data" or u(r, 16, 4) != p.auth(a):
            continue
        if u(r, 20, 2) == 6:
            lim = lim or u(r, 24, 8)
        elif u(r, 20, 2) == 2 and lim:
            n = (u(r, 68, 4) - p.ap0) % p.N
            if n + 1 > top:
                top, counting = n + 1, counting + 1
    return lim, min(lim, counting), top


# --- the encoder ------------------------------------------------------------
def ns(text):
    """'2028-02-07T09:00:00Z' (seconds optional) to nanoseconds."""
    text = text.rstrip("Z")
    if len(text) == 16:
        text += ":00"
    x = datetime.datetime.fromisoformat(text)
    d = x.date().toordinal() - EPOCH_ORD
    return (d * 86400 + x.hour * 3600 + x.minute * 60 + x.second) * SEC


def raw(seq, ts, status, domain=0, cat=0, layout=0, value=0, payload=b"", with_crc=True):
    r = bytearray(128)
    r[0:8] = seq.to_bytes(8, "little")
    r[8:16] = ts.to_bytes(8, "little")
    r[16:20] = domain.to_bytes(4, "little")
    r[20:22] = cat.to_bytes(2, "little")
    r[22], r[23] = status, layout
    r[24:32] = value.to_bytes(8, "little", signed=True)
    r[64:64 + len(payload)] = payload
    r[44] = 1 if with_crc else 0
    return seal(r) if with_crc else r


def seal(r):
    r[40:44] = crc(r).to_bytes(4, "little")
    return r


class Stream:
    """Builds a stream; sequence ids of data records and TICKs count up, epochs are given."""
    def __init__(self, p):
        self.p, self.recs, self.seq, self.ep = p, [], 0, 0

    def _data(self, ts, domain, cat, value, payload):
        self.seq += 1
        self.recs.append(raw(self.seq, ts, DATA, domain, cat, 0xA0, value, payload))
        return self

    def open(self, ts, a, limit, day): return self._data(ts, 1 + a, 1, limit, bytes([day]))
    def limit(self, ts, a, n): return self._data(ts, 1 + a, 6, n, b"")

    def pay(self, ts, a, num, amt):
        return self._data(ts, self.p.ledger(a), 5, amt, (1 + a).to_bytes(4, "little") + num.to_bytes(2, "little"))

    def _req(self, cat, ts, a, n, amt, issuer):
        ap = self.p.approval(a, n)
        iss = 1 + a % self.p.I if issuer is None else issuer
        pl = b"".join(v.to_bytes(k, "little") for v, k in ((1 + a, 4), (ap, 4), (77, 4), (5411, 2), (iss, 2)))
        return self._data(ts, 1 + a if cat == 2 else ap, cat, amt, pl)

    def decide(self, ts, a, n, amt, issuer=None): return self._req(2, ts, a, n, amt, issuer)
    def record(self, ts, a, n, amt, issuer=None): return self._req(3, ts, a, n, amt, issuer)
    def clear(self, ts, a, n, amt): return self._req(4, ts, a, n, amt, None)
    def both(self, ts, a, n, amt, issuer=None): return self.decide(ts, a, n, amt, issuer).record(ts, a, n, amt, issuer)

    def tick(self, ts):
        self.recs.append(raw(0, ts, TICK))
        return self

    def cp(self, ts=0):
        self.ep += 1
        self.recs.append(raw(self.ep, ts, CHECKPOINT))
        return self

    def eos(self):
        self.recs.append(raw(0, 0, EOS))
        return self
