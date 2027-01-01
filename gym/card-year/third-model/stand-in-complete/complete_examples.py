"""Reads stand-in-complete-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The tables are read as standin_examples.py reads those of version 6, with the late answer and the fields of version 17 beside them.
S117 (malformed records), S119 (parameters), S120 (bytes) and S121 (manifest lines) have forms of their own.  older() plays the
examples of version 6 at version 17: every value printed there has to hold but for those that the table at the end of the document
gives.  raised() raises every number of a result by one.  VALUES says how many values each example compares."""
import os
import re
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import complete_a as A
import standin_examples as six
from complete_a import NEVER, V, u
from standin_examples import H, num, rows, when

HERE = os.path.dirname(os.path.abspath(__file__))
RULES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules')
EXAMPLES = os.path.join(RULES, 'stand-in-complete-examples.md')
BASE = {**six.BASE, 'R': V, **A.NEW}
OLDER = '## The examples of version 6 at version 17'
VALUES = {'S73': 88, 'S74': 32, 'S75': 30, 'S76': 20, 'S77': 18, 'S78': 23, 'S79': 30, 'S80': 37, 'S81': 45, 'S82': 46,
          'S83': 19, 'S84': 74, 'S85': 52, 'S86': 31, 'S87': 19, 'S88': 45, 'S89': 108, 'S90': 37, 'S91': 35, 'S92': 36,
          'S93': 46, 'S94': 42, 'S95': 42, 'S96': 44, 'S97': 25, 'S98': 28, 'S99': 23, 'S100': 49, 'S101': 29, 'S102': 36,
          'S103': 47, 'S104': 86, 'S105': 18, 'S106': 34, 'S107': 39, 'S108': 29, 'S109': 39, 'S110': 43, 'S111': 12, 'S112': 41,
          'S113': 60, 'S114': 40, 'S115': 26, 'S116': 17, 'S117': 27, 'S118': 19, 'S119': 19, 'S120': 6, 'S121': 15, 'S122': 34, 'S123': 71, 'S124': 16,
          'S125': 16, 'S126': 20, 'S127': 40}
VALUES_OLDER = 68, 1959                                     # examples, values


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def split(t):
    return ['S' + s for s in re.split(r'^### S', re.sub(r'^## .*\n', '', t, flags=re.M), flags=re.M)[1:]]


def sections():
    return split(text().split(OLDER)[0])


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def parameters(sec, base=None):
    line = re.search(r'^Parameters that differ: (.*)$', sec, re.M)
    return {**(base or BASE), **six_given(line[1] if line else '')}


