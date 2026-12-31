"""Reads account-changes-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_examples as seven
import changes_a as A
from changes_a import DAY_NS, NS, u

five = seven.five
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/account-changes-examples.md')
BASE = dict(R=24, A=2, START_DAY=21_184, DAYS=31, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7, Q=8)
HOUR = 3_600 * NS
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
AT = r'(\d+ \w+ \d\d:\d\d)'
FIELD = r'`(\w+)` (−?[\d,]*\d)'
num, tables, table = five.num, five.tables, five.table
ACCOUNT = {f: k for k in ('LEDGER', 'AUTH') for f in A.F[k]}    # the fields of the first tables


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def when(s):
    """'31 Dec 12:00' is the day before the range."""
    d, mo, h, mi = re.match(r'(\d+) (\w+) (\d+):(\d+)', s).groups()
    return A.ts('%d-%02d-%02dT%s:%s' % (2027 if mo == 'Dec' else 2028, MON[mo], int(d), h, mi))


def record(cell, t, g):
    """The records of one row."""
    m = re.search(r'slots? (\d+)(?: to (\d+))?', cell)
    lo, hi = int(m.group(1)), int(m.group(2) or m.group(1))
    if cell.startswith('`ACCOUNT_OPEN`'):
        return [A.OPENACC(lo, num(re.search(r'limit ([\d,]+\d)', cell).group(1)), int(re.search(r'cycle day (\d+)', cell).group(1)), t)]
    x = num(re.search(r'(−?[\d,]*\d)$', cell).group(1))
    if cell.startswith('`ACCOUNT_CHANGE`'):
        acc = re.search(r'`account_slot` (\d+)', cell)
        kind = 1 if 'credit limit' in cell else 2 if 'request limit' in cell else int(re.search(r'kind (\d)', cell).group(1))
        r, byte = bytearray(A.CHANGE(int(acc.group(1)) if acc else 1, lo, kind, x, t)), re.search(r'`payload\[(\d+)\]` (\d+)', cell)
        if byte:
            r[64 + int(byte.group(1))] = int(byte.group(2))
        return [A.seal(r) if byte else bytes(r)]
    if cell.startswith('`LIMIT_SET`'):
        return [A.LIMIT(lo, x, t)]
    if cell.startswith('`PAYMENT`'):
        return [A.PAY(lo - g.A, g.A, int(re.search(r'number (\d+)', cell).group(1)), x, t)]
    if cell.startswith('`REVERSAL`'):
        return [A.REVERSE(1, lo, x, t)]
    part, out = re.search(r'`part` (\d+), `more` (\d+)', cell), []
    for h in range(lo, hi + 1):
        for k in re.findall(r'`([A-Z_]+)`', cell.split(':')[0]):
            out.append(A.DECIDE(1, h, x, t) if k == 'AUTH_DECIDE' else A.RECORD(1, h, x, t) if k == 'AUTH_RECORD'
                       else A.PART(1, h, x, t, *(map(int, part.groups()) if part else (0, 0))))
    return out


def records(sec):
    """(parameters, [(record, time, outcome)], lives) in stream order, or None for a section without a run."""
    start = re.search(r'Starts: (nothing|open|owes 60,000 and holds 20,000|owes 60,000)(?:, cycle day (\d+))?\.', sec)
    if not start:
        return None
    line = (re.search(r'^Run: (.*)$', sec, re.M) or start).group(0) + ' ' + sec.split('\n| At')[0]
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    g, ev = A.Model(**par), []
    for i in range(24 * par['DAYS'] + 1):
        t = g.START_NS + i * HOUR
        ev.append((t, 0, A.TICK(t), 'tick'))
        if t % DAY_NS == 0:
            ev.append((t, 1, None, 'checkpoint'))
    if start.group(1) != 'nothing':
        t = when('31 Dec 12:00')
        ev.append((t, 2, A.OPENACC(1, 100_000, int(start.group(2) or 28), t), 'dropped'))
    if start.group(1).startswith('owes'):
        t = when('1 Jan 09:30')
        ev += [(t, 2, r, 'approved, emitted') for r in (A.DECIDE(1, g.P0, 60_000, t), A.RECORD(1, g.P0, 60_000, t), A.PART(1, g.P0, 60_000, t))]
    if start.group(1).endswith('20,000'):
        t = when('1 Jan 09:40')
        ev += [(t, 2, r, 'approved, emitted') for r in (A.DECIDE(1, g.P0 + 1, 20_000, t), A.RECORD(1, g.P0 + 1, 20_000, t))]
    stop = None
    for r in next(t for t in tables(sec) if t[0][0] == 'At')[1:]:
        t = when(r[0])
        if r[1] == '`CHECKPOINT`':
            stop = t
            ev.append((t, 2, None, 'checkpoint'))
        elif r[1].startswith('`TICK`'):
            ev.append((t, 2, A.TICK(when(re.search(f'stamped {AT}', r[1]).group(1))), r[2]))
        elif r[1] != '—':
            ev += [(t, 2, rec, r[2]) for rec in record(r[1], t, g)]
    ev.sort(key=lambda e: e[:2])
    out, epochs = [], {}
    for t, _, r, what in ev:
        if what == 'checkpoint':
            epochs[t] = len(epochs) + 1
            r = A.CHECKPOINT(epochs[t], t)
        out.append((r, t, what))
    ends = re.search(f'process ends after the CHECKPOINT of {AT}', line)
    turn = re.search(f'Version (\\d+) applies the stream up to the CHECKPOINT of {AT}, version', line)
    lives = [(par['R'], None)]
    if ends or turn or stop:
        lives = [(int(turn.group(1)) if turn else par['R'], epochs[when((turn.group(2) if turn else ends.group(1))) if ends or turn else stop]), (par['R'], None)]
    return par, out, lives


def after(at, dash):
    """The TICK whose step a row shows."""
    return at if dash else at - at % HOUR + HOUR


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('X1'):
        for r, a, n, q, out in tables(sec)[0][1:]:
            d = {**BASE, 'R': num(r), 'A': num(a), 'N': num(n), 'Q': num(q)}
            try:
                if not (num(a) > 10**6 and out == 'accepted' and make(BASE).__class__ is not A.Model and FITS(d)):
                    make(d)                                 # model B would allocate the 256 GiB that it accepts
                got = 'accepted'
            except (A.Refused, REFUSED):
                got = 'refused'
            cmp((r, a, n, q), got, out)
        return count, err
    par, evs, lives = records(sec)
    g = A.Model(**par)

    def field(m, h, f):
        o, n, s = A.F[g.kind(h)][f]
        b = m.slot(h) if hasattr(m, 't') else m.slot(h).b
        return int.from_bytes(b[o:o + n], 'little', signed=bool(s))
    want = collections.defaultdict(list)                    # what the table has to say after a TICK
    shown = next(t for t in tables(sec) if t[0][0] == 'At')
    for r in shown[1:]:
        for f, c in zip((h.strip('`') for h in shown[0][3:]), r[3:]):
            if c:
                want[after(when(r[0]), r[1] == '—')].append((1 if ACCOUNT[f] == 'AUTH' else 1 + g.A, f, num(c)))
    for t, h, text in re.findall(f'^After the TICK of {AT}, slot (\\d+) has (.*)\\.$', sec, re.M):
        want[when(t)] += [(int(h), f, num(v)) for f, v in re.findall(FIELD, text)]
    asked = collections.defaultdict(list)                   # what a payout would find after a TICK
    for t, text in re.findall(f'^Asked after the TICK of {AT}: (.*)\\.$', sec, re.M):
        told = dict(re.findall(FIELD, text))
        assert list(told) == ['payout_limit', 'credit', 'room', 'paid'], (sec[:20], text)
        asked[when(t)].append(tuple(map(num, told.values())))
    left = sum(map(len, want.values())) + sum(map(len, asked.values()))

    def before(m, r):
        return len(m.egress), len(m.dlq)

    def seen(m, i, told):
        nonlocal left
        r, t, out = evs[i]
        if out == 'tick':
            for h, f, v in want.get(t, ()):
                cmp((t // DAY_NS - 21_183, t // HOUR % 24, h, f), field(m, h, f), v)
                left -= 1
            for v in asked.get(t, ()):
                for name, x, y in zip(('payout_limit', 'credit', 'room', 'paid'), m.asked(0), v):
                    cmp((t // DAY_NS - 21_183, t // HOUR % 24, name), x, y)
                left -= 1
        elif out != 'checkpoint':
            decide = r[22] == 1 and u(r, 20, 2) == 2
            dead = re.match(r'dead letter, reason (\d+)', out)
            got = m.dlq[-1][46] if len(m.dlq) > told[1] else 0
            cmp((i, 'outcome'), (len(m.egress) > told[0], got), (decide and out.startswith('approved'), int(dead.group(1)) if dead else 0))
            if decide and 'code' in out:                    # the answer is in the log until the window closes
                h, k = u(r, 16, 4), (u(r, 68, 4) - g.P0) % g.N
                cmp((i, 'code'), field(m, h, 'decision_log') >> 4 * (k - field(m, h, 'window_base')) & 15, int(re.search(r'code (\d)', out).group(1)))
    recs = [e[0] for e in evs]
    run = five.play(make, par, recs, lives, seen, before)
    assert left == 0, (sec[:20], left)
    if len(lives) > 1:
        cmp('equal to the run without a stop', run == five.play(make, par, recs, [(par['R'], None)]), True)
    end = run[1]

    def last(h, f):
        o, n, s = A.F[g.kind(h)][f]
        return int.from_bytes(end[64 * h + o:64 * h + o + n], 'little', signed=bool(s))
    for t in tables(sec):
        if t[0][0] == 'Slot':
            for r in t[1:]:
                for f, c in zip((h.strip('`') for h in t[0][1:]), r[1:]):
                    cmp((r[0], f), last(int(r[0]), f), num(c))
    for h, text in re.findall(r'^At the end, slot (\d+) has (.*)\.$', sec, re.M):
        for f, v in re.findall(FIELD, text):
            cmp((h, f), last(int(h), f), num(v))
    for z in re.findall(r'^At the end, slot (\d+) is empty\.$', sec, re.M):
        cmp((z, 'empty'), any(end[64 * int(z):64 * int(z) + 64]), False)
    for a, c, z, text in re.findall(r'^`statement\((\d), (\d)\)`, slot (\d+): (.*)\.$', sec, re.M):
        assert int(z) == g.S0 + int(a) * g.C + int(c), (sec[:20], z)
        for day, name in re.findall(r'([\d,]+\d) \((\d+ \w+)\)', text):
            cmp((name, 'day number'), num(day), when(name + ' 00:00') // DAY_NS)
        fs = re.findall(FIELD, text)
        assert len(fs) == 11, (sec[:20], len(fs))
        for f, v in fs:
            cmp((f'statement slot {z}', f), last(int(z), f), num(v))
    if '`recon_breaks`' not in sec:
        cmp('recon_breaks', int.from_bytes(end[28:32], 'little'), 0)
    return count, err


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        for m in re.finditer(r'(?<![\w`.:])(\d+(?:,\d{3})*)(?![\w:])', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line = sec[row:sec.find('\n', i)]
            cells = sec[row:i].count('|')
            result = (re.match(r'\| \d+ \w+ \d\d:\d\d \|', line) and cells >= 3
                      or re.match(r'\| \d+ \| ', line) and cells >= 2 and not sec.startswith('X1')
                      or line.startswith('`statement') and i > row + line.find(':')
                      or re.match('(After the TICK|At the end)', line) and i > row + line.find(' has ') > row
                      or line.startswith('Asked after') and i > row + line.find(': '))
            if not result:
                continue                                    # prose, a record, a time or a slot number: changes_prose.py has the prose
            n += 1
            back = sec[i - 1] == '−'                        # a negative number is raised in its amount
            try:
                silent += [] if example(sec[:i] + str(num(m.group(1)) + 1) + sec[j:], make)[1] else [(sec.split(':')[0], line[:60], m.group(1), back)]
            except ValueError:                              # a date that does not exist
                pass
    return n, silent


REFUSED, FITS = A.Refused, None


def models(mod, fits):
    """Tells this file how model B refuses parameters, and how it says yes without building the table."""
    global REFUSED, FITS
    REFUSED, FITS = mod.Refused, fits
