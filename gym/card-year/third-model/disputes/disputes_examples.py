"""Reads disputes-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:" and the table of events, the expectations from the tables of statements and disputes and
from the lines "After the TICK at". A model starts from the bytes of a table alone where the line "Run:" names a restart."""
import datetime
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import interest_examples as eight
import disputes_a as A
from disputes_a import DAY_NS, NS, crc, interest, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/disputes-examples.md')
BASE = dict(R=11, A=2, START_DAY=21_184, DAYS=61, N=8, I=4, D=8, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
NUM, AT, MONTHS, EPOCH = eight.NUM, eight.AT, eight.MONTHS, eight.EPOCH
num, when, play, tables, table = eight.num, eight.when, eight.play, eight.tables, eight.seven.table
REASONS = {'unauthorized': 1, 'not as agreed': 3}
VERDICTS = {'upheld': 1, 'denied': 2, 'withdrawn': 3}
STATEMENT = 'purchases', 'payments', 'late_fee', 'interest', 'new_balance', 'minimum_due', 'flags'
DISPUTE = 'state', 'disputed', 'credited', 'fee_credited', 'interest_credited', 'opened_on', 'resolve_on', 'credited_on', 'closed_cycle', 'marks', 'turn', 'beside'
RUNS = {}


def day_of(s, par):
    """The day of `1 Jan` from the day before the range on; a dispute may last 90 days beyond the range."""
    d, mo = s.split()[:2]
    for y in 2027, 2028, 2029:
        k = (datetime.date(y, 1 + MONTHS.index(mo), int(d)) - EPOCH).days
        if par['START_DAY'] - 1 <= k <= par['START_DAY'] + par['DAYS'] + 100:
            return k
    raise ValueError(s)


def sections():
    return re.split(r'^## (?=E\d)', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def named(k):
    return next(s for s in sections() if s.startswith(f'E{k}:'))


def params(line):
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    if 'late fees' in line:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, re.search(r'late fees ([\d,]+) and ([\d,]+\d)', line).groups())
    return par


def event(text, g, t, sent):
    """The records of one row of the table of events."""
    issuer, claim = {'issuer': 1}, re.match(r'claim (\d+): (.*)$', text)
    P, Q = (lambda n: g.P0 + int(n)), (lambda k: g.Q0 + int(k))
    if m := re.fullmatch(f'purchase (\\d+) of {NUM}(, more to come)?', text):
        n, x = P(m[1]), num(m[2])
        return [A.DECIDE(1, n, x, t, **issuer), A.RECORD(1, n, x, t, **issuer), A.PART(1, n, x, t, 0, int(bool(m[3])))]
    if m := re.fullmatch(f'purchase (\\d+) of {NUM} in parts, part 0 of {NUM}', text):
        n, x = P(m[1]), num(m[2])
        return [A.DECIDE(1, n, x, t, **issuer), A.RECORD(1, n, x, t, **issuer), A.PART(1, n, num(m[3]), t, 0, 1)]
    if m := re.fullmatch(f'part (\\d+) of purchase (\\d+), {NUM}(, the last)?', text):
        return [A.PART(1, P(m[2]), num(m[3]), t, int(m[1]), int(not m[4]))]
    if m := re.fullmatch(f'payment of {NUM}', text):
        sent.append(1)
        return [A.PAY(1, g.A, len(sent) - 1, num(m[1]), t)]
    if claim:
        k, rest = claim.groups()
        if m := re.fullmatch(f'payment of {NUM} not credited, sent (\\d+ \\w+), statement (\\d+)', rest):
            return [A.CLAIMED(1, Q(k), 0, num(m[1]), day_of(m[2], g.par), t, 4, 0, int(m[3]))]
        m = re.fullmatch(f'purchase (\\d+)(?: part (\\d+))?, {NUM}, (unauthorized|not as agreed), posted (\\d+ \\w+), statement (\\d+)', rest)
        return [A.CLAIMED(1, Q(k), P(m[1]), num(m[3]), day_of(m[5], g.par), t, REASONS[m[4]], int(m[2] or 0), int(m[6]))]
    m = re.fullmatch(f'verdict (\\d+): (upheld|denied|withdrawn) {NUM}', text)
    return [A.FOUND(1, Q(m[1]), VERDICTS[m[2]], num(m[3]), t)]


def records(sec, change=None):
    """(parameters, records, lives) of an example with a table of events."""
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    par = {**params(line), **(change or {})}
    g = A.Model(**{**par, 'R': 11, 'D': par.get('D', 8)})
    g.par = par
    gap = re.search(f'No TICK after {AT} and before {AT}', line)
    gap = [when(s, par) for s in gap.groups()] if gap else (0, 0)
    ev, sent = [], []
    rate, cycle = num(re.search(r'rate ([\d,]*\d)', line)[1]), re.search(r'cycle day (\d+)', line)
    opened = re.search(f'Account 0 is opened at {AT}', line)
    opened = when(opened[1], par) if opened else g.START_NS
    ev.append((opened, 1, A.OPENRATE(1, 99_999_999, int(cycle[1]) if cycle else 1, rate, opened)))
    later = re.search(f'The CHECKPOINT of {AT} stands at {AT}', line)
    for at, what in rows(sec, '| Time | Record |'):
        what, *stamp = what.split(', stamped ')             # a record can carry another time than that of its place
        ev += [(when(at, par), 1, r) for r in event(what, g, when(*stamp or [at], par), sent)]
    for d in range(1, par['DAYS'] + 1):
        t = g.START_NS + d * DAY_NS
        if not gap[0] < t < gap[1]:
            c = when(later[2], par) if later and t == when(later[1], par) else t
            ev += [(t, 0, A.TICK(t)), (c, 0.5 if c == t else 2, A.CHECKPOINT(d, c))]
    if also := re.search(f'A further TICK at {AT}', line):
        t = when(also[1], par)
        ev = [e for e in ev if e[1] != 0.5] + [(t, 0, A.TICK(t))]
        for n, day in enumerate(sorted(e[0] for e in ev if e[1] == 0), 1):          # CHECKPOINTs are numbered in order
            ev.append((day, 0.5, A.CHECKPOINT(n, day)))
    ev.sort(key=lambda e: e[:2])
    end = re.search(f'process ends after the CHECKPOINT of {AT}', line)
    stops = [(par['R'], (when(end[1], par) - g.START_NS) // DAY_NS)] if end else []
    return par, [e[2] for e in ev], stops + [(par['R'], None)]


def rows(sec, head):
    if head not in sec:
        return []
    lines = sec[sec.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next(i for i, l in enumerate(lines) if not l.startswith('|'))]]


class Run:
    def __init__(self, make, par, recs, lives, times=()):
        self.par, self.at, times = par, {}, set(times)

        def seen(m, i, told):
            t = u(recs[i], 8, 8)
            if recs[i][22] == 0xFC and t in times:
                self.at[t] = table(m)
        self.barriers, self.end, self.egress, self.dlq = play(make, par, recs, lives, seen)
        self.g = A.Model(**par)

    def get(self, h, f, t=None):
        o, n, s = A.F[self.g.kind(h)][f]
        b = (self.end if t is None else self.at[t])[64 * h + o:64 * h + o + n]
        return int.from_bytes(b, 'little', signed=bool(s))


def run_of(sec, make, change=None):
    k = make, sec, str(change)
    if k not in RUNS:
        par, recs, lives = records(sec, change)
        RUNS[k] = Run(make, par, recs, lives, [when(s, par) for s in re.findall(f'After the TICK at {AT}', sec)])
    return RUNS[k]


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'E(\d+)', sec)[1])

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if re.search(r'^Run: ', sec, re.M):
        r = run_of(sec, make)
        par, g = r.par, r.g
        cmp('dead letters', len(r.dlq), 0)
        st, led, rate = rows(sec, '| Statement |'), 1 + g.A, r.get(1, 'rate')
        cmp('statements', r.get(led, 'cycles_closed'), len(st))
        for i, (name, *cells) in enumerate(st):
            h = g.S0 + i
            c, closes = re.match(r'S(\d+) \(closes (\d+ \w+)\)', name).groups()
            cmp('row', (int(c), r.get(h, 'closing_day')), (i, day_of(closes, par)))
            for f, w in zip(STATEMENT, cells):
                cmp((name, f), interest(r.get(h, 'interest_sum'), rate) if f == 'interest' else r.get(h, f), num(w))
        ds = rows(sec, '| Dispute |')
        cmp('disputes', sum(r.get(g.Q0 + i, 'legs') > 0 for i in range(g.D)), len(ds))
        for name, *cells in ds:
            h = g.Q0 + int(name)
            for f, w in zip(DISPUTE, cells):
                w = 0 if w == '—' else day_of(w, par) - par['START_DAY'] if f.endswith('_on') else num(re.match(r'\d[\d,]*', w)[0])
                cmp((name, f), r.get(h, f), w)
            if cells[5] != '—':                            # an epoch day of 0 would look like none
                cmp((name, 'opened'), 1 <= r.get(h, 'state') <= 6, True)
        for text in re.findall(r'^LEDGER at the end: (.*)$', sec, re.M):
            for f, w in re.findall(f'`(\\w+)` {NUM}', text):
                cmp(('end', f), r.get(led, f), num(w))
        for t, what, text in re.findall(f'^After the TICK at {AT}, (LEDGER|dispute \\d+|AUTH): (.*)$', sec, re.M):
            h = led if what == 'LEDGER' else 1 if what == 'AUTH' else g.Q0 + int(what.split()[1])
            for f, w in re.findall(f'`(\\w+)` {NUM}', text):
                cmp((t, what, f), r.get(h, f, when(t, par)), num(w))
        if len(records(sec)[2]) > 1:
            p, recs, _ = records(sec)
            cmp('equal to the run without a restart', (r.barriers, r.end), play(make, p, recs, [(p['R'], None)])[:2])
    elif 'epoch day of the receipt' in sec:                 # the last day of a dispute, and the last day of a claim
        for receipt, cycle, last, days in rows(sec, '| Receipt |'):
            cmp((receipt, cycle), last_day(make, whole(receipt), int(cycle)), whole(last))
            cmp((receipt, cycle, 'days'), num(days), whole(last) - whole(receipt))
        for cut, last, days in rows(sec, '| Statement cut |'):
            cmp((cut, 'the last day'), late(make, whole(cut), whole(last)), False)
            cmp((cut, 'the day after'), late(make, whole(cut), whole(last) + 1), True)
            cmp((cut, 'days'), num(days), whole(last) - whole(cut))
    elif '| Record | Changed |' in sec:
        g = A.Model(**BASE)
        for kind, changed, told in rows(sec, '| Record | Changed |'):
            m, rec = make(BASE), bytearray(plain(g, kind))
            for o, n, v in re.findall(r'bytes? (\d+)(?: to (\d+))? = ([\d,]+)', changed):
                rec[int(o):int(n or o) + 1] = num(v).to_bytes(int(n or o) + 1 - int(o), 'little')
            m.push(A.seal(rec))
            got = [(d[45], d[46] + 256 * d[47]) for d in m.dlq]
            cmp((kind, changed), got, {'accepted': [], 'refused': [(0, 11)], 'beyond the table': [(255, 8)]}[told])
            cmp((kind, changed, 'changes a slot'), any(table(m)), told == 'accepted')
    elif 'record_crc32' in sec:
        g, made = A.Model(**BASE), [plain(g, k) for g in [A.Model(**BASE)] for k in ('claim', 'verdict')]
        blocks = re.findall(r'^((?:[0-9a-f]{32}\n)+)', sec, re.M)
        crcs = re.findall(r'record_crc32 = (0x\w+)', sec)
        cmp('blocks', (len(blocks), len(crcs)), (2, 2))
        for rec, b, c in zip(made, blocks, crcs):
            cmp('bytes', rec.hex(), b.replace('\n', '').ljust(256, '0'))
            cmp('crc', crc(rec), int(c, 16))
            m = make(BASE)
            m.push(rec)
            cmp('accepted', len(m.dlq), 0)
    elif '| Records |' in sec:                              # what a place holds after claims and verdicts, before any TICK
        g = A.Model(**BASE)
        for what, legs, amount, verdict in rows(sec, '| Records |'):
            m, t = make(BASE), g.START_NS + 1
            for i, w in enumerate(what.split(', then ')):
                kind, x = re.match(r'(claim of|upheld|denied) ([\d,]+)', w).groups()
                m.push(A.CLAIMED(1, g.Q0, g.P0, num(x), g.START_DAY, t + i, 3) if kind == 'claim of' else A.FOUND(1, g.Q0, VERDICTS[kind], num(x), t + i))
            b = table(m)[64 * g.Q0:64 * g.Q0 + 64]
            cmp(what, (b[0], u(b, 8, 4), u(b, 16, 4)), (num(legs), num(amount), num(verdict)))
    elif 'beside version 10' in sec:                        # these models know no refund and no presentation: version 8 stands for version 10
        base = re.search(r'the stream of (E\d+)', sec)[1][1:]
        par, recs, lives = eight.records(re.search(r'^Run: (.*)$', eight.named(base), re.M)[1])
        old, new = play(make, par, recs, lives), play(make, {**par, 'R': 11, 'D': 8}, recs, [(11, None)])
        cmp('outputs', old[2:], new[2:])
        for e, b in old[0].items():
            cmp(e, new[0][e][:len(b)] == b and not any(new[0][e][len(b):]), True)
        cmp('slots', [len(old[1]) // 64, len(new[1]) // 64], [num(x) for x in re.search(f'has {NUM} slots at version 10 and {NUM}', sec).groups()])
    else:
        assert k in PLAIN, sec[:60]
    return count, err


PLAIN = ()


def whole(s):
    d, mo, y = s.split()
    return (datetime.date(int(y), 1 + MONTHS.index(mo), int(d)) - EPOCH).days


def plain(g, kind):
    t = g.START_NS + 9 * DAY_NS + 12 * 3_600 * NS
    return A.CLAIMED(1, g.Q0, g.P0, 100_000, g.START_DAY, t, 3) if kind == 'claim' else A.FOUND(1, g.Q0, 1, 100_000, t)


def one(make, start, days, cycle, buy, claim):
    """A dispute of a purchase of day `buy`, claimed on day `claim`: its slot after the step of that day."""
    par = {**BASE, 'START_DAY': start, 'DAYS': days}
    m, g = make(par), A.Model(**par)
    m.push(A.OPENRATE(1, 99_999_999, cycle, 0, g.START_NS))
    for d in range(start, claim + 1):
        if d == buy:
            m.push(A.PART(1, g.P0, 100_000, d * DAY_NS))
        if d == claim:
            shown = sum(cut_of(cycle, c) for c in range(buy, claim))
            m.push(A.CLAIMED(1, g.Q0, g.P0, 100_000, buy, d * DAY_NS + DAY_NS - 1, 3, 0, 0))
        m.push(A.TICK((d + 1) * DAY_NS))
    return table(m)[64 * g.Q0:64 * g.Q0 + 64]


def cut_of(cycle, d):
    return (EPOCH + datetime.timedelta(d)).day == cycle


def last_day(make, receipt, cycle):
    b = one(make, receipt - 1, 95, cycle, receipt - 1, receipt)
    return receipt - 1 + u(b, 54, 2)


def late(make, cut, claim):
    """Whether a claim of day `claim` is late when the first statement that shows the purchase is cut on day `cut`."""
    b = one(make, cut - 1, 95, (EPOCH + datetime.timedelta(cut - 1)).day, cut - 1, claim)
    assert b[48] in (1, 10)
    return b[48] == 10


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        k = int(re.match(r'E(\d+)', sec)[1])
        given = [(sec.index(h), sec.index('\n\n', sec.index(h))) for h in ('| Time | Record |',) if h in sec]
        for m in re.finditer(r'(?<!version )(?<![\w:.,\-x`])(\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line = sec[row:sec.find('\n', i)]
            col = line[:i - row].count('|')
            if any(a <= i < b for a, b in given):
                continue
            if line.startswith('| '):
                yes = col > 1 or line.startswith('| S') and 'closes' in line[:i - row]
                if '| Record |' in sec and '| Changed |' in sec:
                    yes = False
            else:
                yes = line.startswith(('After the TICK at', 'LEDGER at the end')) and ': ' in line[:i - row] or re.search(r'slots at version 10|has $', line[i - row:] + line[:i - row]) and 'beside version 10' in sec and 'has ' in line[:i - row]
            if not yes:
                continue
            n += 1
            try:
                told = example(sec[:i] + f'{num(m[1]) + 1:,}' + sec[j:], make)[1]
            except (ValueError, KeyError, OverflowError, AttributeError):
                told = True
            if not told:
                silent.append((f'E{k}', line[:70], m[1]))
    return n, silent
