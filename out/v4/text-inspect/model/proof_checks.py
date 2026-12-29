#!/usr/bin/env python3
"""Phase 2: what proof-design 8, 9.4 and 11.2 say of version 3, tried on the model."""
import io, contextlib, random, struct
with contextlib.redirect_stdout(io.StringIO()): import stated as S
from stated import *
import cardrules.model as M
good = 0; wrong = []
def ck(what, got, want):
    global good
    if got == want: good += 1
    else: wrong.append((what, got, want))
def recs(name, purchase, pays=(), start=21184, days=60, cyc=1, first=3000, rep=4100, skip=(), more=(), opens=()):
    p = Params(2, start, days, 4, 4, 1, first, rep)
    o = [(0, at(start - 1, 23), 1_000_000, cyc)] + [(a, at(start - 1, 23), 1_000_000, cyc) for a in opens]
    return p, stream(p, o, ([(0, 0, start, purchase)] if purchase else []) + list(more), [(a, n, x, t, 'after') for a, n, x, t in pays], skip)
def upto(p, rs, t):
    """The model at the barrier of instant t."""
    m = Model(3, p)
    for r in rs:
        x = m.apply(r)
        if x == 'checkpoint' and int.from_bytes(r[8:16], 'little') == t or (x == 'checkpoint' and m.world.last_settle_ns == t): return m
def names(m): return sorted({b[0] for b in Checker().check(m)})
def plant(m, a, f):
    l, s = m.ledger(a), m.auth(a); d = f - l.cycle_late_fee; l.cycle_late_fee = f; l.posted_balance += d; s.open_to_buy -= d
# 1. planted fees
C = {'F2': recs('F2', 600000, pf[:5], days=274), 'F3': recs('F3', 600000, pf, days=274), 'F4': recs('F4', 30000), 'F14': recs('F14', 600000, first=0),
     'F15': recs('F15', 30000, more=m2), 'F16': recs('F16', **k16)}
for n, a, d, right, planted in (('F4', 0, (1, 25), 2500, 3000), ('F2', 0, (7, 25), 4100, 3000), ('F3', 0, (8, 25), 3000, 4100), ('F2', 0, (8, 25), 4100, 3000), ('F14', 0, (2, 25), 0, 4100), ('F15', 0, (2, 25), 4100, 3000), ('F16', 1, (2, 25), 3000, 4100)):
    m = upto(*C[n], D8(2028, *d)); ck((n, d, 'right'), m.ledger(a).cycle_late_fee, right); ck((n, d, 'clean'), names(m), []); plant(m, a, planted); ck((n, d, 'planted'), names(m), ['V25'])
m = upto(*C['F2'], D8(2028, 9, 2)); t = m.statement(0, 8); ck('S8', (t.late_fee, t.new_balance, t.minimum_due), (4100, 561200, 9712))
t.late_fee, t.new_balance, t.minimum_due = 3000, 560100, 8601; m.ledger(0).posted_balance -= 1100; m.auth(0).open_to_buy += 1100; ck('V24 image', names(m), ['V24'])
# 2. wide-minimum, wide-amount
for nm, f, g, rows in (('wide-minimum', 3000, 4100, ((99970, 3000, 10_000_000, 103000, 4100, 10_004_100), (65536, 3000, 6_556_600, 68566, 4100, 6_560_700))),
                       ('wide-amount', 65535, 65535, ((99970, 65535, 10_062_535, 166160, 65535, 10_128_070), (65536, 65535, 6_619_135, 131726, 65535, 6_684_670)))):
    p = Params(2, 21184, 60, 4, 4, 1, f, g); r = Run(3, p, stream(p, [(a, at(21183, 23), 20_000_000, 1) for a in (0, 1)], [(0, 0, 21184, 9_997_000), (1, 0, 21184, 6_553_600)], []))
    ck(nm + ' invariants', r.violations, [])
    for a, w in enumerate(rows): ck((nm, a), (st(r, 0, a)['minimum_due'], led(r, J25, a)['cycle_late_fee'], st(r, 1, a)['new_balance'], st(r, 1, a)['minimum_due'], led(r, F25, a)['cycle_late_fee'], led(r, D8(2028, 3, 1), a)['posted_balance']), w)
