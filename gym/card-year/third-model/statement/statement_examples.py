"""Reads statement-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:", the expectations from the tables and from the lines "After the TICK at" and "At the end:";
examples without a run follow from their own tables."""
import datetime
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_examples as seven
import statement_a as A
from statement_a import CORRECTION, DAY_NS, NS, R_STATEMENT, WAIVED, WAIVER, F, crc, interest, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/statement-examples.md')
BASE = dict(R=R_STATEMENT, A=2, START_DAY=21_184, DAYS=100, N=6, I=1, RUN_TAG=1)
HOUR, EPOCH = 3_600 * NS, datetime.date(1970, 1, 1)
MONTHS = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
ON = r'(\d+ [A-Z][a-z][a-z](?: \d+:\d\d)?)'
NUM = r'(−?\d+(?:,\d{3})*)'
MONEY = 'purchases', 'payments', 'late_fee', 'interest_sum', 'interest', 'new_balance', 'minimum_due', 'flags'
play, tables = seven.five.play, seven.tables
num = lambda s: int(s.replace(',', '').replace('−', '-'))
RUNS = {}


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def day_of(s, par):
    d, mo = s.split()[:2]
    for y in 2027, 2028, 2029:
        k = (datetime.date(y, 1 + MONTHS.index(mo), int(d)) - EPOCH).days
        if par['START_DAY'] - 1 <= k <= par['START_DAY'] + par['DAYS'] + 60:
            return k
    raise ValueError(s)


def when(s, par):
    """`5 Mar` is noon of that day, `5 Mar 00:00` its time."""
    clock = (s.split() + ['12:00'])[2]
    return day_of(s, par) * DAY_NS + (60 * int(clock[:-3]) + int(clock[-2:])) * 60 * NS


