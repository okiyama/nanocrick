"""Model A of the card year's rules, versions 1 to 4, written from rules-specs.md and
disputes-specs.md. Standard library, integers only. One Model takes records (128 bytes each)
through push(rec) and holds the table; image() gives the slots as bytes.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import struct, zlib, datetime

DAY = 86_400_000_000_000
MAX = 99_999_999
EPOCH = datetime.date(1970, 1, 1).toordinal()

def date(d): return datetime.date.fromordinal(d + EPOCH)
def dom(d): return date(d).day
def eday(y, m, d): return datetime.date(y, m, d).toordinal() - EPOCH

class Refused(Exception): pass

class Params:
    def __init__(s, A=2, START_DAY=21184, DAYS=31, N=4, I=4, R=4, RUN_TAG=1,
                 LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, D=8):
        s.__dict__.update({k: v for k, v in locals().items() if k != 's'})
        def need(c, why):
            if not c: raise Refused(why)
        need(A >= 1, 'A'); need(1 <= START_DAY <= 60000, 'START_DAY'); need(1 <= DAYS <= 3660, 'DAYS')
        need(1 <= N <= 65535, 'N'); need(1 <= I <= 65535, 'I'); need(RUN_TAG != 0, 'RUN_TAG')
        need(R in (1, 2, 3, 4), 'R')
        if R >= 3:
            need(0 <= LATE_FEE_FIRST <= 65535, 'FIRST'); need(0 <= LATE_FEE_REPEAT <= 65535, 'REPEAT')
        if R >= 4: need(0 <= D <= 65535, 'D')
        else: s.D = 0                                                          # DISP-007
        a, b = date(START_DAY), date(START_DAY + DAYS - 1)
        s.C = (b.year - a.year) * 12 + b.month - a.month + 1
        s.slot_count = 1 + A * (2 + s.C + N + s.D)
        need(s.slot_count <= 2**32 - 1, 'slot count')
        s.START_NS = START_DAY * DAY; s.END_NS = (START_DAY + DAYS) * DAY; s.OPEN_NS = s.START_NS - DAY
        s.S0 = 1 + 2 * A; s.P0 = s.S0 + A * s.C; s.D0 = s.P0 + A * N
    def auth(s, a): return 1 + a
    def ledger(s, a): return 1 + s.A + a
    def statement(s, a, c): return s.S0 + a * s.C + c
    def approval(s, a, n): return s.P0 + a * s.N + n
    def dispute(s, a, k): return s.D0 + a * s.D + k

# (name, format, offset)
def _l(t): return [(n, f, int(o)) for n, f, o in (x.split(':') for x in t.split())]
LAY = {
 'WORLD': _l('run_tag:Q:0 last_settle_ns:Q:8 windows_settled:I:16 days_closed:I:20 ticks_ignored:I:24 recon_breaks:I:28'),
 'AUTH': _l('status:B:0 cycle_day:B:1 window_base:H:2 window_next:H:4 open_to_buy:q:8 decision_log:Q:16 credit_limit:I:24 holds_window:I:28'),
 'LEDGER': _l('posted_balance:q:0 confirmed_holds:q:8 cycle_purchases:q:16 cycles_closed:H:24 cycle_purchase_count:H:26 payments_window:6:32 payment_next:H:38 cycle_payments:q:48 past_due:B:56 cycle_late_fee:H:58'),
 'STATEMENT': _l('previous_balance:q:0 purchases:q:8 new_balance:q:16 closing_day:I:24 cut_day:I:28 due_day:I:32 purchase_count:H:36 cycle_index:H:38 status:B:40 flags:B:41 late_fee:H:42 minimum_due:I:44 payments:q:48'),
 'APPROVAL': _l('legs:B:0 mcc:H:2 request_amount:I:4 request_s:I:8 merchant:I:12 clearing_amount:I:16 clearing_s:I:20 state:B:48 response:B:49 flags:B:50 posted_cycle:B:51 hold:I:52 posted:I:56 settled_s:I:60'),
 'DISPUTE': _l('legs:B:0 reason:B:1 verdict:B:2 approval_slot:I:4 claim_amount:I:8 claim_s:I:12 verdict_amount:I:16 verdict_s:I:20 fee_credited:I:24 state:B:48 closed_cycle:B:49 opened_day:I:52 resolve_by:I:56 credited:I:60'),
}

class Slot:
    def __init__(s, kind):
        s.__dict__['kind'] = kind
        for n, _, _ in LAY[kind]: s.__dict__[n] = 0
    def __setattr__(s, k, v):
        assert k in s.__dict__, k
        s.__dict__[k] = v
    def pack(s):
        b = bytearray(64)
        for n, f, o in LAY[s.kind]:
            v = getattr(s, n)
            if f == '6': b[o:o+6] = v.to_bytes(6, 'little')
            else: struct.pack_into('<' + f, b, o, v)     # raises when a value does not fit: nothing wraps silently
        return bytes(b)
    def show(s): return {n: getattr(s, n) for n, _, _ in LAY[s.kind]}

def crc(rec): return zlib.crc32(rec[:40] + b'\0\0\0\0' + rec[44:])

def M(b, f):
    return 0 if b <= 0 else min(b, MAX, max(2500, b // 100 + f))

def due_day(cut, cycle_day):
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    u = cut + 21
    while dom(u) != e: u += 1
    return u

def resolve_by(r, cycle_day):                                                   # DISP-038
    e = r
    while dom(e) != cycle_day: e += 1
    t = date(e); m = t.year * 12 + t.month - 1 + 2
    return min(r + 90, eday(m // 12, m % 12 + 1, cycle_day))

class Model:
    def __init__(s, p):
        s.p = p; s.world = Slot('WORLD')
        s.slots = {}                       # slot id -> Slot, made when first needed; absent = zero
        s.egress = []; s.dlq = []; s.last_ckpt = 0; s.ended = False; s.clean = True
    def g(s, kind, i):
        x = s.slots.get(i)
        if x is None: x = s.slots[i] = Slot(kind)
        return x
    def auth(s, a): return s.g('AUTH', s.p.auth(a))
    def led(s, a): return s.g('LEDGER', s.p.ledger(a))
    def st(s, a, c): assert 0 <= c < s.p.C; return s.g('STATEMENT', s.p.statement(a, c))
    def ap(s, a, n): return s.g('APPROVAL', s.p.approval(a, n))
    def disp(s, a, k): return s.g('DISPUTE', s.p.dispute(a, k))
    def disputes(s, a): return [s.disp(a, k) for k in range(s.p.D)]
    def image(s):
        z = bytes(64)
        return s.world.pack() + b''.join(s.slots[i].pack() if i in s.slots else z for i in range(1, s.p.slot_count))

    # ---- records
    def push(s, rec):
        """'end' | 'control' | 'emit' | 'ok' | ('dlq', reason)"""
        assert len(rec) == 128
        if s.ended: return 'end'
        why = s.host(rec)
        if why: return s.dead(rec, why, 0xFF)
        f = rec[22]
        if f == 0xFE: s.ended = True; return 'control'
        if f == 0xFF: s.last_ckpt = struct.unpack_from('<Q', rec)[0]; return 'control'
        if f == 0xFC: s.tick(struct.unpack_from('<Q', rec, 8)[0]); return 'control'
        if not s.app(rec): return s.dead(rec, 11, 0)
        s.clean = False
        return s.data(rec)
    def dead(s, rec, why, op):
        s.dlq.append(rec[:45] + bytes([op]) + struct.pack('<H', why) + rec[48:]); return ('dlq', why)
    def host(s, r):
        if r[44] & 1 and struct.unpack_from('<I', r, 40)[0] != crc(r): return 4
        f = r[22]
        if f == 2: return 3
        if f == 0xEE: return 1
        if f not in (1, 0xFC, 0xFE, 0xFF): return 2
        if r[44] & 0xFE or any(r[45:48]) or any(r[48:64]): return 5
        if f != 1:
            if any(r[16:22]) or r[23] or any(r[24:40]) or any(r[64:]): return 10
            if f == 0xFF and struct.unpack_from('<Q', r)[0] <= s.last_ckpt: return 9
            return 0
        if r[23] in (1, 2, 3, 4, 5): return 7
        if r[23] != 0xA0: return 6
        if struct.unpack_from('<I', r, 16)[0] >= s.p.slot_count: return 8
        return 0
    def app(s, r):
        p = s.p
        _, ts, dm, cat = struct.unpack_from('<QQIH', r); pv, sv = struct.unpack_from('<qQ', r, 24)
        if not r[44] & 1 or not p.OPEN_NS <= ts < p.END_NS or not 1 <= pv <= MAX or sv: return False
        acct, aps = struct.unpack_from('<II', r, 64)
        is_auth = lambda x: 1 <= x <= p.A
        is_ap = lambda x: p.P0 <= x < p.D0
        if cat == 1: return is_auth(dm) and 1 <= r[64] <= 28 and not any(r[65:])
        if cat in (2, 3, 4):
            return (is_auth(acct) and is_ap(aps) and (aps - p.P0) // p.N == acct - 1
                    and dm == (acct if cat == 2 else aps) and not any(r[80:]))
        if cat == 5 and p.R >= 2:
            return p.A < dm <= 2 * p.A and acct + p.A == dm and struct.unpack_from('<H', r, 68)[0] != 65535 and not any(r[70:])
        if cat in (6, 7) and p.R >= 4:
            if not p.D0 <= dm < p.slot_count: return False                       # DISP-014
            a = (dm - p.D0) // p.D
            if acct != p.auth(a): return False                                  # DISP-015
            if any(r[73:]): return False                                        # DISP-019
            if cat == 6: return is_ap(aps) and (aps - p.P0) // p.N == a and r[72] in (1, 3)
            return not any(r[68:72]) and r[72] in (1, 2)
        return False
    def data(s, r):
        p = s.p
        _, ts, dm, cat = struct.unpack_from('<QQIH', r); x = struct.unpack_from('<q', r, 24)[0]
        sec = (ts - p.OPEN_NS) // 1_000_000_000
        acct, aps, merchant, mcc, issuer = struct.unpack_from('<IIIHH', r, 64)
        if cat == 1:
            u = s.auth(dm - 1)
            if u.status == 0:
                u.status = 1; u.cycle_day = r[64]; u.credit_limit = x; u.open_to_buy += x
        elif cat == 2:
            a = acct - 1; u = s.auth(a); n = (aps - p.P0) % p.N; i = n - u.window_base
            if i < 0: return 'ok'
            if i >= 16: u.window_next = max(u.window_next, n + 1); return 'ok'
            if u.decision_log >> 4 * i & 15: return 'ok'
            code = (4 if issuer != 1 + a % p.I else 3 if not u.status
                    else 2 if x > u.open_to_buy - u.holds_window else 1)
            u.decision_log |= code << 4 * i; u.window_next = max(u.window_next, n + 1)
            if code == 1:
                u.holds_window += x
                e = bytearray(r); e[22] = 2; e[40:44] = struct.pack('<I', crc(bytes(e))); s.egress.append(bytes(e))
                return 'emit'
        elif cat == 3:
            v = s.g('APPROVAL', dm)
            if not v.legs & 1:
                v.legs |= 1; v.mcc = mcc; v.request_amount = x; v.request_s = sec; v.merchant = merchant
        elif cat == 4:
            v = s.g('APPROVAL', dm)
            if not v.legs & 2: v.legs |= 2; v.clearing_amount = x; v.clearing_s = sec
        elif cat == 5:
            l = s.g('LEDGER', dm); num = aps & 0xFFFF
            if num >= l.payment_next: l.payments_window += x; l.payment_next = num + 1
        elif cat == 6:                                                          # DISP-026, 027
            q = s.g('DISPUTE', dm)
            if not q.legs & 1:
                q.legs |= 1; q.reason = r[72]; q.approval_slot = aps; q.claim_amount = x; q.claim_s = sec
        elif cat == 7:                                                          # DISP-028, 029
            q = s.g('DISPUTE', dm)
            if not q.legs & 2: q.legs |= 2; q.verdict = r[72]; q.verdict_amount = x; q.verdict_s = sec
        return 'ok'

    # ---- the settlement step
    def tick(s, S):
        p, w = s.p, s.world
        w.run_tag = p.RUN_TAG
        if not (p.START_NS <= S <= p.END_NS and S > w.last_settle_ns):
            w.ticks_ignored = (w.ticks_ignored + 1) % 2**32; return
        prev = w.last_settle_ns or p.START_NS
        first, last, stop = prev // DAY, (S - 1) // DAY, S // DAY
        for a in range(p.A): s.account_step(a, S, first, last, stop)
        w.last_settle_ns = S; w.windows_settled += 1; w.days_closed += stop - first
        s.clean = True
    def account_step(s, a, S, first, last, stop):
        p = s.p; u, l = s.auth(a), s.led(a)
        assert l.cycles_closed <= p.C
        # window close
        logged = 0
        for i in range(16):
            n = u.window_base + i
            if n < p.N and u.decision_log >> 4 * i & 15 == 1 and s.ap(a, n).legs & 1: logged += s.ap(a, n).request_amount
        if logged != u.holds_window: s.world.recon_breaks += 1
        for n in range(u.window_base, u.window_next):
            i = n - u.window_base
            s.ap(a, n).response = (u.decision_log >> 4 * i & 15 or 15) if i < 16 else 15
        u.decision_log = u.holds_window = 0; u.window_base = u.window_next
        # approvals
        now_s = (S - p.OPEN_NS) // 1_000_000_000
        for n in range(p.N):
            i = p.approval(a, n)
            if i not in s.slots: continue
            v = s.slots[i]
            if v.state == 0 and v.legs & 1 and v.response:
                v.settled_s = now_s
                if v.response == 1: v.state = 1; v.hold = v.request_amount; l.confirmed_holds += v.hold
                else: v.state = 3
            if v.legs & 2 and v.posted == 0:
                v.settled_s = now_s; v.posted = v.clearing_amount
                if p.R >= 4: v.posted_cycle = l.cycles_closed                   # DISP-024
                l.posted_balance += v.posted; l.cycle_purchases += v.posted; l.cycle_purchase_count += 1
                if v.state == 1:
                    l.confirmed_holds -= v.hold; v.hold = 0; v.state = 2
                    v.flags = 2 if v.clearing_amount > v.request_amount else 0
                else:
                    v.flags = 1
                    if v.state == 0: v.state = 2
        if p.R >= 2:
            l.posted_balance -= l.payments_window; l.cycle_payments += l.payments_window; l.payments_window = 0
        if p.R >= 4:
            s.top_up(a)                                                         # DISP-083
            for k in range(p.D): s.take_in(a, k, first)                          # DISP-031
            for k in range(p.D):                                                # DISP-041
                q = s.disp(a, k)
                if q.state == 1 and q.legs & 2 and q.resolve_by >= last: s.end_verdict(a, q)
        for d in range(first, stop):
            v = l.cycles_closed
            if p.R >= 2 and 1 <= v <= p.C and s.st(a, v - 1).due_day == d: s.due_test(a, v)
            if p.R >= 4:
                for q in s.disputes(a):                                         # DISP-045, 046
                    if q.state == 1 and q.resolve_by == d: s.end(a, q, 5, s.amount(q))
            if u.status and u.cycle_day == dom(d) and l.cycles_closed < p.C: s.close(a, d, stop)
        u.open_to_buy = u.credit_limit - l.posted_balance - l.confirmed_holds
    def due_test(s, a, v):
        p, l = s.p, s.led(a); z = s.st(a, v - 1)
        need = s.req(a, v - 1) if p.R >= 4 else z.minimum_due
        if l.cycle_payments < need:
            l.past_due = 1
            if p.R >= 3:
                l.cycle_late_fee = min(need, s.fee_amount(a, v)); l.posted_balance += l.cycle_late_fee
    def fee_amount(s, a, v):
        if s.p.R >= 4: return s.amt(a, v - 1, v)                                # DISP-058
        again = any(s.st(a, j).late_fee for j in range(max(0, v - 6), v))
        return s.p.LATE_FEE_REPEAT if again else s.p.LATE_FEE_FIRST
    def close(s, a, d, cut):
        p, u, l = s.p, s.auth(a), s.led(a); c = l.cycles_closed; z = s.st(a, c)
        z.previous_balance = s.st(a, c - 1).new_balance if c else 0
        z.purchases = l.cycle_purchases; z.purchase_count = l.cycle_purchase_count
        z.new_balance = l.posted_balance; z.closing_day = d; z.cut_day = cut
        z.due_day = due_day(cut, u.cycle_day); z.cycle_index = c; z.status = 1
        if p.R >= 2: z.payments = l.cycle_payments; z.flags = l.past_due
        if p.R >= 3: z.late_fee = l.cycle_late_fee
        if p.R >= 2: z.minimum_due = M(z.new_balance, s.K(a, c - 1, c) if p.R >= 4 and c else z.late_fee)   # DISP-059
        if p.R >= 4 and any(q.state == 1 for q in s.disputes(a)): z.flags |= 2    # DISP-060
        l.cycle_purchases = l.cycle_purchase_count = l.cycle_payments = l.past_due = l.cycle_late_fee = 0
        l.cycles_closed = c + 1

    # ---- disputes
    def item(s, q): return s.g('APPROVAL', q.approval_slot)
    def opened(s, a): return [q for q in s.disputes(a) if 1 <= q.state <= 5]
    def amount(s, q): return min(q.claim_amount, s.item(q).posted)
    def take_in(s, a, k, first):
        q = s.disp(a, k)
        if not q.legs & 1 or q.state: return
        u, v, it = s.auth(a), s.led(a).cycles_closed, s.item(q)
        if u.status == 0: q.state = 6
        elif it.posted == 0: q.state = 7
        elif any(o.approval_slot == q.approval_slot for o in s.opened(a)): q.state = 8
        elif q.reason == 3 and it.posted_cycle < v and first > s.st(a, it.posted_cycle).cut_day + 60: q.state = 9
        else: q.state = 1; q.opened_day = first; q.resolve_by = resolve_by(first, u.cycle_day)
    def end_verdict(s, a, q):
        x = s.amount(q)
        if q.verdict == 2: s.end(a, q, 4, 0)
        elif q.verdict_amount >= x: s.end(a, q, 2, x)
        else: s.end(a, q, 3, q.verdict_amount)
    def end(s, a, q, state, credited):
        l = s.led(a); q.state = state; q.credited = credited; q.closed_cycle = l.cycles_closed
        if credited:
            q.fee_credited = s.fees_due_back(a, l.cycles_closed) - sum(o.fee_credited for o in s.disputes(a) if o is not q)
            assert q.fee_credited >= 0, 'negative fee credit'
            l.posted_balance -= q.credited + q.fee_credited
    def counts(s, a, q, c):                                                      # DISP-051
        return (1 <= q.state <= 5 and s.item(q).posted_cycle <= c and q.opened_day <= s.st(a, c).due_day
                and (q.state == 1 or q.closed_cycle > c))
    def touches(s, a, q, i):                                                     # DISP-052
        return 1 <= q.state <= 5 and s.item(q).posted_cycle <= i and q.opened_day > s.st(a, i).due_day
    def top_up(s, a):                                                            # DISP-083
        l = s.led(a); v = l.cycles_closed
        now = [q for q in s.disputes(a) if q.credited and q.closed_cycle == v]
        if not now: return
        more = s.fees_due_back(a, v) - sum(q.fee_credited for q in s.disputes(a))
        assert more >= 0, 'fee credit falls'
        if more: now[0].fee_credited += more; l.posted_balance -= more
    # The kept fee and what it rests on: K, L, Q and amt of the lines, by recursion on the statement number.
    def X(s, a, i): return sum(s.amount(q) for q in s.disputes(a) if s.counts(a, q, i))   # DISP-053
    def Y(s, a, i, t):                                                           # DISP-062
        return sum(q.credited for q in s.disputes(a) if q.state in (2, 3, 5) and q.closed_cycle <= t and s.touches(a, q, i))
    def K(s, a, i, t, memo=None):                                                # DISP-063
        memo = {} if memo is None else memo
        if (i, t) not in memo:
            F, P = s.FP(a, i)
            if F:
                q = s.Q(a, i, t, memo)
                F = 0 if q < s.Q(a, i, i, memo) and P >= q else min(F, s.amt(a, i, t, memo), q)
            memo[i, t] = F
        return memo[i, t]
    def L(s, a, i, j, t, memo):                                                  # DISP-054
        C = [q for q in s.disputes(a) if s.counts(a, q, i)]
        if any(s.touches(a, q, j) for q in C): return 0
        k = s.K(a, j, t, memo)
        return min(k, s.p.LATE_FEE_FIRST) if any(s.touches(a, q, h) for q in C for h in range(j)) else k
    def Q(s, a, i, t, memo=None):                                                # DISP-055
        memo = {} if memo is None else memo
        gone = sum(s.K(a, j, i, memo) - s.L(a, i, j, t, memo) for j in range(i))
        return M(s.st(a, i).new_balance - s.X(a, i) - s.Y(a, i, t) - gone, s.L(a, i, i - 1, t, memo) if i else 0)
    def req(s, a, c): return s.Q(a, c, c)                                        # DISP-056
    def amt(s, a, i, t, memo=None):                                              # DISP-082
        memo = {} if memo is None else memo
        return s.p.LATE_FEE_REPEAT if any(s.K(a, j, t, memo) for j in range(max(0, i - 6), i)) else s.p.LATE_FEE_FIRST
    def fees_due_back(s, a, t):
        memo = {}
        return sum(s.FP(a, i)[0] - s.K(a, i, t, memo) for i in range(min(t, s.led(a).cycles_closed)))
    def FP(s, a, i):                                                             # DISP-061
        l = s.led(a)
        if i + 1 < l.cycles_closed: z = s.st(a, i + 1); return z.late_fee, z.payments
        return l.cycle_late_fee, l.cycle_payments
    def credits_shown(s, a, c):                                                  # DISP-066
        return [(q.credited, q.fee_credited) for q in s.disputes(a) if q.state in (2, 3, 5) and q.closed_cycle == c]

    # ---- the invariants DV1 to DV10, DV12, DV13 and the version 3 lines that read req()
    def check(s):
        p, bad = s.p, []
        if p.R < 4: return bad
        today = p.START_DAY + s.world.days_closed
        for a in range(p.A):
            def no(n, ok, *w):
                if not ok: bad.append((n, a) + w)
            u, l = s.auth(a), s.led(a); m = min(l.cycles_closed, p.C); Z = [s.st(a, c) for c in range(m)]
            Q = s.disputes(a); O = s.opened(a); aps = [s.ap(a, n) for n in range(p.N)]
            cr = lambda f: sum(q.credited + q.fee_credited for q in Q if f(q))
            no('DV1', l.posted_balance == sum(v.posted for v in aps) - sum(z.payments for z in Z) - l.cycle_payments
               + sum(z.late_fee for z in Z) + l.cycle_late_fee - cr(lambda q: 1))
            for c, z in enumerate(Z):
                no('DV2', z.new_balance == z.previous_balance + z.purchases - z.payments + z.late_fee
                   - cr(lambda q: 2 <= q.state <= 5 and q.closed_cycle == c), c)
                no('DV9', bool(z.flags & 2) == any(q.opened_day < z.cut_day and (q.state == 1 or q.closed_cycle > c) for q in O), c)
                no('DV10', z.purchases == sum(v.posted for v in aps if v.posted and v.posted_cycle == c), c)
                no('INV-030', z.minimum_due == M(z.new_balance, s.K(a, c - 1, c) if c else 0), c)
                want = {min(s.req(a, c - 1), s.amt(a, c - 1, t)) for t in (c - 1, c)} if c and z.flags & 1 else {0}
                no('INV-036', z.late_fee in want, c)
                if c:
                    y = Z[c - 1]; due = y.due_day < z.closing_day
                    no('INV-031a', not z.flags & 1 or due and s.req(a, c - 1) > 0, c)
                    no('INV-031b', not (due and z.payments < s.req(a, c - 1)) or z.flags & 1, c)
            L = Z[-1].new_balance if m else 0
            no('DV3', l.posted_balance == L + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee
               - cr(lambda q: 2 <= q.state <= 5 and q.closed_cycle == m))
            no('INV-037', l.cycle_late_fee in ({min(s.req(a, m - 1), s.amt(a, m - 1, t)) for t in (m - 1, m)} if m and l.past_due else {0}))
            if m:
                due = Z[-1].due_day < today; rq = s.req(a, m - 1)
                no('INV-031c', not l.past_due or due and rq > 0)
                no('INV-031d', not (due and l.cycle_payments < rq) or l.past_due)
            for k, q in enumerate(Q):
                no('DV4', q.state != 1 or q.resolve_by >= today, k)
                no('DV12', not s.clean or not (q.legs & 1 and q.state == 0), k)
                x = s.amount(q) if q in O else 0
                no('DV7', q.state <= 9 and q.legs <= 3 and (q.state not in range(1, 6) or q.reason in (1, 3)) and (q.state != 2 or q.verdict_amount >= x)
                   and (1 <= q.state <= 5 or not (q.closed_cycle or q.opened_day or q.resolve_by)) and (q.state != 1 or not q.closed_cycle), k)
                no('DV7', q.credited == {2: x, 5: x, 3: q.verdict_amount}.get(q.state, 0)
                   and (q.state != 3 or q.credited < x) and (q.state == 0 or q.legs & 1)
                   and (q.state not in (2, 3, 4) or q.legs & 2 and q.verdict == (2 if q.state == 4 else 1)), k)
                no('DV8', q.credited or not q.fee_credited, k)
                if q in O:
                    it = s.item(q)
                    no('DV5', q.resolve_by == resolve_by(q.opened_day, u.cycle_day) and p.START_DAY <= q.opened_day <= today
                       and it.posted and not (q.reason == 3 and it.posted_cycle < m
                       and q.opened_day > s.st(a, it.posted_cycle).cut_day + 60), k)
            for t in range(m + 1): no('DV8', sum(q.fee_credited for q in Q if q.closed_cycle <= t) == s.fees_due_back(a, t), t)
            no('DV6', len({q.approval_slot for q in O}) == len(O))
            no('DV10', all(v.posted_cycle <= m if v.posted else v.posted_cycle == 0 for v in aps))
            no('OTB', not s.clean or u.open_to_buy == u.credit_limit - l.posted_balance - l.confirmed_holds)
        return bad

# ---- building records
class Stream:
    """Encodes records; every method gives the 128 bytes of one record."""
    def __init__(s, p): s.p = p; s.seq = 0; s.epoch = 0; s.pay = {}
    def raw(s, ts, status, dm=0, cat=0, pv=0, payload=b'', layout=0xA0, sv=0, seq=None):
        if seq is None: s.seq += 1; seq = s.seq
        r = struct.pack('<QQIHBBqQIBBH', seq, ts, dm, cat, status, layout, pv, sv, 0, 1, 0, 0) + bytes(16) + payload.ljust(64, b'\0')
        return r[:40] + struct.pack('<I', crc(r)) + r[44:]
    def tick(s, ts): return s.raw(ts, 0xFC, layout=0)
    def ckpt(s, ts): s.epoch += 1; return s.raw(ts, 0xFF, layout=0, seq=s.epoch)
    def open(s, ts, a, limit, cd): return s.raw(ts, 1, s.p.auth(a), 1, limit, bytes([cd]))
    def leg(s, cat, ts, a, n, x, issuer=None):
        aps = s.p.approval(a, n)
        return s.raw(ts, 1, s.p.auth(a) if cat == 2 else aps, cat, x,
                     struct.pack('<IIIHH', 1 + a, aps, 77, 5411, issuer or 1 + a % s.p.I))
    def payment(s, ts, a, x, num=None):
        if num is None: num = s.pay.get(a, 0)
        s.pay[a] = num + 1
        return s.raw(ts, 1, s.p.ledger(a), 5, x, struct.pack('<IH', 1 + a, num))
    def claim(s, ts, a, k, n, x, reason=1):
        return s.raw(ts, 1, s.p.dispute(a, k), 6, x, struct.pack('<IIB', 1 + a, s.p.approval(a, n), reason))
    def verdict(s, ts, a, k, verdict, x):
        return s.raw(ts, 1, s.p.dispute(a, k), 7, x, struct.pack('<IIB', 1 + a, 0, verdict))
