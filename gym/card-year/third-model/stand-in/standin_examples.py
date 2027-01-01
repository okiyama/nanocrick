"""Reads stand-in-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

A section is "### S<n>. <title>", an optional line "Parameters that differ:", and a table of records and states. S44 (parameters),
S45 (bytes) and S66 (manifest lines) have forms of their own. raised() raises every number of a result by one. VALUES says how
many values each example compares, so that a row that is lost or left out does not pass as one that agrees."""
import os
import re
import sys
import standin_a as A
from standin_a import DAY_NS, NS, NEVER, u

HERE = os.path.dirname(os.path.abspath(__file__))
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/stand-in-examples.md')
BASE = dict(R=6, A=2, START_DAY=21_184, DAYS=31, N=20, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7,
            STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5)
H = 3_600 * NS
# values compared in each example; a new row changes its number here
VALUES = dict(S01=30, S02=51, S03=20, S04=14, S05=16, S06=11, S07=24, S08=16, S09=16, S10=20, S11=35, S12=19, S13=34, S14=12,
              S15=17, S16=15, S17=23, S18=13, S19=16, S20=22, S21=37, S22=58, S23=21, S24=17, S25=29, S26=18, S27=36, S28=24,
              S29=21, S30=27, S31=27, S32=22, S33=37, S34=16, S35=12, S36=33, S37=20, S38=24, S39=12, S40=51, S41=55, S42=23,
              S43=13, S44=13, S45=8, S46=32, S47=22, S48=11, S49=84, S50=26, S51=15, S52=20, S53=60, S54=15, S55=17, S56=26,
              S57=47, S58=12, S59=59, S60=39, S61=23, S62=52, S63=49, S64=62, S65=30, S66=13, S67=35, S68=39, S69=48, S70=27,
              S71=30, S72=35)
num = lambda s: int(s.replace(',', '').replace('−', '-'), 0)


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['S' + s for s in re.split(r'^### S', re.sub(r'^## .*\n', '', text(), flags=re.M), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def when(s):
    d, mo, h, mi, sec = re.match(r'(\d+) (\w+) (\d+):(\d+)(?::(\d+))?$', s.strip('* ')).groups()
    return A.ts('%d-%02d-%02dT%s:%s:%s' % (2027 if mo == 'Dec' else 2028, dict(Dec=12, Jan=1, Feb=2, Mar=3)[mo], int(d), h, mi, sec or '00'))


def parameters(sec):
    line = re.search(r'^Parameters that differ: (.*)$', sec, re.M)
    return {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line.group(1) if line else '')}}


def rows(sec):
    return [[c.strip() for c in l.strip('|').split('|')] for l in sec.split('\n') if l.startswith('|') and '---' not in l][1:]


def records(cell, t, m, last):
    """The records of one row: [(kind, bytes)]."""
    acc = 1 + int((re.search(r'account (\d+)', cell) or [0, '0'])[1])
    ms = re.search(r'`answer_ms` (never|[\d,]+)', cell)
    ms = 0 if not ms else NEVER if ms[1] == 'never' else num(ms[1])
    iss = re.search(r', issuer (\d+)', cell)
    kw = dict(merchant=77, mcc=5411, issuer=int(iss[1]) if iss else 1 + (acc - 1) % m.I)
    app = lambda n: m.P0 + (acc - 1) * m.N + n

    def both(n, x): return [('decide', A.DECIDE(acc, app(n), x, t, answer_ms=ms, **kw)), ('leg', A.RECORD(acc, app(n), x, t, answer_ms=ms, **kw))]
    q = re.search(r'request (\d+), ([\d,]+)', cell)
    if cell.startswith('`ACCOUNT_OPEN`'):
        g = re.search(r'limit ([\d,]+), cycle day (\d+)', cell)
        return [('other', A.OPENACC(acc, num(g[1]), int(g[2]), t))]
    if cell.startswith('`LIMIT_SET`'):
        return [('other', A.LIMIT(acc, num(re.search(r', (\d+) request', cell)[1]), t))]
    if cell.startswith('`PAYMENT`'):
        g = re.search(r'number (\d+), ([\d,]+)', cell)
        return [('other', A.PAY(acc, m.A, int(g[1]), num(g[2]), t))]
    if cell.startswith('sixteen requests'):
        return [r for n in range(16) for r in both(n, 100)]
    if cell.startswith('request:'):
        return both(int(q[1]), num(q[2]))
    if cell.startswith('CHECKPOINT'):
        return [('checkpoint', A.CHECKPOINT(int(cell.split()[-1]), t))]
    if cell == 'TICK':
        return [('tick', A.TICK(t))]
    word = cell.split()[0]
    if q and word in ('`AUTH_DECIDE`', '`AUTH_RECORD`', '`ADVICE`', '`CLEARING`'):
        args = acc, app(int(q[1])), num(q[2]), t
        make = {'`AUTH_DECIDE`': A.DECIDE, '`AUTH_RECORD`': A.RECORD, '`ADVICE`': A.ADVICE, '`CLEARING`': A.CLEAR}[word]
        if word in ('`AUTH_DECIDE`', '`AUTH_RECORD`'):
            kw['answer_ms'] = ms
        elif ms:                                            # S72: a payload that is copied whole
            kw['tail'] = ms.to_bytes(4, 'little')
        return [('decide' if word == '`AUTH_DECIDE`' else 'leg', make(*args, **kw))]
    return [('other', malformed(cell, t, m))]


