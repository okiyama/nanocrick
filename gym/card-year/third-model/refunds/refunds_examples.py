"""Reads refunds-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_examples as seven                              # and through it the reader of version 5's examples
import refunds_a as A
from refunds_a import DAY_NS, NS, seal, u

five = seven.five
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/refunds-examples.md')
BASE = dict(R=9, A=2, START_DAY=21_184, DAYS=60, N=4, F=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
HOUR = 3_600 * NS
AT = r'(\d+ \w+ \d\d:\d\d)'
NUM = r'−?\d{1,3}(?:,\d{3})+|−?\d+'
LEDGER = 'posted_balance', 'cycle_purchases', 'cycle_payments', 'past_due', 'cycle_late_fee'
VALUES = 2_639                                              # so many values the examples state: a row that is lost shows here
when, tables = five.when, five.tables
num = lambda s: int(s.replace(',', '').replace('−', '-'))


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def record(cell, t):
    """The records of one row."""
    if cell == '`CHECKPOINT`':
        return [None]
    if cell.startswith('`LIMIT_SET`'):
        return [A.LIMIT(1, num(cell.split(': ')[1]), t)]
    if cell.startswith('`PAYMENT`'):
        n, x = re.search(r'number (\d+), ([\d,]+)', cell).groups()
        return [A.PAY(1, 2, int(n), num(x), t)]
    slot, x = re.search(r'slot (\d+), ([\d,]*\d)', cell).groups()
    slot, x = int(slot), num(x)
    if cell.startswith('`REFUND`'):
        app = re.search(r'for (?:slot (\d+)|no purchase)', cell).group(1)
        acc = re.search(r', account (\d)', cell)
        r = bytearray(A.REFUND(slot, 1 + int(acc.group(1)) if acc else 1, int(app or 0), x, t))
        for b, v in re.findall(r'payload byte (\d+) set to (\d+)', cell):
            r[64 + int(b)] = int(v)
        for f, v in re.findall(r', `(\w+)` (\d+)', cell):
            r[{'category_code': 20, 'secondary_value': 32, 'record_flags': 44, 'issuer': 78}[f]] = int(v)
        return [seal(r) if r[44] else bytes(r)]             # sealing sets the bit that says that a CRC is there
    legs = [A.DECIDE(1, slot, x, t), A.RECORD(1, slot, x, t)]
    if cell.startswith('purchase'):
        return legs + [A.PART(1, slot, x, t)]
    if cell.startswith('`AUTH_DECIDE`, then `AUTH_RECORD`'):
        return legs
    if cell.startswith('`CLEARING`'):
        return [A.PART(1, slot, x, t, *map(int, re.search(r'`part` (\d+), `more` (\d+)', cell).groups()))]
    assert cell.startswith('`REVERSAL`'), cell
    return [A.REVERSE(1, slot, x, t)]


def records(sec):
    """(parameters, [(record, time, outcome)], lives) in stream order, or None for a section without a run."""
    line = re.search(r'^Run: (.*)$', sec, re.M)
    if not line:
        return None
    line = line.group(1)
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}
    if par['R'] == 8:                                       # these models have no version 8; RX3 states nothing in which 7 differs
        par['R'] = 7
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
        ev += [(when(at), 2, r, out if r else 'checkpoint') for r in record(cell, when(at))]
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


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('RX4'):
        for r, n, f, a, out in tables(sec)[0][1:]:
            if num(r) in (6, 8):
                continue                                    # these models have neither version
            try:
                make({**BASE, 'R': num(r), 'N': num(n), 'F': num(f), 'A': num(a)})
                got = 'accepted'
            except (A.Refused, REFUSED):
                got = 'refused'
            cmp((r, n, f, a), got, out)
        return count, err
    if sec.startswith('RX6'):                               # a program's refusals: no model has a manifest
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
                for f, c in zip((h.strip('`') for h in t[0][2:]), r[2:]):
                    want[when(r[0])].append((1 if f == 'open_to_buy' else 3 if f in LEDGER else int(r[1]), f, num(c)))
    for t, h, text in re.findall(f'^After the TICK of {AT}, slot (\\d+) has (.*)\\.$', sec, re.M):
        want[when(t)] += [(int(h), f, num(v)) for f, v in re.findall(rf'`(\w+)` ({NUM})', text)]
    left = sum(map(len, want.values()))

    def before(m, r):
        return len(m.egress), len(m.dlq)

    def seen(m, i, told):
        nonlocal left
        r, t, out = evs[i]
        if out == 'tick':
            for h, f, v in want[t]:
                cmp((five.A.u(r, 8, 8) // HOUR % 24, h, f), field(m, h, f), v)
                left -= 1
        elif out != 'checkpoint':
            emitted, dead = len(m.egress) > told[0], m.dlq[told[1]][45:48] if len(m.dlq) > told[1] else None
            kind = u(r, 20, 2)
            reason = re.match(r'dead letter, reason (\d+)', out)
            reason = reason and {11: b'\0\x0b\0', 8: b'\xff\x08\0'}[int(reason.group(1))]
            cmp((i, 'outcome'), (emitted, dead), (out == 'approved, emitted' and kind == 2, reason))
            if kind == 2:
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
        fs = re.findall(rf'`(\w+)` ({NUM})', text)
        assert len(fs) == 7
        for f, c in fs:
            o, n, s = A.F['STATEMENT'][f]
            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(c))
    cmp('recon_breaks', int.from_bytes(end[28:32], 'little'), 0)
    return count, err


def results(sec):
    """(start, end) of every number that is a result of the example."""
    for m in re.finditer(r'(?<![\w`.:(])(\d+(?:,\d{3})*)(?![\w:])', sec):
        i = m.start()
        row = sec.rfind('\n', 0, i) + 1
        line, cells = sec[row:sec.find('\n', i)], sec[row:i].count('|')
        if (line.startswith('|') and cells >= 3 and re.match(r'\| \d+ \w+ \d\d:\d\d \| \d+ \|', line) and '---' not in line
                or line.startswith('`statement') and i > row + line.find(':')
                or line.startswith('After the TICK of') and i > row + line.find(' has ')):
            yield m.span()


REFUSED = A.Refused


def refusals(mod):
    global REFUSED
    REFUSED = mod.Refused
