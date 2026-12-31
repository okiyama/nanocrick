"""Reads card-numbers-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The reader of ../tokens/tokens_examples.py is loaded a second time under a name of its own and given the records of version 21: a
row's "account 0" says whose card it is, and the record carries a number instead.  A **file** row is compared with `disk` and
`committed` of the model.  N17 (files), N18 (requests), N19 (creations), N21 (parameters) and N22 (bytes) have forms of their own.
COUNTS holds how many values each example compares, so that a row that is deleted is noticed as well as one that is changed.

twelve(make) plays the examples of version 12 with the drawn numbers and says which of them come out otherwise."""
import importlib.util
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in')]
import numbers_a as A
import evidence_a
from numbers_a import NEVER, asked, entry, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/card-numbers-examples.md')
spec = importlib.util.spec_from_file_location('examples_of_version_21', os.path.join(HERE, '..', 'tokens', 'tokens_examples.py'))
tw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tw)
old = tw.old
BASE = {**tw.BASE, 'R': 21}
num, rows, H = old.num, old.rows, old.H
CLASS = {'own': 0, **tw.CLASS}
DRAWN = {(1, 0): 9000001482139077, (1, 1): 9100001705518346, (1, 2): 9200001166204955, (1, 3): 9300001933071421,
         (2, 0): 9000002059188265, (2, 1): 9100002314760501, (2, 2): 9200002880024133, (2, 3): 9300002276493719,
         (5, 0): 9000001600944184, (5, 1): 9100001118753266, (8, 0): 9000008240623615, (9, 0): 9000009047238995, (101, 0): 9000101394419839}
COUNTS = {'N01': 38, 'N02': 17, 'N03': 19, 'N04': 23, 'N05': 14, 'N06': 24, 'N07': 21, 'N08': 13, 'N09': 22, 'N10': 15, 'N11': 30,
          'N12': 21, 'N13': 22, 'N14': 23, 'N15': 25, 'N16': 29, 'N17': 12, 'N18': 42, 'N19': 25, 'N20': 11, 'N21': 6, 'N22': 9, 'N23': 23}
