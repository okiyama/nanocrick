"""Hand-computed cases for model.py. Expected values were worked out from the requirement lines, not from the model."""
import sys
from model import *
from invariants import check

OK = BAD = 0


def eq(name, got, want):
    global OK, BAD
    if got == want:
        OK += 1
    else:
        BAD += 1
        print('FAIL', name, 'got', got, 'want', want)


def refused(name, want=True, **k):
    try:
        Model(**k)
        eq(name, False, want)
    except Refused:
        eq(name, True, want)


HOUR = 3600 * NS
P = dict(A=2, START_DAY=21_184, N=4, I=4)
D0 = 21_184 * DAY_NS                                     # 2028-01-01T00:00Z


def at(day, h=0, m=0, s=0):                              # day 1 = 1 January 2028
    return D0 + (day - 1) * DAY_NS + (h * 3600 + m * 60 + s) * NS


def run(params, recs, until, skip=lambda t: False, step=HOUR, limit=1_000_000, cycle=1, inv=True):
    """Records sorted by time, one TICK per `step` from START_NS to `until`; checks the invariants after each day."""
    m = Model(**{**P, **params})
    s0 = m.START_NS
    q = [(s0 - HOUR, OPENACC(1, limit, cycle, s0 - HOUR))] + sorted(recs, key=lambda x: x[0])
    t = s0
    while t <= until:
        while q and q[0][0] < t:
            r = m.push(q.pop(0)[1])
            assert not r.startswith('dead'), r
        if not skip(t):
            assert m.push(TICK(t)) == 'tick'
            if inv and t % DAY_NS == 0:
                eq('invariants', check(m), [])
        t += step
    return m


def buy(app, x, t, acc=1, rec=None):
    return [(t, DECIDE(acc, app, x, t)), (t, RECORD(acc, app, rec or x, t))]


def f(m, slot, **want):
    s = m.slot(slot)
    return {k: getattr(s, k) for k in want}, want


def expect(name, m, slot, **want):
    eq(name, *f(m, slot, **want))


# 1 known answers of LIFE-028 to -030, WIRE-098, -100, -135
def hexed(r): return r.hex()


H = lambda *x: ''.join(x).replace(' ', '')
eq('LIFE-028', hexed(REVERSE(1, 7, 10_000, 1_830_429_000 * NS, seq=20)),
   H('140000000000000000d0923b7afd6619 07000000060001a01027000000000000 0000000000000000ca3814e401000000',
     '00' * 16, '01000000070000004d00000023150100', '00' * 48))
eq('LIFE-029', hexed(CLEAR(1, 7, 18_000, 1_830_601_800 * NS, part=1, seq=21)),
   H('150000000000000000d0305ea39a6719 07000000040001a05046000000000000 000000000000000027424fc601000000',
     '00' * 16, '01000000070000004d00000023150100', '01' + '00' * 47))
eq('LIFE-030', hexed(CLEAR(1, 7, 12_000, 1_830_429_000 * NS, part=0, more=1, seq=22)),
   H('160000000000000000d0923b7afd6619 07000000040001a0e02e000000000000 00000000000000005d6eb10401000000',
     '00' * 16, '01000000070000004d00000023150100', '0001' + '00' * 46))
eq('LIFE-028 time', 1_830_429_000 * NS, ts('2028-01-02T12:30'))
eq('LIFE-029 time', 1_830_601_800 * NS, ts('2028-01-04T12:30'))
eq('LIFE-028 crc', crc(REVERSE(1, 7, 10_000, 1_830_429_000 * NS, seq=20)), 0xE41438CA)

# 2 base: SETTLE-055, STMT-033, F1, F17, F20 of the base specs, at every version that they can hold at
for R in (1, 2, 3, 4, 5):
    r = buy(7, 30_000, at(1, 9, 30)) + buy(8, 25_000, at(1, 9, 40)) + [(at(1, 15, 15), CLEAR(1, 7, 30_000, at(1, 15, 15)))]
    m = run(dict(DAYS=31, R=R), r, at(1, 16), limit=50_000)
    expect('SETTLE-055 a%d' % R, m, 7, state=2, response=1, flags=0, hold=0, posted=30_000, settled_s=144_000)
    expect('SETTLE-055 b', m, 3, posted_balance=30_000, confirmed_holds=0, cycle_purchases=30_000, cycle_purchase_count=1)
    expect('SETTLE-051', m, 8, state=3, response=2, hold=0, posted=0, settled_s=122_400)
    m = run(dict(DAYS=31, R=R), r, at(2), limit=50_000)
    expect('STMT-033', m, 5, new_balance=30_000, closing_day=21_184, cut_day=21_185, due_day=21_207, purchase_count=1)
