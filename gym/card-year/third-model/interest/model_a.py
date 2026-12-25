#!/usr/bin/env python3
"""Card year, rules versions 1 to 4, from rules-specs.md and interest-specs.md alone.
Standard library, integers only. push(record bytes) -> 'ok' | 'emit' | (reason, op); table() -> bytes.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import struct, zlib, datetime
DAY = 86_400_000_000_000
EPOCH = datetime.date(1970, 1, 1)
MAXAMT = 99_999_999
DEN = 3_650_000

class Refused(Exception): pass

def date(d): return EPOCH + datetime.timedelta(days=d)
def dom(d): return date(d).day
def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def wrap(v, bits, signed):
    v &= (1 << bits) - 1
    return v - (1 << bits) if signed and v >> (bits - 1) else v
def i64(v): return wrap(v, 64, True)
def crc(rec): return zlib.crc32(rec[:40] + b'\0\0\0\0' + rec[44:]) & 0xFFFFFFFF
def interest(q, rate): return tdiv(q * rate, DEN)                       # STMT-102, STMT-103
def minimum(b, fee=0, i=0):                                            # STMT-038, 059, 115
    return 0 if b <= 0 else min(b, MAXAMT, max(2500, tdiv(b, 100) + fee + i))
def due_day(cut, cyc):                                                 # STMT-031
    e = cyc + 23 if cyc <= 5 else cyc - 5
    u = cut + 21
    while dom(u) != e: u += 1
    return u

class Params:
    def __init__(s, A, START_DAY, DAYS, N, I=4, R=4, RUN_TAG=1, FIRST=3000, REPEAT=4100):
        s.A, s.START_DAY, s.DAYS, s.N, s.I, s.R, s.RUN_TAG, s.FIRST, s.REPEAT = \
            A, START_DAY, DAYS, N, I, R, RUN_TAG, FIRST, REPEAT
        if R not in (1, 2, 3, 4): raise Refused('R')
        if A < 1 or not 1 <= START_DAY <= 60000 or not 1 <= DAYS <= 3660: raise Refused('range')
        if not 1 <= N <= 65535 or not 1 <= I <= 65535 or not 1 <= RUN_TAG < 1 << 64: raise Refused('range')
        if R >= 3 and not (0 <= FIRST <= 65535 and 0 <= REPEAT <= 65535): raise Refused('fee')
        a, b = date(START_DAY), date(START_DAY + DAYS - 1)
        s.C = (b.year - a.year) * 12 + b.month - a.month + 1
        s.slots = 1 + A * (2 + s.C + N)
        if s.slots > 2 ** 32 - 1: raise Refused('slots')
        s.START, s.END, s.OPEN = START_DAY * DAY, (START_DAY + DAYS) * DAY, (START_DAY - 1) * DAY
    def auth(s, a): return 1 + a
    def ledger(s, a): return 1 + s.A + a
    def statement(s, a, c): return 1 + 2 * s.A + a * s.C + c
    def approval(s, a, n): return 1 + 2 * s.A + s.A * s.C + a * s.N + n

class Rec(dict):
    __getattr__ = dict.__getitem__
    def __setattr__(s, k, v): s[k] = v

AUTH_F = [('status', 0, 1, 0), ('cycle_day', 1, 1, 0), ('window_base', 2, 2, 0), ('window_next', 4, 2, 0),
          ('rate', 6, 2, 0), ('open_to_buy', 8, 8, 1), ('decision_log', 16, 8, 0), ('credit_limit', 24, 4, 0),
          ('holds_window', 28, 4, 0)]
LEDGER_F = [('posted_balance', 0, 8, 1), ('confirmed_holds', 8, 8, 1), ('cycle_purchases', 16, 8, 1),
            ('cycles_closed', 24, 2, 0), ('cycle_purchase_count', 26, 2, 0), ('payments_window', 32, 6, 0),
            ('payment_next', 38, 2, 0), ('interest_sum', 40, 8, 1), ('cycle_payments', 48, 8, 1),
            ('past_due', 56, 1, 0), ('grace', 57, 1, 0), ('cycle_late_fee', 58, 2, 0)]
STMT_F = [('previous_balance', 0, 8, 1), ('purchases', 8, 8, 1), ('new_balance', 16, 8, 1), ('closing_day', 24, 4, 0),
          ('cut_day', 28, 4, 0), ('due_day', 32, 4, 0), ('purchase_count', 36, 2, 0), ('cycle_index', 38, 2, 0),
          ('status', 40, 1, 0), ('flags', 41, 1, 0), ('late_fee', 42, 2, 0), ('minimum_due', 44, 4, 0),
          ('payments', 48, 8, 1), ('interest_sum', 56, 8, 1)]
APPR_F = [('legs', 0, 1, 0), ('mcc', 2, 2, 0), ('request_amount', 4, 4, 0), ('request_s', 8, 4, 0),
          ('merchant', 12, 4, 0), ('clearing_amount', 16, 4, 0), ('clearing_s', 20, 4, 0), ('state', 48, 1, 0),
          ('response', 49, 1, 0), ('flags', 50, 1, 0), ('hold', 52, 4, 0), ('posted', 56, 4, 0), ('settled_s', 60, 4, 0)]
WORLD_F = [('run_tag', 0, 8, 0), ('last_settle_ns', 8, 8, 0), ('windows_settled', 16, 4, 0), ('days_closed', 20, 4, 0),
           ('ticks_ignored', 24, 4, 0), ('recon_breaks', 28, 4, 0)]
def new(layout): return Rec((f[0], 0) for f in layout)
def pack(layout, r):
    b = bytearray(64)
    for name, off, n, sg in layout: b[off:off + n] = r[name].to_bytes(n, 'little', signed=bool(sg))
    return bytes(b)

class Model:
    def __init__(s, p):
        s.p = p
        s.world = new(WORLD_F)
        s.au = [new(AUTH_F) for _ in range(p.A)]
        s.le = [new(LEDGER_F) for _ in range(p.A)]
        s.st = [[new(STMT_F) for _ in range(p.C)] for _ in range(p.A)]
        s.ap = {}                                       # (a, n) -> approval, sparse
        s.dirty = set()
        s.egress, s.dlq = [], []
        s.epoch, s.ended = 0, False
        s.clean = True
    def appr(s, a, n):
        if (a, n) not in s.ap: s.ap[(a, n)] = new(APPR_F)
        return s.ap[(a, n)]
    # ---------------------------------------------------------------- records
    def push(s, rec):
        if s.ended: return 'after end'
        bad = s.host(rec)
        if bad: return s.dead(rec, bad, 0xFF)
        ts, flag = int.from_bytes(rec[8:16], 'little'), rec[22]
        if flag == 0xFC: s.tick(ts); return 'ok'
        if flag == 0xFE: s.ended = True; return 'ok'
        if flag == 0xFF: s.epoch = int.from_bytes(rec[0:8], 'little'); return 'ok'
        if not s.app(rec, ts): return s.dead(rec, 11, 0)
        s.clean = False
        return s.data(rec, ts)
    def dead(s, rec, reason, op):
        s.dlq.append(rec[:45] + bytes([op]) + reason.to_bytes(2, 'little') + rec[48:])
        return (reason, op)
    def host(s, rec):
        if rec[44] & 1 and int.from_bytes(rec[40:44], 'little') != crc(rec): return 4
        f = rec[22]
        if f == 2: return 3
        if f == 0xEE: return 1
        if f not in (1, 0xFC, 0xFE, 0xFF): return 2
        if rec[44] & 0xFE or any(rec[45:64]): return 5
        if f != 1:
            if any(rec[16:22]) or rec[23] or any(rec[24:40]) or any(rec[64:]): return 10
            return 9 if f == 0xFF and int.from_bytes(rec[0:8], 'little') <= s.epoch else 0
        if rec[23] != 0xA0: return 7 if 1 <= rec[23] <= 5 else 6
        return 8 if int.from_bytes(rec[16:20], 'little') >= s.p.slots else 0
    def app(s, rec, ts):
        p = s.p
        dom_, cat = struct.unpack_from('<IH', rec, 16)
        val, sec = struct.unpack_from('<qQ', rec, 24)
        if not rec[44] & 1 or not p.OPEN <= ts < p.END or not 1 <= val <= MAXAMT or sec: return False
        base = p.approval(0, 0)
        if cat == 1:
            if not 1 <= dom_ <= p.A or not 1 <= rec[64] <= 28: return False
            if p.R <= 3: return not any(rec[65:])
            rate = int.from_bytes(rec[66:68], 'little')
            if rate > 10000: return False          # WIRE-153
            return not rec[65] and not any(rec[68:])                     # WIRE-155
        if cat in (2, 3, 4):
            acc, aps = struct.unpack_from('<II', rec, 64)
            if not 1 <= acc <= p.A or not base <= aps < p.slots or (aps - base) // p.N != acc - 1: return False
            return dom_ == (acc if cat == 2 else aps) and not any(rec[80:])
        if cat == 5 and p.R >= 2:
            acc, num = struct.unpack_from('<IH', rec, 64)
            return 1 + p.A <= dom_ <= 2 * p.A and acc + p.A == dom_ and num != 65535 and not any(rec[70:])
        return False
    def data(s, rec, ts):
        p = s.p
        dom_, cat = struct.unpack_from('<IH', rec, 16)
        val = struct.unpack_from('<q', rec, 24)[0]
        sec = wrap((ts - p.OPEN) // 10 ** 9, 32, False)
        if cat == 1:
            u = s.au[dom_ - 1]
            if u.status == 0:
                u.status, u.cycle_day, u.credit_limit = 1, rec[64], val
                u.open_to_buy = i64(u.open_to_buy + val)
                if p.R >= 4: u.rate = int.from_bytes(rec[66:68], 'little')   # AUTH-055
            return 'ok'
        if cat == 5:
            l, m = s.le[dom_ - 1 - p.A], int.from_bytes(rec[68:70], 'little')
            if m >= l.payment_next:
                l.payments_window = wrap(l.payments_window + val, 48, False)
                l.payment_next = m + 1
            return 'ok'
        a, n = divmod(int.from_bytes(rec[68:72], 'little') - p.approval(0, 0), p.N)
        merchant, mcc, issuer = struct.unpack_from('<IHH', rec, 72)
        if cat == 2:
            u = s.au[a]
            i = n - u.window_base
            if i < 0: return 'ok'
            if i >= 16: u.window_next = max(u.window_next, n + 1); return 'ok'
            if u.decision_log >> 4 * i & 15: return 'ok'
            code = 4 if issuer != 1 + a % p.I else 3 if not u.status else 2 if val > u.open_to_buy - u.holds_window else 1
            u.decision_log |= code << 4 * i
            u.window_next = max(u.window_next, n + 1)
            if code != 1: return 'ok'
            u.holds_window = wrap(u.holds_window + val, 32, False)
            out = rec[:22] + b'\x02' + rec[23:]
            s.egress.append(out[:40] + crc(out).to_bytes(4, 'little') + out[44:])
            return 'emit'
        x = s.appr(a, n)
        if cat == 3 and not x.legs & 1:
            x.legs |= 1
            x.mcc, x.request_amount, x.request_s, x.merchant = mcc, val, sec, merchant
            s.dirty.add((a, n))
        if cat == 4 and not x.legs & 2:
            x.legs |= 2
            x.clearing_amount, x.clearing_s = val, sec
            s.dirty.add((a, n))
        return 'ok'
    # ---------------------------------------------------------------- the step
    def tick(s, S):
        p, w = s.p, s.world
        w.run_tag = p.RUN_TAG
        if not (p.START <= S <= p.END and S > w.last_settle_ns):
            w.ticks_ignored = wrap(w.ticks_ignored + 1, 32, False)
            return
        first = w.last_settle_ns or p.START
        posted_now = [0] * p.A
        for a in range(p.A):                                     # window close
            u = s.au[a]
            tot = 0
            for i in range(16):
                n = u.window_base + i
                if n < p.N and u.decision_log >> 4 * i & 15 == 1 and (a, n) in s.ap and s.ap[(a, n)].legs & 1:
                    tot += s.ap[(a, n)].request_amount
            if tot != u.holds_window: w.recon_breaks = wrap(w.recon_breaks + 1, 32, False)
            for n in range(u.window_base, u.window_next):
                i = n - u.window_base
                s.appr(a, n).response = (u.decision_log >> 4 * i & 15 if i < 16 else 0) or 15
                s.dirty.add((a, n))
            u.decision_log = u.holds_window = 0
            u.window_base = u.window_next
        sec = (S - p.OPEN) // 10 ** 9
        for a, n in sorted(s.dirty):                             # confirm, then post
            x, l = s.ap[(a, n)], s.le[a]
            if x.state == 0 and x.legs & 1 and x.response:
                x.settled_s = sec
                if x.response == 1:
                    x.state, x.hold = 1, x.request_amount
                    l.confirmed_holds = i64(l.confirmed_holds + x.request_amount)
                else: x.state = 3
            if x.legs & 2 and x.posted == 0:
                x.settled_s = sec
                x.posted = x.clearing_amount
                posted_now[a] += x.clearing_amount
                l.posted_balance = i64(l.posted_balance + x.clearing_amount)
                l.cycle_purchases = i64(l.cycle_purchases + x.clearing_amount)
                l.cycle_purchase_count = wrap(l.cycle_purchase_count + 1, 16, False)
                if x.state == 1:
                    l.confirmed_holds = i64(l.confirmed_holds - x.hold)
                    x.hold, x.state = 0, 2
                    x.flags = 2 if x.clearing_amount > x.request_amount else 0
                else:
                    x.flags = 1
                    if x.state == 0: x.state = 2
        s.dirty.clear()
        for a, l in enumerate(s.le):                             # payments
            l.posted_balance = i64(l.posted_balance - l.payments_window)
            l.cycle_payments = i64(l.cycle_payments + l.payments_window)
            l.payments_window = 0
        days = range(first // DAY, S // DAY)
        for d in days:
            for a in range(p.A): s.close_day(a, d, S, posted_now[a], s.au[a], s.le[a])
        for a, u in enumerate(s.au):
            u.open_to_buy = i64(u.credit_limit - s.le[a].posted_balance - s.le[a].confirmed_holds)
        w.last_settle_ns = S
        w.windows_settled = wrap(w.windows_settled + 1, 32, False)
        w.days_closed = wrap(w.days_closed + len(days), 32, False)
        s.clean = True
    def close_day(s, a, d, S, u_step, u, l):
        """One closed day for one account. Accounts share nothing inside the day loop, so the order among them is free."""
        p, R = s.p, s.p.R
        v = l.cycles_closed
        assert v <= p.C
        if R >= 4 and u.status == 1:                             # SETTLE-093 to 097: the day's addition
            ex = 0 if S == (d + 1) * DAY else u_step
            l.interest_sum = i64(l.interest_sum + max(0, (l.posted_balance if l.grace else l.cycle_purchases) - ex))
        if R >= 2 and v >= 1:
            z = s.st[a][v - 1]
            if z.due_day == d:
                if z.minimum_due > l.cycle_payments:             # STMT-045, SETTLE-069 to 071
                    l.past_due = 1
                    if R >= 3:
                        rep = any(s.st[a][j].late_fee for j in range(max(0, v - 6), v))
                        l.cycle_late_fee = min(p.REPEAT if rep else p.FIRST, z.minimum_due)
                        l.posted_balance = i64(l.posted_balance + l.cycle_late_fee)
                if R >= 4 and z.new_balance > l.cycle_payments:  # SETTLE-098 to 101
                    if not l.grace & 1:
                        l.interest_sum = i64(l.interest_sum
                            + (z.new_balance - l.cycle_payments) * (z.due_day + 1 - z.cut_day))
                    l.grace |= 2
        if u.status != 1 or dom(d) != u.cycle_day or v >= p.C: return
        t = s.st[a][v]                                           # cycle close
        q = l.interest_sum if l.grace else 0
        i = interest(q, u.rate)
        l.posted_balance = i64(l.posted_balance + i)
        t.previous_balance = s.st[a][v - 1].new_balance if v else 0
        t.purchases, t.purchase_count, t.new_balance = l.cycle_purchases, l.cycle_purchase_count, l.posted_balance
        t.closing_day, t.cut_day, t.cycle_index, t.status = d, S // DAY, v, 1
        t.due_day = due_day(t.cut_day, u.cycle_day)
        if R >= 2:
            t.payments, t.flags, t.late_fee = l.cycle_payments, l.past_due | (l.grace & 2), l.cycle_late_fee
            t.minimum_due = minimum(t.new_balance, t.late_fee, i)
            t.interest_sum = q
        l.interest_sum = 0
        l.grace = l.grace >> 1 & 1
        l.cycle_purchases = l.cycle_purchase_count = l.cycle_payments = l.past_due = l.cycle_late_fee = 0
        l.cycles_closed = v + 1
    # ---------------------------------------------------------------- views
    def table(s):
        p = s.p
        out = [pack(WORLD_F, s.world)] + [pack(AUTH_F, x) for x in s.au] + [pack(LEDGER_F, x) for x in s.le]
        out += [pack(STMT_F, x) for row in s.st for x in row]
        z = bytes(64)
        out += [pack(APPR_F, s.ap[(a, n)]) if (a, n) in s.ap else z for a in range(p.A) for n in range(p.N)]
        return b''.join(out)
    def text(s, a, c):
        """STMT-117 to 124: whole cents, whole cent-days, dates as year, month and day."""
        t, r = s.st[a][c], s.au[a].rate
        yr = date(t.closing_day).year
        same = [x for x in s.st[a][:c + 1] if date(x.closing_day).year == yr]
        return dict(apr='%d.%02d%%' % divmod(r, 100), balance_subject=t.interest_sum,
                    interest_period=interest(t.interest_sum, r), interest_ytd=sum(interest(x.interest_sum, r) for x in same),
                    fees_period=t.late_fee, fees_ytd=sum(x.late_fee for x in same),
                    pay_by=date(t.due_day).isoformat() if t.new_balance > 0 and r and not t.flags & 2 else None,
                    no_grace_notice=bool(t.new_balance > 0 and r and t.flags & 2))

# -------------------------------------------------------------------- invariants
def unpack(layout, b): return Rec((n, int.from_bytes(b[o:o + k], 'little', signed=bool(sg))) for n, o, k, sg in layout)
def check(tab, p):
    """V2, V3, V4, V13, V19, V20 and V24 to V29 of a table at R = 4, from its bytes and the parameters."""
    bad = set()
    slot = lambda k: tab[64 * k:64 * k + 64]
    w = unpack(WORLD_F, slot(0))
    if any(slot(0)[32:]): bad.add('V13')
    now = p.START_DAY + w.days_closed
    for a in range(p.A):
        u, l = unpack(AUTH_F, slot(p.auth(a))), unpack(LEDGER_F, slot(p.ledger(a)))
        sts = [unpack(STMT_F, slot(p.statement(a, c))) for c in range(p.C)]
        aps = [slot(p.approval(a, n)) for n in range(p.N)]
        lb = slot(p.ledger(a))
        if any(slot(p.auth(a))[32:]) or any(lb[28:32]) or any(lb[60:]): bad.add('V13')
        if any(x[1] or any(x[24:48]) or x[51] for x in aps): bad.add('V13')
        m = min(l.cycles_closed, p.C)
        cut = sts[:m]
        ii = [interest(x.interest_sum, u.rate) for x in cut]
        if l.posted_balance != sum(int.from_bytes(x[56:60], 'little') for x in aps) - sum(x.payments for x in cut) \
           + sum(x.late_fee for x in cut) + sum(ii) - l.cycle_payments + l.cycle_late_fee: bad.add('V2')
        if l.cycles_closed > p.C: bad.add('V3')
        for c, x in enumerate(cut):
            prev = cut[c - 1].new_balance if c else 0
            if x.status != 1 or x.cycle_index != c or x.previous_balance != prev or \
               x.new_balance != prev + x.purchases - x.payments + x.late_fee + ii[c]: bad.add('V3')
            if x.minimum_due != minimum(x.new_balance, x.late_fee, ii[c]): bad.add('V19')
        L = cut[-1].new_balance if m else 0
        if l.posted_balance != L + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee: bad.add('V4')
        def marks(name, pays_due, b, bit):
            """b: value of the mark in the ledger; bit: its place in STATEMENT.flags; pays_due: minimum_due or new_balance."""
            if m == 0 and b: bad.add(name)
            if m and cut[0].flags >> bit & 1: bad.add(name)
            for z, y in zip(cut, cut[1:]):
                f, over = y.flags >> bit & 1, z.due_day < y.closing_day
                if f and not (over and z[pays_due] > 0): bad.add(name)
                if not f and over and y.payments < z[pays_due]: bad.add(name)
            if m:
                z = cut[-1]; over = z.due_day < now; miss = l.cycle_payments < z[pays_due]
                if b and not (over and z[pays_due] > 0): bad.add(name)
                if not b and over and miss: bad.add(name)
                if w.last_settle_ns == (z.due_day + 1) * DAY and bool(b) != miss: bad.add(name)
        if l.past_due > 1: bad.add('V20')
        marks('V20', 'minimum_due', l.past_due, 0)
        def fee(k):                                              # fee expected for a miss of statement k - 1
            rep = any(cut[j].late_fee for j in range(max(0, k - 6), k))
            return min(cut[k - 1].minimum_due, p.REPEAT if rep else p.FIRST)
        for c, x in enumerate(cut):
            if x.late_fee != (fee(c) if c and x.flags & 1 else 0): bad.add('V24')
        if l.cycle_late_fee != (fee(m) if m and l.past_due == 1 else 0): bad.add('V25')
        if l.interest_sum < 0: bad.add('V26')
        for c, x in enumerate(cut):
            if x.interest_sum < 0 or x.interest_sum and not (x.flags & 2 or c and cut[c - 1].flags & 2): bad.add('V26')
            if x.flags & 0xFC: bad.add('V27')
            if x.flags & 1 and not x.flags & 2: bad.add('V28')
        if l.grace & 0xFC or (l.grace and not m) or (m and (l.grace & 1) != cut[-1].flags >> 1 & 1): bad.add('V27')
        marks('V27', 'new_balance', l.grace >> 1 & 1, 1)
        if l.past_due == 1 and not l.grace & 2: bad.add('V28')
        if u.rate > 10000 or (u.rate and not u.status): bad.add('V29')
    return bad

def check_v30(tab, p, payments):
    """INV-048 for a well-formed stream: [(account, cycle, interest_sum, expected)] where it does not hold.
    payments: (ledger slot, payment number, amount, timestamp) of every accepted PAYMENT before the barrier, in order."""
    bad = []
    slot = lambda k: tab[64 * k:64 * k + 64]
    for a in range(p.A):
        m = min(unpack(LEDGER_F, slot(p.ledger(a))).cycles_closed, p.C)
        cut = [unpack(STMT_F, slot(p.statement(a, c))) for c in range(m)]
        ap = [unpack(APPR_F, slot(p.approval(a, n))) for n in range(p.N)]
        buys = [(p.START_DAY - 1 + x.clearing_s // 86400, x.posted) for x in ap if x.posted]
        pays, nxt = [], 0
        for sl, num, amt, ts in payments:
            if sl == p.ledger(a) and num >= nxt: nxt = num + 1; pays.append((ts // DAY, amt))
        for z, y in zip(cut, cut[1:]):
            first = z.closing_day + 1
            B = lambda d: sum(x for e, x in buys if first <= e <= d)
            K = lambda d: sum(x for e, x in pays if first <= e <= d)
            G = lambda d: max(0, z.new_balance + B(d) - K(d) + (y.late_fee if d > z.due_day else 0))
            if z.flags & 2: want = sum(G(d) for d in range(first, y.closing_day + 1))
            elif y.flags & 2:
                want = (z.due_day + 1 - z.cut_day) * (z.new_balance - K(z.due_day)) \
                    + sum(B(d) for d in range(first, z.due_day + 1)) \
                    + sum(G(d) for d in range(z.due_day + 1, y.closing_day + 1))
            else: want = 0
            if want != y.interest_sum: bad.append((a, y.cycle_index, y.interest_sum, want))
    return bad

def report(tab, p, payments=None, well_formed=False, earlier=None):
    """(violated, skipped): V26 to V31 as INV-049 to INV-054 have a checker name them, with the older ones of check()."""
    bad, skipped = check(tab, p), set()
    if payments is None or not well_formed: skipped.add('V30')
    elif check_v30(tab, p, payments): bad.add('V30')
    if earlier is None: skipped.add('V31')
    else:
        for a in range(p.A):
            o, n = (unpack(LEDGER_F, t[64 * p.ledger(a):64 * p.ledger(a) + 64]) for t in (earlier, tab))
            if o.cycles_closed == n.cycles_closed and o.grace & 2 and not n.grace & 2: bad.add('V31')
    return bad, skipped

# -------------------------------------------------------------------- building records
class Stream:
    """Helpers that encode records and push them."""
    def __init__(s, p):
        s.p, s.m, s.seq = p, Model(p), 0
    def raw(s, ts, flag, layout=0, domain=0, cat=0, val=0, payload=b'', seq=None):
        s.seq += 1
        b = struct.pack('<QQIHBBqQIBBH16s', s.seq if seq is None else seq, ts, domain, cat, flag, layout, val, 0, 0, 1, 0, 0, b'')
        b += payload.ljust(64, b'\0')
        return b[:40] + crc(b).to_bytes(4, 'little') + b[44:]
    def send(s, *a, **k): return s.m.push(s.raw(*a, **k))
    def tick(s, ts): return s.send(ts, 0xFC)
    def open(s, a, limit, cyc, rate, ts=None, tail=b'', b65=0):
        return s.send(s.p.OPEN if ts is None else ts, 1, 0xA0, 1 + a, 1, limit, bytes([cyc, b65]) + rate.to_bytes(2, 'little') + tail)
    def leg(s, cat, a, n, amt, ts):
        aps = s.p.approval(a, n)
        return s.send(ts, 1, 0xA0, 1 + a if cat == 2 else aps, cat, amt, struct.pack('<IIIHH', 1 + a, aps, 77, 5411, 1 + a % s.p.I))
    def buy(s, a, n, amt, ts):
        s.leg(2, a, n, amt, ts); s.leg(3, a, n, amt, ts); return s.leg(4, a, n, amt, ts)
    def pay(s, a, num, amt, ts):
        return s.send(ts, 1, 0xA0, s.p.ledger(a), 5, amt, struct.pack('<IH', 1 + a, num))

def run(p, opens, events, ticks=None, hook=None):
    """events: (ts, 'buy'|'clear'|'pay', a, n, amount). ticks: list of times; default hourly over the range.
    A record stands before a TICK when its timestamp is below the TICK's; one on the TICK's own stamp stands after it."""
    s = Stream(p)
    for o in opens: s.open(*o)
    ticks = range(p.START, p.END + 1, DAY // 24) if ticks is None else ticks
    ev, k = sorted(events, key=lambda e: e[0]), 0
    for t in ticks:
        while k < len(ev) and ev[k][0] < t:
            ts, kind, a, n, amt = ev[k]; k += 1
            if kind == 'buy': s.buy(a, n, amt, ts)
            elif kind == 'clear': s.leg(4, a, n, amt, ts)
            else: s.pay(a, n, amt, ts)
        s.tick(t)
        if hook: hook(s.m, t)
    return s.m
