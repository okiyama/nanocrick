"""Reads account-openings-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import datetime
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_examples as seven
import openings_a as A
from openings_a import DAY_NS, NS, u

five = seven.five
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/account-openings-examples.md')
BASE = dict(R=18, A=2, START_DAY=21_184, DAYS=60, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
HOUR = 3_600 * NS
AT = r'(\d+ \w+(?: 2028)? \d\d:\d\d)'
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
FIELD = r'`(\w+)` (−?[\d,]*\d)'
num, tables, table = five.num, five.tables, five.table
GRACE = False                                               # bit 1 of a statement's flags is of version 8: the models of this folder do not have it


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def when(s):
    """'31 Dec 23:00' is the day before the range; the December of 2028 is written with its year."""
    d, mo, y, h, mi = re.match(r'(\d+) (\w+)( 2028)? (\d+):(\d+)', s).groups()
    return A.ts('%d-%02d-%02dT%s:%s' % (2027 if mo == 'Dec' and not y else 2028, MON[mo], int(d), h, mi))


def record(cell, t):
    """The records of one row, all but a TICK and a CHECKPOINT."""
    stamp = re.search(f'stamped {AT}', cell)
    t = when(stamp.group(1)) if stamp else t
    slot = int(re.search(r'slot (\d+)', cell).group(1))
    if cell.startswith('`ACCOUNT_OPEN`'):
        return [A.OPENACC(slot, num(re.search(r'limit ([\d,]+\d)', cell).group(1)), int(re.search(r'cycle day (\d+)', cell).group(1)), t)]
    x = num(re.search(r'([\d,]*\d)$', cell).group(1))
    if cell.startswith('`LIMIT_SET`'):
        return [A.LIMIT(slot, x, t)]
    if cell.startswith('`PAYMENT`'):
        return [A.PAY(slot - 2, 2, int(re.search(r'number (\d+)', cell).group(1)), x, t)]
    if cell.startswith('`REVERSAL`'):
        return [A.REVERSE(1, slot, x, t)]
    part = re.search(r'`part` (\d+), `more` (\d+)', cell)
    to = re.search(r', issuer (\d+): ', cell)
    to = {'issuer': int(to.group(1))} if to else {}
    kinds, out = re.findall(r'`([A-Z_]+)`', cell.split(':')[0]), []
    for k in kinds:
        out.append(A.DECIDE(1, slot, x, t, **to) if k == 'AUTH_DECIDE' else A.RECORD(1, slot, x, t, **to) if k == 'AUTH_RECORD'
                   else A.PART(1, slot, x, t, *(map(int, part.groups()) if part else (0, 0))))
    return out


def records(sec):
    """(parameters, [(record, time, outcome)], lives) in stream order, or None for a section without a run."""
    line = re.search(r'^Run: (.*)$', sec, re.M)
    if not line:
        return None
    line = line.group(1)
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    g, ev = A.Model(**par), []
    gap = re.search(f'No TICK after {AT} and before {AT}', line)
    gap = [when(s) for s in gap.groups()] if gap else (0, 0)
    for i in range(24 * par['DAYS'] + 1):
        t = g.START_NS + i * HOUR
        if not gap[0] < t < gap[1]:
            ev.append((t, 0, A.TICK(t), 'tick'))
            if t % DAY_NS == 0:
                ev.append((t, 1, None, 'checkpoint'))
    for r in next(t for t in tables(sec) if t[0][0] == 'Record at')[1:]:
        t = when(r[0])
        if r[1].startswith('`TICK`'):
            ev.append((t, 2, A.TICK(when(re.search(f'stamped {AT}', r[1]).group(1))), r[2]))
        elif r[1] == '`CHECKPOINT`':
            ev.append((t, 2, None, 'checkpoint'))
        else:
            ev += [(t, 2, rec, r[2]) for rec in record(r[1], t)]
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
    if ends or turn:
        lives = [(int(turn.group(1)) if turn else par['R'], epochs[when((turn.group(2) if turn else ends.group(1)))]), (par['R'], None)]
    return par, out, lives


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('X1'):
        for r, n, h, out in tables(sec)[0][1:]:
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
    want = collections.defaultdict(list)                    # what the table has to say after a TICK or at a CHECKPOINT
    shown = next((t for t in tables(sec) if t[0][0] == 'After the TICK'), [])
    for r in shown[1:]:
        for f, c in zip((h.strip('`') for h in shown[0][2:]), r[2:]):
            want['tick', when(r[0])].append((int(r[1]) - (par['A'] if f == 'open_to_buy' else 0), f, num(c)))
    for word, kind in (('After the TICK', 'tick'), ('At the CHECKPOINT', 'checkpoint')):
        for t, h, text in re.findall(f'^{word} of {AT}, slot (\\d+) has (.*)\\.$', sec, re.M):
            want[kind, when(t)] += [(int(h), f, num(v)) for f, v in re.findall(FIELD, text)]
    left = sum(map(len, want.values()))

    def before(m, r):
        return len(m.egress), len(m.dlq)

    def seen(m, i, told):
        nonlocal left
        r, t, out = evs[i]
        for h, f, v in want.get((out, t), ()):
            cmp((out, t // HOUR % 24, h, f), field(m, h, f), v)
            left -= 1
        if out not in ('tick', 'checkpoint'):
            emitted = len(m.egress) > told[0]
            decide = r[22] == 1 and u(r, 20, 2) == 2
            cmp((i, 'outcome'), (emitted, len(m.dlq) > told[1]), (decide and out.startswith('approved'), False))
            if decide and 'code' in out:                    # the answer is in the log until the window closes
                h, k = u(r, 16, 4), (u(r, 68, 4) - g.P0) % g.N
                cmp((i, 'code'), field(m, h, 'decision_log') >> 4 * (k - field(m, h, 'window_base')) & 15, int(re.search(r'code (\d)', out).group(1)))
    recs = [e[0] for e in evs]
    run = five.play(make, par, recs, lives, seen, before)
    assert left == 0, (sec[:20], left)
    if len(lives) > 1:
        cmp('equal to the run without a change or a restart', run == five.play(make, par, recs, [(par['R'], None)]), 'this is not the run' not in sec)
    end = run[1]
    for a, c, z, text in re.findall(r'^`statement\((\d), (\d)\)`, slot (\d+): (.*)\.$', sec, re.M):
        assert int(z) == g.S0 + int(a) * g.C + int(c), (sec[:20], z)
        for day, name in re.findall(r'([\d,]+\d) \((\d+ \w+(?: 2028)?)\)', text):
            cmp((name, 'day number'), num(day), when(name + ' 00:00') // DAY_NS)
        fs = re.findall(FIELD, text)
        assert len(fs) == 11, (sec[:20], len(fs))
        for f, v in fs:
            o, n, s = A.F['STATEMENT'][f]
            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(v) & ~2 if f == 'flags' and not GRACE else num(v))
    for z in re.findall(r'^At the end, slot (\d+) is empty\.$', sec, re.M):
        cmp((z, 'empty'), any(end[64 * int(z):64 * int(z) + 64]), False)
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
            dated = line.startswith('`statement') and line.rfind('(', 0, i - row) > line.rfind(')', 0, i - row)
            result = (re.match(r'\| \d+ \w+(?: 2028)? \d\d:\d\d \| \d+ \|', line) and cells >= 3
                      or line.startswith('`statement') and i > row + line.find(':') and not (dated and m.group(1) == '2028')
                      or re.match('(After the TICK|At the CHECKPOINT) of', line) and i > row + line.find(' has ')
                      or re.match(r'\| .* \| declined, code \d \|$', line) and cells == 3)
            if not result:
                continue                                    # prose, a record, a time or a slot number: openings_prose.py has the prose
            n += 1
            try:
                silent += [] if example(sec[:i] + str(num(m.group(1)) + 1) + sec[j:], make)[1] else [(sec.split(':')[0], line[:60], m.group(1))]
            except ValueError:                              # a date that does not exist
                pass
    return n, silent


REFUSED = A.Refused


def refusals(mod):
    global REFUSED
    REFUSED = mod.Refused
