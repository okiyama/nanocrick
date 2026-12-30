"""Reads interest-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:", the expectations from the table of statements, from the lines "After the TICK at" and
"Shown:", and, for the examples that are not one run, from their own sentences and tables."""
import datetime
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_examples as seven
import interest_a as A
from interest_a import DAY_NS, NS, crc, interest, minimum8, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/interest-examples.md')
BASE = dict(R=8, A=2, START_DAY=21_184, DAYS=60, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0, HOLD_DAYS=7)
HOUR, EPOCH = 3_600 * NS, datetime.date(1970, 1, 1)
MONTHS = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
AT = r'(\d+ \w+ \d+:\d\d(?::\d\d)?)'
NUM = r'(−?\d+(?:,\d{3})*)'
COLUMNS = 'purchases', 'payments', 'late_fee', 'interest_sum', 'interest', 'new_balance', 'minimum_due', 'flags'
play, tables = seven.five.play, seven.tables
num = lambda s: int(s.replace(',', '').replace('−', '-'))
RUNS = {}                                                   # played runs, for raised()


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def named(k):
    return next(s for s in sections() if s.startswith(f'E{k}:'))


def day_of(s, par):
    """The day of `1 Jan` that lies in the range, or up to two months after it, or the day before it."""
    d, mo = s.split()[:2]
    for y in 2027, 2028, 2029:
        k = (datetime.date(y, 1 + MONTHS.index(mo), int(d)) - EPOCH).days
        if par['START_DAY'] - 1 <= k <= par['START_DAY'] + par['DAYS'] + 60:
            return k
    raise ValueError(s)


def when(s, par):
    h, mi, sec = (s.split()[2] + ':00').split(':')[:3]
    return day_of(s, par) * DAY_NS + (int(h) * 3_600 + int(mi) * 60 + int(sec)) * NS


