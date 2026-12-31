"""Reads chargebacks-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:" and the table of events. The head of a table of results names the fields it compares. A
model starts from the bytes of a table alone where the line "Run:" names a restart."""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'disputes'))
import disputes_examples as eleven
import chargebacks_a as A
from chargebacks_a import DAY_NS, NS, crc, interest, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/chargebacks-examples.md')
BASE = dict(R=23, A=2, START_DAY=21_184, DAYS=61, N=8, I=4, D=8, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7,
            H=16, SEND_DAYS=60, ANSWER_DAYS=30, TIP_PERCENT=30)
OWN = 'H', 'SEND_DAYS', 'ANSWER_DAYS', 'TIP_PERCENT'
NUM, AT, num, when, play, table, day_of = (getattr(eleven, x) for x in ('NUM', 'AT', 'num', 'when', 'play', 'table', 'day_of'))
RUNS = {}


def sections():
    return re.split(r'^## (?=RB\d)', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def named(k):
    return next(s for s in sections() if s.startswith(f'RB{k}:'))


def params(line):
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    if 'late fees' in line:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, re.search(r'late fees ([\d,]+) and ([\d,]+\d)', line).groups())
    return par


def event(text, g, t, sent):
    """The records of one row of the table of events; an int in their place is a purchase whose stand-in approval is reported."""
    P, X, Q = (lambda n: g.P0 + int(n)), (lambda k: g.X0 + int(k)), (lambda k: g.Q0 + int(k))
    if m := re.fullmatch(f'request (\\d+) of {NUM}(, declined)?(, no record)?', text):
        n, x, how = P(m[1]), num(m[2]), dict(issuer=2 if m[3] else 1)
        return [A.DECIDE(1, n, x, t, **how)] + ([] if m[4] else [A.RECORD(1, n, x, t, **how)])
    if m := re.fullmatch(f'record of request (\\d+) of {NUM}', text):
        return [A.RECORD(1, P(m[1]), num(m[2]), t, issuer=1)]
    if m := re.fullmatch(f'reversal of request (\\d+), {NUM}', text):
        return [A.REVERSE(1, P(m[1]), num(m[2]), t)]
    if m := re.fullmatch(r'report of a stand-in approval of request (\d+)', text):
        return [P(m[1])]
    if m := re.fullmatch(f'chargeback (\\d+): purchase (\\d+), {NUM}, (?:dispute (\\d+)|no approval)', text):
        return [A.ORDER(1, X(m[1]), P(m[2]), num(m[3]), t, *((1, Q(m[4])) if m[4] else (2, 0)))]
    if m := re.fullmatch(f'answer (\\d+): purchase (\\d+), {NUM}', text):
        return [A.REPLY(1, X(m[1]), P(m[2]), num(m[3]), t)]
    return eleven.event(text, g, t, sent)