BROKEN = 'its entries are written, and the process is killed before it commits'


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['N' + s for s in re.split(r'^### N', re.sub(r'^## .*\n', '', text(), flags=re.M), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def number_of(cell, acc, cls):
    given = re.search(r', number (\d+)(?=[,|]|$)', cell)
    return int(given[1]) if given else DRAWN[acc, cls]


def presented(cell, r, m):
    """The two legs as their sender writes them: the value is made for the account whose card it is."""
    bare = re.sub(r', number \d+(?=,|$)', '', cell)
    clause = re.search(r' with the value for (the card itself|the first token|the second token|merchant [\d,]*\d|[^,|]+)', bare)
    rest, acc = bare.replace(clause[0], '') if clause else bare, u(r, 64, 4)
    merchant = re.search(r', merchant ([\d,]*\d)', rest)
    if merchant:
        r = seal(r[:72] + num(merchant[1]).to_bytes(4, 'little') + r[76:])
    with_ = lambda q, v: seal(q[:32] + v.to_bytes(8, 'little') + q[40:])
    r = with_(r, number_of(cell, acc, tw.class_of(rest)))
    if clause and clause[1].startswith('the '):
        other = tw.dressed(rest, with_(r, DRAWN[acc, tw.CLASS.get(clause[1][4:], 0)]))
        r = seal(other[:32] + r[32:40] + other[40:])
    else:
        r = tw.dressed(bare, r)
    n = int(re.search(r'request (\d+)', cell)[1]) if 'sixteen' not in cell else (u(r, 68, 4) - m.P0) % m.N
    return seal(asked(r, m.P0, m.N)[:68] + n.to_bytes(4, 'little') + r[72:])


def records(cell, t, m, last):
    if cell == '**file**':
        return [('file', b'')]
    if cell == 'the process is resumed from the image':
        return [('kill', None)]
    acc = 1 + int((re.search(r'account (\d+)', cell) or [0, '0'])[1])
    if cell.startswith('`CREDENTIAL`'):
        r = tw.credential(re.sub(r', number \d+(?=,|$)', '', cell), t, m.I)
        return [('other', seal(r[:32] + number_of(cell, acc, u(r, 32, 8) // 10**14 % 10).to_bytes(8, 'little') + r[40:]))]
    if re.match(r'request:|sixteen|`AUTH_', cell):
        return [(kind, presented(cell, r, m)) for kind, r in tw.plain(cell, t, m, last)]
    got = tw.plain(cell, t, m, last)
    if cell.startswith('`ACCOUNT_OPEN`') or cell.startswith('`CLEARING`') and ', number ' in cell:
        return [(kind, seal(r[:32] + number_of(cell, acc, 0).to_bytes(8, 'little') + r[40:])) for kind, r in got]
    return got


def listed(m, disk, said):
    """The entries of a file as a **file** row says them, with the index of each creation where the row gives one."""
    out = []
    told = [', record ' in x for x in said.split('; ')]
    for i in range(0, len(disk), 32):
        e = disk[i:i + 32]
        v, acc, cls, bound = u(e, 0, 8), u(e, 8, 4), e[12], e[13]
        assert entry(m.RUN_TAG, i // 32, v, acc, cls, bound, u(e, 16, 8)) == e
        name = next(w for w, c in CLASS.items() if c == cls)
        out.append('account %d %s%s' % (acc - 1, name, '' if bound else ' without a number') + (', record %d' % u(e, 16, 8) if told[i // 32:i // 32 + 1] == [True] else ''))
    return '%d entr%s: %s' % (len(out), 'y' if len(out) == 1 else 'ies', '; '.join(out))


SPECIAL = {}
old.A, old.BASE, old.records, old.sections, old.SPECIAL, old.when = A, BASE, records, sections, SPECIAL, tw.when
field, raw = old.field, old.raw


def events(sec):
    """old.events, in which a row of a file or of a restart is an event of its own."""
    par, evs = old.events(sec.replace('| — | the process is killed and resumed from the image | — |', '| — | kill | — |'))
    return par, evs


def stream(sec):
    """(parameters, records) of a played example, up to its first kill: what follows is said twice."""
    par, evs = events(sec)
    out = []
    for _, row, kind, b in evs:
        if kind == 'kill':
            break
        out += [b] * bool(b)
    return par, out


def example(sec, make, base=None):
    """Plays one example on one model. Returns (values compared, mismatches)."""
    name = sec.split('.')[0]
    if name in SPECIAL:
        n, err = SPECIAL[name](sec, make)
        return (n, err + [('values compared', n, 'stored', COUNTS.get(name))] * (bool(COUNTS) and COUNTS.get(name) != n))
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = events(sec)
    m, g, index = make(par), A.Model(**par), 0
    last, disk = None, b''
    file = lambda: getattr(m, 'disk', b'')
    for t, row, kind, b in evs:
        if kind == 'kill':
            eg, dl = m.egress, m.dlq
            at = last
            m = make(par)
            m.load(at[0], at[1], disk, at[2], at[3])
            m.egress, m.dlq, index, disk = eg[:at[4]], dl[:at[5]], at[3], file()
        elif kind == 'file':
            said, committed = re.fullmatch(r'(.*); (\d+) committed', row[2]).groups()
            cmp((row[0], 'file'), listed(g, disk, said), said)
            cmp((row[0], 'committed'), last[2] // 32, int(committed))
        elif kind == 'state':
            fields, egress = old.slots(row[2])
            for k, h, f, v in fields:
                cmp((row[0], k, h, 'kind'), g.kind(h), k)
                if g.kind(h) == k:
                    cmp((row[0], k, h, f), field(m, g, h, f), v)
            if egress is not None:
                cmp((row[0], 'egress'), [divmod(u(r, 68, 4) - g.P0, g.N) for r in m.egress], egress)
        else:
            eg, dl, w = len(m.egress), len(m.dlq), raw(m, 0)
            m.push(b)
            index += 1
            if kind == 'checkpoint':
                disk = file()
                if BROKEN in row[2]:
                    cmp((row[0], 'broken'), row[2], BROKEN)
                    continue
                last = m.table() if hasattr(m, 'table') else bytes(m.t), u(b, 0, 8), getattr(m, 'committed', 0), index, len(m.egress), len(m.dlq)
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
    if COUNTS and base is None and COUNTS.get(name) != count:
        err.append(('values compared', count, 'stored', COUNTS.get(name)))
    return count, err


# -- the examples with forms of their own -----------------------------------------------------------------------------------
def fresh(make, tokens=True):
    """A run with the accounts 0 and 1 open and the first token of account 0 issued."""
    m, t = make(BASE), A.ts('2027-12-31T23:00')
    m.push(A.OPENED(1, 100_000, 15, t, DRAWN[1, 0]))
    m.push(A.OPENED(2, 50_000, 15, t, DRAWN[2, 0]))
    if tokens:
        m.push(A.CREDENTIALED(1, DRAWN[1, 1], t, 1, 3))
    return m, t


def f_files(sec, make):
    m, t = fresh(make)
    m.push(A.CHECKPOINT(1, t))
    table, good = m.table() if hasattr(m, 'table') else bytes(m.t), m.disk
    more = make({**BASE, 'RUN_TAG': 2})
    for r in (A.OPENED(1, 100_000, 15, t, DRAWN[1, 0]), A.OPENED(2, 50_000, 15, t, DRAWN[2, 0]), A.CREDENTIALED(1, DRAWN[1, 1], t, 1, 3), A.CHECKPOINT(1, t)):
        more.push(r)
    err = [] if len(good) == m.committed == 96 else [('length', len(good))]
    for cell, out in rows(sec):
        flip = re.search(r'the lowest bit of byte (\d+) changed', cell)
        disk = {'as it was left': good, 'one entry longer': good + entry(1, 3, DRAWN[1, 3], 1, 3, 1, 9), '17 bytes longer': good + good[:17],
                'one entry shorter': good[:64], 'one byte shorter': good[:95], 'missing': None, 'the first two entries exchanged': good[32:64] + good[:32] + good[64:],
                'written by a run with `RUN_TAG` 2': more.disk}.get(cell, good)
        if flip:
            i = int(flip[1])
            disk = good[:i] + bytes([good[i] ^ 1]) + good[i + 1:]
        x = make(BASE)
        try:
            x.load(table, 1, disk, 96, 4)
            got = 'resumes' + (', and cuts it to 96 bytes' if len(disk) > len(x.disk) == 96 else '')
        except Exception as e:
            assert type(e).__name__ == 'Damaged', e
            got = 'refused'
        if got != out:
            err.append((cell, got, out))
    return len(rows(sec)) + 1, err


def f_requests(sec, make):
    err, t = [], A.ts('2028-01-01T09:30')
    for cell, out in rows(sec):
        for build in (A.DECIDE, A.RECORD):
            m, _ = fresh(make)
            mine = seal(build(1, 7 + 3, 100, t, merchant=77, mcc=5411, issuer=1)[:32] + DRAWN[1, 0].to_bytes(8, 'little') + build(1, 10, 100, t, merchant=77, mcc=5411, issuer=1)[40:])
            v = re.search(r'`secondary_value` (\d+)', cell)
            if v:
                mine = seal(mine[:32] + int(v[1]).to_bytes(8, 'little') + mine[40:])
            there = 2 if v and int(v[1]) == DRAWN[2, 0] else 1    # the account and the approval slot that the row leads to
            slot = 7 + 20 * (there - 1) + (19 if cell.startswith('`approval_slot` 19') else 3)
            if 'with the value that is right there' in cell:
                mine = seal(mine[:16] + (there if build is A.DECIDE else slot).to_bytes(4, 'little') + mine[20:64] + there.to_bytes(4, 'little') + slot.to_bytes(4, 'little') + mine[72:])
            r = bytearray(asked(A.shown(mine, 2), m.P0 if hasattr(m, 'P0') else m.ap0, 20))
            for name, off in (('`domain_id`', 16), ('`account_slot`', 64), ('`approval_slot`', 68)):
                if cell.startswith(name):
                    r[off:off + 4] = int(cell.split()[1].strip(',')).to_bytes(4, 'little')
            byte = re.match(r'record byte (\d+) is (\d+)', cell)
            if byte:
                r[int(byte[1])] = int(byte[2])
            if cell.startswith('the lowest bit of record byte 88'): r[88] ^= 1
            r = bytearray(seal(r))
            if cell.startswith('the last CRC'): r[43] ^= 1
            if cell.startswith('without `CRC'): r[40:45] = bytes(5)
            r, n = bytes(r), len(m.dlq)
            m.push(r)
            if len(m.dlq) > n:
                d = m.dlq[-1]
                plain = lambda b, *skip: bytes(0 if i in range(40, 44) or i in range(45, 48) or any(i in range(*s) for s in skip) else x for i, x in enumerate(b))
                acc = there if build is A.DECIDE else slot
                how = ('as it came' if d[:45] + d[48:] == r[:45] + r[48:] else 'with `domain_id` 0' if u(d, 16, 4) == 0 and plain(d) == plain(r, (16, 20))
                       else 'with its account' if (u(d, 16, 4), u(d, 64, 4), u(d, 68, 4)) == (acc, there, slot) and plain(d, (16, 20), (64, 72)) == plain(r, (16, 20), (64, 72)) else 'otherwise')
                if d[44] & 1 and u(d, 46, 2) != 4 and u(d, 40, 4) != A.crc(d[:45] + r[45:48] + d[48:]):
                    how += ', with a wrong CRC'
                got = 'dead letter, reason %d, %s' % (u(d, 46, 2), how)
            else:
                hit = [a for a in (0, 1) if (u(raw(m, 1 + a), 16, 8) if build is A.DECIDE else any(raw(m, 7 + 20 * a + n)[0] for n in range(20)))]
                got = 'accepted' + ''.join(', for account %d' % a for a in hit if a) if len(hit) == 1 or 'approval_slot` 19' in cell else 'without effect'
            if got != out:
                err.append((cell, build.__name__, got, out))
    return 2 * len(rows(sec)), err


def f_creations(sec, make):
    err, t = [], A.ts('2027-12-31T23:10')
    good = {'opening': A.OPENED(2, 50_000, 15, t, DRAWN[2, 0]), 'issue': A.CREDENTIALED(2, DRAWN[2, 1], t, 1, 3), 'end': A.CREDENTIALED(2, DRAWN[2, 1], t)}
    for cell, out in rows(sec):
        r = bytearray(good[re.match(r'the good (\w+)', cell)[1]])
        for part in cell.split(', ')[1:]:
            v = int(part.split()[-1])
            if part.startswith('byte'): r[int(part.split()[1])] = v
            elif part.startswith('number'): r[32:40] = v.to_bytes(8, 'little')
            elif part.startswith('`timestamp_ns`'): r[8:16] = int(part.split()[-1]).to_bytes(8, 'little')
            else:
                assert part.startswith('`domain_id`'), part
                r[16:20] = v.to_bytes(4, 'little')
        m = make(BASE)
        m.push(seal(r))
        n = len(m.dlq)
        m.push(A.CHECKPOINT(1, t))
        got = 'dead letter, reason %d' % u(m.dlq[0], 46, 2) if n else 'accepted'
        got += {0: '', 1: ', one entry'}[len(m.disk) // 32]
        if got != out or m.disk and u(m.disk, 0, 8) != u(bytes(r), 32, 8):
            err.append((cell, got, out))
    return len(rows(sec)), err


def known():
    """The records of N22: an opening, a request as it comes, and an issue."""
    t = A.ts('2027-12-31T23:00')
    o = A.OPENED(1, 100_000, 15, t, DRAWN[1, 0], seq=2_100)
    d = A.DECIDE(1, 10, 15_000, A.ts('2028-01-01T09:30'), seq=2_101, merchant=77, mcc=5411, issuer=1)
    return o, A.shown(seal(d[:32] + DRAWN[1, 0].to_bytes(8, 'little') + d[40:]), 2)


def f_bytes(sec, make):
    blocks = [bytes.fromhex(re.sub(r'\s', '', b)) for b in re.findall(r'```\n(.*?)```', sec, re.S)]
    crcs = [int(c, 16) for c in re.findall(r'`(0x[0-9A-F]{8})`', sec)]
    opening, inside = known()
    came = asked(inside, 7, 20)
    m = make(BASE)
    m.push(blocks[0])
    m.push(blocks[1])
    m.push(A.CHECKPOINT(1, u(came, 8, 8)))
    sent = [bytes(r) for r in m.egress]
    checks = [('opening', blocks[0], opening), ('as it comes', blocks[1], came), ('behind the resolver', blocks[2], inside), ('entry', blocks[3], m.disk),
              ('entry, by its layout', blocks[3], entry(1, 0, DRAWN[1, 0], 1, 0, 1, 0)),
              ('crcs', crcs, [u(opening, 40, 4), u(came, 40, 4), u(inside, 40, 4), u(blocks[3], 24, 4)]),
              ('value', blocks[1][88:96], evidence_a.value(blocks[2])), ('emitted', [r[:22] + r[23:40] + r[44:] for r in sent], [inside[:22] + inside[23:40] + inside[44:]]),
              ('no dead letter', len(m.dlq), 0)]
    return len(checks), [(n, a if not isinstance(a, bytes) else a.hex(), b if not isinstance(b, bytes) else b.hex()) for n, a, b in checks if a != b]


SPECIAL.update({'N17': f_files, 'N18': f_requests, 'N19': f_creations, 'N21': old.s_params, 'N22': f_bytes})


def wrong(sec, make):
    try:
        return bool(example(sec, make)[1])
    except Exception:                                       # a table that no longer reads is noticed too
        return True


ENTRIES = r'\d+(?= entr)|(?<=, record )\d+|(?<=account )\d+|(?<=; )\d+(?= committed)|own|first|second|virtual'


def raised(make):
    """Raises each number of a result by one, one at a time, and then deletes each row: the example must disagree every time."""
    n, silent, gone, kept = 0, [], 0, []
    other = {'accepted': 'refused', 'refused': 'accepted', 'resumes': 'refused', 'own': 'first token', 'first': 'second', 'second': 'first', 'virtual': 'own', 'one': 'two'}
    for sec in sections():
        name = sec.split('.')[0]
        for line in re.finditer(r'^\| .* \|$', sec, re.M):
            if '---' in line[0]:
                continue
            state = re.match(r'^\| \*\*.*?\*\* \| \*\*(state|file)\*\* \| (.*) \|$', line[0])
            lo, pattern = ((state.start(2), tw.STATE if state[1] == 'state' else ENTRIES) if state else
                           (line[0].index('|', 1), r'\d+|accepted|refused|resumes|one(?= entry)') if name in SPECIAL else (0, None))
            for g in re.finditer(pattern, line[0][lo:]) if pattern else ():
                v = g[0]
                new = other[v] if v.isalpha() else hex(num(v) + 1) if v.startswith('0x') else str(num(v) + 1)
                at = line.start() + lo + g.start()
                n += 1
                if not wrong(sec[:at] + new + sec[at + len(v):], make):
                    silent.append((name, line[0][:60], v))
            if line[0].startswith(('| When', '| Record', '| Value', '| The file', '| —')):
                continue
            gone += 1
            if not wrong(sec[:line.start()] + sec[line.end() + 1:], make):
                kept.append((name, line[0][:60]))
    return n, silent, gone, kept


def twelve(make):
    """{example of version 12: its mismatches at version 21, with the drawn numbers}; those with forms of their own are left out, and
    so is each mismatch that version 12 has as well once a refused leg is a dead letter there."""
    spec12 = importlib.util.spec_from_file_location('examples_12_plain', os.path.join(HERE, '..', 'tokens', 'tokens_examples.py'))
    plain = importlib.util.module_from_spec(spec12)
    spec12.loader.exec_module(plain)
    out = {}
    for s in plain.sections():
        name = s.split('.')[0]
        if name not in plain.SPECIAL and '`R = 10`' not in s:
            alike = lambda e: re.sub(r"b(['\"]).*?\1", '', repr(e))
            there = {alike(e) for e in plain.example(s, lambda d: A.tokens.Model(**d))[1]}
            out[name] = [e for e in example(s, make, base=12)[1] if alike(e) not in there]
    return out


if __name__ == '__main__':
    import numbers_check as c
    for make in (c.new_a, c.new_b):
        for s in sections():
            n, err = example(s, make)
            if err:
                print(make.__name__, s.split('\n')[0], n, *err, sep='\n   ')
    print({s.split('.')[0]: example(s, c.new_a)[0] for s in sections()})