for R in (3, 4, 5):
    r = buy(11, 600_000, at(1, 9, 30)) + [(at(1, 15, 15), CLEAR(1, 11, 600_000, at(1, 15, 15)))]
    m = run(dict(DAYS=91, R=R), r, at(92))
    expect('STMT-078', m, 7, late_fee=4_100, new_balance=607_100, minimum_due=10_171, due_day=21_267, flags=1)
    expect('STMT-078', m, 3, cycles_closed=3, past_due=1, cycle_late_fee=4_100, posted_balance=611_200)
    m = run(dict(DAYS=61, R=R), r, at(62), skip=lambda t: at(24, 23) < t < at(62))
    expect('STMT-097', m, 3, cycles_closed=3, past_due=0, cycle_late_fee=0, posted_balance=603_000)
    expect('STMT-097', m, 6, late_fee=3_000, minimum_due=9_030, cut_day=21_245, due_day=21_267)
    r = buy(23, 600_000, at(1, 9, 30)) + [(at(1, 15, 15), CLEAR(1, 23, 600_000, at(1, 15, 15)))]
    m = run(dict(DAYS=274, R=R, LATE_FEE_REPEAT=0), r, at(275))
    expect('STMT-100', m, 13, late_fee=3_000, new_balance=606_000, minimum_due=9_060)

# 3 parameters: LIFE-001 to -007
refused('R 0', R=0); refused('R 6', R=6)
for R in (4, 5):
    refused('H 0', R=R, HOLD_DAYS=0); refused('H 3661', R=R, HOLD_DAYS=3_661)
    refused('H 1', False, R=R, HOLD_DAYS=1); refused('H 3660', False, R=R, HOLD_DAYS=3_660)
    refused('fee', R=R, LATE_FEE_FIRST=65_536)
refused('H free at R 3', False, R=3, HOLD_DAYS=99_999)
refused('N 2047', False, R=5, N=2_047); refused('N 2048', R=5, N=2_048); refused('N 65535 at 4', False, R=4, N=65_535)

# 4 records: LIFE-016 to -026. A = 2, DAYS = 31, C = 1: approvals of account 1 are 7..10, of account 2 11..14
T = at(1, 1)


def push1(R, r):
    m = Model(**{**P, 'R': R, 'DAYS': 31})
    return m.push(r)


eq('reversal at 5', push1(5, REVERSE(1, 7, 1, T)), 'applied')
eq('reversal at 4', push1(4, REVERSE(1, 7, 1, T)), 'dead 11')
eq('payment at 4', push1(4, PAY(1, 2, 0, 5, T)), 'applied')
eq('category 7', push1(5, data(7, 7, 1, T)), 'dead 11')
eq('category 0', push1(5, data(0, 7, 1, T)), 'dead 11')
eq('part 31', push1(5, CLEAR(1, 7, 1, T, 31)), 'applied')
eq('part 32', push1(5, CLEAR(1, 7, 1, T, 32)), 'dead 11')
eq('more 2', push1(5, CLEAR(1, 7, 1, T, 0, 2)), 'dead 11')
eq('part 1 at 4', push1(4, CLEAR(1, 7, 1, T, 1)), 'dead 11')
eq('clearing byte 82', push1(5, CLEAR(1, 7, 1, T, tail=b'\1')), 'dead 11')
eq('reversal byte 80', push1(5, REVERSE(1, 7, 1, T, part=1)), 'dead 11')
eq('reversal other account', push1(5, REVERSE(1, 11, 1, T)), 'dead 11')
eq('reversal account 3', push1(5, REVERSE(3, 7, 1, T)), 'dead 11')
eq('reversal amount 0', push1(5, REVERSE(1, 7, 0, T)), 'dead 11')
eq('reversal issuer free', push1(5, REVERSE(1, 7, 1, T, issuer=9, mcc=0, merchant=0)), 'applied')
r = bytearray(REVERSE(1, 7, 1, T)); r[16] = 8
eq('reversal domain differs', push1(5, seal(r)), 'dead 11')
r[16] = 200
eq('reversal domain beyond table', push1(5, seal(r)), 'dead 8')

