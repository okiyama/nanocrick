"""Reads mid-year-rule-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

A section is a line "Run:", a table of records, and tables of slots at given times. A section may take the records of Y1 and
change them, and may say in a line "Lives:" which version applies the stream up to which epoch; each life then goes on from
the bytes of the last table alone, and the run is also compared with the throughout run of the same stream."""
import collections
import datetime
import hashlib
import os
import re
import limit_a as A
from limit_a import DAY_NS, NS, u

HERE = os.path.dirname(os.path.abspath(__file__))
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md')
MON = dict(Jan=1, Feb=2, Mar=3, Apr=4, Dec=12)
BASE = dict(R=5, A=2, START_DAY=21_184, DAYS=60, N=32, I=4, RUN_TAG=77, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
HOUR = 3_600 * NS
DEAD = b'\0\x0b\0'                                          # dlq_op_index 0, dlq_reason 11
num = lambda s: int(s.replace(',', '').replace('−', '-').split()[0], 0)
sha = lambda b: hashlib.sha256(b).hexdigest()
table = lambda m: m.table() if hasattr(m, 'table') else bytes(m.t)


def sections(letters='KY'):
    text = re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]
    return [s for s in text if s[0] in letters and re.search(r'^Run: ', s, re.M)]


def when(s):
    d, mo, h, mi, sec = re.match(r'(\d+) (\w+) (\d+):(\d+)(?::(\d+))?', s).groups()
    return A.ts('%d-%02d-%02dT%s:%s:%s' % (2027 if mo == 'Dec' else 2028, MON[mo], int(d), h, mi, sec or '00'))


def records(cell, t, g):
    """The records of one row: [(record, what the row's outcome is about)]."""
    a = 1 if 'account 1' in cell else 0
    amount = lambda: num(re.search(r' of ([\d,]+)', cell).group(1))
    kind, value, word, n, last = re.match(r'`(\w+)`(?: ([−\d,]+))?|(requests|request|leg) (\d+)(?: to (\d+))?', cell).groups()
    value = value and num(value.rstrip(','))
    if kind == 'CHECKPOINT':
        return [(None, 'checkpoint')]
    if kind == 'LIMIT_SET':
        r = bytearray(A.LIMIT(a + 1, value, t))
        for k, v in re.findall(r'record byte (\d+) is (\d+)', cell):
            r[int(k)] = int(v)
        for v in re.findall(r'`domain_id` (\d+)', cell):
            r[16] = int(v)
        return [(A.seal(r), 'record')]
    if kind == 'ACCOUNT_OPEN':
        v = re.search(r'limit ([\d,]+), cycle day (\d+)', cell).groups()
        return [(A.OPENACC(a + 1, num(v[0]), int(v[1]), t), 'record')]
    if kind == 'CLEARING':
        return [(A.CLEAR(a + 1, g.P0 + a * g.N + value, amount(), t), 'record')]
    if kind == 'PAYMENT':
        return [(A.PAY(a + 1, g.A, value, amount(), t), 'record')]
    assert word, cell
    iss = re.search(r'issuer (\d+)', cell)
    kw = dict(issuer=int(iss.group(1))) if iss else {}
    out = []
    for k in range(int(n), int(last or n) + 1):
        args = a + 1, g.P0 + a * g.N + k, amount(), t
        out.append((A.DECIDE(*args, **kw), 'decision'))
        if word != 'leg':
            out.append((A.RECORD(*args, **kw), 'leg'))
    return out


def tables(sec):
    """The tables of a section: lists of rows, each a list of cells; the first row is the head."""
    out, fresh = [], True
    for line in sec.split('\n'):
        if line.startswith('|'):
            if '---' not in line:
                if fresh:
                    out.append([])
                out[-1].append([c.strip() for c in line.strip('|').split('|')])
            fresh = False
        else:
            fresh = True
    return out


def parameters(sec):
    line = re.search(r'^Run: (.*)$', sec, re.M).group(1)
    return line, {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line)}}


def rows(sec):
    """[(time, cell, outcome)] of the records, those of Y1 included where the section says so."""
    line = parameters(sec)[0]
    got = [(when(r[0]), r[1], r[2]) for t in tables(sec) if t[0][0] == 'Record at' for r in t[1:]]
    if 'The records of Y1' in line:
        base = rows(next(s for s in sections('Y') if s.startswith('Y1:')))
        at = {r[0] for r in got} if 'in place of' in line else ()
        got = sorted([r for r in base if r[0] not in at] + got, key=lambda r: r[0])
    return got


