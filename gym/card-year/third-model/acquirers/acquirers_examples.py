"""Reads acquirers-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
import refunds_examples as nine                             # and through it the readers of versions 5 and 7
import acquirers_a as A
from acquirers_a import DAY_NS, seal, u, via

five = nine.five
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/acquirers-examples.md')
BASE = {**nine.BASE, 'R': 19, 'Q': 3}
HOUR, AT, NUM, num, when, tables = nine.HOUR, nine.AT, nine.NUM, nine.num, nine.when, nine.tables
VALUES = 1_094                                               # so many values the examples state: a row that is lost shows here


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def record(cell, t, par):
    """The records of one row."""
    if cell == '`CHECKPOINT`':
        return [None]
    acc = 2 if re.search(r', account 1\b', cell) or cell == '`ACCOUNT_OPEN`: account 1' else 1
    stamp = re.search(f'stamped {AT}', cell)
    t = when(stamp.group(1)) if stamp else t
    if cell.startswith('`ACCOUNT_OPEN`'):
        return [A.OPENACC(acc, 1_000_000, 1, t)]
    if cell.startswith('`LIMIT_SET`'):
        return [A.LIMIT(1, num(cell.split(': ')[1]), t)]
    if cell.startswith('`PAYMENT`'):
        n, x = re.search(r'number (\d+), ([\d,]+)', cell).groups()
        return [A.PAY(1, 2, int(n), num(x), t)]
    slot, x = re.search(r'slot (\d+), ([\d,]*\d)', cell).groups()
    slot, x = int(slot), num(x)
    named = re.search(r'`account_slot` (\d+)', cell)
    acc = int(named.group(1)) if named else acc
    if cell.startswith('`REFUND`'):
        app = re.search(r'for (?:slot (\d+)|no purchase)', cell).group(1)
        out = [A.REFUND(slot, acc, int(app or 0), x, t)]
    elif cell.startswith('`REVERSAL`'):
        out = [A.REVERSE(acc, slot, x, t)]
    else:
        out = []
        if cell.startswith(('purchase', '`AUTH_DECIDE`')):
            out.append(A.DECIDE(acc, slot, x, t))
        if cell.startswith(('purchase', '`AUTH_RECORD`', '`AUTH_DECIDE`, then `AUTH_RECORD`')):
            out.append(A.RECORD(acc, slot, x, t))
        if cell.startswith(('purchase', '`CLEARING`')):
            part = re.search(r'`part` (\d+), `more` (\d+)', cell)
            out.append(A.PART(acc, slot, x, t, *map(int, part.groups() if part else (0, 0))))
        assert out, cell
    merchant, bank = re.search(r', merchant ([\d,]*\d)', cell), re.search(r', bank ([\d,]*\d)', cell)
    merchant = num(merchant.group(1)) if merchant else 77
    if par['R'] >= 19 or bank:                              # an older version knows no bank: the bytes stay 0
        out = [via(r, bank and num(bank.group(1)), par['Q'], merchant) for r in out]
    for b, v in re.findall(r'payload byte (\d+) set to (\d+)', cell):
        spoilt = [bytearray(r) for r in out]
        for r in spoilt:
            r[64 + int(b)] = int(v)
        out = [seal(r) for r in spoilt]
    return out


def records(sec):
    """(parameters, [(record, time, outcome)], lives) in stream order, or None for a section without a run."""
    line = re.search(r'^Run: (.*)$', sec, re.M)
    if not line:
        return None
    line = line.group(1)
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    g = A.Model(**par)
    gap = re.search(f'No TICK after {AT} and before {AT}', line)
    gap = [when(s) for s in gap.groups()] if gap else (0, 0)
    ev = [(g.START_NS - HOUR, 2, A.OPENACC(1, 1_000_000, 1, g.START_NS - HOUR), 'dropped')]
    for i in range(24 * par['DAYS'] + 1):
        t = g.START_NS + i * HOUR
        if not gap[0] < t < gap[1]:
            ev.append((t, 0, A.TICK(t), 'tick'))
            if t % DAY_NS == 0:
                ev.append((t, 1, None, 'checkpoint'))
    for at, cell, out in next(t for t in tables(sec) if t[0][0] == 'Record at')[1:]:
        ev += [(when(at), 2, r, out if r else 'checkpoint') for r in record(cell, when(at), par)]
    ev.sort(key=lambda e: e[:2])
    ends = re.search(f'process ends after the CHECKPOINT of {AT}', line)
    lives, evs, epoch = [(par['R'], None)], [], 0
    for t, _, r, out in ev:
        if out == 'checkpoint':
            epoch += 1
            r = A.CHECKPOINT(epoch, t)
            if ends and t == when(ends.group(1)):
                lives.insert(0, (par['R'], epoch))
        evs.append((r, t, out))
    assert len(lives) == 1 + bool(ends)
    return par, evs, lives


def slot_of(g, name):
    """The slot of a column of a table of banks."""
    word, *n = name.split()
    return g.Y0 + {'issuer': lambda i: i - 1, 'acquirer': lambda q: g.I + q - 1, 'unassigned': lambda: g.I + g.Q}[word](*map(int, n))


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('RQ37'):
        names, *lines = tables(sec)[0]
        for *row, out in lines:
            try:
                make({**BASE, **{k.strip('`'): num(v) for k, v in zip(names, row)}})
                got = 'accepted'
            except (A.Refused, REFUSED):
                got = 'refused'
            cmp(tuple(row), got, out)
        return count, err
    if sec.startswith('RQ38'):                              # a program's refusals: no model has a manifest
        return len(tables(sec)[0]) - 1, err
    par, evs, lives = records(sec)
    g = A.Model(**par)

    def field(m, h, f):
        o, n, s = A.F[g.kind(h)][f]
        b = m.slot(h) if hasattr(m, 't') else m.slot(h).b
        return int.from_bytes(b[o:o + n], 'little', signed=bool(s))
    want = collections.defaultdict(list)                    # what the table after each TICK has to say
    for t in tables(sec):
        if t[0][0] == 'After the TICK':
            for r in t[1:]:
                for name, c in zip(t[0][2:], r[2:]):
                    want[when(r[0])].append((slot_of(g, name), r[1].strip('`'), num(c)))
    for t, h, text in re.findall(f'^After the TICK of {AT}, slot (\\d+) has (.*)\\.$', sec, re.M):
        got = re.findall(rf'`(\w+)` ({NUM})', text)
        assert len(got) == text.count('`') // 2, text
        want[when(t)] += [(int(h), f, num(v)) for f, v in got]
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
        elif out != 'checkpoint':
            emitted, dead = len(m.egress) > told[0], m.dlq[told[1]][45:48] if len(m.dlq) > told[1] else None
            kind = u(r, 20, 2)
            reason = re.match(r'dead letter, reason (\d+)', out)
            reason = reason and {11: b'\0\x0b\0', 8: b'\xff\x08\0'}[int(reason.group(1))]
            cmp((i, 'outcome'), (emitted, dead), (out == 'approved, emitted' and kind == 2, reason))
            if kind == 2 and not reason:
                a, n = divmod(u(r, 68, 4) - g.P0, g.N)
                log = field(m, 1 + a, 'decision_log') >> 4 * (n - field(m, 1 + a, 'window_base')) & 15
                cmp((i, 'code'), log, 1 if out.startswith('approved') else int(re.search(r'code (\d)', out).group(1)))
    recs = [e[0] for e in evs]
    run = five.play(make, par, recs, lives, seen, before)
    assert left == 0, (sec[:20], left)
    if len(lives) > 1:
        cmp('equal to the run without a restart', run == five.play(make, par, recs, [(par['R'], None)]), True)
    end = run[1]
    for z, text in re.findall(r'^`statement\(0, \d\)`, slot (\d): (.*)\.$', sec, re.M):
        for f, c in re.findall(rf'`(\w+)` ({NUM})', text):
            o, n, s = A.F['STATEMENT'][f]
            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(c))
    if '`recon_breaks`' not in sec:
        cmp('recon_breaks', int.from_bytes(end[28:32], 'little'), 0)
    return count, err


def results(sec):
    """(start, end) of every number that is a result of the example."""
    for m in re.finditer(r'(?<![\w`.:(])(\d+(?:,\d{3})*)(?![\w:])', sec):
        i = m.start()
        row = sec.rfind('\n', 0, i) + 1
        line, cells = sec[row:sec.find('\n', i)], sec[row:i].count('|')
        if (line.startswith('|') and cells >= 3 and re.match(r'\| \d+ \w+ \d\d:\d\d \| `', line) and re.match(r'\| [^|]* \| `\w+` \| [−\d]', line)
                or line.startswith('`statement') and i > row + line.find(':')
                or line.startswith('After the TICK of') and i > row + line.find(' has ')):
            yield m.span()


REFUSED = A.Refused


def refusals(mod):
    global REFUSED
    REFUSED = mod.Refused
