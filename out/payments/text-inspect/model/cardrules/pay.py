"""Rules version 15 (payments completed), written from payments-design.md and payments-specs.md alone, on the inspector's model of version 8.
Works on real 128-byte records and 64-byte slots. `wrong`: names of misreadings the inspector plants (see plants_v15.py)."""
import struct
from dataclasses import dataclass
from .records import DAY_NS, TICK, EOS, CHECKPOINT, crc, pack
from . import model as base
from .model import Model, Params, Slot, LAYOUT, MAX_AMOUNT, interest, minimum_due, Refused, dom, year
LAYOUT['PAYMENT'] = dict(legs=(0, 'B'), returns_refused=(2, 'H'), amount=(4, 'I'), refused_count=(8, 'I'), refused_sum=(16, 'Q'), paid_ns=(24, 'Q'), held=(32, 'I'),
                         interest_added=(40, 'q'), state=(48, 'B'), marks=(49, 'B'), credited_cycle=(50, 'H'), credited_day=(52, 'H'), returned_cycle=(54, 'H'), returned_day=(56, 'H'), fee_charged=(58, 'H'))
LAYOUT['HISTORY'] = {}
CLOSED = -2 ** 63

@dataclass
class Params15(Params):
    PLACES: int = None
    def __post_init__(s):
        super().__post_init__()
        if s.PLACES is None: s.PLACES = 2 * s.C + 51
    @property
    def Y(s): return 1 + s.A * (2 + s._C + s.N)
    def place(s, a, m): return s.Y + a * (s.PLACES + 1) + min(m, s.PLACES)
    def history(s, a, k): return s.Y + s.A * (s.PLACES + 1) + 24 * a + k
    @property
    def slot_count(s): return s.Y + s.A * (s.PLACES + 25)

def payment(p, a, number, ts, amount, seq=0, domain=None, tail=b''):
    return pack(seq, ts, p.place(a, number) if domain is None else domain, 5, 1, 0xA0, amount, struct.pack('<IH', p.auth(a), number) + tail)
def giveback(p, a, number, ts, amount, paid, seq=0, domain=None, tail=b''):
    return pack(seq, ts, p.place(a, number) if domain is None else domain, 20, 1, 0xA0, amount, struct.pack('<IHHQ', p.auth(a), number, 0, paid) + tail)

