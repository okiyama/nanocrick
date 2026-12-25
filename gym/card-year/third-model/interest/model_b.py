"""Model B of the card year, rules versions 1 to 4, from the requirement lines. stdlib, integers only.
Provisional: built on the draft's recommended option. Julian has not ruled.
Records are logical (decoded) dicts; host checks (CRC, status, layout) are not modelled, and
accounts are named by number, so slot-consistency application checks cannot fail."""
import datetime, struct

DAY_NS = 86_400_000_000_000
EPOCH = datetime.date(1970, 1, 1)
M32 = 2**32

def date_of(d): return EPOCH + datetime.timedelta(days=d)
def day_of(y, m, d): return (datetime.date(y, m, d) - EPOCH).days
def ns(y, m, d, H=0, M=0, S=0): return day_of(y, m, d) * DAY_NS + (H*3600 + M*60 + S) * 10**9
def dom(d): return date_of(d).day

def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a >= 0) == (b > 0) else -q

# record constructors
def OPEN(ts, a, limit, cycle_day, rate=0, reserved=0): return dict(k="open", ts=ts, a=a, amt=limit, cycle_day=cycle_day, rate=rate, reserved=reserved)
def DECIDE(ts, a, n, amt, issuer=None): return dict(k="decide", ts=ts, a=a, n=n, amt=amt, issuer=issuer)
def RECORD(ts, a, n, amt, merchant=1, mcc=5411): return dict(k="record", ts=ts, a=a, n=n, amt=amt, merchant=merchant, mcc=mcc)
def CLEAR(ts, a, n, amt): return dict(k="clear", ts=ts, a=a, n=n, amt=amt)
def PAY(ts, a, num, amt): return dict(k="pay", ts=ts, a=a, num=num, amt=amt)
def TICK(ts): return dict(k="tick", ts=ts)
def CHECKPOINT(seq, ts=0): return dict(k="ckpt", ts=ts, seq=seq)
def EOS(): return dict(k="eos", ts=0)

def new_auth(): return dict(status=0, cycle_day=0, window_base=0, window_next=0, rate=0, open_to_buy=0,
                           decision_log=0, credit_limit=0, holds_window=0)
def new_ledger(): return dict(posted_balance=0, confirmed_holds=0, cycle_purchases=0, cycles_closed=0,
    cycle_purchase_count=0, payments_window=0, payment_next=0, interest_sum=0, cycle_payments=0,
    past_due=0, grace=0, cycle_late_fee=0)
STMT_FIELDS = ("previous_balance", "purchases", "new_balance", "closing_day", "cut_day", "due_day",
    "purchase_count", "cycle_index", "status", "flags", "late_fee", "minimum_due", "payments", "interest_sum")
def new_stmt(): return {f: 0 for f in STMT_FIELDS}
def new_appr(): return dict(legs=0, mcc=0, request_amount=0, request_s=0, merchant=0, clearing_amount=0,
    clearing_s=0, state=0, response=0, flags=0, hold=0, posted=0, settled_s=0)

def interest_of(q, rate): return (q * rate) // 3_650_000

def minimum_due(R, b, f, i):
    if R < 2 or b <= 0: return 0
    base = b // 100
    if R >= 3: base += f
    if R >= 4: base += i
    return min(b, 99_999_999, max(2500, base))

def due_day_of(cut_day, cycle_day):
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    u = cut_day + 21
    while dom(u) != e: u += 1
    return u