def malformed(cell, t, m):                                  # S42: one thing changed in a good advice
    r = bytearray(A.ADVICE(1, 7, 100, t, issuer=0, merchant=0, mcc=0))
    put = lambda off, v, n: r.__setitem__(slice(off, off + n), v.to_bytes(n, 'little'))
    if cell.startswith('`ADVICE`'):
        assert '`domain_id` 7, `account_slot` 1, `approval_slot` 7, amount 100' in cell
    elif cell.startswith('an `AUTH_DECIDE`'):
        r = bytearray(A.DECIDE(1, 7, 100, t, issuer=0, merchant=0, mcc=0))
        put(84, 1, 1)
    elif cell.startswith('a `CLEARING`'):
        r = bytearray(A.CLEAR(1, 7, 100, t, issuer=0, merchant=0, mcc=0))
        put(80, 1, 1)
    elif cell == 'without `CRC_PRESENT`':
        r[40:45] = bytes(5)
        return bytes(r)
    elif cell == 'stamped `END_NS`':
        put(8, m.END_NS, 8)
    elif cell.startswith('amount'):
        put(24, num(cell.split()[1]), 8)
    elif cell.startswith('record byte 80'):
        put(80, int(cell.split()[-1]), 1)
    elif cell.startswith('`category_code`'):
        put(20, int(cell.split()[1]), 2)
    else:
        hit = [n for n in ('`domain_id`', '`account_slot`', '`approval_slot`') if n in cell]
        g = re.findall(r'(?<=` )\d+', cell)
        assert hit and len(g) in (1, len(hit)), cell
        for i, n in enumerate(hit):
            put({'`domain_id`': 16, '`account_slot`': 64, '`approval_slot`': 68}[n], int(g[min(i, len(g) - 1)]), 4)
    return A.seal(r)


def events(sec):
    """(parameters, [(time, row or None, kind, bytes)]): the records in stream order, the hourly TICKs among them."""
    par = parameters(sec)
    m, got, listed = A.Model(**par), [], 'Only the TICKs listed' in sec
    stop = max(when(r[0]) for r in rows(sec) if r[0] != '—')
    ticks = [] if listed else [t for t in range(m.START_NS, stop + 1, H)]
    # a row stands after every TICK of its instant, and rows keep their order whatever the records are stamped
    high = 0
    for r in rows(sec):
        t = when(r[0]) if r[0] != '—' else high
        high = max(high, t)
        while ticks and ticks[0] <= high:
            got.append((ticks[0], None, 'tick', A.TICK(ticks.pop(0))))
        if r[0] == '—':
            got.append((t, r, 'kill', None))
        elif r[1] == '**state**':
            got.append((t, r, 'state', None))
        else:
            recs = records(r[1], t, m, None)
            got += [(t, r, k, b) for k, b in recs]
    return par, got