# 5 expiry, versions 4 and 5. Confirmed at day 1 10:00: settled_s = 122,400
for R in (4, 5):
    b = buy(7, 30_000, at(1, 9, 30))
    par = dict(DAYS=31, R=R)
    m = run(par, b, at(8, 23))                           # 7 d are complete at day 8 10:00, no day closes then
    expect('not before a day closes', m, 7, state=1, hold=30_000, settled_s=122_400)
    m = run(par, b, at(9))                               # 122,400 + 604,800 = 727,200 <= 777,600 (day 9 00:00)
    expect('expired', m, 7, state=4, hold=0, settled_s=777_600, posted=0, flags=0)
    expect('expired holds', m, 3, confirmed_holds=0)
    expect('expired otb', m, 1, open_to_buy=1_000_000)
    b0 = buy(7, 30_000, at(1, 23, 30))                   # confirmed day 2 00:00, settled_s 172,800
    m = run(par, b0, at(8, 23))
    expect('exact term not yet', m, 7, state=1)
    m = run(par, b0, at(9))                              # 777,600 - 172,800 = 604,800 exactly
    expect('exact term', m, 7, state=4, settled_s=777_600)
    m = run({**par, 'HOLD_DAYS': 8}, b, at(9))
    expect('longer term', m, 7, state=1)
    c = [(at(8, 23, 30), CLEAR(1, 7, 30_000, at(8, 23, 30)))]
    m = run(par, b + c, at(9))                           # posted in the step that would expire it
    expect('post before expiry', m, 7, state=2, flags=0, posted=30_000, settled_s=777_600)
    for x, fl in ((30_000, 4), (30_001, 6), (29_999, 4)):
        c = [(at(9, 1, 30), CLEAR(1, 7, x, at(9, 1, 30)))]
        m = run(par, b + c, at(9, 2))
        expect('after end %d' % x, m, 7, state=4, flags=fl, posted=x, hold=0, settled_s=777_600 + 7_200)
        expect('after end ledger', m, 3, posted_balance=x, confirmed_holds=0, cycle_purchase_count=1)
        expect('after end otb', m, 1, open_to_buy=1_000_000 - x)
    # a late confirm: decision and record on day 1, no TICK until day 20: confirmed there, not expired
    m = run(par, b, at(20), skip=lambda t: at(1) < t < at(20))
    expect('no expiry in the confirming step', m, 7, state=1, settled_s=86_400 * 20, hold=30_000)
    # without the AUTH_RECORD it stays pending
    m = run(par, b[:1], at(20))
    expect('pending never expires', m, 7, state=0, response=1, hold=0)
    # the hold's release is seen by the decision after it
    m = run(par, buy(7, 900_000, at(1, 9, 30)) + buy(8, 200_000, at(9, 0, 30)), at(9, 1))
    expect('credit back', m, 8, state=1, response=1)
    m = run(par, buy(7, 900_000, at(1, 9, 30)) + buy(8, 200_000, at(8, 23, 30)), at(9, 1))
    expect('credit not back', m, 8, state=3, response=2)
m = run(dict(DAYS=31, R=3), buy(7, 30_000, at(1, 9, 30)), at(31))
expect('version 3 never expires', m, 7, state=1)

# 6 reversal and parts, version 5
par = dict(DAYS=31, R=5)
b = buy(7, 30_000, at(1, 9, 30))


def V(x, t): return (t, REVERSE(1, 7, x, t))
def K(x, t, part=0, more=0): return (t, CLEAR(1, 7, x, t, part, more))