def records(line):
    """The line "Run:" -> (parameters, records, lives)."""
    head, rest = line.split('Purchases:')
    buys, rest = rest.split('Payments:')
    pays, rest = rest.split('Credits:')
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', head) if k != 'C'}}
    fees = re.search(r'late fees ([\d,]*\d) and ([\d,]*\d)', head)
    if fees:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, fees.groups())
    top = re.search(r'ceilings ([\d,]*\d) and ([\d,]*\d)', head)
    if top:
        par['LATE_FEE_FIRST_MAX'], par['LATE_FEE_REPEAT_MAX'] = map(num, top.groups())
    g = A.Model(**{**par, 'R': R_STATEMENT, 'LATE_FEE_FIRST_MAX': 65_535, 'LATE_FEE_REPEAT_MAX': 65_535})
    gap = re.search(f'No TICK after {ON} and before {ON}', rest)
    gap = [when(s, par) for s in gap.groups()] if gap else (0, 0)
    more = [when(t, par) for t in re.findall(f'A TICK more at {ON}', rest)]
    ticks = sorted([t for t in range(g.START_NS, g.END_NS + 1, DAY_NS) if not gap[0] < t < gap[1]] + more)
    opened, limit = g.START_NS - HOUR, re.search(r'limit ([\d,]+\d)', head)
    ev = [(opened, 2, A.OPENRATE(1, num(limit[1]) if limit else 99_999_999, 1, num(re.search(r'rate ([\d,]*\d)', head)[1]), opened))]
    put = lambda t, *made: ev.extend((t, 2, r) for r in made)
    for n, text in enumerate(re.findall(r'[^;]+', buys.strip().rstrip('.')) if 'none' not in buys else ()):
        (x, t), *parts = re.findall(f'{NUM} on {ON}', text)
        h, t = g.P0 + n, when(t, par)
        put(t, A.DECIDE(1, h, num(x), t, issuer=1), A.RECORD(1, h, num(x), t, issuer=1))
        if not text.strip().startswith('request') or parts:  # "request for x on t, cleared as y on t and z on t"
            for k, (y, q) in enumerate(parts or [(x, None)]):
                q = when(q, par) if q else t
                put(q, A.PART(1, h, num(y), q, k, int(k + 1 < len(parts) or 'in part' in text)))
    for i, (x, t, k) in enumerate(re.findall(f'{NUM} on {ON}(?: as number (\\d+))?', pays)):
        put(when(t, par), A.PAY(1, g.A, int(k) if k else i, num(x), when(t, par)))
    for j, t in re.findall(f'waiver for S(\\d+) on {ON}', rest):
        put(when(t, par), A.CREDIT(g, 1, int(j), WAIVER, 0, when(t, par)))
    for j, x, right, came, t in re.findall(f'correction for S(\\d+) with {NUM} from {ON} to {ON} on {ON}', rest):
        put(when(t, par), A.CREDIT(g, 1, int(j), CORRECTION, num(x), when(t, par), (day_of(right, par), day_of(came, par))))
    for t in ticks:
        ev += [(t, 0, A.TICK(t))] + ([(t, 1, A.CHECKPOINT(1 + t // DAY_NS - par['START_DAY'], t))] if t not in more else [])
    ev.sort(key=lambda e: e[:2])
    ends = re.search(r'process ends after the CHECKPOINTs? of ([^.]*)\.', rest)
    lives = [(par['R'], 1 + when(s, par) // DAY_NS - par['START_DAY']) for s in re.findall(ON, ends[1])] if ends else []
    return par, [e[2] for e in ev], lives + [(par['R'], None)]


class Run:
    def __init__(self, make, par, recs, lives, times=()):
        self.par, self.at, self.g, times = par, {}, A.Model(**par), set(times)

        def seen(m, i, told):
            if recs[i][22] == 0xFC and u(recs[i], 8, 8) in times:
                self.at[u(recs[i], 8, 8)] = seven.table(m)
        self.barriers, self.end, self.egress, self.dlq = play(make, par, recs, lives, seen)
        m = make(par)
        m.load(self.end, 0)
        self.pages = pages(m)
        self.judged = judged(m)

    def get(self, h, f, t=None):
        o, n, s = F[self.g.kind(h)][f]
        return int.from_bytes((self.end if t is None else self.at[t])[64 * h + o:64 * h + o + n], 'little', signed=bool(s))


def pages(m):
    """The figures of the pages of account 0."""
    return m.pages_of(0) if hasattr(m, 'pages_of') else [A.figures(m, 0, c) for c in range(m.ledger(0).cycles_closed)] if m.R == R_STATEMENT else []


def judged(m):
    """[(required, fee that holds for it)] of the cut statements of account 0."""
    if m.R < R_STATEMENT:
        return []
    if hasattr(m, 'story'):
        told = m.story(0)
        return [(asked[1], hold) for asked, hold in zip(told.asked, told.holds)]
    got = m.judge(0)
    return list(zip(got.required, got.kept))


def run_of(sec, make):
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    times = re.findall(f'After the TICK at {ON}', sec)
    k = make, line, *times
    if k not in RUNS:
        par, recs, lives = records(line)
        RUNS[k] = Run(make, par, recs, lives, [when(s, par) for s in times])
    return RUNS[k]


def m_start():
    return BASE['START_DAY'] * DAY_NS


def notice(make, b, rate, least):
    mod = sys.modules[type(make(BASE)).__module__]
    return mod.estimate(b, least, rate) if hasattr(mod, 'estimate') else mod.notices(b, least, rate)


def in_words(make, months):
    mod = sys.modules[type(make(BASE)).__module__]
    return mod.in_words(months) if hasattr(mod, 'in_words') else mod.printed(months)


WORDS = 'none', 'full', 'short', 'never', 'too long'         # by A.notice_of


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'J(\d+)', sec)[1])
    what = re.search(r'^(Notices|Months|Edges|Required|Records|Bytes|Starts|Slots|Page):', sec, re.M)

    def cmp(name, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((name, 'model', got, 'example', want))
    fields = lambda text: [(f, num(v)) for f, v in re.findall(f'`(\\w+)` {NUM}', text)]
    rows = lambda: tables(sec)[0][1:]
    if re.search(r'^Run: ', sec, re.M):
        r = run_of(sec, make)
        par, g = r.par, r.g
        cmp('dead letters', len(r.dlq), 0)
        cmp('C', g.C, int(re.search(r'`C = (\d+)`', sec)[1]))
        n = r.get(1 + g.A, 'cycles_closed')
        seen = re.findall(r'^\| S(\d+) \((\d+ \w+), due (\d+ \w+)\) \|(.*)\|$', sec, re.M)
        cmp('statements', [int(s[0]) for s in seen], list(range(1, n)))
        cmp('nothing on S0', any(r.end[64 * g.S0:][:24]), False)
        for c, closes, due, cells in seen:
            c, h = int(c), g.S0 + int(c)
            if c >= n:
                continue
            cmp((c, 'days'), (r.get(h, 'closing_day'), r.get(h, 'due_day')), (day_of(closes, par), day_of(due, par)))
            for f, w in zip(MONEY, cells.split('|')):
                cmp((c, f), interest(r.get(h, 'interest_sum'), r.get(1, 'rate')) if f == 'interest' else r.get(h, f), num(w.strip()))
        named = {}
        for c, cells in re.findall(r'^\| P(\d+) \|(.*)\|$', sec, re.M):
            counted, required, holds, counts, asked, waived, fees, back = [x.strip() for x in cells.split('|')]
            c = int(c)
            named[c], h = 1, g.Q0 + c
            if c < n:
                cmp((c, 'counted'), r.get(h, 'counted'), num(counted))
                cmp((c, 'judged'), r.judged[c], (num(required), num(holds)))
                tested = r.get(g.S0 + c, 'due_day') < par['START_DAY'] + r.get(0, 'days_closed') and (c + 1 == n or r.get(g.S0 + c, 'due_day') <= r.get(g.S0 + c + 1, 'closing_day'))
                cmp((c, 'counts as'), 'missed' if r.pages[c][7] else 'not tested' if not tested else 'corrected' if r.get(h, 'corrected_day') else 'met', counts)
            named_ = re.search(f'correction with {NUM} from {ON} to {ON}', asked)
            want = 'waiver' in asked, *((num(named_[1]), day_of(named_[2], par), day_of(named_[3], par)) if named_ else (0, 0, 0))
            assert named_ or asked in ('—', 'waiver'), asked
            cmp((c, 'asked'), (r.get(h, 'asked') >= WAIVED, r.get(h, 'asked') % WAIVED, r.get(h, 'right_day'), r.get(h, 'entered_day')), want)
            for f, d, cell in ('waived', 'waived_day', waived), ('fees_back', 'corrected_day', fees), ('interest_back', 'corrected_day', back):
                m = re.match(f'{NUM} on (.*)$', cell)
                cmp((c, f), (r.get(h, f), r.get(h, d)), (num(m[1]), day_of(m[2], par)) if m else (0, 0))
        for c in range(g.C):
            cmp((c, 'place not named'), c in named or not any(r.end[64 * (g.Q0 + c):][:14]), True)
        for t, slot, text in re.findall(f'^After the TICK at {ON}, (LEDGER|AUTH): (.*)$', sec, re.M):
            for f, w in fields(text):
                cmp((t, f), r.get(1 if slot == 'AUTH' else 1 + g.A, f, when(t, par)), w)
        for text in re.findall(r'^At the end: (.*)$', sec, re.M):
            for f, w in fields(text):
                cmp(('end', f), r.get(1 + g.A if f in F['LEDGER'] else 1, f), w)
        for i, code in re.findall(r'Request (\d) is answered (\d)', sec):
            cmp(('request', i), r.get(g.P0 + int(i), 'response'), int(code))
        for c, year in re.findall(r'^S(\d)\'s totals of the year: ([\d,]+) of late fees', sec, re.M):
            cmp(('year', c), sum(r.get(g.S0 + x, 'late_fee') for x in range(int(c) + 1)), num(year))
        for c, text in re.findall(r'^On the page of S(\d): (.*)$', sec, re.M):
            _, time, saving, credits, items, rest, in_time, _ = r.pages[int(c)]
            said = re.findall(f'(\\d+ [A-Z]\\w\\w) (late fee waived|late fees given back|interest given back), S(\\d), {NUM}', text)
            word = {'late fee waived': 'waived', 'late fees given back': 'fees', 'interest given back': 'interest'}
            cmp((c, 'credits'), credits, sorted((day_of(d, par), word[w], int(j), num(x)) for d, w, j, x in said))
            cmp((c, 'purchases'), [(x[1], x[2][8:].lstrip('0') + ' ' + MONTHS[int(x[2][5:7]) - 1]) for x in items],
                [(num(x), d) for d, x in re.findall(f'(\\d+ [A-Z]\\w\\w) purchase of {NUM}', text)])
            cmp((c, 'rest'), rest, num((re.search(f'other parts {NUM}', text) or [0, '0'])[1]))
            cmp((c, 'in time'), in_time, [(int(j), num(x), day_of(d, par)) for x, j, d in re.findall(f'{NUM} for S(\\d) count from {ON}', text)])
            cmp((c, 'time'), time, (re.search(r'(\d+ (?:months|years)) at the minimum', text) or [0, None])[1])
            cmp((c, 'saving'), saving, num(re.search(f'saving {NUM}', text)[1]) if 'saving' in text else None)
            h = g.Q0 + int(c)
            cmp((c, 'cost'), (r.get(h, 'months_cost'), r.get(h, 'payment_36')), tuple(num((re.search(p + NUM, text) or [0, '0'])[1]) for p in ('in total ', '36 payments of ')))
        if len(records(re.search(r'^Run: (.*)$', sec, re.M)[1])[2]) > 1:
            p, recs, _ = records(re.search(r'^Run: (.*)$', sec, re.M)[1])
            cmp('as without a restart', (r.barriers, r.end), play(make, p, recs, [(p['R'], None)])[:2])
        same = re.search(r'as in J(\d+)', sec)
        if same:
            other = run_of(next(s for s in sections() if s.startswith(f'J{same[1]}:')), make)
            cmp('posted as in J' + same[1], r.get(1 + g.A, 'posted_balance'), other.get(1 + other.g.A, 'posted_balance'))
    elif what[1] == 'Notices':
        for b, rate, least, word, n, said, cost, pay in rows():
            got = notice(make, num(b), num(rate), num(least))
            z = lambda s: 0 if s == '—' else num(s)
            word_ = 'too long' if got[0] > 1_200 else ('full' if got[2] else 'short') if got[0] else 'never' if got[2] else 'none'
            cmp((b, rate, least), (word_, *got), (word, 1_201 if word == 'too long' else z(n), z(cost), z(pay)))
            cmp((b, 'printed'), in_words(make, got[0]) if 0 < got[0] <= 1_200 else '—', said)
    elif what[1] == 'Months':
        b, rate = map(num, re.search(f'^Months: {NUM} at rate {NUM}', sec, re.M).groups())
        s, n = b, 0
        for row in rows():
            if row[0] == '…':
                continue
            while n < int(row[0]):
                n, was, (i, p, s) = n + 1, s, A.month(s, rate)
            cmp((b, n), [was, i, was + i, p, s], [num(x) for x in row[1:]])
        cmp((b, 'months'), notice(make, b, rate, A.minimum8(b, 0, 0))[:2], (n, num(re.search(f'cost {NUM}', sec)[1])))
        cmp((b, 'repaid'), s, 0)
    elif what[1] == 'Edges':
        rate = num(re.search(f'at rate {NUM}', sec)[1])
        for n, said, low, high in rows():
            for b, x in (num(low) - 1, int(n) - 1), (num(low), int(n)), (num(high), int(n)), (num(high) + 1, int(n) + 1):
                cmp((n, b), notice(make, b, rate, 2_500)[0], x)
            cmp((n, 'said'), in_words(make, int(n)), said)
    elif what[1] == 'Required':
        for name, b, f, i, back_b, back_f, back_i, least, required in rows():
            b, f, i, x, y, z = map(num, (b, f, i, back_b, back_f, back_i))
            cmp((name, 'minimum'), A.minimum8(b, f, i), num(least))
            cmp((name, 'required'), A.minimum8(b - x, f - y, i - z), num(required))
    elif what[1] == 'Records':
        for change, answer in rows():
            g = A.Model(**{**BASE, 'R': R_STATEMENT})
            par, x = dict(BASE), {'reason': 2, 'amount': 500, 'place': g.Q0 + 1, 'account': 1, 'time': m_start(), 'version': R_STATEMENT,
                                  'from': BASE['START_DAY'] + 4, 'to': BASE['START_DAY'] + 6}
            for f, v in re.findall(f'(reason|amount|place|account|time|version|from|to) {NUM}', change):
                x[f] = num(v)
            rec = bytearray(A.CREDIT(g, 1, 0, x['reason'], x['amount'], x['time'], (x['from'], x['to'])))
            rec[16:20], rec[64:68] = x['place'].to_bytes(4, 'little'), x['account'].to_bytes(4, 'little')
            for at in re.findall(r'byte (\d+) set', change):
                rec[int(at)] = 1
            m = make({**par, 'R': x['version']})
            m.push(seal(rec))
            want = re.match(r'dead letter, (\d+)', answer)
            cmp(change, [d[46] for d in m.dlq], [int(want[1])] if want else [])
            if not want:
                t, said = seven.table(m)[64 * x['place']:][:64], re.search(f'(a waiver|{NUM} from {NUM} to {NUM})', answer)
                cmp((change, 'slot'), (u(t, 0, 4), u(t, 4, 2), u(t, 6, 2), any(t[8:])),
                    (WAIVED, 0, 0, False) if said[1] == 'a waiver' else (*map(num, said.groups()[1:]), False))
    elif what[1] == 'Bytes':
        g = A.Model(**BASE)
        x, j, right, came, t, seq = (num(v) for v in re.search(
            f'correction of J1, {NUM} for S(\\d+) .*? from {NUM} to {NUM} .*?\\(`([\\d,]+)`\\).*?`sequence_id` {NUM}', sec, re.S).groups())
        rec = A.CREDIT(g, 1, j, CORRECTION, x, t, (right, came), seq=seq)
        cmp('bytes', rec.hex(), ''.join(re.findall(r'^([0-9a-f]{32})$', sec, re.M)))
        cmp('crc', crc(rec), int(re.search(r'record_crc32 = (0x\w+)', sec)[1], 16))
        cmp('place', u(rec, 16, 4), num(re.search(f'place {NUM}', sec)[1]))
        m = make(BASE)
        m.push(rec)
        cmp('taken', (len(m.dlq), u(seven.table(m), 64 * u(rec, 16, 4), 4)), (0, x))
    elif what[1] == 'Starts':
        for first, repeat, most, most_again, said in rows():
            try:
                make({**BASE, 'LATE_FEE_FIRST': num(first), 'LATE_FEE_REPEAT': num(repeat), 'LATE_FEE_FIRST_MAX': num(most), 'LATE_FEE_REPEAT_MAX': num(most_again)})
                got = 'runs'
            except Exception as e:
                assert type(e).__name__ == 'Refused'
                got = 'refused'
            cmp((first, repeat, most, most_again), got, said)
    elif what[1] == 'Slots':
        a, days, n = (num(x) for x in re.search(f'`A = {NUM}`, `DAYS = {NUM}` .*?`N = {NUM}`', sec).groups())
        d = {**BASE, 'A': a, 'DAYS': days, 'N': n}
        new, old = A.Model(**d), A.Model(**{**d, 'R': 8})
        got = [new.C, old.slot_count, new.slot_count, new.Q0, new.Q0 + new.C, new.Q0 + 2 * new.C - 1]
        for (name, want), x in zip(rows(), got):
            cmp(name, x, num(want))
        cmp('model', len(seven.table(make(d))) // 64, new.slot_count)
        cmp('version 8 has another size', len(seven.table(make({**d, 'R': 8}))) // 64, old.slot_count)
    else:
        raise ValueError(sec[:50])
    return count, err


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        if not re.search(r'^Run: |^\| ', sec, re.M):
            continue
        for m in re.finditer(r'(?<![\w:.,\-x])(\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line, at = sec[row:(sec + '\n').find('\n', i)], i - row
            head = line[:at]
            if line.startswith(('| S', '| P')):
                yes = head.count('|') > 1 or '(' in head
            elif line.startswith('| '):
                yes = head.count('|') > {'Notices': 3, 'Months': 1, 'Edges': 1, 'Required': 7, 'Records': 2, 'Starts': 9, 'Slots': 1}[
                    re.search(r'^(Notices|Months|Edges|Required|Records|Starts|Slots):', sec, re.M)[1]]
            else:
                yes = (line.startswith(('After the TICK at', 'On the page of')) and ': ' in head or line.startswith('At the end:')
                       or re.search(r"^S\d's totals of the year: $|Request \d is answered $|, cost $", head))
            if not yes or head.endswith('no line for '):
                continue                                    # prose or what is given: statement_prose.py has the prose
            n += 1
            try:
                told = example(sec[:i] + f'{num(m[1]) + 1:,}' + sec[j:], make)[1]
            except (ValueError, KeyError, OverflowError, IndexError):
                told = True
            if not told:
                silent.append((sec.split(':')[0], line[:90], m[1]))
    return n, silent
