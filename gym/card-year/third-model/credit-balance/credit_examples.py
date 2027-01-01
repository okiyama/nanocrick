"""Reads credit-balance-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""
import collections
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
import refunds_examples as nine                             # the reader of version 9's examples
import credit_a as A
import credit_b as B
from credit_a import DAY_NS, NS, seal, u

five, num, when, tables, NUM, AT = nine.five, nine.num, nine.when, nine.tables, nine.NUM, nine.AT
five.MON.update(May=5, Jun=6, Jul=7)                        # months that no earlier example has
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/credit-balance-examples.md')
BASE = {**nine.BASE, 'R': 14, 'PAYOUT_DAYS': 5, 'PAYOUT_CYCLES': 6}
HOUR = 3_600 * NS
VALUES = 2_086                                                  # so many values the examples state: a row that is lost shows here


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def record(cell, t):
    """The records of one row."""
    m = re.search(f', stamped {AT}', cell)
    if m:
        cell, t = cell.replace(m.group(0), ''), when(m.group(1))
    acc = 1 + int((re.search(r', account (\d)', cell) or [0, 0])[1])
    if cell.startswith('`PAYMENT`: numbers'):
        a, b, x = re.search(r'numbers (\d+) to (\d+), ([\d,]+) each', cell).groups()
        return [A.PAY(1, 2, n, num(x), t) for n in range(int(a), int(b) + 1)]
    if cell.startswith('`PAYOUT_REQUEST`'):
        r = A.PAYOUT_REQUEST(int(re.search(r'slot (\d+)', cell)[1]), acc, t, num((re.search(r'amount (\d+)', cell) or '01')[1]))
    elif cell.startswith('`REFUND_TAKE_BACK`'):
        s, x, why = re.search(r'slot (\d+), ([\d,]+), reason (\d+)', cell).groups()
        r = A.TAKE_BACK(int(s), acc, num(x), t, int(why))
    else:
        return nine.record(cell, t)
    r = bytearray(r)
    for b, v in re.findall(r'payload byte (\d+) set to (\d+)', cell):
        r[64 + int(b)] = int(v)
    return [seal(r)]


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
    ev = [(g.START_NS - HOUR, 2, A.OPENACC(1, 100_000, 1, g.START_NS - HOUR), 'dropped')]
    for i in range(24 * par['DAYS'] + 1):
        t = g.START_NS + i * HOUR
        if not gap[0] < t < gap[1]:
            ev.append((t, 0, A.TICK(t), 'tick'))
            if t % DAY_NS == 0:
                ev.append((t, 1, None, 'checkpoint'))
    for at, cell, out in tables(sec)[0][1:]:
        ev += [(when(at), 2, r, out) for r in record(cell, when(at))]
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


def field(m, g, h, f):
    o, n, s = A.F[g.kind(h)][f]
    b = m.slot(h) if hasattr(m, 't') else m.slot(h).b
    return int.from_bytes(b[o:o + n], 'little', signed=bool(s))


def example(sec, make):
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if sec.startswith('CX1'):
        for r, d, w, k, y, n in tables(sec)[0][1:]:
            try:
                m = make({**BASE, 'R': num(r), 'DAYS': num(d), 'PAYOUT_DAYS': num(w), 'PAYOUT_CYCLES': num(k)})
                got = (m.slot_count, m.Y) if hasattr(m, 'Y') else (m.slots, m.y)
            except (A.Refused, *REFUSED):
                got = None, None
            cmp((r, d, w, k, 'slot_count'), got[0], None if n == 'refused' else num(n))
            cmp((r, d, w, k, 'per account'), got[1], None if y == 'refused' else num(y))
        return count, err
    if sec.startswith(('CX2', 'CX3')):
        t = when('3 Jan 10:00')
        for cell, out in tables(sec)[0][1:]:
            m = make({**BASE, 'R': 14 if sec.startswith('CX2') else 13})
            for r in (A.TICK(t), *record(cell, t + NS)):
                m.push(r)
            cmp(cell, m.dlq[0][45:48] if m.dlq else None, None if out == 'dropped' else b'\0\x0b\0')
            cmp((cell, 'output'), len(m.egress), 0)
        return count, err
    if sec.startswith('CX4'):
        for s in nine.sections():
            got = nine.records(s)
            if not got or got[0]['R'] != 9 or len(got[2]) > 1 or any(r != 9 for r, _ in got[2]):
                continue
            old, new = make({**got[0], 'R': 13}), make({**got[0], 'R': 14, 'PAYOUT_CYCLES': 6})
            for r, *_ in got[1]:
                old.push(r), new.push(r)
            a, b = five.table(old), five.table(new)
            cmp((s.split(':')[0], 'slots'), a, b[:len(a)])
            cmp((s.split(':')[0], 'the rest'), any(b[len(a):]), False)
            beyond = {n for n, r in enumerate(old.dlq) if r[45:48] == b'\xff\x08\0'}     # RX2 and RX5: the slot is a PAYOUT slot now
            cmp((s.split(':')[0], 'has a record behind the table'), bool(beyond), s.startswith(('RX2', 'RX5')))
            told = [r[:45] + b'\0\x0b\0' + r[48:] if n in beyond else r for n, r in enumerate(old.dlq)]
            cmp((s.split(':')[0], 'outputs'), (old.egress, told), (new.egress, new.dlq))
        return count, err
    if sec.startswith('CX5'):
        cmp('slots', [getattr(m, 'slot_count', None) or m.slots for m in (make({**BASE, 'R': 13}), make(BASE))], [25, 49])
        return count, err
    par, evs, lives = records(sec)
    g, want, last = A.Model(**par), collections.defaultdict(list), []
    for at, h, cell in tables(sec)[1][1:]:
        got = re.findall(rf'`(\w+)` ({NUM})', cell)
        assert len(got) == cell.count('`') // 2, cell
        h = int(h)
        led = g.kind(h) == 'LEDGER'
        for f, v in got:
            (last if at == 'end of the run' else want[when(at)]).append((h - g.A if led and f in ('open_to_buy', 'cycle_requests') else h, f, num(v)))
    told, tables_, run, same = observe(sec.split(':')[0], make, par, evs, lives, set(want))
    assert set(want) == set(tables_), (sec[:20], 'a time without a TICK')

    def cell(t, h, f):
        o, n, s = A.F[g.kind(h)][f]
        return int.from_bytes(t[64 * h + o:64 * h + o + n], 'little', signed=bool(s))
    for i, out, code in told:
        cmp((i, 'outcome'), out, evs[i][2])
        cmp((i, 'code'), code, 1 if evs[i][2].startswith('approved') else None)
    for t in sorted(want):
        for h, f, v in want[t]:
            cmp((t // HOUR % 24, h, f), cell(tables_[t], h, f), v)
    if len(lives) > 1:
        cmp('equal to the run without a restart', same, True)
    end = run[1]
    for h, f, v in last:
        cmp(('end', h, f), cell(end, h, f), v)
    cmp('recon_breaks', int.from_bytes(end[28:32], 'little'), 0)
    return count, err


LAST = [None, None]                                        # the run that was played last, for a document whose results are changed


def observe(name, make, par, evs, lives, times):
    """Plays a run -> ([(index, outcome, code of a request)], {time: table after its TICK}, run, equal to the run in one life)."""
    recs = [e[0] for e in evs]
    key = name, make, tuple(par.items()), tuple(recs), tuple(lives), tuple(sorted(times))
    if LAST[0] == key:
        return LAST[1]
    g, told, seen_at = A.Model(**par), [], {}

    def seen(m, i, before):
        r, t, out = evs[i]
        if out == 'tick':
            if t in times:
                seen_at[t] = five.table(m)
        elif out != 'checkpoint':
            asks = u(r, 20, 2) == 2
            did = 'dead letter' if len(m.dlq) > before[1] else 'dropped'
            a, n = divmod(u(r, 68, 4) - g.P0, g.N) if asks else (0, 0)
            code = field(m, g, 1 + a, 'decision_log') >> 4 * (n - field(m, g, 1 + a, 'window_base')) & 15 if asks else None
            if u(r, 20, 2) in (2, 3, 4) and out.startswith('approved'):     # one row stands for all records of a purchase
                did = 'approved, emitted' if did == 'dropped' and (len(m.egress) > before[0]) == asks else did
            told.append((i, did, code if asks else 1 if out.startswith('approved') else None))
    run = five.play(make, par, recs, lives, seen, lambda m, r: (len(m.egress), len(m.dlq)))
    same = len(lives) == 1 or run == five.play(make, par, recs, [(par['R'], None)])
    LAST[:] = key, (told, seen_at, run, same)
    return LAST[1]


def results(sec):
    """(start, end) of every number that is a result of the example."""
    for m in re.finditer(r'(?<=` )−?(\d+(?:,\d{3})*)(?![\w:])', sec):
        row = sec.rfind('\n', 0, m.start()) + 1
        if re.match(r'\| (\d+ \w+ \d\d:\d\d|end of the run) \| \d+ \|', sec[row:]):
            yield m.span()


REFUSED = B.Refused,