def stream(sec):
    """(parameters, [(record, time, kind, outcome or None)]) in stream order; the time of a record is its row's."""
    line, par = parameters(sec)
    g = A.Model(**par)
    ticks = range(g.START_NS, g.END_NS + 1, 12 * HOUR if 'TICKs at 00:00 and 12:00 only' in line else HOUR)
    gap = re.search(r'No TICK after (.*?) and before (.*?)\.', line)
    gap = (when(gap.group(1)), when(gap.group(2))) if gap else (0, 0)
    stamp = re.search(r'Request (\d+) is stamped (.*?)\.', line)
    ev = [(t, 0, None, 'tick', None) for t in ticks if not gap[0] < t < gap[1]]
    ev += [(t, 1, None, 'checkpoint', None) for t in ticks if not gap[0] < t < gap[1] and t % DAY_NS == 0]
    ev.append((g.START_NS - HOUR, 2, A.OPENACC(1, 1_000_000, 10, g.START_NS - HOUR), 'record', 'accepted'))
    for t, cell, out in rows(sec):
        s = when(stamp.group(2)) if stamp and cell.startswith('request ' + stamp.group(1)) else t
        ev += [(t, 2, r, what, out) for r, what in records(cell, s, g)]
    out, epoch = [], 0
    for t, _, r, what, want in sorted(ev, key=lambda e: e[:2]):
        if what == 'tick':
            r = A.TICK(t)
        elif what == 'checkpoint':
            epoch += 1
            r = A.CHECKPOINT(epoch, t)
        out.append((r, t, what, want))
    return par, out + [(A.END(), g.END_NS, 'end', None)]


def plan_of(text):
    """'version 4 to epoch 38, then version 5' -> [(4, 38), (5, None)]"""
    return [(int(v), e and int(e)) for v, e in re.findall(r'version (\d)(?: to epoch (\d+))?', text)]


def play(make, par, recs, plan, seen=lambda *_: None, before=lambda *_: None, at=lambda m, j: None):
    """The stream in lives; a life's stop is an epoch, None the end. seen(model, index, record, state before) after each record.
    `at` may spoil a model that has just been loaded: j is the number of the life. Returns ({epoch: table}, table, outputs)."""
    egress, dlq, barriers, i, last = [], [], {}, 0, None
    for j, (version, stop) in enumerate(plan):
        m = make({**par, 'R': version})
        if last:
            m.load(*last)
            at(m, j)
        m.egress, m.dlq = egress, dlq
        while i < len(recs):
            r = recs[i]
            told = before(m, r)
            m.push(r)
            seen(m, i, told)
            i += 1
            if r[22] == 0xFF:
                last = table(m), u(r, 0, 8)
                barriers[last[1]] = last[0]
                if last[1] == stop:
                    break
    return barriers, table(m), b''.join(egress), b''.join(dlq)


def responses(cell):
    out = []
    for part in cell.split(', '):
        v, _, k = part.partition(' × ')
        out += [int(v)] * int(k or 1)
    return out


