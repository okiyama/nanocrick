#!/usr/bin/env python3
"""tests3.py [--write DIR]: the worked cases F0 to F20 of RD 10.3 (by hand from the design) and every worked line of
RS (SETTLE-077 to 090, STMT-065 to 100: stream and values read from the words of the line). Reports, does not stop."""
import re
import sys
import datetime
import oracle as o
import rand3
from oracle import AUTH, LEDGER, STATEMENT, rd

SPECS = '/home/julian/projects/nanocrick-m-a6/docs/intent/gym/card-year/rules/rules-specs.md'
SEC, HOUR, DAY = 10**9, 3600 * 10**9, o.DAY_NS
wrong, checked = [], 0


def T(y, mo, d, h=0, mi=0, s=0):
    return (datetime.date(y, mo, d).toordinal() - 719_163) * DAY + (h * 3600 + mi * 60 + s) * SEC


def check(case, where, got, want):
    global checked
    checked += 1
    if got != want:
        wrong.append((case, where, got, want))


class Run:
    def __init__(self, name, start, days, opens, requests, pays, fees=(3_000, 4_100), gaps=(), full=False, A=2, N=4, I=4):
        self.name = name
        m = self.m = o.Model(A, start, days, N, I, 3, 77, full, *fees)
        T0, q = start * DAY, []
        for slot, limit, cd, ts in opens:
            q.append((ts, 5, rand3.make(1, 0, ts, slot, 1, limit, bytes([cd]))))
        for ts, clear_ts, h, x, issuer in requests:
            a = (h - m.approval0) // N
            tail = rand3.u(4, 1 + a, h, 0) + rand3.u(2, 0, issuer)
            q += [(ts, 5, rand3.make(1, 0, ts, 1 + a, 2, x, tail)), (ts, 6, rand3.make(1, 0, ts, h, 3, x, tail)),
                  (clear_ts, 5, rand3.make(1, 0, clear_ts, h, 4, x, tail))]
        for slot, x, number, ts in pays:
            q.append((ts, 5, rand3.make(1, 0, ts, slot, 5, x, rand3.u(4, slot - A) + rand3.u(2, number))))
        epoch = 0
        for k in range(days * 24 + 1):
            t = T0 + k * HOUR
            if not any(lo < t < hi for lo, hi in gaps):
                q.append((t, 0, rand3.make(0xFC, k, t)))
                if k % 24 == 0:
                    epoch += 1
                    q.append((t, 1, rand3.make(0xFF, epoch, t)))
        q.sort(key=lambda e: e[:2])
        self.records = [bytes(r) for _, _, r in q] + [bytes(rand3.make(0xFE, 0, 0))]
        self.ticks, self.sent = {}, 0
        for r in self.records:
            e, d, _ = m.push(r)
            assert d is None, (name, r.hex())
            self.sent += e is not None
            if r[22] == 0xFC:
                self.ticks[rd(r, 0, o.RECORD['timestamp_ns'])] = bytes(m.table)
        self.end = T0 + days * DAY
        self.args = dict(A=A, start_day=start, days=days, N=N, I=I, records=self.records, fees=fees, label=name)

    def at(self, t, slot, **fields):
        table = self.ticks[t]
        kind = {'AUTH': AUTH, 'LEDGER': LEDGER, 'STATEMENT': STATEMENT}[self.m.kind_of(slot)]
        for f, v in fields.items():
            if f == 'ytd':
                continue
            check(self.name, (datetime.datetime.fromtimestamp(t // SEC, datetime.UTC).isoformat()[:16], slot, f),
                  rd(table, slot * 64, kind[f]), v)


# ------------------------------------------------------------------------------------------- by hand, from the design

J1 = 21_184
S = lambda c: 5 + c


def plain(name, purchase, start=J1, days=60, pays=(), cd=1, second=(), **kw):
    t0 = start * DAY
    C = o.Model(2, start, days, 4, 4, 3, 1).C
    h = 5 + 2 * C
    req = [(t0 + 9 * HOUR + HOUR // 2, t0 + 15 * HOUR + HOUR // 4, h, purchase, 1)] if purchase else []
    req += [(t0 + d * DAY + 9 * HOUR + HOUR // 2, t0 + d * DAY + 15 * HOUR + HOUR // 4, h + 1 + k, x, 1)
            for k, (d, x) in enumerate(second)]
    r = Run(name, start, days, [(1, 1_000_000, cd, t0 - HOUR)], req,
            [(3, x, k, t) for k, (x, t) in enumerate(pays)], **kw)
    check(name, 'approved', r.sent, len(req))
    # the general sentences of 10.3
    t = r.ticks[r.end]
    for c in range(C):
        late = c > 0
        if name not in ('F15',) and late:
            r.at(r.end, S(c), purchases=0, purchase_count=0)
        if late:
            r.at(r.end, S(c), previous_balance=rd(t, S(c - 1) * 64, STATEMENT['new_balance']))
    r.at(r.end, S(0), previous_balance=0, late_fee=0, flags=0, purchases=purchase or 0, purchase_count=1 if purchase else 0,
         payments=10_000 if name == 'F7' else 0)
    for tick, table in r.ticks.items():                          # open_to_buy is 1,000,000 - posted_balance
        d, h16 = divmod(tick - t0, DAY)
        if tick < t0 + 16 * HOUR or name == 'F15' and d == 2 and 10 * HOUR <= h16 <= 15 * HOUR:
            continue
        if rd(table, 64, AUTH['open_to_buy']) != 1_000_000 - rd(table, 192, LEDGER['posted_balance']):
            wrong.append((name, ('open_to_buy', tick), rd(table, 64, AUTH['open_to_buy']), None))
    if purchase:
        r.at(t0 + 10 * HOUR, 1, open_to_buy=1_000_000 - purchase)
    r.at(r.end, 3, cycle_purchases=0, cycle_payments=0, payments_window=0)
    return r


def ends(r, past_due, fee, balance, slot=3):
    r.at(r.end, slot, past_due=past_due, cycle_late_fee=fee, posted_balance=balance)


def ytd(r, values, a=0):
    for c, v in enumerate(values):
        if v is not None:
            check(r.name, ('year to date', c), r.m.year_to_date(a, c), v)


def by_hand(full):
    runs = []

    def new(*a, **k):
        r = plain(*a, full=full, **k)
        runs.append(r)
        return r
    r = new('F0', 600_000, days=91)
    r.at(T(2028, 1, 2), S(0), new_balance=600_000, late_fee=0, minimum_due=6_000, due_day=21_207, flags=0)
    r.at(T(2028, 1, 25), 3, past_due=1, cycle_late_fee=3_000, posted_balance=603_000, cycle_purchases=0)
    r.at(T(2028, 1, 25), 1, open_to_buy=397_000)
    r.at(T(2028, 2, 2), S(1), previous_balance=600_000, purchases=0, payments=0, late_fee=3_000, new_balance=603_000,
         minimum_due=9_030, closing_day=21_215, due_day=21_238, purchase_count=0, flags=1)
    r.at(T(2028, 2, 2), 3, past_due=0, cycle_late_fee=0)
    r.at(T(2028, 2, 25), 3, past_due=1, cycle_late_fee=4_100, posted_balance=607_100)                            # F1
    r.at(T(2028, 3, 2), S(2), previous_balance=603_000, purchases=0, payments=0, late_fee=4_100, new_balance=607_100,
         minimum_due=10_171, closing_day=21_244, due_day=21_267, flags=1)
    r.at(T(2028, 3, 25), 3, cycle_late_fee=4_100, posted_balance=611_200)
    ytd(r, [0, 3_000, 7_100]); ends(r, 1, 4_100, 611_200)

    pays = [(10_000, T(2028, m, 20, 12)) for m in range(2, 8)]
    table = [(0, 3_000, 603_000, 9_030, 1), (10_000, 0, 593_000, 5_930, 0), (10_000, 0, 583_000, 5_830, 0),
             (10_000, 0, 573_000, 5_730, 0), (10_000, 0, 563_000, 5_630, 0), (10_000, 0, 553_000, 5_530, 0)]
    for name, count, more in (('F2', 5, [(0, 4_100, 557_100, 9_671, 1), (0, 4_100, 561_200, 9_712, 1)]),
                              ('F3', 6, [(10_000, 0, 543_000, 5_430, 0), (0, 3_000, 546_000, 8_460, 1)])):
        r = new(name, 600_000, days=274, pays=pays[:count])
        for c, row in enumerate(table + more, 1):
            r.at(T(2028, c + 1, 2), S(c), **dict(zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), row)))
        ytd(r, [None] * 7 + [7_100] if name == 'F2' else [None] * 8 + [6_000])
        ends(r, 1, 4_100, 565_300 if name == 'F2' else 550_100)

    JAN = lambda d, h=0, mi=0, s=0: T(2028, 1, d, h, mi, s)
    for name, buy, paid, s0, test, s1, end in (
            ('F4', 30_000, [], (30_000, 2_500), (1, 2_500, 32_500), (0, 2_500, 32_500, 2_825, 1), (1, 2_825, 35_325)),
            ('F5', 1_500, [], (1_500, 1_500), (1, 1_500, 3_000), (0, 1_500, 3_000, 2_500, 1), (1, 2_500, 5_500)),
            ('F6', 30_000, [(2_499, JAN(20, 12))], (30_000, 2_500), (1, 2_500, 30_001), (2_499, 2_500, 30_001, 2_800, 1), (1, 2_800, 32_801)),
            ('F7', 0, [(10_000, JAN(1, 15, 15))], (-10_000, 0), (0, 0, -10_000), (0, 0, -10_000, 0, 0), (0, 0, -10_000)),
            ('F8', 30_000, [(30_000, JAN(24, 23, 59, 59))], (30_000, 2_500), (0, 0, 0), (30_000, 0, 0, 0, 0), (0, 0, 0)),
            ('F9', 30_000, [(30_000, JAN(25, 0, 0, 1))], (30_000, 2_500), (1, 2_500, 32_500), (30_000, 2_500, 2_500, 2_500, 1), (1, 2_500, 5_000)),
            ('F9b', 30_000, [(30_000, JAN(25))], (30_000, 2_500), (1, 2_500, 32_500), (30_000, 2_500, 2_500, 2_500, 1), (1, 2_500, 5_000))):
        r = new(name, buy, pays=paid)
        r.at(JAN(2), S(0), new_balance=s0[0], minimum_due=s0[1])
        r.at(JAN(25), 3, past_due=test[0], cycle_late_fee=test[1], posted_balance=test[2])
        r.at(T(2028, 2, 2), S(1), **dict(zip(('payments', 'late_fee', 'new_balance', 'minimum_due', 'flags'), s1)))
        r.at(T(2028, 2, 25), 3, past_due=end[0], cycle_late_fee=end[1], posted_balance=end[2])
        ends(r, *end)
        if name[:2] == 'F9':
            r.at(JAN(25, 1), 3, past_due=1, cycle_late_fee=2_500, posted_balance=2_500)
    r = Run('F7-none', J1, 60, [(1, 1_000_000, 1, J1 * DAY - HOUR)], [], [], full=full)
    for c in (0, 1):
        r.at(r.end, S(c), new_balance=0, minimum_due=0, late_fee=0)
    ends(r, 0, 0, 0)

    for name, start, days, due, charge, close, feb5, mar6 in (
            ('F10-2027', 20_850, 59, 20_877, T(2027, 3, 1), 20_882, T(2027, 2, 6), T(2027, 3, 6)),
            ('F10-2028', 21_215, 60, 21_242, T(2028, 2, 29), 21_248, T(2028, 2, 6), T(2028, 3, 6))):
        r = new(name, 600_000, start=start, days=days, cd=5)
        r.at(feb5, S(0), new_balance=600_000, minimum_due=6_000, due_day=due)
        r.at(charge - HOUR, 3, past_due=0, cycle_late_fee=0)
        r.at(charge, 3, past_due=1, cycle_late_fee=3_000, posted_balance=603_000)
        r.at(mar6, S(1), closing_day=close, late_fee=3_000, new_balance=603_000, minimum_due=9_030, flags=1)
        ends(r, 1, 4_100, 607_100)

    r = new('F11', 600_000, start=21_458, days=123)
    for c, row in enumerate([(21_458, 0, 600_000, 6_000), (21_489, 3_000, 603_000, 9_030),
                             (21_519, 4_100, 607_100, 10_171), (21_550, 4_100, 611_200, 10_212)]):
        r.at(r.end, S(c), **dict(zip(('closing_day', 'late_fee', 'new_balance', 'minimum_due'), row)))
    for t, fee in ((T(2028, 10, 25), 3_000), (T(2028, 11, 25), 4_100), (T(2028, 12, 25), 4_100), (T(2029, 1, 25), 4_100)):
        r.at(t - HOUR, 3, cycle_late_fee=0); r.at(t, 3, cycle_late_fee=fee)
    ytd(r, [0, 3_000, 7_100, 4_100]); ends(r, 1, 4_100, 615_300)

    gap = [(JAN(24, 23), T(2028, 2, 2))]
    r = new('F12', 600_000, gaps=gap)
    r.at(T(2028, 2, 2), S(1), previous_balance=600_000, purchases=0, payments=0, late_fee=3_000, new_balance=603_000,
         minimum_due=9_030, closing_day=21_215, cut_day=21_216, due_day=21_238, purchase_count=0, flags=1)
    r.at(T(2028, 2, 2), 3, past_due=0, cycle_late_fee=0, posted_balance=603_000)
    check('F12', 'S1 as in F0', r.ticks[T(2028, 2, 2)][S(1) * 64:S(2) * 64], runs[0].ticks[T(2028, 2, 2)][S(1) * 64:S(2) * 64])
    ends(r, 1, 4_100, 607_100)
    r = new('F13', 600_000, gaps=gap, pays=[(6_000, JAN(26, 12))])
    r.at(T(2028, 2, 2), S(1), payments=6_000, late_fee=0, new_balance=594_000, minimum_due=5_940, flags=0)
    ends(r, 1, 3_000, 597_000)
    r = new('F14', 600_000, fees=(0, 4_100))
    r.at(JAN(25), 3, past_due=1, cycle_late_fee=0)
    r.at(T(2028, 2, 2), S(1), flags=1, late_fee=0, new_balance=600_000, minimum_due=6_000)
    r.at(T(2028, 2, 25), 3, past_due=1, cycle_late_fee=0, posted_balance=600_000); ends(r, 1, 0, 600_000)
    r = new('F15', 30_000, second=[(2, 600_000)])
    r.at(JAN(25), 3, cycle_late_fee=2_500)
    r.at(JAN(3, 10), 1, open_to_buy=370_000); r.at(JAN(3, 15), 1, open_to_buy=370_000)
    r.at(T(2028, 2, 2), S(1), purchases=600_000, purchase_count=1, late_fee=2_500, new_balance=632_500, minimum_due=8_825)
    r.at(T(2028, 2, 25), 3, cycle_late_fee=4_100, posted_balance=636_600); ends(r, 1, 4_100, 636_600)

    q = [(JAN(1, 9, 30), JAN(1, 15, 15), h, 600_000, i) for h, i in ((9, 1), (13, 2))]
    r = Run('F16', J1, 60, [(s, 1_000_000, 1, J1 * DAY - HOUR) for s in (1, 2)], q, [(4, 10_000, 0, JAN(20, 12))], full=full)
    runs.append(r)
    r.at(JAN(25), 3, cycle_late_fee=3_000); r.at(JAN(25), 4, cycle_late_fee=0, past_due=0)
    r.at(T(2028, 2, 2), 8, payments=10_000, late_fee=0, new_balance=590_000, minimum_due=5_900)
    r.at(T(2028, 2, 25), 3, cycle_late_fee=4_100); r.at(T(2028, 2, 25), 4, cycle_late_fee=3_000, posted_balance=593_000)
    ends(r, 1, 4_100, 607_100); ends(r, 1, 3_000, 593_000, 4)

    r = new('F17', 600_000, days=61, gaps=[(JAN(24, 23), T(2028, 3, 2))])
    r.at(r.end, S(1), cut_day=21_245, due_day=21_267, late_fee=3_000, new_balance=603_000, minimum_due=9_030, flags=1)
    r.at(r.end, S(2), cut_day=21_245, due_day=21_267, late_fee=0, new_balance=603_000, minimum_due=6_030, flags=0)
    check('F17', 'last TICK', r.end, T(2028, 3, 2)); ends(r, 0, 0, 603_000)
    r = new('F18', 600_000, gaps=[(JAN(1, 23), JAN(15)), (JAN(31, 23), T(2028, 2, 26))])
    r.at(JAN(15), S(0), cut_day=21_198, due_day=21_238)
    r.at(T(2028, 2, 26), S(1), cut_day=21_240, due_day=21_267); r.at(T(2028, 2, 26), 3, posted_balance=600_000, past_due=0)
    ends(r, 0, 0, 600_000)
    r = new('F19', 600_000, start=21_458, days=123, cd=28)
    for c, (d, fee) in enumerate(((21_485, 0), (21_516, 3_000), (21_546, 4_100), (21_577, 4_100))):
        r.at(r.end, S(c), closing_day=d, late_fee=fee)
    check('F19', 'S2 due in 2029', o.datetime.date.fromordinal(719_163 + rd(r.m.table, 7 * 64, STATEMENT['due_day'])).year, 2029)
    ytd(r, [0, 3_000, 7_100, 4_100]); ends(r, 0, 0, 611_200)
    r = new('F20', 600_000, days=274, fees=(3_000, 0))
    r.at(r.end, S(1), late_fee=3_000, new_balance=603_000)
    for c in range(2, 8):
        r.at(r.end, S(c), late_fee=0, new_balance=603_000, minimum_due=6_030, flags=1)
    r.at(r.end, S(8), late_fee=3_000, new_balance=606_000, minimum_due=9_060, flags=1); ends(r, 1, 0, 606_000)
    return runs


# --------------------------------------------------------------------------- the lines of the requirements, by machine

def from_lines(full):
    text = open(SPECS, encoding='utf-8').read().replace('`', '').replace('\u2212', '-')
    text = re.sub(r'(?<=\d),(?=\d{3})', '', text)
    iso = lambda s: (lambda d: T(d.year, d.month, d.day, d.hour, d.minute, d.second))(datetime.datetime.fromisoformat(s.rstrip('Z')))
    stamp = r'(\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d)?Z)'
    n = 0
    for line in re.findall(r'\*\*(?:NC-[A-Z-]*?)?((?:SETTLE|STMT)-\d+\*\*.*LATE_FEE_FIRST = \d+ and LATE_FEE_REPEAT = \d+, when the stream.*)', text):
        name = line.split('*')[0]
        number = int(name[-3:])
        stream, shall = line.split(' shall, after the TICK at ', 1) if ' shall, after the TICK at ' in line else (line, None)
        if shall is None:                                             # STMT-075, STMT-101: statements shown as text
            stream, totals = re.split(r'program of the card year that shows', line)
            shall = None
        P = {k: int(v) for k, v in re.findall(r'(DAYS|START_DAY|LATE_FEE_FIRST|LATE_FEE_REPEAT|\bA|\bN|\bI) = (\d+)', stream)}
        T0 = P['START_DAY'] * DAY
        limit, cd, ts = re.search(r'ACCOUNT_OPEN for slot 1 \(credit limit (\d+), cycle day (\d+), stamped ' + stamp, stream).groups()
        opens = [(1, int(limit), int(cd), iso(ts))] + ([(2, int(limit), int(cd), iso(ts))] if 'ACCOUNT_OPEN for slot 2 with' in stream else [])
        gaps = [(iso(a), iso(b)) for a, b in re.findall(r'those after ' + stamp + ' and before ' + stamp, stream)]
        gaps += [(iso(a), iso(b)) for a, b in re.findall(r'full hour up to ' + stamp + r', and again one at ' + stamp, stream)]
        req = []
        for day, h, x, i, h2, x2 in re.findall(r'on (the first day of the range|\d{4}-\d\d-\d\d) at 09:30 an AUTH_DECIDE and an AUTH_RECORD for approval slot (\d+) \((\d+) cents, issuer (\d+)\) and at 15:15 a CLEARING for approval slot (\d+) \((\d+) cents\)', stream):
            assert (h, x) == (h2, x2)
            t = T0 if day.startswith('the') else iso(day + 'T00:00Z')
            req.append((t + 9 * HOUR + HOUR // 2, t + 15 * HOUR + HOUR // 4, int(h), int(x), int(i)))
        pays = [(int(s), int(x), int(k), iso(t)) for s, x, k, t in re.findall(r'PAYMENT to slot (\d+) of (\d+) cents \(payment_number (\d+)\) at ' + stamp, stream)]
        pays += [(3, int(x), int(k), iso(t)) for x, k, t in re.findall(r'a PAYMENT of (\d+) cents \(payment_number (\d+)\) at ' + stamp, stream)]
        many = re.search(r'PAYMENT records to slot 3 of (.*?) with payment_number', stream)
        if many:
            pays += [(3, int(x), k, iso(t)) for k, (x, t) in enumerate(re.findall(r'(\d+) cents at ' + stamp, many[1]))]
        assert len(req) == stream.count('AUTH_DECIDE'), name
        assert bool(pays) != ('and no PAYMENT, ' in stream or ('no PAYMENT to slot' in stream and name != 'STMT-096')), name
        r = Run(name, P['START_DAY'], P['DAYS'], opens, req, pays, (P['LATE_FEE_FIRST'], P['LATE_FEE_REPEAT']), gaps, full, P['A'], P['N'], P['I'])
        n += 1
        if shall is None:
            want = [int(x) for x in re.search(r'calendar year to date ([-\d, and]+) cents', totals)[1].replace('and', ',').replace(',', ' ').split()]
            assert len(want) == 4
            ytd(r, want)
            fees = re.search(r'\(u16 at byte 42\) (\d+), (\d+), (\d+) and (\d+), shall', totals)
            for c, fee in enumerate(fees.groups() if fees else ()):
                r.at(r.end, 5 + c, late_fee=int(fee))
            for c, d in enumerate(re.findall(r'\d{4}-\d\d-\d\d', totals)):
                r.at(r.end, 5 + c % 4, **{'closing_day' if c < 4 else 'due_day': iso(d + 'T00:00Z') // DAY})
            continue
        when, rest = re.match(r'(END_NS|' + stamp + ')(.*)', shall).group(1, 3)
        pieces = re.split(r'in slot (\d+) ', re.sub(r'\(case.*', '', rest))
        before = checked
        for slot, body in zip(pieces[1::2], pieces[2::2]):
            fields = {f: int(v) for f, v in re.findall(r'([a-z_]+) (-?\d+)', body)}
            assert fields and all(f in LEDGER or f in STATEMENT or f in AUTH for f in fields), (name, fields)
            r.at(r.end if when == 'END_NS' else iso(when), int(slot), **fields)
        assert checked - before >= 4, name
    return n


def table_060():
    for b, f, want in ((-1, 2_500, 0), (0, 3_000, 0), (1, 3_000, 1), (100, 2_500, 100), (5_000, 2_500, 2_550),
                       (32_500, 2_500, 2_825), (249_999, 1, 2_500), (250_000, 1, 2_501), (250_100, 0, 2_501),
                       (603_000, 3_000, 9_030), (9_999_999_900, 4_100, 99_999_999)):
        check('STMT-060', (b, f), o.minimum_payment(b, f), want)


if __name__ == '__main__':
    for full in (False, True):
        runs = by_hand(full)
        table_060()
        hand = checked
        n = from_lines(full)
        print(f'full scan {full}: {len(runs) + 1} runs by hand, {n} lines by machine, {checked} values so far, {len(wrong)} differ')
    for w in wrong[:60]:
        print('DIFFERS', *w)
    if '--write' in sys.argv:
        out = sys.argv[sys.argv.index('--write') + 1]
        for r in runs:
            rand3.write_run(f'{out}/{r.name.lower()}', **r.args | {'label': r.name.lower()})
    sys.exit(bool(wrong))