class Card:
    def __init__(self, R=4, A=2, START_DAY=21184, DAYS=366, N=4, I=4, fee_first=3000, fee_repeat=4100, RUN_TAG=1):
        self.R, self.A, self.START_DAY, self.DAYS, self.N, self.I = R, A, START_DAY, DAYS, N, I
        self.fee_first, self.fee_repeat, self.RUN_TAG = fee_first, fee_repeat, RUN_TAG
        self.C = len({(date_of(d).year, date_of(d).month) for d in range(START_DAY, START_DAY + DAYS)})
        self.START_NS = START_DAY * DAY_NS
        self.END_NS = (START_DAY + DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.world = dict(run_tag=0, last_settle_ns=0, windows_settled=0, days_closed=0, ticks_ignored=0, recon_breaks=0)
        self.auth = [new_auth() for _ in range(A)]
        self.ledger = [new_ledger() for _ in range(A)]
        self.stmt = [[new_stmt() for _ in range(self.C)] for _ in range(A)]
        self.appr = {}
        self.taken = [[] for _ in range(A)]    # (day, amount) of each payment taken, for V30 only
        self.egress, self.dlq = [], []
        self.last_ckpt = 0
        self.done = False

    def ap(self, a, n):
        if (a, n) not in self.appr: self.appr[(a, n)] = new_appr()
        return self.appr[(a, n)]

    def run(self, records):
        for r in records:
            if self.done: break
            self.push(r)
        return self

    def valid(self, r):
        k = r["k"]
        if not self.OPEN_NS <= r["ts"] < self.END_NS: return False
        if not 1 <= r["amt"] <= 99_999_999: return False
        if not 0 <= r["a"] < self.A: return False
        if k == "open":
            if not 1 <= r["cycle_day"] <= 28 or r["reserved"]: return False
            if self.R >= 4: return 0 <= r["rate"] <= 10_000
            return r["rate"] == 0
        if k == "pay": return self.R >= 2 and 0 <= r["num"] <= 65_534
        return 0 <= r["n"] < self.N

    def push(self, r):
        k = r["k"]
        if k == "tick": return self.tick(r["ts"])
        if k == "eos": self.done = True; return
        if k == "ckpt":
            if r["seq"] > self.last_ckpt: self.last_ckpt = r["seq"]
            return
        if not self.valid(r):
            self.dlq.append(r); return
        a = r["a"]; au = self.auth[a]; le = self.ledger[a]
        sec = lambda: (r["ts"] - self.OPEN_NS) // 10**9
        if k == "open":
            if au["status"] == 0:
                au["status"] = 1; au["cycle_day"] = r["cycle_day"]; au["credit_limit"] = r["amt"]
                au["open_to_buy"] += r["amt"]
                if self.R >= 4: au["rate"] = r["rate"]
        elif k == "decide":
            n = r["n"]
            if n < au["window_base"]: return
            i = n - au["window_base"]
            if i >= 16: au["window_next"] = max(au["window_next"], n + 1); return
            if (au["decision_log"] >> 4*i) & 15: return
            own = 1 + a % self.I
            issuer = own if r["issuer"] is None else r["issuer"]
            if issuer != own: code = 4
            elif au["status"] == 0: code = 3
            elif r["amt"] > au["open_to_buy"] - au["holds_window"]: code = 2
            else: code = 1
            au["decision_log"] |= code << 4*i
            au["window_next"] = max(au["window_next"], n + 1)
            if code == 1:
                au["holds_window"] += r["amt"]; self.egress.append(r)
        elif k == "record":
            p = self.ap(a, r["n"])
            if not p["legs"] & 1:
                p["legs"] |= 1; p["mcc"] = r["mcc"]; p["request_amount"] = r["amt"]
                p["request_s"] = sec(); p["merchant"] = r["merchant"]
        elif k == "clear":
            p = self.ap(a, r["n"])
            if not p["legs"] & 2:
                p["legs"] |= 2; p["clearing_amount"] = r["amt"]; p["clearing_s"] = sec()
        elif k == "pay":
            if r["num"] >= le["payment_next"]:
                le["payments_window"] += r["amt"]; le["payment_next"] = r["num"] + 1
                self.taken[a].append((r["ts"] // DAY_NS, r["amt"]))

    def tick(self, S):
        w = self.world; R = self.R
        w["run_tag"] = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w["last_settle_ns"]):
            w["ticks_ignored"] = (w["ticks_ignored"] + 1) % M32; return
        p = w["last_settle_ns"] or self.START_NS
        S_s = (S - self.OPEN_NS) // 10**9
        posted_now = [0] * self.A          # u: clearings the step posts
        for a in range(self.A):
            self.window_close(a)
            au, le = self.auth[a], self.ledger[a]
            for n in range(self.N):
                x = self.appr.get((a, n))
                if x is None: continue
                if x["state"] == 0 and x["legs"] & 1 and x["response"]:
                    if x["response"] == 1:
                        x["state"] = 1; x["hold"] = x["request_amount"]; le["confirmed_holds"] += x["request_amount"]
                    else:
                        x["state"] = 3
                    x["settled_s"] = S_s
                if x["legs"] & 2 and x["posted"] == 0:
                    st = x["state"]; amt = x["clearing_amount"]
                    x["posted"] = amt; le["posted_balance"] += amt; le["cycle_purchases"] += amt
                    le["cycle_purchase_count"] = (le["cycle_purchase_count"] + 1) % 65536
                    posted_now[a] += amt
                    if st == 1:
                        le["confirmed_holds"] -= x["hold"]; x["hold"] = 0; x["state"] = 2
                        if amt > x["request_amount"]: x["flags"] = 2
                    elif st == 0:
                        x["state"] = 2; x["flags"] = 1
                    elif st == 3:
                        x["flags"] = 1
                    x["settled_s"] = S_s
            if R >= 2:
                le["posted_balance"] -= le["payments_window"]
                le["cycle_payments"] += le["payments_window"]
                le["payments_window"] = 0
        first, end = p // DAY_NS, S // DAY_NS
        for d in range(first, end):
            if R >= 4:
                for a in range(self.A):
                    au, le = self.auth[a], self.ledger[a]
                    if au["status"] != 1: continue
                    u = 0 if S == (d + 1) * DAY_NS else posted_now[a]
                    base = le["posted_balance"] if le["grace"] else le["cycle_purchases"]
                    le["interest_sum"] += max(0, base - u)
            if R >= 2:
                for a in range(self.A): self.due_tests(a, d)
            for a in range(self.A):
                au, le = self.auth[a], self.ledger[a]
                if au["status"] == 1 and au["cycle_day"] == dom(d) and le["cycles_closed"] < self.C:
                    self.close(a, d, end)
        for a in range(self.A):
            au, le = self.auth[a], self.ledger[a]
            au["open_to_buy"] = au["credit_limit"] - le["posted_balance"] - le["confirmed_holds"]
        w["last_settle_ns"] = S
        w["windows_settled"] = (w["windows_settled"] + 1) % M32
        w["days_closed"] = (w["days_closed"] + end - first) % M32

    def window_close(self, a):
        au = self.auth[a]; base, nxt, log = au["window_base"], au["window_next"], au["decision_log"]
        for n in range(base, nxt):
            if n >= self.N: break
            i = n - base
            self.ap(a, n)["response"] = (((log >> 4*i) & 15) or 15) if i <= 15 else 15
        tot = 0
        for i in range(16):
            n = base + i
            if n < self.N and (log >> 4*i) & 15 == 1:
                x = self.appr.get((a, n))
                if x and x["legs"] & 1: tot += x["request_amount"]
        if tot != au["holds_window"]:
            self.world["recon_breaks"] = (self.world["recon_breaks"] + 1) % M32
        au["decision_log"] = 0; au["holds_window"] = 0; au["window_base"] = nxt

    def due_tests(self, a, d):
        le = self.ledger[a]; v = le["cycles_closed"]
        if not 1 <= v <= self.C: return
        z = self.stmt[a][v - 1]
        if z["due_day"] != d: return
        missed_min = z["minimum_due"] > le["cycle_payments"]
        missed_full = z["new_balance"] > le["cycle_payments"]
        if missed_min:
            le["past_due"] = 1
            if self.R >= 3:
                recent = any(self.stmt[a][j]["late_fee"] for j in range(max(0, v - 6), v))
                fee = min(self.fee_repeat if recent else self.fee_first, z["minimum_due"])
                le["cycle_late_fee"] = fee; le["posted_balance"] += fee
        if self.R >= 4 and missed_full:
            if not le["grace"] & 1:
                le["interest_sum"] += (z["new_balance"] - le["cycle_payments"]) * (z["due_day"] + 1 - z["cut_day"])
            le["grace"] |= 2

    def close(self, a, d, cut_day):
        au, le = self.auth[a], self.ledger[a]; c = le["cycles_closed"]; R = self.R
        q = le["interest_sum"] if (R >= 4 and le["grace"]) else 0
        i = interest_of(q, au["rate"])
        le["posted_balance"] += i
        s = self.stmt[a][c]
        f = le["cycle_late_fee"]
        s.update(previous_balance=self.stmt[a][c-1]["new_balance"] if c else 0,
                 purchases=le["cycle_purchases"], new_balance=le["posted_balance"], closing_day=d,
                 cut_day=cut_day, due_day=due_day_of(cut_day, au["cycle_day"]),
                 purchase_count=le["cycle_purchase_count"], cycle_index=c, status=1,
                 flags=(le["past_due"] + 2 * ((le["grace"] >> 1) & 1)) if R >= 2 else 0,
                 late_fee=f, minimum_due=minimum_due(R, le["posted_balance"], f, i),
                 payments=le["cycle_payments"] if R >= 2 else 0, interest_sum=q)
        le["interest_sum"] = 0
        le["grace"] = 1 if le["grace"] & 2 else 0
        le.update(cycle_purchases=0, cycle_purchase_count=0, cycles_closed=c + 1,
                  cycle_payments=0, past_due=0, cycle_late_fee=0)

    def shown(self, a, c):
        """What STMT-117 to STMT-121 ask a statement shown as text to say."""
        s = self.stmt[a][c]; rate = self.auth[a]["rate"]; year = date_of(s["closing_day"]).year
        return dict(apr="%d.%02d%%" % (rate // 100, rate % 100), balance_subject=s["interest_sum"],
            total_interest=interest_of(s["interest_sum"], rate),
            interest_ytd=sum(interest_of(t["interest_sum"], rate) for t in self.stmt[a][:c+1]
                             if date_of(t["closing_day"]).year == year),
            **self.grace_text(s, rate))

    def grace_text(self, s, rate):
        """STMT-121 to STMT-123."""
        owed = s["new_balance"] > 0 and rate > 0
        if not owed: return dict(pay_by=None, no_grace_notice=False)
        if (s["flags"] >> 1) & 1: return dict(pay_by=None, no_grace_notice=True)
        return dict(pay_by=str(date_of(s["due_day"])), no_grace_notice=False)

    def table(self):
        """The slot table as bytes, in slot order (WIRE-156 to WIRE-158 and the lines they stand on)."""
        w = self.world
        out = [struct.pack("<QQIIII32x", w["run_tag"], w["last_settle_ns"], w["windows_settled"], w["days_closed"], w["ticks_ignored"], w["recon_breaks"])]
        for x in self.auth:
            out.append(struct.pack("<BBHHHqQII32x", x["status"], x["cycle_day"], x["window_base"], x["window_next"], x["rate"],
                                   x["open_to_buy"], x["decision_log"], x["credit_limit"], x["holds_window"]))
        for x in self.ledger:
            out.append(struct.pack("<qqqHH4xIHHqqBBH4x", x["posted_balance"], x["confirmed_holds"], x["cycle_purchases"], x["cycles_closed"],
                                   x["cycle_purchase_count"], x["payments_window"] % M32, x["payments_window"] >> 32, x["payment_next"],
                                   x["interest_sum"], x["cycle_payments"], x["past_due"], x["grace"], x["cycle_late_fee"]))
        for row in self.stmt:
            for x in row:
                out.append(struct.pack("<qqqIIIHHBBHIqq", *(x[f] for f in STMT_FIELDS)))
        for a in range(self.A):
            for n in range(self.N):
                x = self.appr.get((a, n)) or new_appr()
                out.append(struct.pack("<BxHIIIII24xBBBxIII", x["legs"], x["mcc"], x["request_amount"], x["request_s"], x["merchant"],
                                       x["clearing_amount"], x["clearing_s"], x["state"], x["response"], x["flags"], x["hold"], x["posted"], x["settled_s"]))
        return b"".join(out)

def ticks(first_ns, last_ns, step_ns=DAY_NS):
    return [TICK(t) for t in range(first_ns, last_ns + 1, step_ns)]

def stream(events, last_ns, start_ns=None, step_ns=DAY_NS):
    """Merge data records with a tick every step_ns; a tick stamped t comes after records stamped before t."""
    start_ns = start_ns if start_ns is not None else ns(2028, 1, 1)
    items = [(t["ts"], 0, j, t) for j, t in enumerate(ticks(start_ns, last_ns, step_ns))]
    items += [(e["ts"], 1, j, e) for j, e in enumerate(events)]
    return [x[3] for x in sorted(items, key=lambda x: x[:3])]