def slots(cell):
    """'AUTH 1: `a` 1, `b` 2; egress so far: request 0' -> ([(kind, slot, field, value)], [approval ids] or None)"""
    fields, egress = [], None
    for part in cell.split('; '):
        head, _, body = part.partition(': ')
        if head == 'egress so far':
            egress = []
            if body != 'nothing':
                body = re.sub(r'^requests? ', '', body)
                for item in body.split(', '):
                    a = int((re.search(r'account (\d+)', item) or [0, 0])[1])
                    n = [int(x) for x in re.findall(r'\d+', item.split(' of ')[0])]
                    egress += [(a, k) for k in range(n[0], n[-1] + 1)]
            continue
        kind, h = head.split()
        for f in body.split(', `'):
            name, v = re.fullmatch(r'`?(\w+)` `?([−\w,]+)`?', f).groups()
            fields.append((kind, int(h), name, num(v)))
    return fields, egress


def raw(m, h):
    return bytes(m.slot(h) if hasattr(m, 't') else m.slot(h).b)


def field(m, g, h, name):
    if name in ('payments_window', 'payments_owed'):
        w = field(m, g, h, 'payments_u48')
        return w >> 43 if name == 'payments_owed' else w % 2**43
    o, n, s = A.F[g.kind(h)][name]
    return int.from_bytes(raw(m, h)[o:o + n], 'little', signed=bool(s))


def example(sec, make):
    """Plays one example on one model. Returns (values compared, mismatches)."""
    name = sec.split('.')[0]
    if name in SPECIAL:
        return SPECIAL[name](sec, make)
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = events(sec)
    m, g, seen = make(par), A.Model(**par), None
    recs, last = [], None
    for t, row, kind, b in evs:
        if kind == 'kill':
            eg, dl = m.egress, m.dlq
            m = make(par)
            m.load(*last)
            m.egress, m.dlq = eg, dl
        elif kind == 'state':
            fields, egress = slots(row[2])
            for k, h, f, v in fields:
                cmp((row[0], k, h, 'kind'), g.kind(h), k)
                if g.kind(h) == k:
                    cmp((row[0], k, h, f), field(m, g, h, f), v)
            if egress is not None:
                cmp((row[0], 'egress'), [divmod(u(r, 68, 4) - g.P0, g.N) for r in m.egress], egress)
        else:
            eg, dl, w = len(m.egress), len(m.dlq), raw(m, 0)
            m.push(b)
            recs.append(b)
            if kind == 'checkpoint':
                last = m.table() if hasattr(m, 'table') else bytes(m.t), u(b, 0, 8)
            if row is None or kind == 'checkpoint':
                continue
            out = row[2].strip('*').replace('**, each', '')
            what = (row[0], row[1][:50], kind)
            if kind == 'tick':
                cmp(what, 'ignored' if raw(m, 0)[24:28] != w[24:28] else 'effective', out)
                continue
            sent, dead = len(m.egress) > eg, m.dlq[dl] if len(m.dlq) > dl else None
            if out == 'emitted':
                cmp(what, (sent, dead), (kind == 'decide', None))
            elif out == 'dropped':
                cmp(what, (sent, dead), (False, None))
            else:
                cmp(what, (sent, dead and u(dead, 46, 2)), (False, int(re.fullmatch(r'dead letter, reason (\d+)', out)[1])))
    return count, err


