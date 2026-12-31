"""Reads approval-parts-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_examples as five
import parts_a as A
from parts_a import DAY_NS, NS, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/approval-parts-examples.md')
BASE = dict(R=7, A=2, START_DAY=21_184, DAYS=31, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
HOUR = 3_600 * NS
AT = r'(\d+ \w+ \d\d:\d\d)'
STATES = 'PENDING', 'OPEN', 'CLEARED', 'DECLINED', 'EXPIRED', 'REVERSED'
LEDGER = 'posted_balance', 'confirmed_holds', 'cycle_purchases', 'cycle_purchase_count'
num, when, tables, table = five.num, five.when, five.tables, five.table


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def alone():
    """The examples without a word of stand-in, which these models can play."""
    return [s for s in sections() if 'ADVICE' not in s and '`answer_ms`' not in s]


def record(cell, t):
    """The records of one row."""
    slot, stamp = re.search(r'slot (\d+), ([\d,]+)', cell), re.search(r'stamped (\d+ \w+ [\d:]*\d)', cell)
    t = when(stamp.group(1)) if stamp else t
    if cell.startswith('`LIMIT_SET`'):
        return [A.LIMIT(1, num(cell.split(': ')[1]), t)]
    if cell.startswith('`PAYMENT`'):
        n, x = re.search(r'number (\d+), ([\d,]+)', cell).groups()
        return [A.PAY(1, 2, int(n), num(x), t)]
    app, x = int(slot.group(1)), num(slot.group(2))
    if cell.startswith('32 ×'):
        return [A.PART(1, app, x, t + i * 60 * NS, i, 1) for i in range(32)]
    if cell.startswith('`AUTH_DECIDE`, then `AUTH_RECORD`'):
        return [A.DECIDE(1, app, x, t), A.RECORD(1, app, x, t)]
    if cell.startswith('`CLEARING`'):
        r = bytearray(A.PART(1, app, x, t, *map(int, re.search(r'`part` (\d+), `more` (\d+)', cell).groups())))
    else:
        assert cell.startswith('`REVERSAL`'), cell
        r = bytearray(A.REVERSE(1, app, x, t))
    for b, v in re.findall(r'payload byte (\d+) set to (\d+)', cell):
        r[64 + int(b)] = int(v)
    for v in re.findall(r'`category_code` (\d+)', cell):
        r[20] = int(v)
    return [seal(r)]


def records(sec):
    """(parameters, [(record, time, kind, outcome)], versions) in stream order, or None for a section without a run."""
    line = re.search(r'^Run: (.*)$', sec, re.M)
    if not line:
        return None
    line = line.group(1)
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    g = A.Model(**par)
    gap = re.search(f'No TICK after {AT} and before {AT}', line)
    gap = [when(s) for s in gap.groups()] if gap else (0, 0)
    limit, cycle = re.search(r'limit ([\d,]+\d)', line), re.search(r'cycle day (\d+)', line)
    ev = [(g.START_NS - HOUR, 2, A.OPENACC(1, num(limit.group(1)) if limit else 50_000, int(cycle.group(1)) if cycle else 28,
                                            g.START_NS - HOUR), 'dropped')]
    for i in range(24 * par['DAYS'] + 1):
        t = g.START_NS + i * HOUR
        if not gap[0] < t < gap[1]:
            ev.append((t, 0, A.TICK(t), 'tick'))
            if t % DAY_NS == 0:
                ev.append((t, 1, A.CHECKPOINT(1 + i // 24, t), 'checkpoint'))
    for r in next(t for t in tables(sec) if t[0][0] == 'Record at')[1:]:
        ev += [(when(r[0]), 2, rec, r[2]) for rec in record(r[1], when(r[0]))]
    ev.sort(key=lambda e: e[:2])
    ends = re.search(f'process ends after the CHECKPOINT of {AT}', line)
    turn = re.search(f'Version 4 applies the stream up to the CHECKPOINT of {AT}, version 5', line)
    lives = [(par['R'], None)]
    if ends or turn:
        epoch = 1 + (when((ends or turn).group(1)) - g.START_NS) // DAY_NS
        lives = [(4 if turn else par['R'], epoch), (par['R'], None)]
    return par, [(e[2], e[0], e[3]) for e in ev], lives


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('X4'):
        for r, n, h, out in tables(sec)[0][1:]:
            if num(r) == 6:
                continue                                    # these models have no version 6
            try:
                make({**BASE, 'R': num(r), 'N': num(n), 'HOLD_DAYS': num(h)})
                got = 'accepted'
            except (A.Refused, REFUSED):
                got = 'refused'
            cmp((r, n, h), got, out)
        return count, err
    par, evs, lives = records(sec)
    g = A.Model(**par)

    def field(m, h, f):
        o, n, s = A.F[g.kind(h)][f]
        b = m.slot(h) if hasattr(m, 't') else m.slot(h).b
        return int.from_bytes(b[o:o + n], 'little', signed=bool(s))
    want, answers = collections.defaultdict(list), {}       # what each TICK's table has to say; response by slot
    shown = [t for t in tables(sec) if t[0][0] == 'After the TICK']
    for r in shown[0][1:]:
        for f, c in zip((h.strip('`') for h in shown[0][0][2:]), r[2:]):
            if f == 'state':
                cmp((r[0], 'name of the state'), STATES[num(c)] if num(c) < 6 else None, c.split('`')[1])
            want[when(r[0])].append((1 if f == 'open_to_buy' else 3 if f in LEDGER else int(r[1]), f, num(c)))
    for t, h, text in re.findall(f'^After the TICK of {AT}, slot (\\d+) has (.*)\\.$', sec, re.M):
        want[when(t)] += [(int(h), f, num(v)) for f, v in re.findall(r'`(\w+)` ([\d,]*\d)', text)]
    left = sum(map(len, want.values()))

    def before(m, r):
        return len(m.egress), len(m.dlq)

    def seen(m, i, told):
        nonlocal left
        r, t, out = evs[i]
        if out == 'tick':
            for h, f, v in want[t]:
                cmp((t // HOUR % 24, h, f), field(m, h, f), v)
                left -= 1
                if h in answers:
                    cmp((h, 'response'), field(m, h, 'response'), answers[h])
        elif out != 'checkpoint':
            emitted, dead = len(m.egress) > told[0], m.dlq[told[1]][45:48] if len(m.dlq) > told[1] else None
            leg = u(r, 20, 2) == 3 and dead is None         # the outcome of a request is that of its AUTH_DECIDE
            cmp((i, 'outcome'), (emitted, dead), (out.startswith('approved') and not leg, bytes((0, int(re.search(r'reason (\d+)', out).group(1)), 0)) if out.startswith('dead') else None))
            if u(r, 20, 2) == 2:
                answers[u(r, 68, 4)] = 1 if out.startswith('approved') else int(re.search(r'code (\d)', out).group(1))
    recs = [e[0] for e in evs]
    run = five.play(make, par, recs, lives, seen, before)
    assert left == 0, (sec[:20], left)
    if len(lives) > 1:
        cmp('equal to the run without a change or a restart', run == five.play(make, par, recs, [(par['R'], None)]), True)
    end = run[1]
    for z, text in re.findall(r'^`statement\(0, \d\)`, slot (\d): (.*)\.$', sec, re.M):
        fs = re.findall(r'`(\w+)` ([\d,]*\d)', text)
        assert len(fs) == 11
        for f, c in fs:
            o, n, s = A.F['STATEMENT'][f]
            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(c))
    cmp('recon_breaks', int.from_bytes(end[28:32], 'little'), 0)
    return count, err


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in alone():
        for m in re.finditer(r'(?<![\w`.:])(\d+(?:,\d{3})*)(?![\w:])', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line = sec[row:sec.find('\n', i)]
            cells = sec[row:i].count('|')
            result = (line.startswith('|') and cells >= 3 and '|---' not in line and 'Record at' not in line and ' 2028 ' not in line
                      and re.match(r'\| \d+ \w+ \d\d:\d\d \| \d+ \|', line) or line.startswith('`statement') and i > row + line.find(':')
                      or line.startswith('After the TICK of') and i > row + line.find(' has ')
                      or line.startswith('|') and re.search(r'\| (dead-lettered, reason|declined, code) $', sec[row:i]))
            if not result:
                continue                                    # prose, a record, a time or a slot number: parts_prose.py has the prose
            n += 1
            if not example(sec[:i] + str(num(m.group(1)) + 1) + sec[j:], make)[1]:
                silent.append((sec.split(':')[0], line[:60], m.group(1)))
    return n, silent


REFUSED = A.Refused


def refusals(mod):
    global REFUSED
    REFUSED = mod.Refused