class Model15(Model):
    def __init__(m, p, wrong=(), R=15):
        if not 2 * p.C + 51 <= p.PLACES <= 65535: raise Refused('PLACES')
        if p.slot_count > 2 ** 32 - 1: raise Refused('id plan')
        super().__init__(8, p); m.R = R; m.wrong = set(wrong)
        m.pays = {}; m.steps_at = []        # notes for the checker: accepted payments and returns; nothing reads them in a rule
        m.fees_due = []; m.fees_back = []; m.back = []; m.creds = []; m.unknown = []
        m.live = {a: set() for a in range(p.A)}        # speed only: places with a payment
        m.mem = {}
    def slot(m, i):
        p = m.p
        if i < p.Y: return super().slot(i)
        return Slot(m.table, i, 'PAYMENT' if i < p.Y + p.A * (p.PLACES + 1) else 'HISTORY', 15)
    def pay(m, a, n): return Slot(m.table, m.p.place(a, n), 'PAYMENT', 15)
    # ---- HISTORY (4.5) ----
    def day(m, a, d):
        o = 64 * m.p.history(a, d % 92 // 4) + 16 * (d % 92 % 4); return struct.unpack_from('<qq', m.table, o)
    def set_day(m, a, d, bal, pur):
        o = 64 * m.p.history(a, d % 92 // 4) + 16 * (d % 92 % 4); struct.pack_into('<qq', m.table, o, bal, pur)
    def ent(m, a, c):
        o = 64 * m.p.history(a, 23) + 16 * (c % 4); return [struct.unpack_from('<q', m.table, o)[0], int.from_bytes(m.table[o + 8:o + 15], 'little'), m.table[o + 15]]
    def set_ent(m, a, c, miss, ch, nx):
        o = 64 * m.p.history(a, 23) + 16 * (c % 4); struct.pack_into('<q', m.table, o, miss); m.table[o + 8:o + 15] = ch.to_bytes(7, 'little'); m.table[o + 15] = nx
    # ---- one record ----
    def apply(m, b):
        status = b[22]; cat = b[20] | b[21] << 8
        if m.ended or status != 1 or cat not in (5, 20): return super().apply(b)
        seq, ts, domain, cat, status, layout, prim, sec, c, flags, op, reason = struct.unpack_from('<QQIHBBqQIBBH', b)
        def dead(r, host=True):
            d = bytearray(b); d[45] = 0xFF if host else 0; d[46:48] = r.to_bytes(2, 'little'); m.dead.append(bytes(d)); return ('dead', r)
        if flags & 1 and c != crc(b): return dead(4)
        if flags & 0xFE or op or reason or any(b[48:64]): return dead(5)
        if not (1 <= layout <= 5 or layout == 0xA0): return dead(6)
        if layout != 0xA0: return dead(7)
        if domain >= m.p.slot_count: return dead(8)
        pl = b[64:]; acct, num = struct.unpack_from('<IH', pl)
        ok = flags & 1 and m.OPEN_NS <= ts < m.END_NS and 1 <= prim <= MAX_AMOUNT and sec == 0 and 1 <= acct <= m.p.A and domain == m.p.place(acct - 1, num)
        ok = ok and not (any(pl[6:]) if cat == 5 else any(pl[6:8]) or any(pl[16:]))
        if not ok: return dead(11, False)
        m.clean = False; a = acct - 1; q = m.pay(a, num); paid = ts if cat == 5 else struct.unpack_from('<Q', pl, 8)[0]
        m.pays.setdefault(a, []).append((cat, num, prim, paid, len(m.eff)))
        fits = q.amount == prim and (q.paid_ns == paid or 'return without time' in m.wrong and cat == 20)
        last = num >= m.p.PLACES
        if cat == 5:
            if last: refuse = True
            elif q.legs & 1 == 0:
                refuse = False
                if q.legs == 2 and not fits: q.legs = 0; q.returns_refused = min(65535, q.returns_refused + 1)
                q.legs |= 1; q.amount = prim; q.paid_ns = paid; m.live[a].add(num)
            else: refuse = not fits
            if refuse: q.refused_count += 1; q.refused_sum += prim
        else:
            if last or q.legs & 2 or q.legs == 1 and not fits: q.returns_refused = min(65535, q.returns_refused + 1)
            else:
                if q.legs == 0: q.amount = prim; q.paid_ns = paid
                q.legs |= 2
        return 'accepted'
    def _payment(m, *x): raise AssertionError
    # ---- the step (6.1) ----
    def tick(m, S):
        w = m.world; w.run_tag = m.p.RUN_TAG
        if not (m.START_NS <= S <= m.END_NS and S > w.last_settle_ns): w.ticks_ignored += 1; return
        A, N = m.p.A, m.p.N; p = w.last_settle_ns or m.START_NS; closes = S // DAY_NS > p // DAY_NS; f = p // DAY_NS
        m.released = {}; m.stopped = set(); m.steps += 1; m.eff.append(S); m.fresh = [0] * A
        for a in range(A):
            s, l = m.auth(a), m.ledger(a); B, X, log = s.window_base, s.window_next, s.decision_log
            for n in range(B, X): m.approval(a, n).response = (log >> 4 * (n - B) & 15 if n - B < 16 else 0) or 15
            T = 0
            for i in range(16):
                if log >> 4 * i & 15 == 1 and B + i < N:
                    q = m.approval(a, B + i)
                    if q.legs & 1: T += q.request_amount
            if T != s.holds_window: w.recon_breaks += 1
            s.decision_log = 0; s.holds_window = 0; s.window_base = X
            for n in range(N):
                q = m.approval(a, n)
                if q.legs or q.response: m._settle_approval(l, q, S, closes)
            m.payments_step(a, f)
        for d in range(f, S // DAY_NS):
            for a in range(A): m._addition(a, d, S)
            for a in range(A): m._due_test(a, d)
            for a in range(A): m._close(a, d, S // DAY_NS)
        today = S // DAY_NS
        for a in range(A):
            s, l = m.auth(a), m.ledger(a)
            s.open_to_buy = s.credit_limit - l.posted_balance - l.confirmed_holds - m.held(a, today)
        w.days_closed += today - f; w.last_settle_ns = S; w.windows_settled += 1; m.clean = True
    def held(m, a, today):
        if 'no hold' in m.wrong: return 0
        H = 0
        for n in m.live[a]:
            q = m.pay(a, n)
            if q.state == 1 and today - q.credited_day <= 60: H += q.held
        return H
    def payments_step(m, a, f):
        s, l = m.auth(a), m.ledger(a); v = l.cycles_closed; order = sorted(m.live[a]); group = []; W = m.wrong
        due = m.statement(a, v - 1).due_day if v else None
        def back(new):
            for n in order:
                q = m.pay(a, n)
                if q.state != 1 or q.legs != 3 or q.marks & 1 or (n in fresh) != new: continue
                if f - q.credited_day > 60: q.marks |= 1; continue
                l.posted_balance += q.amount; q.state = 2; q.returned_cycle = v; q.returned_day = f; group.append(n)
                m.back.append((m.steps, a, n, q.amount))
        fresh = set()
        def credit():
            for n in order:
                q = m.pay(a, n)
                if q.state or not q.legs & 1: continue
                x = q.amount; q.held = max(0, x - max(0, l.posted_balance + l.confirmed_holds))
                l.posted_balance -= x; l.cycle_payments += x; q.state = 1; q.credited_cycle = v; q.credited_day = f; fresh.add(n)
                m.creds.append((m.steps, a, n, x))
                if v and f <= due: e = m.ent(a, v - 1); m.set_ent(a, v - 1, e[0] - x, e[1], e[2])
        if 'new money first' in W: credit(); back(False)
        else: back(False); credit()
        back(True)
        if group: m.interest_again(a, f, v, group); m.minimum_again(a, f, v, group)
    # ---- 8 ----
    def interest_again(m, a, f, v, group):
        s, l = m.auth(a), m.ledger(a); W = m.wrong; Q = {n: m.pay(a, n) for n in group}; k0 = min(q.credited_cycle for q in Q.values()); START = m.p.START_DAY
        first = lambda k: m.statement(a, k - 1).closing_day + 1 if k else START
        lastday = lambda k: m.statement(a, k).closing_day if k < v else f - 1
        lo = max(first(k0), f - 92)                                    # nothing older is kept, nor read (8.3)
        if any(m.day(a, d)[0] != CLOSED for d in range(max(START, first(k0)), lo)): pass
        D = {d: list(m.day(a, d)) for d in range(lo, f)}; E = {c: m.ent(a, c) for c in range(max(0, k0 - 1), v)}; old = {c: e[1] for c, e in E.items()}
        for q in Q.values():
            for d in D:
                if d >= q.credited_day and D[d][0] != CLOSED: D[d][0] += q.amount
            for c in E:
                in_time = q.credited_cycle == c + 1 and q.credited_day <= m.statement(a, c).due_day
                if 'late payment counts as in time' in W and q.credited_cycle == c + 1: in_time = True
                if c >= q.credited_cycle and 'missing of later statements not raised' not in W or in_time: E[c][0] += q.amount
        total = 0
        for k in range(k0, v + 1):
            days = [d for d in range(max(lo, first(k)), lastday(k) + 1)]; z = m.statement(a, k - 1) if k else None
            pos = lambda ds: sum(max(0, D[d][0]) for d in ds)
            due_in = k > 0 and first(k) <= z.due_day <= lastday(k)
            short = k > 0 and due_in and E[k - 1][0] > 0
            if k and E[k - 1][2]: q = pos(days); nx = int(short)
            elif short:
                q = E[k - 1][0] * (z.due_day + 1 - z.cut_day) + sum(D[d][1] for d in days if d <= z.due_day) + pos(d for d in days if d > z.due_day); nx = 1
            else: q = 0 if k < v else sum(D[d][1] for d in days); nx = 0
            if k < v:
                i = q * s.rate // 3_650_000; add = i - E[k][1]
                if 'one division' in W: add = 0; m.mem['q'] = m.mem.get('q', 0) + q - 0
                m.fell = getattr(m, 'fell', 0) + (add < 0)
                if 'interest on added interest left out' not in W:
                    for d in D:
                        if d > lastday(k) and D[d][0] != CLOSED: D[d][0] += add
                if 'added interest not missing' not in W:
                    for c in range(k, v): E[c][0] += add
                E[k][1] = i; E[k][2] = nx; total += add
            else:
                l.interest_sum = q; l.grace = (E[v - 1][2] if v else 0) | nx << 1
        for d in D: m.set_day(a, d, *D[d])
        for c in E: m.set_ent(a, c, *E[c])
        l.posted_balance += total; l.returned_interest = l.returned_interest + total
        cand = [n for n in group if Q[n].credited_cycle < v]
        if cand: Q[min(cand)].interest_added = total
        else: assert total == 0
    # ---- 7 ----
    def minimum_again(m, a, f, v, group):
        l = m.ledger(a)
        for c in sorted({m.pay(a, n).credited_cycle for n in group}):
            if not (c >= 1 and v - 1 <= c <= v): continue
            z = m.statement(a, c - 1)
            of = [n for n in group if m.pay(a, n).credited_cycle == c and m.pay(a, n).credited_day <= z.due_day]
            if not of or not z.due_day < f: continue
            if c == v - 1 and not z.due_day <= m.statement(a, c).closing_day: continue
            allc = [m.pay(a, n) for n in m.live[a]]
            if l.past_due if c == v else m.statement(a, c).flags & 1: continue
            if any(q.state and q.credited_cycle == c and q.marks & 2 for q in allc): continue
            stands = sum(q.amount for q in allc if q.state == 1 and q.credited_cycle == c and q.credited_day <= z.due_day)
            if stands >= z.minimum_due: continue
            q = m.pay(a, min(of)); q.marks |= 2
            if c == v: l.past_due = 1
            if l.cycle_late_fee: continue
            x = m.p.LATE_FEE_REPEAT if any(m.statement(a, j).late_fee for j in range(max(0, v - 6), v)) else m.p.LATE_FEE_FIRST
            y = z.minimum_due; u = m.statement(a, v - 1)
            if c == v - 1 and u.due_day < f: y = min(y, u.minimum_due)
            fee = min(x, y); l.cycle_late_fee = fee; q.fee_charged = fee; l.posted_balance += fee; m.fees_back.append((m.steps, a, fee))
    # ---- closed days (6.4, 6.5) ----
    def _addition(m, a, d, S):
        l = m.ledger(a); u = 0 if S == (d + 1) * DAY_NS else m.fresh[a]
        if m.auth(a).status == 0: m.set_day(a, d, CLOSED, 0); return
        bal, pur = l.posted_balance - u, max(0, l.cycle_purchases - u); m.set_day(a, d, bal, pur)
        l.interest_sum += max(0, bal) if l.grace else pur
    def _due_test(m, a, d):
        l = m.ledger(a); v = l.cycles_closed
        if not v: return
        z = m.statement(a, v - 1)
        if z.due_day != d: return
        miss = m.ent(a, v - 1)[0]
        if miss > 0:
            if not l.grace & 1: l.interest_sum += miss * (z.due_day + 1 - z.cut_day)
            l.grace |= 2
        back = sum(m.pay(a, n).amount for n in m.live[a] if m.pay(a, n).state == 2 and m.pay(a, n).credited_cycle == v)
        if l.cycle_payments - back < z.minimum_due:
            l.past_due = 1
            if l.cycle_late_fee == 0: x = m.fee(a, v); l.cycle_late_fee = x; l.posted_balance += x; m.fees_due.append((d, a, x))
    def _close(m, a, d, cut):
        l = m.ledger(a); c = l.cycles_closed; g = l.grace; ri = l.returned_interest
        super()._close(a, d, cut)
        if l.cycles_closed == c: return
        t = m.statement(a, c); i = interest(t.interest_sum, m.auth(a).rate)
        if 'added interest not in the minimum' not in m.wrong: t.minimum_due = minimum_due(t.new_balance, t.late_fee, i + ri)
        m.set_ent(a, c, t.new_balance, i, g >> 1 & 1); l.returned_interest = 0

LAYOUT['LEDGER']['returned_interest'] = (32, 'q')

def resume15(m):
    q = Model15(m.p, m.wrong); q.table = bytearray(m.table); q.last_epoch = m.last_epoch
    for k in ('log', 'eff', 'part_seen', 'rev_seen', 'posts', 'steps', 'closed_at', 'payments_seen', 'limit_seen', 'closes_seen', 'clean', 'pays', 'fees_due', 'fees_back', 'back', 'creds'): setattr(q, k, getattr(m, k))
    q.egress, q.dead = list(m.egress), list(m.dead)
    for a in range(m.p.A): q.live[a] = {n for n in range(m.p.PLACES) if q.pay(a, n).legs & 1}
    return q
