#!/usr/bin/env python3
"""Own cases. Expected values are worked by hand from the text (arithmetic in the comments) or are properties the text states."""
import random, re, sys, datetime
from model import *
OK = BAD = 0
def eq(name, got, want):
    global OK, BAD
    if got == want: OK += 1
    else: BAD += 1; print('FAIL', name, 'got', got, 'want', want)
def T(s):
    d = datetime.datetime.fromisoformat(s); e = datetime.datetime(1970, 1, 1)
    return int((d - e).total_seconds()) * 10 ** 9
H = DAY // 24
def P(days=91, R=4, **k): return Params(2, 21184, days, 4, R=R, **k)
def S(m, a, c, *f): return tuple(m.st[a][c][x] for x in f)
def L(m, a, *f): return tuple(m.le[a][x] for x in f)
B = lambda amt, ts='2028-01-01T15:15': (T(ts), 'buy', 0, 0, amt)

# 1-3: vectors the text gives
for q, r, i in [(0, 10000, 0), (930000, 0, 0), (999, 3650, 0), (1000, 3650, 1), (364, 10000, 0), (365, 10000, 1),
                (3649999, 1, 0), (3650000, 1, 1), (310000, 2499, 212), (46 * 10 ** 17, 10000, 12602739726027397)]:
    eq('STMT-104', interest(q, r), i)
for t, w in zip([(-1, 0, 0), (0, 0, 0), (1, 0, 1), (2500, 0, 930), (30930, 0, 930), (163200, 0, 868), (163200, 0, 869),
                 (200000, 0, 3945), (615245, 3000, 12245), (9000, 2500, 6500), (5 * 10 ** 9, 65535, 49999999)],
                [0, 0, 1, 2500, 2500, 2500, 2501, 5945, 21397, 9000, 99999999]): eq('STMT-116', minimum(*t), w)
for t, w in zip([(-1, 2500), (0, 3000), (1, 3000), (100, 2500), (5000, 2500), (32500, 2500), (249999, 1), (250000, 1),
                 (250100, 0), (603000, 3000), (9999999900, 4100)],
                [0, 0, 1, 100, 2550, 2825, 2500, 2501, 2501, 9030, 99999999]): eq('STMT-060', minimum(*t), w)