def records(sec, change=None):
    """(parameters, records, lives) of an example with a table of events."""
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    par = {**params(line), **(change or {})}
    g = A.Model(**{**BASE, **par, 'R': 23})
    g.par = par
    gap = re.search(f'No TICK after {AT} and before {AT}', line)
    gap = [when(s, par) for s in gap.groups()] if gap else (0, 0)
    ev, sent = [], []
    rate, cycle, limit = num(re.search(r'rate ([\d,]*\d)', line)[1]), re.search(r'cycle day (\d+)', line), re.search(r'limit ([\d,]*\d)', line)
    ev.append((g.START_NS, 1, A.OPENRATE(1, num(limit[1]) if limit else 99_999_999, int(cycle[1]) if cycle else 1, rate, g.START_NS)))
    for at, what in rows(sec, '| Time | Record |'):
        ev += [(when(at, par), 1, r) for r in event(what, g, when(at, par), sent)]
    for d in range(1, par['DAYS'] + 1):
        t = g.START_NS + d * DAY_NS
        if not gap[0] < t < gap[1]:
            ev += [(t, 0, A.TICK(t)), (t, 0.5, A.CHECKPOINT(d, t))]
    ev.sort(key=lambda e: e[:2])
    end = re.search(f'process ends after the CHECKPOINT of {AT}', line)
    stops = [(par['R'], (when(end[1], par) - g.START_NS) // DAY_NS)] if end else []
    return par, [e[2] for e in ev], stops + [(par['R'], None)]


def rows(sec, head):
    return eleven.rows(sec, head)


def reported(make):
    """A model that takes an int in the stream for the report of a stand-in approval: bit 2 of the slot's legs is set."""
    def build(par):
        m = make(par)
        inner = m.push

        def push(r):
            if isinstance(r, bytes):
                return inner(r)
            if isinstance(getattr(m, 'slots', None), dict):
                m.slot(r).legs |= A.STAND_IN
            else:
                m.t[64 * r] |= A.STAND_IN
            return 'applied'
        m.push = push
        return m
    return build


class Run:
    def __init__(self, make, par, recs, lives, times=()):
        self.par, self.at, times = par, {}, set(times)
        self.g = A.Model(**par)
        if all(isinstance(r, bytes) for r in recs):
            def seen(m, i, told):
                t = u(recs[i], 8, 8)
                if recs[i][22] == 0xFC and t in times:
                    self.at[t] = table(m)
            self.barriers, self.end, self.egress, self.dlq = play(make, par, recs, lives, seen)
            return
        m = reported(make)(par)
        for r in recs:
            m.push(r)
            if isinstance(r, bytes) and r[22] == 0xFC and u(r, 8, 8) in times:
                self.at[u(r, 8, 8)] = table(m)
        self.end, self.dlq = table(m), list(m.dlq)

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


def fields(sec, first):
    """[(first cell, {field: cell})] of the table whose head begins with `first`; the head names the fields."""
    head = next((l for l in sec.split('\n') if l.startswith(f'| {first} |')), None)
    if head is None:
        return []
    names = [c.strip().strip('`*') for c in head.strip('|').split(' | ')][1:]
    return [(r[0], dict(zip(names, r[1:]))) for r in rows(sec, head)]


def value(f, cell, par):
    if cell == '—':
        return 0
    if f.endswith('_on') or f in ('answer_by', 'ended_day'):
        return day_of(cell, par) - par['START_DAY']
    return num(re.match(r'−?\d[\d,]*', cell)[0].replace('−', '-'))


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'RB(\d+)', sec)[1])

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if re.search(r'^Run: ', sec, re.M):
        r = run_of(sec, make)
        par, g, led = r.par, r.g, 1 + r.g.A
        dead = re.search(r'^Dead letters: (\d+)', sec, re.M)
        cmp('dead letters', len(r.dlq), int(dead[1]) if dead else 0)
        st, rate = fields(sec, 'Statement'), r.get(1, 'rate')
        cmp('statements', r.get(led, 'cycles_closed'), len(st))
        for i, (name, cells) in enumerate(st):
            h = g.S0 + i
            c, closes = re.match(r'S(\d+) \(closes (\d+ \w+)\)', name).groups()
            cmp('row', (int(c), r.get(h, 'closing_day')), (i, day_of(closes, par)))
            for f, w in cells.items():
                cmp((name, f), interest(r.get(h, 'interest_sum'), rate) if f == 'interest' else r.get(h, f), value(f, w, par))
        for what, first, n, base in (('disputes', 'Dispute', g.D, g.Q0), ('exchanges', 'Chargeback', g.H, g.X0)):
            got = fields(sec, first)
            cmp(what, sum(r.get(base + i, 'legs') > 0 for i in range(n)), len(got))
            for name, cells in got:
                h = base + int(name)
                for f, w in cells.items():
                    if f == 'left out':
                        notes = [(r.get(h, f'left_of_{j}'), r.get(h, f'left_out_{j}')) for j in range(3)]
                        want = [(int(c) + 1, num(x)) for x, c in re.findall(r'([\d,]+) of S(\d+)', w)]
                        cmp((name, f), notes, want + [(0, 0)] * (3 - len(want)))
                        cmp((name, f, 'said'), bool(want), w != '0')
                    else:
                        cmp((name, f), r.get(h, f), value(f, w, par))
        for name, cells in fields(sec, 'Purchase'):
            for f, w in cells.items():
                cmp((name, f), r.get(g.P0 + int(name), f), value(f, w, par))
        for text in re.findall(r'^LEDGER at the end: (.*)$', sec, re.M):
            for f, w in re.findall(f'`(\\w+)` (−?{NUM[1:-1]})', text):
                cmp(('end', f), r.get(led, f), num(w.replace('−', '-')))
        for t, what, text in re.findall(f'^After the TICK at {AT}, (LEDGER|dispute \\d+|chargeback \\d+|purchase \\d+|AUTH): (.*)$', sec, re.M):
            kind, _, n = what.partition(' ')
            h = {'LEDGER': led, 'AUTH': 1, 'dispute': g.Q0, 'chargeback': g.X0, 'purchase': g.P0}[kind] + int(n or 0)
            for f, w in re.findall(f'`(\\w+)` (−?{NUM[1:-1]})', text):
                cmp((t, what, f), r.get(h, f, when(t, par)), num(w.replace('−', '-')))
        if len(records(sec)[2]) > 1:
            p, recs, _ = records(sec)
            cmp('equal to the run without a restart', (r.barriers, r.end), play(make, p, recs, [(p['R'], None)])[:2])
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
        g = A.Model(**BASE)
        blocks = re.findall(r'^((?:[0-9a-f]{32}\n)+)', sec, re.M)
        crcs = re.findall(r'record_crc32 = (0x\w+)', sec)
        cmp('blocks', (len(blocks), len(crcs)), (2, 2))
        for rec, b, c in zip([plain(g, k) for k in ('chargeback', 'answer')], blocks, crcs):
            cmp('bytes', rec.hex(), b.replace('\n', '').ljust(256, '0'))
            cmp('crc', crc(rec), int(c, 16))
            m = make(BASE)
            m.push(rec)
            cmp('accepted', len(m.dlq), 0)
    elif '| Records |' in sec:                              # what a place holds before any TICK
        g = A.Model(**BASE)
        for what, *cells in rows(sec, '| Records |'):
            m, t = make(BASE), g.START_NS + 1
            for i, w in enumerate(what.split(', then ')):
                kind, x, p = re.match(r'(chargeback|answer) of ([\d,]+) for purchase (\d+)', w).groups()
                m.push((A.ORDER if kind == 'chargeback' else A.REPLY)(1, g.X0, g.P0 + int(p), num(x), t + i))
            b = table(m)[64 * g.X0:64 * g.X0 + 64]
            cmp(what, [b[0], u(b, 12, 4), u(b, 4, 4) and u(b, 4, 4) - g.P0, u(b, 16, 4), u(b, 20, 4) and u(b, 20, 4) - g.P0],
                [num(c) if c != '—' else 0 for c in cells])
    elif 'beside version 11' in sec:
        base = named(re.search(r'the stream of RB(\d+)', sec)[1])
        par, recs, _ = records(base)
        recs = [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (18, 19))]
        old = play(make, {**{k: v for k, v in par.items() if k not in OWN}, 'R': 11}, recs, [(11, None)])
        new = play(make, par, recs, [(23, None)])
        g = A.Model(**par)
        cmp('outputs', old[2:], new[2:])
        apart = {o for e, b in old[0].items() for o in range(len(new[0][e])) if new[0][e][o] != (b[o] if o < len(b) else 0)}
        said = {num(x) + 64 * h for x in re.search(r'bytes ([\d, and]+) of its slot', sec)[1].replace(' and ', ', ').split(', ') for h in (g.P0,)}
        cmp('bytes apart', apart, said)
        said = [num(x) for x in re.search(f'`last_cycle_posted` {NUM}, which is `0x(\\w+)`', sec).groups()[:1]] + [int(re.search(r'`0x(\w+)`', sec)[1], 16)]
        cmp('last_cycle_posted', [u(new[1], 64 * g.P0 + 32, 4)] * 2, said)
        cmp('zero slots at the end', len(new[1]) // 64 - len(old[1]) // 64, num(re.search(f'the last {NUM} are zero', sec)[1]))
        cmp('slots', [len(old[1]) // 64, len(new[1]) // 64], [num(x) for x in re.search(f'has {NUM} slots at version 11 and {NUM}', sec).groups()])
    elif '| Parameter |' in sec:
        for what, value_, told in rows(sec, '| Parameter |'):
            try:
                make({**BASE, what.strip('`'): num(value_)})
                got = 'accepted'
            except A.Refused:
                got = 'refused'
            except Exception as e:                          # model B has a class of its own for it
                got = 'refused' if type(e).__name__ == 'Refused' else repr(e)
            cmp((what, value_), got, told)
    else:
        raise AssertionError(sec[:60])
    return count, err


def plain(g, kind):
    t = g.START_NS + 9 * DAY_NS + 12 * 3_600 * NS
    return A.ORDER(1, g.X0, g.P0, 60_000, t, 1, g.Q0) if kind == 'chargeback' else A.REPLY(1, g.X0, g.P0, 60_000, t)


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        k = int(re.match(r'RB(\d+)', sec)[1])
        given = [(sec.index(h), (sec + '\n\n').index('\n\n', sec.index(h))) for h in ('| Time | Record |', '| Parameter |') if h in sec]
        for m in re.finditer(r'(?<!version )(?<![\w:.,\-x`])(\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line = sec[row:sec.find('\n', i)]
            col = line[:i - row].count('|')
            if any(a <= i < b for a, b in given):
                continue
            if line.startswith('| '):
                yes = (col > 1 or line.startswith('| S') and 'closes' in line[:i - row]) and '| Record | Changed |' not in sec
            else:
                yes = line.startswith(('After the TICK at', 'LEDGER at the end', 'Dead letters')) and ': ' in line[:i - row] \
                    or 'beside version 11' in sec and ('has ' in line[:i - row] or 'bytes ' in line[:i - row])
            if not yes:
                continue
            n += 1
            try:
                told = example(sec[:i] + f'{num(m[1]) + 1:,}' + sec[j:], make)[1]
            except (ValueError, KeyError, OverflowError, AttributeError, IndexError):
                told = True
            if not told:
                silent.append((f'RB{k}', line[:70], m[1]))
    return n, silent