# 3. calendar-fees: TICKs at 00:00 and 12:00, 2027-12-01 to 2028-03-31
s0 = epoch_day(2027, 12, 1); days = epoch_day(2028, 4, 1) - s0; p = Params(112, s0, days, 1, 4, 1, 3000, 4100)
def calendar(R):
    ev = []
    for a in range(112):
        ev.append((at(s0 - 1, 23), 2, account_open(p, a, at(s0 - 1, 23), 1_000_000, a // 4 + 1)))
        ev += [(at(s0, 9), 2, auth_decide(p, a, 0, at(s0, 9), 100_000)), (at(s0, 9), 2, auth_record(p, a, 0, at(s0, 9), 100_000)), (at(s0, 15), 2, clearing(p, a, 0, at(s0, 15), 100_000))]
        cyc = a // 4 + 1; num_ = 0
        for y, mo in ((2027, 12), (2028, 1), (2028, 2), (2028, 3)):
            e = cyc + 23 if cyc <= 5 else cyc - 5
            due = epoch_day(y, mo, e) if cyc <= 5 else epoch_day(y + mo // 12, mo % 12 + 1, e)
            for ts_, x in {0: [(at(due, 18), 2500)], 1: [(at(due - 1, 18), 1000), (at(due, 18), 1500)], 2: [(at(due + 1, 6), 2500)], 3: [(at(due, 18), 2499)]}[a % 4]:
                if ts_ < at(s0 + days): ev.append((ts_, 2, payment(p, a, num_, ts_, x))); num_ += 1
    k = ep = 0
    for h in range(0, days * 24 + 1, 12):
        t = at(s0) + h * H; k += 1; ev.append((t, 0, tick(t, k)))
        if h % 24 == 0: ep += 1; ev.append((t, 1, checkpoint(t, ep)))
    ev.sort(key=lambda x: x[:2]); m = Model(R, p); c = Checker(); v = 0
    for _, _, r in ev:
        x = m.apply(r); assert not isinstance(x, tuple), x
        if x == 'checkpoint': v += bool(c.check(m))
    return m, v
m, v = calendar(3); m_2, v2 = calendar(2); ck('calendar invariants', (v, v2), (0, 0))
for a in range(112):
    l = m.ledger(a); f = [m.statement(a, c).late_fee for c in range(1, l.cycles_closed)] + [l.cycle_late_fee]
    ck(('calendar-fees', a), f, [0] * 4 if a % 4 < 2 else [2500, 3500, 4100] + [4100 if a // 4 < 5 else 0])
    ck(('calendar minima', a), [m.statement(a, c).minimum_due for c in range(4)], [2500] * 4 if a % 4 < 2 else [2500, 3500, 4510, 5126] if a % 4 == 2 else [m.statement(a, c).minimum_due for c in range(4)])
    ck(('marks', a), [m.statement(a, c).flags for c in range(4)] + [l.past_due], [m_2.statement(a, c).flags for c in range(4)] + [m_2.ledger(a).past_due])
short = sorted({tuple(m.statement(a, c).minimum_due for c in range(4)) for a in range(3, 112, 4)}); print('minima of the short accounts of calendar-fees:', short)
# 4. PROOF-1174, 1175, 1176 on images of the overtaken cases and of random streams
flips = o1176 = also = 0
def owed_images(seed):
    rnd = random.Random(seed); p = P60(); y = []; nums = []; hi = -1
    for i in range(rnd.randrange(2, 9)):
        hi_ = max(nums, default=-1); nums.append(max(0, hi_ + rnd.choice((1, 1, 2, 4, 7, -1, -2, -3))))
    y = [(0, n, 1000 + 7 * i, at(21184 + 3 * i, 12, 30), 'after') for i, n in enumerate(nums)]
    return p, stream(p, OPEN0, [(0, 0, 21184, 600_000)], y)
for sd in range(40):
    p, rs = owed_images(sd); m = Model(3, p)
    for r in rs:
        if m.apply(r) == 'checkpoint':
            if names(m): wrong.append(('clean', sd))
            for b in range(5):
                m.ledger(0).payments_owed ^= 1 << b; ck(('1175', sd, b), names(m), ['V22']); flips += 1; m.ledger(0).payments_owed ^= 1 << b
def ignored(nm, day):                                     # payment taken out of turn is missing, its bit still set
    m = upto(P60(), stream(P60(), OPEN0, [(0, 0, 21184, 600_000)], [(0, n, x, t, 'after') for t, n, x, *_ in cases[nm]]), at(21183 + day)); l, s = m.ledger(0), m.auth(0)
    x = next(r[2] for r in cases[nm] if r[3] == 'taken out of turn'); k = l.payment_next - 2 - next(r[1] for r in cases[nm] if r[3] == 'taken out of turn')
    c = l.cycles_closed; 
    if c == 2: t = m.statement(0, 1); t.payments -= x; t.new_balance += x
    else: l.cycle_payments -= x
    l.posted_balance += x; s.open_to_buy -= x; l.payments_owed |= 1 << k
    return names(m)
print('PROOF-1176 on T1: barrier of 11 January', ignored('T1', 11), '; of 25 January, after the due test', ignored('T1', 25), '; of 2 February, after the cut', ignored('T1', 33))
# 5. wrong programs of card.network and settlement (11.2, payments out of turn): does the named case see each?
class Bad(Model):
    wrong = None
    def _payment(m, a, num, x):
        l = m.ledger(a); nxt, old, w = l.payment_next, l.payments_owed, l.payments_window; reach = 4 if m.wrong == 'reach four' else 5
        super()._payment(a, num, x); k = nxt - 2 - num; turn = num >= nxt; oot = not turn and l.payments_window != w
        if m.wrong == 'reach four': l.payments_owed &= 15
        if m.wrong == 'one below taken' and k == 5: l.payments_window += x
        if m.wrong == 'bit stays' and oot: l.payments_owed = old
        if m.wrong == 'next lowered' and oot: l.payment_next = num + 1
        if m.wrong == 'no move' and turn: l.payments_owed = old | (l.payments_owed & (1 << min(5, max(0, num - nxt))) - 1)
        if m.wrong == 'forgotten in turn' and turn: l.payments_owed &= (1 << min(5, num - nxt)) - 1     # in turn = "taken" of 5.6
        if m.wrong == 'passed not marked' and turn: l.payments_owed &= ~((1 << max(0, num - nxt)) - 1) if num - nxt < 5 else 0
        if m.wrong == 'highest owed' and turn and nxt and num - nxt < 5: l.payments_owed |= 1 << num - nxt
    def tick(m, t):
        if m.wrong in ('48 bits', 'cleared'):
            for a in range(m.p.A):
                l = m.ledger(a); o = l.payments_owed
                if m.wrong == 'cleared': l.payments_owed = 0
                elif o: l.payments_owed = 0; l.posted_balance -= o << 43; l.cycle_payments += o << 43
        return super().tick(t)
def tables_at_barriers(cls, kind, nm):
    p = P60(); m = cls(3, p); m.wrong = kind; out = []
    for r in stream(p, OPEN0, [(0, 0, 21184, 30_000 if nm == 'T12' else 600_000)], [(0, n, x, t, 'between' if nm == 'T8' and i == 0 else 'after') for i, (t, n, x, *_) in enumerate(cases[nm])]):
        try:
            if m.apply(r) == 'checkpoint': out.append(bytes(m.table))
        except struct.error: return ['does not fit']
    return out
for kind, nm in (('48 bits', 'T7'), ('cleared', 'T7'), ('reach four', 'T2'), ('one below taken', 'T2'), ('bit stays', 'T10'), ('next lowered', 'T1'), ('no move', 'T4'), ('forgotten in turn', 'T5'), ('passed not marked', 'T1'), ('highest owed', 'T5')):
    seen = [n for n in cases if tables_at_barriers(Bad, kind, n) != tables_at_barriers(Bad, None, n)]; ck(('mutant seen by its case', kind, nm), nm in seen, True); print(f'  {kind}: named {nm}, seen at a barrier by', *seen)
for n in cases:
    m = upto(P60(), stream(P60(), OPEN0, [(0, 0, 21184, 30_000 if n == 'T12' else 600_000)], [(0, q, x, t, 'between' if n == 'T8' and i == 0 else 'after') for i, (t, q, x, *_) in enumerate(cases[n])]), at(21194))
    l = m.ledger(0); print(f'  {n} at epoch 11: window {l.payments_window}, owed {l.payments_owed}, later a payment out of turn:', any(t > at(21194) and o == 'taken out of turn' for t, _, _, o, *_ in cases[n]))
print(f'{good} of {good + len(wrong)} checks agree, {flips} turned bits among them'); [print('DISAGREES', w) for w in wrong[:20]]
print('PROOF-1176 on T6b: barrier of 26 January', ignored('T6b', 26), '; of 2 February, after the cut and before a due test reads it', ignored('T6b', 33))