m = run(par, b + [V(10_000, at(1, 11, 30))], at(1, 12))
expect('partial reversal', m, 7, state=1, hold=20_000, reversed_amount=10_000, legs=17, settled_s=122_400)
expect('partial reversal otb', m, 1, open_to_buy=980_000)
m = run(par, b + [V(30_000, at(1, 11, 30))], at(1, 12))
expect('full reversal', m, 7, state=5, hold=0, posted=0, flags=0, settled_s=129_600)
m = run(par, b + [V(10_000, at(1, 11, 30)), V(12_000, at(1, 11, 40)), V(11_000, at(1, 13, 30))], at(1, 14))
expect('totals, not amounts', m, 7, reversed_amount=12_000, hold=18_000)
m = run(par, b + [V(30_000, at(1, 9, 40))], at(1, 10))
expect('confirmed and reversed in one step', m, 7, state=5, hold=0, settled_s=122_400)
expect('confirmed and reversed ledger', m, 3, confirmed_holds=0)
m = run(par, [V(10_000, at(1, 8, 30))] + b, at(1, 10))
expect('reversal before the request', m, 7, state=1, hold=20_000)
m = run(par, b + [V(30_000, at(1, 11, 30)), K(5_000, at(1, 12, 30))], at(1, 13))
expect('clearing after reversal', m, 7, state=5, flags=6, posted=5_000, settled_s=133_200)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 1)], at(1, 12))
expect('first part', m, 7, state=1, hold=18_000, posted=12_000, parts=1, legs=3, settled_s=122_400, flags=0)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 1), K(18_000, at(3, 12, 30), 1, 0)], at(3, 13))
expect('two parts', m, 7, state=2, hold=0, posted=30_000, parts=3, legs=7, flags=0, settled_s=86_400 * 3 + 46_800)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 1), K(10_000, at(1, 11, 40), 1, 0)], at(1, 12))
expect('two parts in one step', m, 7, state=2, posted=22_000)
expect('two parts in one step count 1', m, 3, cycle_purchase_count=1, cycle_purchases=22_000, confirmed_holds=0)
m = run(par, b + [K(30_000, at(1, 11, 30), 0, 1)], at(1, 12))
expect('part uses all, not final', m, 7, state=2, legs=3, flags=0, hold=0)
m = run(par, b + [K(30_000, at(1, 11, 30), 0, 1), K(1, at(1, 12, 30), 1, 0)], at(1, 13))
expect('a part after the end', m, 7, state=2, legs=7, flags=6, posted=30_001)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 0), K(5_000, at(1, 12, 30), 1, 0)], at(1, 13))
expect('second final, within the approval', m, 7, state=2, legs=15, flags=4, posted=17_000, settled_s=133_200)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 1), K(99, at(1, 11, 40), 0, 0)], at(1, 12))
expect('repeated part', m, 7, state=1, legs=3, posted=12_000, hold=18_000, clearing_s=86_400 + 41_400)
m = run(par, b + [K(5, at(1, 11, 40), 1, 1), (at(1, 11, 45), CLEAR(1, 7, 6, at(1, 11, 30), 0, 1))], at(1, 12))
expect('clearing_s is that of the last taken', m, 7, parts=3, clearing_s=86_400 + 41_400)
m = run(par, [K(5_000, at(1, 8, 30), 0, 1)] + b, at(1, 10))
expect('clearing before the request', m, 7, state=2, flags=1, posted=5_000, hold=0)
m = run(par, [K(5_000, at(1, 8, 30), 0, 1)] + b + [K(6_000, at(1, 12, 30), 1, 0)], at(1, 13))
expect('and its second part', m, 7, state=2, flags=5, posted=11_000)
m = run(dict(DAYS=31, R=5), buy(7, 30_000, at(1, 9, 30)) + [K(5_000, at(1, 11, 30), 0, 1), K(6_000, at(1, 12, 30), 1, 0)],
        at(1, 13), limit=100)
expect('declined, two parts', m, 7, state=3, flags=1, posted=11_000, settled_s=133_200)
m = run(par, b + [K(12_000, at(1, 11, 30), 0, 1), V(20_000, at(1, 12, 30))], at(1, 13))
expect('reversal after a part: stands 10,000 < 12,000', m, 7, state=2, hold=0, flags=2, settled_s=133_200)
m = run(par, b + [K(30_000, at(1, 11, 30)), V(1, at(1, 12, 30))], at(1, 13))
expect('late reversal marks a cleared approval', m, 7, state=2, flags=2, posted=30_000, settled_s=129_600)
expect('and takes nothing back', m, 3, posted_balance=30_000)
m = run(par, b + [K(12_000, at(5, 11, 30), 0, 1)], at(9))
expect('a part does not renew the term', m, 7, state=4, hold=0, posted=12_000, flags=0, settled_s=777_600)
expect('expired rest', m, 3, posted_balance=12_000, confirmed_holds=0)
m = run(par, b + [K(12_000, at(5, 11, 30), 0, 1), K(18_000, at(9, 11, 30), 1, 0)], at(9, 12))
expect('part after expiry within the approval', m, 7, state=4, posted=30_000, flags=4)
m = run(par, b + [K(12_000, at(5, 11, 30), 0, 1), V(20_000, at(9, 11, 30))], at(9, 12))
expect('reversal after expiry marks', m, 7, state=4, posted=12_000, flags=2, settled_s=777_600)
m = run(dict(DAYS=31, R=5), [x for y in [b] for x in y] + [K(99_999_999, at(1, 11, 30), k, 1) for k in range(32)], at(1, 12))
expect('32 full parts', m, 7, posted=3_199_999_968, state=2, flags=2, parts=2**32 - 1)
expect('32 full parts balance', m, 3, posted_balance=3_199_999_968)

# 7 the statement purchases of an approval posted in two cycles (LIFE-076 against STMT-027); cycle day 1, DAYS 60: C = 2
r = buy(9, 30_000, at(1, 9, 30)) + [(at(1, 11, 30), CLEAR(1, 9, 10_000, at(1, 11, 30), 0, 1)),
                                    (at(3, 11, 30), CLEAR(1, 9, 5_000, at(3, 11, 30), 1, 0))]
m = run(dict(DAYS=60, R=5), r, at(33))
expect('cycle 1', m, 5, purchases=10_000, purchase_count=1)
expect('cycle 2', m, 6, purchases=5_000, purchase_count=1, new_balance=15_000 + 2_500)

print('%d checks equal, %d not' % (OK, BAD))
sys.exit(BAD > 0)