def example(sec, make):
    """Plays one example on one model. Returns the number of values compared and the list of mismatches."""
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = stream(sec)
    g, recs = A.Model(**par), [e[0] for e in evs]
    want, digests, used = collections.defaultdict(list), {}, 0
    for t in tables(sec):
        for r in t[1:]:
            if t[0][0] == 'At':
                want[when(r[0])].append((int(r[1]), {h.strip('`'): c for h, c in zip(t[0][2:], r[2:]) if c != '—'}))
            elif t[0] == ['Epoch', 'SHA-256']:
                digests[int(r[0])] = r[1].strip('`')

    def field(m, h, f):
        if f in ('payments_window', 'payments_owed'):
            word = field(m, h, 'payments_u48')
            return word >> 43 if f == 'payments_owed' else word % 2**43
        o, n, s = A.F[g.kind(h)][f]
        b = m.slot(h) if hasattr(m, 't') else m.slot(h).b
        return int.from_bytes(b[o:o + n], 'little', signed=bool(s))

    def look(m, t):
        nonlocal used
        for h, fields in want.get(t, []):
            used += 1
            for f, c in fields.items():
                if f == 'Responses':
                    got, exp = [field(m, g.P0 + (h - 1) * g.N + k, 'response') for k in range(g.N)], responses(c)
                    cmp((h, f, t), got, exp + [0] * (g.N - len(exp)))
                elif f == 'Bytes 40 to 47':
                    cmp((h, f, t), bytes(m.slot(h) if hasattr(m, 't') else m.slot(h).b)[40:48].hex(' '), c)
                else:
                    cmp((h, f, t), field(m, h, f), num(c))

    def before(m, r):
        h = u(r, 16, 4)
        return len(m.egress), len(m.dlq), field(m, h, 'decision_log') if 1 <= h <= g.A else None

    def seen(m, i, told):
        r, t, what, out = evs[i]
        eg, dl, log = told
        if what == 'tick' or what == 'checkpoint' and t % HOUR:
            look(m, t) if what == 'tick' else None
        if out is None:
            return
        cmp((i, 'dead letter'), m.dlq[dl][45:48] if len(m.dlq) > dl else None, DEAD if out == 'dead letter' else None)
        if what == 'decision':
            cmp((i, 'emitted'), len(m.egress) > eg, out == 'code 1')
            h = u(r, 16, 4)
            k = (u(r, 68, 4) - g.P0) % g.N - field(m, h, 'window_base')
            if out == 'no code':
                cmp((i, 'log'), field(m, h, 'decision_log'), log)
            else:
                cmp((i, 'code'), field(m, h, 'decision_log') >> 4 * k & 15 if 0 <= k < 16 else None, int(out[5:]))
        if t % HOUR and evs[i + 1][1] != t:
            look(m, t)
    lives = re.search(r'^Lives: (.*?)\.', sec, re.M)
    plan = plan_of(lives.group(1)) if lives else [(par['R'], None)]
    run = play(make, par, recs, plan, seen, before)
    if lives:
        cmp('equal to the throughout run', run == play(make, par, recs, [(par['R'], None)]), True)
    for e, d in digests.items():
        cmp(('SHA-256', e), sha(run[0][e]), d)
    assert used == sum(map(len, want.values())), (sec[:40], used)
    e, d = re.search(r'At the end: (\d+) egress records?, (\d+) dead letters?', sec).groups()
    cmp('egress', len(run[2]) // 128, int(e))
    cmp('dead letters', len(run[3]) // 128, int(d))
    return count, err


def raised(make):
    """Raises each number in the results of the examples by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        for m in re.finditer(r'(?<![\w`.])(0x[0-9a-f]+|\d+(?:,\d{3})*)(?![\w`])', sec):
            i, j = m.start(), m.end()
            head = max(sec.rfind('| At |', 0, i), 0)
            row = sec.rfind('\n', 0, i) + 1
            line = sec[row:sec.find('\n', i)]
            if not (line.startswith('At the end') or 0 < head < row and '\n\n' not in sec[head:i] and sec[row:i].count('|') > 2):
                continue                                    # prose, a record, a time or a slot number
            v = int(m.group(1).replace(',', ''), 16 if 'x' in m.group(1) else 10) + 1
            n += 1
            if not example(sec[:i] + (hex(v) if m.group(1).startswith('0x') else str(v)) + sec[j:], make)[1]:
                silent.append((sec.split(':')[0], line[:60], m.group(1)))
    return n, silent


def named(name):
    return next(s for s in sections() if s.startswith(name + ':'))


def spoiled(text):
    """What a line of Y14 does to a table a life begins with."""
    def at(m, j):
        if 'every count at 0' in text and j == 2:
            for a in range(2):
                put(m, 1 + a, 42, bytes(2))
        if 'zero bytes' in text and j == 1:
            fresh = bytes(64)
            for h in range(len(table(m)) // 64):
                put(m, h, 0, fresh)
            if hasattr(m, 'payments'):
                m.payments = {}
    return at


def put(m, h, off, b):
    if hasattr(m, 't'):
        m.t[64 * h + off:64 * h + off + len(b)] = b
    else:
        m.slot(h).b[off:off + len(b)] = b


def year(make):
    """Y3, Y13 and Y14, whose statements are about more than one run. Returns (values compared, mismatches)."""
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = stream(named('Y1'))
    recs = [e[0] for e in evs]
    whole = play(make, par, recs, [(5, None)])
    for e in range(1, 39):
        cmp(('Y3', e), play(make, par, recs, [(4, e), (5, None)]) == whole, True)
    never = play(make, par, [e[0] for e in stream(named('Y13'))[1]], [(5, None)])
    old = play(make, par, [r for r in recs if r[20:22] != b'\6\0'], [(4, None)])
    cmp('Y13 outputs', never[2:] == old[2:], True)
    cmp('Y13 table', {i for i, (x, y) in enumerate(zip(never[1], old[1])) if x != y} <= set(range(64 + 40, 64 + 46)), True)
    cmp('Y13 zeros', old[1][104:112], bytes(8))
    text = re.search(r'^## Y14:.*?(?=^## )', open(EXAMPLES, encoding='utf-8').read(), re.M | re.S).group(0)
    for name, lives, first, code, egress, dead, digest in tables(text)[0][1:]:
        run = play(make, par, recs, plan_of(lives), at=spoiled(lives))
        cmp((name, 'first'), next(e for e in whole[0] if run[0][e] != whole[0][e]), int(first))
        cmp((name, 'code'), run[1][64 * (9 + 5) + 49], int(code))
        cmp((name, 'outputs'), (len(run[2]) // 128, len(run[3]) // 128), (int(egress), int(dead)))
        cmp((name, 'digest'), sha(run[0][61]), digest.strip('`'))
        if name == 'N2':
            slot = run[0][41][64:128]
            cmp('N2 at 41', (u(slot, 42, 2), u(slot, 8, 8)), (1, 347_000))
            cmp('N2, a kill at 42', play(make, par, recs, [(4, 38), (5, 42), (5, None)], at=spoiled(lives)) == whole, True)
        if name == 'N5':
            slot = run[0][41][64:128]
            cmp('N5 at 41', (u(slot, 44, 2), u(slot, 4, 2)), (5, 6))
    z = stream(named('Y16'))[1]
    cmp('Z', (len(z), sum(e[2] == 'checkpoint' for e in z)), (308, 93))
    return count, err


def date(ns):
    d = datetime.datetime.fromtimestamp(ns // NS, datetime.timezone.utc)
    return d.day, '%d %s' % (d.day, d.strftime('%B')), d.strftime('%H:%M')


def spans(epochs):
    """[31, 38, 39, 40] -> '31, 38 to 40'"""
    out = []
    for e in epochs:
        if out and out[-1][1] == e - 1:
            out[-1][1] = e
        else:
            out.append([e, e])
    return ', '.join(str(a) if a == b else '%d to %d' % (a, b) for a, b in out)


def prose(make):
    """The sentences beside the tables that repeat a number or say what would happen otherwise, each worked out from runs.
    Returns (values compared, mismatches)."""
    err, count = [], 0

    def says(name, pattern, *want):
        nonlocal count
        got = re.search(pattern, whole_text(name))
        count += len(want)
        if not got or got.groups() != tuple(str(w) for w in want):
            err.append((name, pattern[:50], 'text', got and got.groups(), 'model', want))

    def code(run, par, n):
        return run[1][64 * (A.Model(**par).P0 + n) + 49]
    comma = lambda v: format(v, ',')
    get = lambda tab, h, off, size: int.from_bytes(tab[64 * h + off:64 * h + off + size], 'little')

    par, evs = stream(named('K4'))                          # K4: the answer without the limit, and with the right issuer
    recs = [e[0] for e in evs]
    run = play(make, par, recs, [(5, None)])
    free = play(make, par, [r for r in recs if r[20:23] != b'\6\0\1'], [(5, None)])
    par2, ev2 = stream(named('K4').replace(', issuer 2', ''))
    routed = play(make, par2, [e[0] for e in ev2], [(5, None)])
    says('K4', r'Request 1 exceeds the open-to-buy as well and gets (\d), not (\d)', code(run, par, 1), code(free, par, 1))
    says('K4', r'Request 2 is refused by the limit as well and gets (\d), not (\d)', code(run, par, 2), code(routed, par, 2))

    par, evs = stream(named('Y1'))
    recs = [e[0] for e in evs]
    y1 = play(make, par, recs, [(5, None)])
    start, open_ns = A.Model(**par).START_NS, A.Model(**par).OPEN_NS
    six = next(i for i, r in enumerate(recs) if r[20:23] == b'\6\0\1')
    last = max(u(r, 0, 8) for r in recs[:six] if r[22] == 0xFF)
    equal = [e for e in y1[0] if play(make, par, recs, [(4, e), (5, None)]) == y1]
    says('Y1', r'The epochs (.*?) are early: the `LIMIT_SET` is the first data record after the CHECKPOINT of epoch (\d+)', spans(equal), last)
    says('Y3', r'for the change at each of the epochs (.*?)\.', spans(equal[1:]))

    counted = [r for r in recs[:next(i for i, e in enumerate(evs) if e[1] > when('9 Feb 09:10'))] if r[22] == 1 and r[20] == 2]
    says('Y6', r'leg (\d+) of', (u(counted[-1], 68, 4) - A.Model(**par).P0) % par['N'])  # the last request counted before it

    approval = A.Model(**par).P0 + 1                         # Y9: the hold of request 1
    begun = open_ns + get(y1[0][27], approval, 60, 4) * NS
    ends = begun + par['HOLD_DAYS'] * DAY_NS
    gone = next(e for e in y1[0] if get(y1[0][e], approval, 48, 1) == 4)
    change = start + (last - 1) * DAY_NS
    says('Y9', r'confirms the hold on (\d+ \w+) at ([\d:]+)\.', *date(begun)[1:])
    says('Y9', r'term of (\d+) days ends on (\d+ \w+) at ([\d:]+), (\w+) days into version 5', par['HOLD_DAYS'], *date(ends)[1:],
         {1: 'one', 2: 'two', 3: 'three'}[(ends - change) // DAY_NS])
    says('Y9', r'the step of (\d+ \w+) ([\d:]+) ends it', *date(start + (gone - 1) * DAY_NS)[1:])
    says('Y9', r'counted from (\d+ \w+) it would end on (\d+ \w+)\.', date(change)[1], date(change + par['HOLD_DAYS'] * DAY_NS)[1])

    due = get(y1[0][36], 5, 32, 4)                           # Y10: STATEMENT 5
    says('Y10', r'`minimum_due` ([\d,]+) and `due_day` ([\d,]+), the (\d+)th of (\w+)', comma(get(y1[0][36], 5, 44, 4)), comma(due),
         date(due * DAY_NS)[0], date(due * DAY_NS)[1].split()[1])
    says('Y10', r'finds ([\d,]+) paid', comma(get(y1[0][36], 3, 48, 8)))

    n2 = [(4, 38), (5, 40), (5, None)]                       # Y14
    lost = spoiled('every count at 0')
    a, b = play(make, par, recs, n2, at=lost)[0][41], y1[0][41]
    says('Y14', r'N2 has `cycle_requests` (\d+) and `open_to_buy` ([\d,]+) at epoch 41, where Y1 has (\d+) and ([\d,]+)\.',
         get(a, 1, 42, 2), comma(get(a, 1, 8, 8)), get(b, 1, 42, 2), comma(get(b, 1, 8, 8)))
    closed = next(e for e in y1[0] if e > 40 and not get(y1[0][e], 1, 42, 2))   # the first barrier at which the count is 0 again
    same = play(make, par, recs, [(4, 38), (5, closed), (5, None)], at=lost) == y1
    says('Y14', r'With the kill at epoch (\d+) instead it equals Y1', closed if same else 'none')
    n3 = play(make, par, recs, [(4, 38), (5, None)], at=spoiled('zero bytes'))
    says('Y14', r'N3 has `status` (\d) on AUTH 1, so every later request gets code (\d)', n3[1][64], code(n3, par, 5))
    n5 = play(make, par, recs, [(5, 40), (4, None)])[0][41]
    says('Y14', r'N5 has `limit_next` (\d+) beside `window_next` (\d+) at epoch 41', get(n5, 1, 44, 2), get(n5, 1, 4, 2))

    par, evs = stream(named('Y16'))
    recs = [e[0] for e in evs]
    m = A.Model(**par)
    six = next(i for i, r in enumerate(recs) if r[20:23] == b'\6\0\1')
    offered = [u(r, 0, 8) for r in recs[:six] if r[22] == 0xFF]
    stamp = next(u(r, 8, 8) for r in recs if r[22] == 0xFF and u(r, 0, 8) == offered[-1])
    says('Y16', r'The epochs (.*?) are offered\. The last, (\d+), is the CHECKPOINT of (\d+ \w+) ([\d:]+)', spans(offered), offered[-1], *date(stamp)[1:])
    tab = play(make, par, recs, [(5, None)])[0]
    held = lambda n: spans([e for e in offered if get(tab[e], m.P0 + n, 48, 1) == 1])
    row = lambda line: r'\| `SWITCH-%s` \| `E(?: = |` from )([\d a-z]+)`?:' % line
    says('Y16', row('015'), spans([e for e in offered if get(tab[e], 1, 16, 8)]))
    says('Y16', row('016'), held(1))
    says('Y16', row('019'), spans([e for e in offered if get(tab[e], 3, 58, 2)]))
    says('Y16', row('020'), spans([e for e in offered if get(tab[e], 6, 42, 2)]))
    says('Y16', row('051'), held(2))
    says('Y16', row('052'), spans([e for e in offered if get(tab[e], 4, 32, 6) >> 43]))
    first = next(e for e in tab if get(tab[e], 1, 42, 2))
    says('Y16', r'a kill after the commit of epoch (\d+): the count is (\d) of (\d)\.', first, get(tab[first], 1, 42, 2), get(tab[first], 1, 40, 2))
    return count, err


def whole_text(name):
    return re.search(r'^## %s:.*?(?=^#|\Z)' % name, open(EXAMPLES, encoding='utf-8').read(), re.M | re.S).group(0)
