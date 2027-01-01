"""Reads payments-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:", the expectations from the table of statements and from the lines "After the TICK at"."""
import datetime
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import interest_examples as eight
import pay_a as A
from pay_a import DAY_NS, NS, crc, interest, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/payments-examples.md')
BASE = dict(R=A.R_PAYMENTS, A=2, START_DAY=21_184, DAYS=60, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0, HOLD_DAYS=7)
HOUR = 3_600 * NS
MONTHS = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
AT, NUM = r'(\d+ \w+(?: \d{4})? \d+:\d\d(?::\d\d)?)', r'(−?\d+(?:,\d{3})*)'
COLUMNS = 'purchases', 'payments', 'late_fee', 'interest_sum', 'interest', 'new_balance', 'minimum_due', 'flags'
play, table = eight.play, eight.seven.table
num = lambda s: int(s.replace(',', '').replace('−', '-'))
RUNS = {}


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def named(k):
    return next(s for s in sections() if s.startswith(f'P{k}:'))


def day_of(s, par):
    """The first day with this day and month that is not before the day before the range."""
    d, mo, *y = s.split()
    if y and ':' not in y[0]:
        return (datetime.date(int(y[0]), 1 + MONTHS.index(mo), int(d)) - datetime.date(1970, 1, 1)).days
    first = datetime.date(1970, 1, 1) + datetime.timedelta(par['START_DAY'] - 1)
    for y in range(first.year, first.year + 3):
        if (int(d), mo) != (29, 'Feb') or y % 4 == 0:
            day = datetime.date(y, 1 + MONTHS.index(mo), int(d))
            if day >= first and (day - first).days <= par['DAYS'] + 1:
                return (day - datetime.date(1970, 1, 1)).days
    raise ValueError(s)


def when(s, par):
    h, mi, sec = (s.split()[-1] + ':00').split(':')[:3]
    return day_of(s, par) * DAY_NS + (int(h) * 3_600 + int(mi) * 60 + int(sec)) * NS