def records(line, change=lambda a: {}, extra=()):
    """The line "Run:" -> (parameters, records, lives). change and extra make a second account or further records."""
    head, rest = line.split('Purchases:')
    buys, pays = rest.split('Payments:')
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', head) if k != 'C'}}
    if 'late fees' in head:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, re.search(r'late fees ([\d,]+) and ([\d,]+\d)', head).groups())
    par.update(change('par') or {})
    g = A.Model(**par)
    gap = re.search(f'No TICK after {AT} and before {AT}', pays)
    gap = [when(s, par) for s in gap.groups()] if gap else (0, 0)
    ticks = [t for t in range(g.START_NS, g.END_NS + 1, HOUR) if not gap[0] < t < gap[1]]
    opened = re.search(f'opened {AT}', head)
    opened = when(opened[1], par) if opened else g.START_NS - HOUR
    rate, cycle = num(re.search(r'rate ([\d,]*\d)', head)[1]), re.search(r'cycle day (\d+)', head)
    ev = []
    for a in range(2):
        who = change(a) if a else {'rate': rate, 'limit': 1_000_000, **change(a)}
        if not who:
            continue
        put = lambda t, *made: ev.extend((t, 2, r) for r in made)
        put(opened, (A.OPENRATE if par['R'] >= 8 else lambda acc, limit, day, rate, t: A.OPENACC(acc, limit, day, t))
            (a + 1, who['limit'], int(cycle[1]) if cycle else 1, who['rate'], opened))
        if 'limit of 1 request' in head:
            put(opened, A.LIMIT(a + 1, 1, opened))
        n = -1
        for text in re.split(r'[;,] (?=[\d a-z])', buys.strip().rstrip('.')):
            x, t = num(re.search(NUM + r' (?:cleared|at)', text)[1]), when(re.search(AT, text)[1], par)
            issuer = {'issuer': 1 + a}
            h = lambda: g.P0 + a * g.N + n
            if ' cleared ' in text or text.startswith('request'):
                n += 1
                q = max(s for s in ticks if s <= t) if ' cleared ' in text else t
                put(q, A.DECIDE(a + 1, h(), x, q, **issuer), A.RECORD(a + 1, h(), x, q, **issuer))
                if ' cleared ' in text:
                    put(t, A.PART(a + 1, h(), x, t))
                else:
                    assert n == int(text.split()[1]), text
            elif 'part' in text:
                put(t, A.PART(a + 1, h(), x, t, int(re.search(r'part (\d+)', text)[1]), int(not text.startswith('final'))))
            else:
                assert text.startswith('reversal'), text
                put(t, A.REVERSE(a + 1, h(), x, t))
        if a == 0:
            for i, (x, t, k) in enumerate(re.findall(NUM + f' at {AT}(?: as number (\\d+))?', pays)):
                put(when(t, par), A.PAY(1, g.A, int(k) if k else i, num(x), when(t, par)))
    ev += [(t, 2, r) for t, r in extra]
    for t in ticks:
        ev.append((t, 0, A.TICK(t)))
        if t % DAY_NS == 0:
            ev.append((t, 1, A.CHECKPOINT(1 + t // DAY_NS - par['START_DAY'], t)))
    ev.sort(key=lambda e: e[:2])
    ends = re.search(f'process ends after the CHECKPOINTs of {AT} and {AT}', pays)
    lives = [(par['R'], 1 + when(s, par) // DAY_NS - par['START_DAY']) for s in ends.groups()] if ends else []
    return par, [e[2] for e in ev], lives + [(par['R'], None)]


class Run:
    """A played stream: the table after every TICK named in `times`, the last table, the outputs, the statements as text."""
    def __init__(self, make, par, recs, lives, times=()):
        self.par, self.at, times = par, {}, set(times)

        def seen(m, i, told):
            t = u(recs[i], 8, 8)
            if recs[i][22] == 0xFC and t in times:
                self.at[t] = seven.table(m)
        self.barriers, self.end, self.egress, self.dlq = play(make, par, recs, lives, seen)
        m = make(par)
        m.load(self.end, 0)
        self.texts = [m.texts(a) if hasattr(m, 'texts') else [A.shown(m, a, c) for c in range(min(m.C, m.ledger(a).cycles_closed))]
                      for a in range(par['A'])]
        self.g = A.Model(**par)

    def get(self, h, f, t=None):
        o, n, s = A.F[self.g.kind(h)][f]
        b = (self.end if t is None else self.at[t])[64 * h + o:64 * h + o + n]
        return int.from_bytes(b, 'little', signed=bool(s))

    def statement(self, a, c):
        return self.g.S0 + a * self.g.C + c


def run_of(sec, make, change=lambda a: {}, extra=(), key=''):
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    times = re.findall(f'After the TICK at {AT}', sec)
    k = make, line, key, *times
    if k not in RUNS:
        par, recs, lives = records(line, change, extra)
        RUNS[k] = Run(make, par, recs, lives, [when(s, par) for s in times])
    return RUNS[k]


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'E(\d+)', sec)[1])

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))

    def fields(text):
        return [(f, num(v)) for f, v in re.findall(f'`(\\w+)` {NUM}', text)]
    if re.search(r'^Run: ', sec, re.M):
        r = run_of(sec, make)
        par, g = r.par, r.g
        c = re.search(r'`C = (\d+)`', sec)
        cmp('C', g.C, int(c[1]))
        cmp('dead letters', len(r.dlq), 0)
        prev = 0
        rows = re.findall(r'^\| S(\d) \(closes (\d+ \w+)(?:, cut (\d+ \w+))?\) \|(.*)\|$', sec, re.M)
        assert len(rows) == len(re.findall(r'^\| S\d', sec, re.M)) > 0
        cmp('statements cut', len(r.texts[0]), len(rows))
        for (c, closes, cut, cells), i in zip(rows, range(9)):
            cells, h, close = [x.strip() for x in cells.split('|')], r.statement(0, i), day_of(closes, par)
            cmp('row', int(c), i)
            if i >= len(r.texts[0]):
                break
            for f, w in zip(COLUMNS, cells[:-1]):
                cmp((i, f), r.texts[0][i][2] if f == 'interest' else r.get(h, f), num(w))
            due = re.match(r'([\d,]+) \((\d+ \w+)\)', cells[-1])
            cmp((i, 'due_day'), r.get(h, 'due_day'), num(due[1]))
            cmp((i, 'due date'), r.get(h, 'due_day'), day_of(due[2], par))
            cmp((i, 'days'), (r.get(h, 'closing_day'), r.get(h, 'cut_day')), (close, day_of(cut, par) if cut else close + 1))
            cmp((i, 'rest'), (r.get(h, 'status'), r.get(h, 'cycle_index'), r.get(h, 'previous_balance')), (1, i, prev))
            prev = num(cells[COLUMNS.index('new_balance')])
        for t, h, text in re.findall(f'^After the TICK at {AT}, (LEDGER|approval \\d): (.*)$', sec, re.M):
            h = g.P0 + int(h[-1]) if h[0] == 'a' else 1 + g.A
            for f, w in fields(text):
                cmp((t, f), r.get(h, f, when(t, par)), w)
        said = re.search(r'calendar year to date (?:is|are) ([\d, and]+\d)', sec)
        if said:
            cmp('year to date', [x[3] for x in r.texts[0]], [num(x) for x in re.split(r', (?=\d+(?:,\d{3})*(?:,| and))| and ', said[1])])
        if len(records(re.search(r'^Run: (.*)$', sec, re.M)[1])[2]) > 1:
            p, recs, _ = records(re.search(r'^Run: (.*)$', sec, re.M)[1])
            cmp('equal to the run without a restart', (r.barriers, r.end), play(make, p, recs, [(p['R'], None)])[:2])
        if k == 25:
            fees = [num(x) for x in re.search(r'those of late fees ([\d,]+), ([\d,]+), ([\d,]+) and ([\d,]*\d)', sec).groups()]
            f = [r.get(r.statement(0, c), 'late_fee') for c in range(4)]
            cmp('fees to date', [f[0], f[0] + f[1], f[0] + f[1] + f[2], f[3]], fees)
        if k == 35:
            cmp('declined, NO_APPROVAL', (r.get(g.P0, 'response'), r.get(g.P0, 'flags')), (3, 1))
    elif k == 39:
        for r, rate, byte, out in tables(sec)[0][1:]:
            m = make({**BASE, 'R': int(r[-2])})
            rec = bytearray(A.OPENRATE(1, 50_000, 1, num(rate), m_start() - HOUR))
            if byte != '—':
                rec[int(byte)] = 1
            m.push(seal(rec))
            want = re.match(f'accepted, `AUTH.rate` {NUM}', out)
            slot = seven.table(m)[64:128]
            cmp((r, rate, byte), (len(m.dlq), int.from_bytes(slot[6:8], 'little'), any(slot)), (0, num(want[1]), True) if want else (1, 0, False))
            for d in m.dlq:
                cmp('reason', (d[45], d[46] + 256 * d[47]), tuple(int(x) for x in re.search(r'`dlq_reason` (\d+) and `dlq_op_index` (\d+)', sec).groups())[::-1])
    elif k == 40:
        m = make(BASE)
        one, two, three = re.findall(f'limit {NUM}, cycle day (\\d+)[^.]*?`rate` {NUM}', sec)[:2] + [re.search(f'third with `rate` {NUM}', sec)[1]]
        for lim, day, rate in one, two, (two[0], two[1], three):
            m.push(A.OPENRATE(1, num(lim), int(day), num(rate), m_start() - HOUR))
        b = seven.table(m)[64:128]
        got = [(f, int.from_bytes(b[o:o + n], 'little')) for f in ('credit_limit', 'cycle_day', 'rate') for o, n, _ in [A.F['AUTH'][f]]]
        cmp('slot', got, fields(sec.split('changes nothing')[1].split('A third')[0]))
        cmp('dead letters', [d[46] + 256 * d[47] for d in m.dlq], [int(re.search(r'`dlq_reason` (\d+)', sec)[1])])
    elif k == 41:
        rec = A.OPENRATE(1, 50_000, 1, num(re.search(f'`rate` {NUM}', sec)[1]), num(re.search(r'\(`([\d,]+)`\)', sec)[1]), seq=1)
        hexes = re.findall(r'^([0-9a-f]{32})', sec, re.M)
        cmp('bytes', rec.hex(), ''.join(hexes[:5] + hexes[5:] * 3))
        cmp('crc', crc(rec), int(re.search(r'record_crc32 = (0x\w+)', sec)[1], 16))
        cmp('stamp', num(re.search(r'\(`([\d,]+)`\)', sec)[1]), m_start() - HOUR)
        m = make(BASE)
        m.push(rec)
        cmp('accepted', (len(m.dlq), seven.table(m)[70:72]), (0, rec[66:68]))
    elif k == 42:
        rate = num(re.search(f'at rate {NUM}', sec)[1])
        r = run_of(named(1), make, lambda a: {'rate': rate, 'limit': 1_000_000} if a == 1 else {}, key=f'two {rate}')
        one = run_of(named(1), make)
        cmp('S1 of account 0', r.end[64 * r.statement(0, 1):][:64], one.end[64 * one.statement(0, 1):][:64])
        h, text = r.statement(1, 1), sec.split('S1 of account 1 has')[1]
        cmp('interest', r.texts[1][1][2], num(re.search(f'interest {NUM} ', text)[1]))
        for f, w in fields(text):
            cmp(f, r.get(h, f), w)
    elif k == 43:
        limit = num(re.search(f'limit {NUM}', sec)[1])
        x, code, y = (num(v) for v in re.search(f'a request for {NUM} is answered (\\d).*?one for {NUM}', sec).groups())
        t = m_start() + 33 * DAY_NS + 9 * HOUR
        P0 = A.Model(**BASE).P0
        extra = [(t + i, f(1, P0 + n, v, t + i)) for i, (n, v) in enumerate(((1, x), (2, y))) for f in (A.DECIDE, A.RECORD)]
        both = [m_start() + 32 * DAY_NS - HOUR, m_start() + 32 * DAY_NS]
        par, recs, lives = records(re.search(r'^Run: (.*)$', named(1), re.M)[1], lambda a: {'limit': limit} if a == 0 else {}, extra)
        r = Run(make, par, recs, lives, both)
        a, b = re.search(f'`open_to_buy` is {NUM}; .*? = {NUM}`', sec).groups()
        cmp('open_to_buy', [r.get(1, 'open_to_buy', t) for t in both], [num(a), num(b)])
        cmp('answers', [r.get(P0 + n, 'response') for n in (1, 2)], [code, 1])
        cmp('S1', r.end[64 * r.statement(0, 1):][:64], run_of(named(1), make).end[64 * r.statement(0, 1):][:64])
    elif k == 44:
        old, new = run_of(named(19), make, lambda a: {'R': 7} if a == 'par' else {}, key='7'), run_of(named(19), make)
        h = new.statement(0, 1)
        for r, text in (old, sec.split('S1 at version 7 has')[1].split('At version 8')[0]), (new, sec.split('At version 8')[1]):
            for f, w in fields(text):
                cmp(f, r.get(h, f), w)
        cmp('bytes 56 to 63', old.end[64 * h + 56:64 * h + 64], bytes(8))
        cmp('same', [new.get(h, f) for f in ('new_balance', 'minimum_due')], [old.get(h, f) for f in ('new_balance', 'minimum_due')])
        cmp('outputs', (old.egress, old.dlq), (new.egress, new.dlq))
        g, may = new.g, set()
        for i in range(g.P0):
            may |= {64 * i + b for b in ([*range(40, 48), 57] if g.kind(i) == 'LEDGER' else [41, *range(56, 64)] if g.kind(i) == 'STATEMENT' else [])}
        cmp('other bytes', [i for i, (x, y) in enumerate(zip(old.end, new.end)) if x != y and i not in may], [])
    elif k == 45:
        for q, rate, i, rest in ([num(c) for c in row] for row in tables(sec)[0][1:]):
            cmp((q, rate), closed(make, rate, q, 0, 0)[0], i)
            cmp((q, rate, 'rest'), q * rate % 3_650_000, rest)
            cmp((q, rate, 'model A'), interest(q, rate), i)
    elif k == 46:
        for b, f, i, least in ([num(c) for c in row[:4]] for row in tables(sec)[0][1:]):
            cmp((b, f, i), minimum8(b, f, i), least)
            cmp((b, f, i, 'by a close'), closed(make, 3_650, 1_000 * i, b - i, f)[1], least)
    elif k == 47:
        x = run_of(named(25), make).texts[0]
        rate, q, i, year = re.search(f'Rate (\\S+%);.*?Interest Rate {NUM},.*?Interest {NUM} .*? and {NUM} for', sec).groups()
        cmp('S2', x[2], (rate, num(q), num(i), num(year), 'none'))
        cmp('S3', x[3][2:4], tuple(num(v) for v in re.search(f'two totals are {NUM} and {NUM}', sec).groups()))
    elif k == 51:
        for name, flags, b, rate, said in tables(sec)[0][1:]:
            c, e = map(int, re.match(r'S(\d) of E(\d+)', name).groups())
            r = run_of(named(e), make)
            cmp(name, (r.get(r.statement(0, c), 'flags'), r.get(r.statement(0, c), 'new_balance'), r.get(1, 'rate')), (num(flags), num(b), num(rate)))
            cmp((name, 'said'), r.texts[0][c][4], {'the': said[-10:], 'no ': 'none', 'nei': None}[said[:3]])
    else:
        assert k == 52, sec[:40]                            # judged by interest_check.py planted
    return count, err


def m_start():
    return BASE['START_DAY'] * DAY_NS


def closed(make, rate, q, balance, fee):
    """(interest, minimum_due) of a cycle that is closed charged, with the sum, the balance before interest and the fee given."""
    d = {**BASE, 'START_DAY': BASE['START_DAY']}
    m = make(d)
    m.push(A.OPENRATE(1, 1_000_000, 1, rate, m_start() - HOUR))
    m.push(A.TICK(m_start()))
    t = bytearray(seven.table(m))
    for f, v in (('posted_balance', balance), ('interest_sum', q), ('cycle_late_fee', fee), ('grace', 1)):
        o, n, _ = A.F['LEDGER'][f]
        t[64 * 3 + o:64 * 3 + o + n] = v.to_bytes(n, 'little', signed=v < 0)
    m = make(d)
    m.load(bytes(t), 0)
    m.since = {0: BASE['START_DAY'] + 1}                     # model B: no day is left to add
    m.cycle_close(0, BASE['START_DAY'], BASE['START_DAY'] + 1)   # the close alone, without the day's addition
    end = seven.table(m)
    get = lambda f: int.from_bytes(end[64 * 5 + A.F['STATEMENT'][f][0]:][:A.F['STATEMENT'][f][1]], 'little', signed=True)
    return get('new_balance') - balance, get('minimum_due')


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        k = int(re.match(r'E(\d+)', sec)[1])
        for m in re.finditer(r'(?<![\w:.,\-x])(\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line, at = sec[row:sec.find('\n', i)], i - row
            head = line[:at]
            if line.startswith('| S') and k != 51:
                yes = head.count('|') > 1 or 'closes' in head
            elif line.startswith('| '):
                n_th = head.count('|')
                yes = {39: n_th == 4, 45: n_th > 2, 46: n_th == 4, 51: 1 < n_th < 5}.get(k, False) and '| `' not in line
            else:
                yes = (line.startswith('After the TICK at') and ': ' in head
                       or re.search(r'year to date (?:is|are) [\d, and]*$|those of late fees [\d, and]*$', head)
                       or k in (40, 42, 44) and re.search(r'`\w+` $', head) and not re.search('An opening|followed|A third', head[-90:])
                       or k == 40 and re.search(r'changes nothing: .*`(credit_limit|cycle_day|dlq_reason)` $|2,499\. .*x$|changes nothing: [^.]*`rate` $', head)
                       or k == 42 and re.search(r'930,000, interest $', head)
                       or k == 43 and re.search(r'`open_to_buy` is $|30,930 = $', head) or k == 47 and re.search(r'Interest Rate $|Interest $|period and $|totals are [\d, and]*$', head))
            if not yes or line.startswith('Run:'):
                continue                                    # prose or what is given: interest_prose.py has the prose
            n += 1
            try:
                told = example(sec[:i] + f'{num(m[1]) + 1:,}' + sec[j:], make)[1]
            except (ValueError, KeyError, OverflowError):   # no such day, or no field holds it
                told = True
            if not told:
                silent.append((f'E{k}', line[:70], m[1]))
    return n, silent