# rules version 3: every worked example STMT-078 .. 100 of rules-specs.md, stream and expectation read from the text
def v3(path):
    n = 0
    for line in open(path, encoding='utf8'):
        k = re.match(r'- \[.\] \*\*NC-GYM-CARD-RULES-STMT-(\d+)\*\*', line)
        if not k or not 78 <= int(k[1]) <= 100: continue
        num = lambda x: int(x.replace(',', '').replace('−', '-'))
        g = {x: num(re.search('`%s = ([\\d,]+)`' % x, line)[1]) for x in
             ('A', 'START_DAY', 'DAYS', 'N', 'I', 'R', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT')}
        p = Params(g['A'], g['START_DAY'], g['DAYS'], g['N'], g['I'], g['R'], 1, g['LATE_FEE_FIRST'], g['LATE_FEE_REPEAT'])
        cyc, ts = re.search(r'cycle day (\d+), stamped ([\dT:-]+)Z', line).groups()
        opens = [(0, 1000000, int(cyc), 0, T(ts))] + ([(1, 1000000, int(cyc), 0, T(ts))] if 'for slot 2 with' in line else [])
        ev = []
        for day, sl, amt in re.findall(r'on ([\d-]+) at 09:30 an `AUTH_DECIDE` and an `AUTH_RECORD` for approval slot (\d+) \(([\d,]+) cents, issuer \d\) and at 15:15', line):
            a, j = divmod(int(sl) - p.approval(0, 0), p.N)
            ev.append((T(day + 'T15:15'), 'buy', a, j, num(amt)))
        for sl, amt, j, ts in re.findall(r'to slot (\d)(?: a `PAYMENT`)? of ([\d,]+) cents \(`payment_number` (\d+)\) at ([\dT:-]+)Z', line): ev.append((T(ts), 'pay', int(sl) - 3, int(j), num(amt)))
        for amt, j, ts in re.findall(r'a `PAYMENT` of ([\d,]+) cents \(`payment_number` (\d+)\) at ([\dT:-]+)Z', line): ev.append((T(ts), 'pay', 0, int(j), num(amt)))
        skip = [(T(x), T(y)) for x, y in re.findall(r'those after ([\dT:-]+)Z and before ([\dT:-]+)Z', line)]
        m = run(p, opens, ev, [t for t in range(p.START, p.END + 1, H) if not any(x < t < y for x, y in skip)])
        tab, exp = m.table(), line[line.index('after the TICK at `END_NS`'):]
        parts = re.split(r'in slot (\d+) ', exp)
        for sl, body in zip(parts[1::2], parts[2::2]):
            sl = int(sl)
            lay = AUTH_F if sl <= 2 else LEDGER_F if sl <= 4 else STMT_F
            r = unpack(lay, tab[64 * sl:64 * sl + 64])
            for f, v in re.findall(r'`(\w+)` ([−\d,]*\d)', body): eq('STMT-%s slot %d %s' % (k[1], sl, f), r[f], num(v)); n += 1
    print('rules version 3 examples: %d fields compared' % n)
if len(sys.argv) > 1: v3(sys.argv[1])

# A: nothing paid. 310,000 cents at 24.99 %, cycle day 1. Statement 0: 310,000, due 24 Jan, minimum 3,100, no interest.
hist = {}
m = run(P(), [(0, 10 ** 7, 1, 2499)], [B(310000)], hook=lambda m, t: hist.__setitem__(t, L(m, 0, 'interest_sum', 'grace', 'posted_balance', 'past_due')))
eq('A0', S(m, 0, 0, 'new_balance', 'interest_sum', 'flags', 'minimum_due', 'due_day'), (310000, 0, 0, 3100, 21207))
eq('A grace holds to the due day', hist[T('2028-01-24T23:00')], (0, 0, 310000, 0))
# due day closed: 310,000 x (21,207 + 1 - 21,185) = 310,000 x 23 = 7,130,000; fee min(3,000; 3,100)
eq('A due day', hist[T('2028-01-25T00:00')], (7130000, 2, 313000, 1))
eq('A fee in the next day', hist[T('2028-01-26T00:00')], (7443000, 2, 313000, 1))
# 25 Jan .. 1 Feb = 8 days x 313,000 = 2,504,000 -> 9,634,000 x 2,499 / 3,650,000 = 6,595.93 -> 6,595; minimum 3,195 + 3,000 + 6,595
eq('A1', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags', 'late_fee', 'minimum_due', 'payments', 'purchases'), (9634000, 319595, 3, 3000, 12790, 0, 0))
eq('A1 after the close', hist[T('2028-02-02T00:00')], (0, 1, 319595, 0))
# February cycle (2 Feb .. 1 Mar = 29 days): 23 x 319,595 (2 .. 24 Feb) + 6 x 323,695 (fee 4,100) = 7,350,685 + 1,942,170 = 9,292,855 -> 6,362
eq('A2', S(m, 0, 2, 'interest_sum', 'new_balance', 'flags', 'late_fee'), (9292855, 330057, 3, 4100))
eq('A no second reach back', hist[T('2028-02-25T00:00')], (7350685, 3, 323695, 1))
eq('A V', check(m.table(), P()), set()); eq('A V30', check_v30(m), [])
x = m.text(0, 2)
eq('A text', (x['apr'], x['balance_subject'], x['interest_period'], x['interest_ytd'], x['fees_ytd'], x['pay_by']), ('24.99%', 9292855, 6362, 6595 + 6362, 7100, '2028-03-24'))

# B: paid in full on the due day: no interest. C: one cent short: 1 x 23, then 1 cent for 8 days, and the mark.
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-01-24T23:59:59'), 'pay', 0, 0, 310000)])
eq('B', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags', 'minimum_due'), (0, 0, 0, 0)); eq('B grace', L(m, 0, 'grace', 'interest_sum'), (0, 0))
m = run(P(60), [(0, 10 ** 7, 1, 10000)], [B(310000), (T('2028-01-24T23:59:59'), 'pay', 0, 0, 309999)])
eq('C', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags', 'late_fee'), (31, 1, 2, 0)); eq('C grace', L(m, 0, 'grace', 'past_due'), (3, 1))
# D: paid in full one second late: interest on the whole 310,000 to the due day, on the fee after it (3,000 x 8)... 25 Jan is paid by its midnight
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-01-25T00:00:00'), 'pay', 0, 0, 310000)])
eq('D', S(m, 0, 1, 'interest_sum', 'flags', 'new_balance'), (7130000 + 24000, 3, 3000 + 7154000 * 2499 // 3650000))
# E: residual interest. A, then 319,595 paid on 10 Feb: grace mark clears only at the close of 1 March; interest for 2 .. 9 Feb = 8 x 319,595
m = run(P(), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-02-10T12:00'), 'pay', 0, 0, 319595)])
eq('E', S(m, 0, 2, 'interest_sum', 'flags', 'new_balance', 'minimum_due'), (2556760, 0, 1750, 1750))
# statement 2 (1,750, due 24 Mar) is not paid: grace was 0 again, so 1,750 x 23 + (1,750 + fee 1,750) x 7 days to 31 Mar
eq('E grace', L(m, 0, 'grace', 'interest_sum', 'posted_balance'), (2, 1750 * 23 + 3500 * 7, 3500))
# F: purchases of the grace cycle. 100,000 on 1 Jan, 50,000 on 10 Jan 12:00, statement 0 half paid on 20 Jan (50,000).
# 10 .. 24 Jan = 15 x 50,000 = 750,000; test 50,000 x 23 = 1,150,000; 25 Jan .. 1 Feb: 8 x 100,000
m = run(P(60), [(0, 10 ** 7, 1, 10000)], [B(100000), (T('2028-01-10T12:00'), 'buy', 0, 1, 50000), (T('2028-01-20T12:00'), 'pay', 0, 0, 50000)])
eq('F', S(m, 0, 1, 'interest_sum', 'purchases', 'payments', 'flags'), (2700000, 50000, 50000, 2)); eq('F V30', check_v30(m), [])
eq('F balance', S(m, 0, 1, 'new_balance', 'minimum_due'), (100000 + 7397, 1073 + 7397))
# G: same, statement 0 paid in full: the 750,000 + ... counted is thrown away at the close
seen = {}
m = run(P(60), [(0, 10 ** 7, 1, 10000)], [B(100000), (T('2028-01-10T12:00'), 'buy', 0, 1, 50000), (T('2028-01-20T12:00'), 'pay', 0, 0, 100000)],
        hook=lambda m, t: seen.__setitem__(t, L(m, 0, 'interest_sum', 'grace')))
eq('G before', seen[T('2028-02-01T00:00')], (22 * 50000, 0)); eq('G', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags'), (0, 50000, 0))
# H: credit balance, never negative sums
m = run(P(60), [(0, 10 ** 7, 1, 10000)], [(T('2028-01-01T12:00'), 'pay', 0, 0, 10000)])
eq('H', L(m, 0, 'posted_balance', 'interest_sum', 'grace'), (-10000, 0, 0))
# I: account 1 not open: clearing posts, no interest_sum
m = run(P(60), [(0, 10 ** 7, 1, 10000)], [(T('2028-01-03T12:00'), 'clear', 1, 0, 777)])
eq('I', L(m, 1, 'posted_balance', 'cycle_purchases', 'interest_sum'), (777, 777, 0))
# J: the exclusion. Daily TICKs at 01:00 only: 1,000 cleared 5 Jan 12:00 are posted by the step of 6 Jan 01:00, which closes 5 Jan and leaves them out
m = run(P(60), [(0, 10 ** 7, 20, 10000)], [(T('2028-01-05T12:00'), 'clear', 0, 0, 1000)], [21184 * DAY] + [(21185 + i) * DAY + H for i in range(6)])
eq('J', L(m, 0, 'interest_sum', 'cycle_purchases'), (1000, 1000))              # 6 Jan alone
m = run(P(60), [(0, 10 ** 7, 20, 10000)], [(T('2028-01-05T12:00'), 'clear', 0, 0, 1000)], [21184 * DAY] + [(21185 + i) * DAY for i in range(6)])
eq('J midnight', L(m, 0, 'interest_sum'), (2000,))                             # 5 and 6 Jan
# K: one step closes 1 .. 10 Jan at midnight of 11 Jan; cleared 1 Jan: counted for 10 Jan only (S = (d + 1) x DAY_NS)
m = run(P(60), [(0, 10 ** 7, 20, 10000)], [(T('2028-01-01T12:00'), 'clear', 0, 0, 1000)], [21184 * DAY, 21194 * DAY])
eq('K', L(m, 0, 'interest_sum'), (1000,))
# M: a step that closes due day and closing day. No TICK between 24 Jan 23:00 and 2 Feb 00:00. Same as A but for nothing: no purchase in the gap
gap = lambda p, x, y: [t for t in range(p.START, p.END + 1, H) if not T(x) < t < T(y)]
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000)], gap(P(60), '2028-01-24T23:00', '2028-02-02T00:00'))
eq('M', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags'), (9634000, 319595, 3))
# N: with 310,000 paid on 26 Jan inside that gap the same step credits it before the test: passed (SETTLE-104)
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-01-26T12:00'), 'pay', 0, 0, 310000)], gap(P(60), '2028-01-24T23:00', '2028-02-02T00:00'))
eq('N', S(m, 0, 1, 'interest_sum', 'new_balance', 'flags'), (0, 0, 0))
# O: statement cut late: 1 Jan closes in the step of 15 Jan, due 24 Feb, next close 1 Feb: never tested, not failed (SETTLE-103)
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000)], gap(P(60), '2028-01-01T23:00', '2028-01-15T00:00'))
eq('O', S(m, 0, 0, 'cut_day', 'due_day') + S(m, 0, 1, 'interest_sum', 'flags', 'late_fee', 'previous_balance'), (21198, 21238, 0, 0, 0, 310000))
eq('O2', L(m, 0, 'grace', 'past_due'), (2, 1))
# Q: cut late and still tested: cycle day 28, closes 28 Jan in the step of 1 Feb: cut 21,215, due 23 Feb = 21,237, 23 days of 1,000, not 26
m = run(P(60), [(0, 10 ** 7, 28, 10000)], [(T('2028-01-05T12:00'), 'clear', 0, 0, 1000)], gap(P(60), '2028-01-28T23:00', '2028-02-01T00:00'))
eq('Q', S(m, 0, 0, 'closing_day', 'cut_day', 'due_day') + S(m, 0, 1, 'interest_sum',), (21211, 21215, 21237, 23000 + 5 * 2000))

# acceptance
def op(R, rate, b65=0, tail=b''):
    s = Stream(P(R=R)); r = s.open(0, 1000, 5, rate, None, tail, b65); return r, s.m.au[0].rate, s.m.au[0].status
eq('rate 10,000', op(4, 10000), ('ok', 10000, 1)); eq('rate 10,001', op(4, 10001), ((11, 0), 0, 0)); eq('rate 0', op(4, 0), ('ok', 0, 1))
eq('byte 65', op(4, 5, 1), ((11, 0), 0, 0)); eq('byte 68', op(4, 5, 0, b'\1'), ((11, 0), 0, 0)); eq('byte 127', op(4, 5, 0, bytes(59) + b'\1'), ((11, 0), 0, 0))
eq('R 3 with a rate', op(3, 1), ((11, 0), 0, 0)); eq('R 3 without', op(3, 0), ('ok', 0, 1))
s = Stream(P()); s.open(0, 1000, 5, 700); s.open(0, 1000, 5, 900); eq('AUTH-056', s.m.au[0].rate, 700)
for bad in (dict(R=0), dict(R=5), dict(FIRST=65536), dict(REPEAT=-1), dict(RUN_TAG=0)):
    try: P(**bad); eq('refuse %s' % bad, 'accepted', 'refused')
    except Refused: eq('refuse', 1, 1)
b = Stream(Params(2, 21184, 60, 4, R=2)); b.seq = 8
r = b.raw(1832351400000000000, 1, 0xA0, 3, 5, 10000, struct.pack('<IH', 1, 0))
eq('WIRE-135/136', (r[:64].hex(), crc(r)), ('09000000000000000090b0dce3d16d1903000000050001a010270000000000000000000000000000efcdb29701000000' + '0' * 32, 0x97B2CDEF))
eq('WIRE-099', crc(bytes.fromhex('f00300000000000000f0191813a566192a000000020001a03930000000000000000000000000000068c01b980100000000000000000000000000000000000000' '2a000000c03400004d00000023150200') + bytes(48)), 0x981BC068)

# properties over random streams
def rnd(rng, R, rates, hourly=False, alt=()):
    days = rng.choice([45, 91, 130, 250]); p = Params(3, rng.choice([21184, 21200, 20850, 21230]), days, 12, R=R)
    st = Stream(p, alt); base = p.START
    opens = [(a, rng.choice([5000, 10 ** 6, 10 ** 8 - 1]), rng.randint(1, 28), rng.choice(rates), p.OPEN) for a in range(3) if rng.random() < .9]
    ev = []
    for _ in range(rng.randint(5, 30)):
        t = p.START + rng.randrange(days * DAY); a = rng.randrange(3)
        ev.append((t, rng.choice(['buy', 'clear']), a, rng.randrange(12), rng.choice([1, 100, 2500, 30000, rng.randint(1, 10 ** 6)])))
    for a in range(3):
        for k, t in enumerate(sorted(rng.randrange(days * DAY) for _ in range(rng.randint(0, days // 20)))):
            ev.append((p.START + t, 'pay', a, k, rng.choice([1, 2500, 30000, rng.randint(1, 10 ** 6)])))
    if hourly: ticks = range(p.START, p.END + 1, DAY // 4)
    else: ticks = sorted({p.START} | {p.START + rng.randrange(days * DAY) // H * H for _ in range(rng.choice([3, 12, days, 3 * days]))} | {p.START + rng.randrange(days) * DAY for _ in range(days // 2)} | {p.END})
    return p, opens, ev, ticks
fails = v30 = other = charged = 0
def mask(tab, p):
    b = bytearray(tab)
    for a in range(p.A):
        k = 64 * p.ledger(a); b[k + 40:k + 48] = bytes(8); b[k + 57] = 0
        for c in range(p.C): k = 64 * p.statement(a, c); b[k + 56:k + 64] = bytes(8); b[k + 41] &= 0xFD
    return bytes(b)
for seed in range(400):
    p, o, e, t = rnd(random.Random(seed), 4, [0, 1, 1999, 2499, 10000], seed % 2 == 0)
    probs = set()
    m = run(p, o, e, t, hook=lambda m, _: probs.update(check(m.table(), p)) if random.random() < .05 else None)
    probs |= check(m.table(), p)
    if probs: fails += 1; print('seed', seed, probs)
    if seed % 2 == 0 and check_v30(m): v30 += 1; print('V30 seed', seed, check_v30(m)[:2])
    charged += any(x.interest_sum for r in m.st for x in r)
    p3 = Params(p.A, p.START_DAY, p.DAYS, p.N, R=3); o0 = [x[:3] + (0,) + x[4:] for x in o]
    m3, m4 = run(p3, o0, e, t), run(p, o0, e, t)
    if m3.table() != mask(m4.table(), p) or m3.egress != m4.egress or m3.dlq != m4.dlq: other += 1; print('WIRE-151 seed', seed)
eq('V2..V29 on 400 random streams', fails, 0); eq('V30 on 200 of them', v30, 0); eq('WIRE-151 on 400', other, 0)
print('random streams with a charged statement:', charged)

# WIRE-162: largest balance and sum: 65,535 clearings of 99,999,999 on day one, 100 %, 3,660 days, TICK at every midnight
p = Params(1, 21184, 3660, 65535, I=1, R=4, FIRST=65535, REPEAT=65535)
for cyc in (1, 28):
    s = Stream(p); s.open(0, 1, cyc, 10000); s.tick(p.START); top = 0
    for n in range(65535): s.leg(4, 0, n, MAXAMT, p.START)
    for d in range(1, 3661): s.tick(p.START + d * DAY); top = max(top, s.m.le[0].interest_sum)
    pb = s.m.le[0].posted_balance
    print('cycle day', cyc, 'posted_balance', pb, 'of 2^58 = %d;' % 2 ** 58, 'largest interest_sum', top, 'of 2^63')
    eq('WIRE-162', pb < 2 ** 58 and top < 2 ** 63 and top * 10000 > 2 ** 64, True)
print('%d checks equal, %d not equal' % (OK, BAD)); sys.exit(BAD > 0)