def six_given(cell):
    return {k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', cell)}


def changed(cell, t, m):                                    # S117: one thing changed in a good late answer
    r = bytearray(A.LATE(1, 7, 100, t, issuer=0, merchant=0, mcc=0))
    put = lambda off, v, n: r.__setitem__(slice(off, off + n), v.to_bytes(n, 'little'))
    where = {'`domain_id`': 16, '`account_slot`': 64, '`approval_slot`': 68}
    if cell.startswith('`LATE_ANSWER`,'):
        assert '`domain_id` 1, `account_slot` 1, `approval_slot` 7, amount 100' in cell
    elif cell == 'without `CRC_PRESENT`':
        r[40:45] = bytes(5)
        return bytes(r)
    elif cell == 'stamped `END_NS`':
        put(8, m.END_NS, 8)
    elif cell.startswith('amount'):
        put(24, num(cell.split()[1]), 8)
    elif cell.startswith('record byte'):
        put(int(cell.split()[2]), int(cell.split()[-1]), 1)
    elif cell.startswith('`category_code`'):
        put(20, int(cell.split()[1]), 2)
    else:
        name, v = re.match(r'(`\w+`) (\d+)', cell).groups()
        put(where[name], int(v), 4)
    return A.seal(r)


def records(sec, cell, t, m, last):
    if sec.startswith('S117.') and not cell.startswith('`ACCOUNT_OPEN`'):
        return [('other', changed(cell, t, m))]
    several = re.match(r'\w+ requests, (\d+) to (\d+): account (\d+), (\d+) each, (`answer_ms` \w+)$', cell)
    if several:
        first, end, acc, x, ms = several.groups()
        return [r for n in range(int(first), int(end) + 1) for r in six.records(f'request: account {acc}, request {n}, {x}, {ms}', t, m, last)]
    if cell.startswith('`LATE_ANSWER`'):
        acc = 1 + int(re.search(r'account (\d+)', cell)[1])
        n, x = re.search(r'request (\d+), ([\d,]+)', cell).groups()
        iss, ms = re.search(r', issuer (\d+)', cell), re.search(r', `answer_ms` ([\d,]+)', cell)
        return [('leg', A.LATE(acc, m.P0 + (acc - 1) * m.N + int(n), num(x), t, merchant=77, mcc=5411, issuer=int(iss[1]) if iss else 1 + (acc - 1) % m.I,
                               answer_ms=num(ms[1]) if ms else 9_000))]
    return six.records(cell, t, m, last)


def events(sec, base=None):
    keep = six.records, six.parameters, six.A
    six_records = keep[0]
    six.parameters = lambda s: parameters(s, base)
    def mine(cell, t, m, last):
        six.records = six_records
        try:
            return records(sec, cell, t, m, last)
        finally:
            six.records = mine
    six.records, six.A = mine, A
    try:
        return six.events(sec)
    finally:
        six.records, six.parameters, six.A = keep


def field(m, g, h, name):
    if name in ('standin_count', 'standin_block'):
        b = six.raw(m, h)[38]
        return b >> 5 if name == 'standin_block' else b & 31
    return six.field(m, g, h, name)


def example(sec, make, base=None, other=None):
    """Plays one example on one model -> (values compared, mismatches). other: {(row, slot, field): value} in place of the text's."""
    name = sec.split('.')[0]
    if name in SPECIAL and base is None:
        return SPECIAL[name](sec, make)
    err, count, other = [], 0, dict(other or {})

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = events(sec, base)
    m, g, last, seen = make(par), A.Model(**par), None, {}
    for t, row, kind, b in evs:
        if kind == 'kill':
            eg, dl = m.egress, m.dlq
            m = make(par)
            m.load(*last)
            m.egress, m.dlq = eg, dl
        elif kind == 'state':
            at = row[0].strip('*')
            seen[at] = seen.get(at, 0) + 1
            at += ', second' * (seen[at] == 2)
            fields, egress = six.slots(row[2])
            for k, h, f, v in fields:
                if f == 'legs':
                    v &= 7                                  # bit 3 is of version 7, whose rules these models do not have
                cmp((at, k, h, 'kind'), g.kind(h), k)
                if g.kind(h) == k:
                    cmp((at, k, h, f), field(m, g, h, f), other.pop((at, h, f), v))
            if egress is not None:
                cmp((at, 'egress'), [divmod(u(r, 68, 4) - g.P0, g.N) for r in m.egress], egress)
        else:
            eg, dl, w = len(m.egress), len(m.dlq), six.raw(m, 0)
            m.push(b)
            if kind == 'checkpoint':
                last = m.table() if hasattr(m, 'table') else bytes(m.t), u(b, 0, 8)
            if row is None or kind == 'checkpoint':
                continue
            out, what = row[2].strip('*').replace('**, each', ''), (row[0], row[1][:50], kind)
            sent, dead = len(m.egress) > eg, m.dlq[dl] if len(m.dlq) > dl else None
            if kind == 'tick':
                cmp(what, 'ignored' if six.raw(m, 0)[24:28] != w[24:28] else 'effective', out)
            elif out == 'emitted':
                cmp(what, (sent, dead), (kind == 'decide', None))
            elif out == 'dropped':
                cmp(what, (sent, dead), (False, None))
            else:
                cmp(what, (sent, dead and u(dead, 46, 2)), (False, int(re.fullmatch(r'dead letter, reason (\d+)', out)[1])))
    err += [('no such place', k) for k in other]
    return count, err


# -- the examples of version 6 at version 17 ----------------------------------------------------------------------------
def table():
    """{example: {(row, slot, field): value}} of the table at the end of the document."""
    out = {}
    for name, at, cell, *_ in rows(text().split(OLDER)[1].split('**What version 7 adds.**')[0]):
        for _, h, f, v in six.slots(cell)[0]:
            out.setdefault(name, {})[at, h, f] = v
    return out


LEFT = ('S43', 'S44', 'S45', 'S66')


def older(make, with_table=True):
    """-> (examples played, values compared, mismatches)"""
    t, n, err, total = table() if with_table else {}, 0, [], 0
    assert not with_table or set(t) <= {s.split('.')[0] for s in six.sections()} - set(LEFT)
    for sec in six.sections():
        name = sec.split('.')[0]
        if name in LEFT:
            continue
        sec = sec.replace('47, which is `slot_count`', '219, which is `slot_count`')       # version 17 has the places of payouts and payments
        c, e = example(sec, make, BASE, t.get(name))
        n, total, err = n + 1, total + c, err + [(name, *x) for x in e]
    return n, total, err


# -- the forms of their own ---------------------------------------------------------------------------------------------
def s_params(sec, make):
    err, rs = [], rows(sec)
    for cell, out in rs:
        try:
            make({**BASE, **six_given(cell)})
            got = 'accepted'
        except Exception as e:
            assert type(e).__name__ == 'Refused', e
            got = 'refused'
        if got != out.split(';')[0]:
            err.append((cell, got, out))
    return len(rs), err


def s_bytes(sec, make):
    block = re.search(r'```\n(.*?)```', sec, re.S)[1]
    rec = bytes.fromhex(re.sub(r'\s|\(twice\)', '', block)) + bytes(16)
    seq, at = (num(re.search(r'`%s` ([\d,]+)' % k, sec)[1]) for k in ('sequence_id', 'timestamp_ns'))
    want = A.LATE(1, 7, 20_000, when('1 Jan 09:30:09'), answer_ms=9_000, seq=1_010, merchant=77, mcc=5411, issuer=1)
    m = make(BASE)
    for r in (A.OPENACC(1, 50_000, 15, when('1 Jan 09:00')), A.DECIDE(1, 7, 20_000, when('1 Jan 09:30'), answer_ms=9_000, issuer=1), rec):
        m.push(r)
    checks = [('record', rec, want), ('sequence_id', seq, u(want, 0, 8)), ('timestamp', at, u(want, 8, 8)),
              ('crc', int(re.search(r'`(0x[0-9A-F]{8})`', sec)[1], 16), u(want, 40, 4)), ('entry', six.raw(m, 1)[16], 12), ('no dead letter', len(m.dlq), 0)]
    return len(checks), [(n, a, b) for n, a, b in checks if a != b]


def s_manifest(sec, make):
    import complete_world as w
    groups = [g.split('\n') for g in re.search(r'```\n(.*?)\n```', sec, re.S)[1].split('\n\n')]
    own = w.additions(w.DEFAULTS, [], {})
    err = [] if [(g[0].split()[0], g[1:]) for g in groups] == own else [('lines', own)]
    old = w.six_lines()
    new = ['rules_version = 17'] + w.merged(old, own)
    for cell, out in rows(sec):
        lines = list(new)
        if cell.startswith('`rules_version = 12`'):               # complete_world.py has the lines of version 6 for those of version 12
            lines = ['rules_version = 6'] + old
            if 'at its place' in cell:
                lines.insert(lines.index('records_advice = 0') + 1, 'records_late_answer = 0')
        elif 'version 12 only' in cell:
            lines = ['rules_version = 17'] + old
        elif 'the same without' in cell:
            lines = [l for l in lines if not l.startswith(re.search(r'without `(\w+)`', cell)[1] + ' ')]
        elif 'before' in cell:
            i, j = lines.index('late_answers = 0'), lines.index('advices_lost = 0')
            lines[i], lines[j] = lines[j], lines[i]
        elif 'the same with' in cell:
            k, v = re.search(r'with `(\w+) = (\d+)`', cell).groups()
            assert any(l.startswith(k + ' ') for l in lines), k
            lines = ['%s = %s' % (k, v) if l.startswith(k + ' ') else l for l in lines]
        got = w.read(lines)
        if got != (int(out.split()[-1]) if out != 'accepted' else out):
            err.append((cell, got, out))
    return len(rows(sec)) + 1, err


SPECIAL = {'S119': s_params, 'S120': s_bytes, 'S121': s_manifest}


def stream(sec):
    par, evs = events(sec)
    return par, [b for *_, b in evs if b]


def stopped(sec):
    """The records with a CHECKPOINT after each TICK, at each row of state and after the last record, none beside another."""
    par, evs = events(sec)
    out, epoch, high = [], 0, 0
    for i, (t, _, kind, b) in enumerate([*evs, (0, None, 'state', None)]):
        high = max(high, t)
        if b and kind != 'checkpoint':
            out.append(b)
        if kind in ('tick', 'state', 'checkpoint') and out and out[-1][22] != 0xFF:
            epoch += 1
            out.append(A.CHECKPOINT(epoch, high))
    return par, out


NUMBER = r'(?<=` )−?\d+(?:,\d{3})*|0x[0-9a-f]+|(?<=: requests )\d+|(?<=: request )\d+|(?<=, )\d+(?= of|, |; | \||$)'


def raised(make):
    """Raises each number in the state rows and in the last table by one, one at a time: the example must then disagree."""
    n, silent = 0, []

    def bumped(s, g):
        v = num(g[0]) + 1
        return hex(v) if g[0].startswith('0x') else str(v).replace('-', '−')
    for sec in sections():
        if sec.split('.')[0] in SPECIAL:
            continue
        for line in re.finditer(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', sec, re.M):
            for g in re.finditer(NUMBER, line[1]):
                at = line.start(1) + g.start()
                n += 1
                if not example(sec[:at] + bumped(sec, g) + sec[at + len(g[0]):], make)[1]:
                    silent.append((sec.split('.')[0], line[1][:60], g[0]))
    t, olds = table(), {s.split('.')[0]: s for s in six.sections()}
    for name, cells in t.items():
        for k in cells:
            n += 1
            if not example(olds[name], make, BASE, {**cells, k: cells[k] + 1})[1]:
                silent.append((name, k))
    return n, silent


if __name__ == '__main__':
    import complete_check as c
    for make in (c.new_a, c.new_b):
        for s in sections():
            if s.split('.')[0] == 'S121' and not os.path.exists(os.path.join(HERE, 'complete_world.py')):
                continue
            n, err = example(s, make)
            if err:
                print(s.split('\n')[0], n, *err, sep='\n   ')
        print(older(make)[:2], *older(make)[2], sep='\n  ')