def given(cell):
    return {k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', cell)}


def s_params(sec, make):
    err, rs = [], rows(sec)
    for cell, out in rs:
        try:
            make({**BASE, **given(cell)})
            got = 'accepted'
        except Exception as e:
            assert type(e).__name__ == 'Refused', e
            got = 'refused'
        if got != out.split(';')[0]:
            err.append((cell, got, out))
    return len(rs), err


def s_bytes(sec, make):
    err, blocks = [], re.findall(r'```\n(.*?)```', sec, re.S)
    recs = [bytes.fromhex(re.sub(r'\s|\(twice\)', '', b)) + bytes(16) for b in blocks]
    crcs = re.findall(r'`(0x[0-9A-F]{8})`', sec)
    seqs = [num(v) for v in re.findall(r'`sequence_id` ([\d,]+)', sec)]
    times = [num(v) for v in re.findall(r'`timestamp_ns` ([\d,]+)', sec)]
    t0, t1 = when('1 Jan 09:30'), when('1 Jan 09:45')
    kw = dict(merchant=77, mcc=5411, issuer=1)
    want = [A.DECIDE(1, 7, 15_000, t0, answer_ms=2_001, seq=1_008, **kw), A.ADVICE(1, 7, 15_000, t1, seq=1_009, **kw)]
    m = make(BASE)
    m.push(A.OPENACC(1, 100_000, 15, t0 - 10 * H))
    for r in want:
        m.push(r)
    got = [int(c, 16) for c in crcs]
    checks = [('decide', recs[0], want[0]), ('advice', recs[1], want[1]), ('seqs', seqs, [1_008, 1_009]), ('times', times, [t0, t1]),
              ('crcs', got, [u(want[0], 40, 4), u(m.egress[0], 40, 4), u(want[1], 40, 4)]), ('one emitted', len(m.egress), 1),
              ('byte 22', m.egress[0][22], int(re.search(r'record byte 22, `(0x\d+)`', sec)[1], 16)),
              ('no dead letter', len(m.dlq), 0)]
    return len(checks), [(n, a if not isinstance(a, bytes) else a.hex(), b if not isinstance(b, bytes) else b.hex()) for n, a, b in checks if a != b]


def s_manifest(sec, make):
    import standin_world as w
    groups = [g.split('\n') for g in re.search(r'```\n(.*?)\n```', sec, re.S)[1].split('\n\n')]
    p = {**w.old.limits, **w.STANDIN, 'R': 6}
    n = dict(advices=0, advices_beyond_range=0)
    own = [(after, lines) for after, lines in w.additions(p, [], n)]
    err = [] if [(g[0].split()[0], g[1:]) for g in groups] == own else [('lines', own)]
    if groups[0][0] != 'request_limit_spread_days = %d' % w.old.LIMITS['limit_spread']:
        err.append(('default', groups[0][0]))
    five = [g[0] for g in groups]
    six = ['rules_version = 6'] + [l for g in groups for l in g]
    for cell, out in rows(sec):
        lines = list(six)
        if '`rules_version = 5`' in cell:
            lines = ['rules_version = 5'] + five + ['advices = 0'] * ('advices' in cell)
        elif 'version 5 only' in cell:
            lines = ['rules_version = 6'] + five
        elif 'the same without' in cell:
            lines = [l for l in lines if not l.startswith(re.search(r'without `(\w+)`', cell)[1] + ' ')]
        elif 'before' in cell:
            i, j = lines.index('advices = 0'), lines.index('limits_beyond_range = 0')
            lines[i], lines[j] = lines[j], lines[i]
        elif 'the same with' in cell:
            k, v = re.search(r'with `(\w+) = (\d+)`', cell).groups()
            lines = ['%s = %s' % (k, v) if l.startswith(k + ' ') else l for l in lines]
        got = w.read(lines)
        if got != (int(out.split()[-1]) if out != 'accepted' else out):
            err.append((cell, got, out))
    return len(rows(sec)) + 2, err


SPECIAL = {'S44': s_params, 'S45': s_bytes, 'S66': s_manifest}


def stream(sec):
    """(parameters, records) of a played example, for the vectors and the misreadings."""
    par, evs = events(sec)
    return par, [b for *_, b in evs if b]


def raised(make):
    """Raises each number in the state rows by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        if sec.split('.')[0] in SPECIAL:
            continue
        for line in re.finditer(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', sec, re.M):
            for g in re.finditer(r'(?<=` )−?\d+(?:,\d{3})*|0x[0-9a-f]+|(?<=: requests )\d+|(?<=: request )\d+|(?<=, )\d+(?= of|, |; | \||$)', line[1]):
                old = g[0]
                v = num(old) + 1
                new = hex(v) if old.startswith('0x') else str(v).replace('-', '−')
                at = line.start(1) + g.start()
                n += 1
                if not example(sec[:at] + new + sec[at + len(old):], make)[1]:
                    silent.append((sec.split('.')[0], line[1][:60], old))
    return n, silent


if __name__ == '__main__':
    import standin_check as c
    for make in (c.new_a, c.new_b):
        for s in sections():
            n, err = example(s, make)
            if err:
                print(s.split('\n')[0], n, *err, sep='\n   ')