def records(sec, R=None):
    """The line "Run:" -> (parameters, records, epochs after which the process ends)."""
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    head, rest = line.split('Purchases:')
    buys, pays = rest.split('Payments:')
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', head) if k != 'C'}}
    if R:
        par['R'] = R
    if 'late fees' in head:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, re.search(r'late fees ([\d,]+) and ([\d,]+\d)', head).groups())
    g, ev = A.Model(**par), []
    got = lambda word, other: num(m[1]) if (m := re.search(word + r' ([\d,]*\d)', head)) else other
    put = lambda t, *made: ev.extend((t, 2, r) for r in made)
    opened = re.search(f'opened {AT}', head)
    for acc in 1, 2:
        t = when(opened[1], par) if opened and acc == 1 else g.START_NS - HOUR
        put(t, A.OPENRATE(acc, got('limit', 1_000_000), got('cycle day', 1), got('rate', 3_650), t))
    for n, text in enumerate(t for t in buys.strip().rstrip('.').split('; ') if t != 'none'):
        only, x, t = re.fullmatch(f'(request )?{NUM} at {AT}', text).groups()
        t, h = when(t, par), g.P0 + n
        put(t, A.DECIDE(1, h, num(x), t), A.RECORD(1, h, num(x), t))
        if not only:
            put(t, A.PART(1, h, num(x), t))
    pays, *more = re.split(r'\. (?=[A-Z])', pays.strip().rstrip('.'))
    ends, late = [], {}
    for text in more:
        if text.startswith('Return'):
            acc, n, x, s, t = re.fullmatch(f'Return (?:to account (1) )?of {NUM}: {NUM} of {AT}, at {AT}', text).groups()
            put(when(t, par), A.RETURN(g, 2 if acc else 1, num(n), num(x), when(s, par), when(t, par)))
        elif text.startswith('No TICK'):
            gap = [when(s, par) for s in re.fullmatch(f'No TICK after {AT} and before {AT}', text).groups()]
        elif text.startswith('The TICK'):
            late.update([[when(s, par) for s in re.fullmatch(f'The TICK of {AT} comes at {AT}', text).groups()]])
        else:
            ends = [when(s, par) // DAY_NS - par['START_DAY'] + 1 for s in re.fullmatch(f'The process ends after the CHECKPOINTs of {AT} and {AT}', text).groups()]
    gap = gap if 'No TICK' in line else (0, 0)
    for text in pays.split('; '):
        if text == 'none':
            continue
        if ' from number ' in text:
            k, x, n, t = re.fullmatch(f'{NUM} of {NUM} from number {NUM} at {AT}', text).groups()
            put(when(t, par), *(A.PAYMENT(g, 1, num(n) + i, num(x), when(t, par)) for i in range(num(k))))
            continue
        n, x, t, rest = re.fullmatch(f'{NUM}: {NUM} at {AT}((?:, (?:back|again|arrives) {AT})*)', text).groups()[:4]
        t, stream = when(t, par), None
        rec = A.PAYMENT(g, 1, num(n), num(x), t)
        for word, s in re.findall(f'(back|again|arrives) {AT}', rest):
            s = when(s, par)
            if word == 'back':
                put(s, A.RETURN(g, 1, num(n), num(x), t, s))
            elif word == 'again':
                put(s, rec)
            else:
                stream = s
        put(t if stream is None else stream, rec)
    for t in range(g.START_NS, g.END_NS + 1, DAY_NS):
        if not gap[0] < t < gap[1]:
            at = late.get(t, t)
            ev += [(at, 0, A.TICK(at)), (at, 1, A.CHECKPOINT(1 + t // DAY_NS - par['START_DAY'], at))]
    ev.sort(key=lambda e: e[:2])
    return par, [e[2] for e in ev], ends


class Run:
    def __init__(self, make, sec):
        par, recs, ends = records(sec)
        self.par, self.recs, self.at, self.g = par, recs, {}, A.Model(**par)
        times = {when(s, par) for s in re.findall(f'After the TICK at {AT}', sec)}

        def seen(m, i, told):
            if recs[i][22] == 0xFC and u(recs[i], 8, 8) in times:
                self.at[u(recs[i], 8, 8)] = table(m)
        R = par['R']
        self.barriers, self.end, self.egress, self.dlq = play(make, par, recs, [(R, e) for e in ends] + [(R, None)], seen)
        self.whole = play(make, par, recs, [(R, None)]) if ends else None

    def get(self, h, f, t=None):
        o, n, s = A.F[self.g.kind(h)][f]
        return int.from_bytes((self.end if t is None else self.at[t])[64 * h + o:64 * h + o + n], 'little', signed=bool(s))

    def slot(self, name):
        a = 1 if name.startswith('account 1 ') else 0
        word, *n = name.replace('account 1 ', '').split()
        g = self.g
        return {'LEDGER': 1 + g.A + a, 'AUTH': 1 + a}.get(word) or (g.Y0 + a * (g.PLACES + 1) + num(n[0]) if word == 'payment' else g.P0 + a * g.N + num(n[0]))


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'P(\d+)', sec)[1])

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if not re.search(r'^Run: ', sec, re.M):
        return of_records(k, sec, make, cmp) or (count, err)
    if (make, sec) not in RUNS:
        RUNS[make, sec] = Run(make, sec)
    r = RUNS[make, sec]
    par, g = r.par, r.g
    cmp('C', g.C, int(re.search(r'`C = (\d+)`', sec)[1]))
    cmp('dead letters', len(r.dlq), 0)
    rows = {int(c): (closes, cut, cells) for c, closes, cut, cells in re.findall(r'^\| S(\d+) \((\d+ \w+(?: \d{4})?)(?:, cut (\d+ \w+))?\) \|(.*)\|$', sec, re.M)}
    if '| Statement |' in sec:
        heads = re.search(r'^\| Statement \|(.*)\|$', sec, re.M)[1]
        cmp('column heads', tuple(h.strip(' `*') for h in heads.split('|')), COLUMNS)
        prev = 0
        for c in range(r.get(1 + g.A, 'cycles_closed')):
            h = g.S0 + c
            have = [interest(r.get(h, 'interest_sum'), r.get(1, 'rate')) if f == 'interest' else r.get(h, f) for f in COLUMNS]
            if c in rows:
                closes, cut, cells = rows[c]
                for f, x, y in zip(COLUMNS, have, cells.split('|'), strict=True):
                    cmp((c, f), x, num(y.strip()))
                cmp((c, 'days'), (r.get(h, 'closing_day'), r.get(h, 'cut_day')), (day_of(closes, par), day_of(cut, par) if cut else day_of(closes, par) + 1))
            else:
                cmp((c, 'without a row'), have, [0] * 8)
            cmp((c, 'previous'), r.get(h, 'previous_balance'), prev)
            prev = r.get(h, 'new_balance')
        cmp('rows', max(rows) < r.get(1 + g.A, 'cycles_closed'), True)
    for t, name, text in re.findall(f'^After the TICK at {AT}, ([\\w ]+): (.*)$', sec, re.M):
        for f, w in re.findall(f'`(\\w+)` {NUM}', text):
            cmp((t, name, f), r.get(r.slot(name), f, when(t, par)), num(w))
    if r.whole:
        cmp('equal to the run without a restart', (r.barriers, r.end, r.egress, r.dlq), r.whole)
        if k == 50:
            cmp('equal to P3', r.end, Run(make, named(3)).end)
    if m := re.search(r'^Charged in all: interest ([\d,]+), late fees ([\d,]+)\.$', sec, re.M):
        cmp('charged in all', (charged(r), sum(r.get(g.S0 + c, 'late_fee') for c in range(13))), (num(m[1]), num(m[2])))
    return count, err


def charged(r):
    g = r.g
    return (sum(interest(r.get(g.S0 + c, 'interest_sum'), r.get(1, 'rate')) for c in range(r.get(1 + g.A, 'cycles_closed')))
            + sum(r.get(g.Y0 + m, 'interest_added') for m in range(g.PLACES)))


def two():
    par = {**BASE, 'DAYS': 32}
    g = A.Model(**par)
    t = when('10 Jan 12:00', par), when('12 Jan 12:00', par)
    return par, g, A.PAYMENT(g, 1, 3, 2_500, t[0], 7), A.RETURN(g, 1, 3, 2_500, t[0], t[1], 8)


def of_records(k, sec, make, cmp):
    par, g, pay, back = two()
    if k == 44:
        cmp('places', (g.C, g.PLACES, g.Y0, g.Y0 + g.PLACES + 1), tuple(num(x) for x in re.search(
            r'`C = (\d+)` and `PLACES = (\d+)`, slot (\d+) is the first place of account 0 and slot (\d+)', sec).groups()))
        for rec, text in zip((pay, back), re.findall(r'^```\n(.*?)```', sec, re.M | re.S), strict=True):
            cmp('bytes', rec.hex(), re.sub(r'\s', '', text))
            cmp('stamp', f'{u(rec, 8, 8):,}' in sec, True)
            cmp('crc', f'0x{crc(rec):08X}' in sec, True)
        m = make(par)
        for r in (A.TICK(g.START_NS), pay, back):
            m.push(r)
        cmp('accepted', len(m.dlq), 0)
        return
    assert k == 45, sec[:40]
    rows = re.findall(r'^\| (PAYMENT|RETURN) \| (.*) \|$', sec, re.M)
    cmp('rows', len(rows) > 12, True)
    for kind, text in rows:
        rec = bytearray(pay if kind == 'PAYMENT' else back)
        what, x = re.search(r'(?:`(?:domain_id|account_slot|payment_number|primary_value|secondary_value)`|byte \d+)(?: is)?', text)[0], num(re.search(NUM + r'(?:,| ?$)', text)[1])
        o, n = {'`domain_id`': (16, 4), '`account_slot`': (64, 4), '`payment_number`': (68, 2), '`primary_value`': (24, 8),
                '`secondary_value`': (32, 8)}.get(what) or (int(what.split()[1]), 1)
        rec[o:o + n] = x.to_bytes(n, 'little')
        m = make(par)
        m.push(A.TICK(g.START_NS))
        before = table(m)
        m.push(seal(rec))
        cmp((kind, text), ([(d[45], d[46] + 256 * d[47]) for d in m.dlq], table(m) == before), ([(0, 11)], True))
    rec = bytearray(back)
    rec[72] ^= 1
    m = make(par)
    for r in (A.TICK(g.START_NS), pay, seal(rec)):
        m.push(r)
    cmp('another time', (len(m.dlq), table(m)[64 * (g.Y0 + 3)], table(m)[64 * (g.Y0 + 3) + 2]), (0, 1, 1))


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        for m in re.finditer(r'(?<![\w:.,\-−])(−?\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line, at = sec[row:sec.find('\n', i)], i - row
            if not (line.startswith('| S') and line[:at].count('|') > 1 or line.startswith('After the TICK at') and ': ' in line[:at]
                    or line.startswith('Charged in all')):
                continue
            n += 1
            x = num(m[1]) + 1
            bad = sec[:i] + (f'{x:,}' if x >= 0 else f'−{-x:,}') + sec[j:]
            if (make, sec) in RUNS:
                RUNS[make, bad] = RUNS[make, sec]
            if not example(bad, make)[1]:
                silent.append((sec.split(':')[0], line[:at][-60:], m[1]))
            RUNS.pop((make, bad), None)
    return n, silent
