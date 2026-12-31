"""Reads tokens-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The reader of ../front-of-path/front_examples.py is loaded a second time under a name of its own and given the records of version 12.
T29 (every pair of reasons), T36 (numbers on a leg), T37 (CREDENTIAL records), T39 (parameters) and T40 (bytes) have forms of their
own.  COUNTS holds how many values each example compares, so that a row that is deleted is noticed as well as one that is changed."""
import importlib.util
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('front-of-path', 'stand-in')]
import evidence_a
import evidence_b
import tokens_a as A
from tokens_a import NEVER, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/tokens-examples.md')
spec = importlib.util.spec_from_file_location('examples_of_version_12', os.path.join(HERE, '..', 'front-of-path', 'front_examples.py'))
ten = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ten)
old = ten.old
BASE = {**ten.BASE, 'R': 12}
num, H, plain_rows = old.num, old.H, old.rows
CLASS = {'first token': 1, 'second token': 2, 'virtual card': 3}
KIND = {'device wallet': 1, "merchant's file": 2, 'online checkout': 3, 'reusable': 4, 'single use': 5}
COUNTS = {'T01': 37, 'T02': 40, 'T03': 17, 'T04': 22, 'T05': 18, 'T06': 23, 'T07': 29, 'T08': 32, 'T09': 21, 'T10': 39, 'T11': 19,
          'T12': 13, 'T13': 19, 'T14': 20, 'T15': 30, 'T16': 15, 'T17': 21, 'T18': 61, 'T19': 21, 'T20': 21, 'T21': 23, 'T22': 18,
          'T23': 15, 'T24': 18, 'T25': 36, 'T26': 19, 'T27': 28, 'T28': 25, 'T29': 164, 'T30': 38, 'T31': 20, 'T32': 14, 'T33':
          33, 'T34': 15, 'T35': 18, 'T36': 26, 'T37': 31, 'T38': 13, 'T39': 7, 'T40': 14}


def rows(sec):
    """The rows of the first table of an example; "refused" is the outcome of a request whose legs become dead letters."""
    return [r[:2] + ['dead letter, reason 11'] if len(r) == 3 and r[2] == 'refused' else r for r in plain_rows(sec)]


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['T' + s for s in re.split(r'^### T', re.sub(r'^## .*\n', '', text(), flags=re.M), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def when(s):
    d, mo, h, mi = re.match(r'(\d+) (\w+) (\d+):(\d+)$', s.strip('* ')).groups()
    return A.ts('%d-%02d-%02dT%s:%s:00' % (2027 if mo == 'Dec' else 2028, dict(Dec=12, Jan=1, Feb=2, Mar=3)[mo], int(d), h, mi))


def class_of(cell):
    return next((c for w, c in CLASS.items() if ', ' + w in cell), 0)


def credential(cell, t, I):
    """The record of "`CREDENTIAL` account 0, issue first token, device wallet, last month 3"."""
    acc = 1 + int(re.search(r'account (\d+)', cell)[1])
    what, name = re.search(r', (issue|end) (first token|second token|virtual card)', cell).groups()
    if what == 'end':
        return A.CREDENTIAL(acc, CLASS[name], t, I=I)
    kind = next(k for w, k in KIND.items() if ', ' + w in cell)
    merchant = re.search(r', merchant ([\d,]*\d)', cell)
    limit = re.search(r', ([\d,]*\d), last month', re.sub(r', merchant [\d,]*\d', '', cell))
    kind += 2 * (kind > 3 and merchant is not None)
    assert (CLASS[name] == 3) == (limit is not None), cell
    return A.CREDENTIAL(acc, CLASS[name], t, kind, int(re.search(r'last month (\d+)', cell)[1]), num(merchant[1]) if merchant else 0,
                        num(limit[1]) if limit else A.MOST, I=I)


plain, dressed = old.plain if hasattr(old, 'plain') else ten.plain, ten.presented


def presented(cell, r, I):
    """The leg with its merchant, its number and the presentation that the cell names, in this order."""
    clause = re.search(r' with the value for (the card itself|the first token|the second token|merchant [\d,]*\d|[^,|]+)', cell)
    rest = cell.replace(clause[0], '') if clause else cell
    merchant = re.search(r', merchant ([\d,]*\d)', rest)
    if merchant:
        r = A.seal(r[:72] + num(merchant[1]).to_bytes(4, 'little') + r[76:])
    if class_of(rest):
        r = A.carrying(r, class_of(rest), I)
    if not clause or not clause[1].startswith('the '):
        return dressed(cell, r)
    c = CLASS.get(clause[1][4:], 0)
    other = A.carrying(r, c, I) if c else A.seal(r[:32] + bytes(8) + r[40:])
    return A.seal(dressed(rest, other)[:32] + r[32:40] + dressed(rest, other)[40:])


def records(cell, t, m, last):
    if cell.startswith('`CREDENTIAL`'):
        return [('other', credential(cell, t, m.I))]
    if not re.match(r'request:|sixteen|`AUTH_', cell):
        return plain(cell, t, m, last)
    return [(kind, presented(cell, r, m.I)) for kind, r in plain(cell, t, m, last)]


def grid(sec):
    """The tables of T29: [(late, row, column, code or None)]."""
    out = []
    for late, block in enumerate(re.findall(r'(?:^\|.*\n)+', sec, re.M)):
        lines = [[c.strip() for c in l.strip('|\n').split('|')] for l in block.split('\n') if l and '---' not in l]
        for line in lines[1:]:
            assert len(line) == len(lines[0]), line
            out += [(bool(late), line[0], head, None if v == '—' else v if v == 'dead' else int(v)) for head, v in zip(lines[0][1:], line[1:])]
    return out


def pair(make, late, why):
    """The code of one request to which all the reasons in `why` apply, or "dead" when it does not arrive."""
    t, m = A.ts('2028-01-01T09:30'), make({**BASE})
    card = why & {'card number', 'control', 'virtual'}
    if 'not open' not in why:
        m.push(A.OPENACC(1, 100_000, 15, t - 10 * H))
    if 'request limit' in why:
        m.push(A.LIMIT(1, 1, t - 10 * H))
    if card:
        m.push(A.CREDENTIAL(1, 3, t - 10 * H, 4, 3, 0, 50 if 'control' in why else 1_000_000))
    if 'card number' in why:
        m.push(A.CREDENTIAL(1, 3, t - 10 * H))
    earlier = 5 if 'overtaken' in why else 0 if 'request limit' in why else None
    if earlier is not None:
        m.push(A.shown(A.DECIDE(1, 7 + earlier, 100, t, merchant=77, mcc=5411, issuer=1)))
    r = A.DECIDE(1, 8, 100_001 if 'funds' in why else 20_001 if 'network limit' in why else 100, t, answer_ms=NEVER if late else 0,
                 merchant=77, mcc=5411, issuer=2 if 'route' in why else 1)
    if card or 'token' in why:
        r = A.carrying(r, 3 if card else 1)
    r = bytearray(A.shown(r, *((6, 2) if card else (2, 0))))
    r[88] ^= 'presentation' in why
    m.push(A.seal(r))
    return 'dead' if m.dlq else u(old.raw(m, 1), 16, 8) >> 4 & 15


def f_pairs(sec, make):
    cells, err = grid(sec), []
    for late, a, b, want in cells:
        both = {a, b}
        never = 'token' in both and bool(both & {'card number', 'control', 'virtual'})
        got = None if never else pair(make, late, both)
        if got != want:
            err.append((late, a, b, got, want))
    return len(cells), err


def outcome(m, r, stored):
    n = len(m.dlq)
    m.push(r)
    if len(m.dlq) > n:
        return 'dead letter, reason %d' % u(m.dlq[-1], 46, 2) if m.dlq[-1][45] == 0 else 'dead letter of another operator'
    return 'accepted' if stored(m) else 'without effect'


def f_numbers(sec, make):
    err, t = [], A.ts('2028-01-01T09:30')
    for cell, out in rows(sec):
        v = int(re.match(r'\d+', cell)[0])
        for build, stored in ((A.DECIDE, lambda m: u(old.raw(m, 1), 16, 8)), (A.RECORD, lambda m: old.raw(m, 7)[0])):
            m = make(BASE)
            m.push(A.OPENACC(1, 100_000, 15, t - 10 * H))
            r = build(1, 7, 100, t, merchant=77, mcc=5411, issuer=1)
            got = outcome(m, A.shown(r[:32] + v.to_bytes(8, 'little') + r[40:], 2), stored)
            if got != out:
                err.append((cell, build.__name__, got, out))
    return 2 * len(rows(sec)), err


def f_records(sec, make):
    err, t = [], A.ts('2027-12-31T23:10')
    good = {'issue': A.CREDENTIAL(1, 1, t, 1, 3), 'card': A.CREDENTIAL(1, 3, t, 4, 3, 0, 10_000), 'end': A.CREDENTIAL(1, 1, t)}
    for cell, out in rows(sec):
        r = bytearray(good[re.match(r'the good (\w+)', cell)[1]])
        for part in cell.split(', ')[1:]:
            v = num(re.search(r'[\d,]+$', part)[0])
            if part.startswith('byte'): r[int(part.split()[1])] = v
            elif part.startswith('number'): r[32:40] = v.to_bytes(8, 'little')
            elif part.startswith('merchant'): r[68:72] = v.to_bytes(4, 'little')
            elif part.startswith('amount'): r[24:32] = v.to_bytes(8, 'little')
            else:
                assert part.startswith('`domain_id`'), part
                r[16:20] = v.to_bytes(4, 'little')
        got = outcome(make(BASE), A.seal(r), lambda m: any(old.raw(m, 1)[48:]))
        if got != out:
            err.append((cell, got, out))
    return len(rows(sec)), err


def known():
    """The two records of T40."""
    issue = A.CREDENTIAL(2, 3, A.ts('2027-12-31T23:10'), A.SINGLE_LOCKED, 11, 901, 25_000, seq=1_020)
    leg = A.shown(A.carrying(A.DECIDE(1, 7, 15_000, A.ts('2028-01-01T09:30'), seq=1_021, merchant=77, mcc=5411, issuer=1), 1), 2)
    return issue, leg


def f_bytes(sec, make):
    blocks = [bytes.fromhex(re.sub(r'\s', '', b)) for b in re.findall(r'```\n(.*?)```', sec, re.S)]
    crcs = [int(c, 16) for c in re.findall(r'`(0x[0-9A-F]{8})`', sec)]
    t = [num(v) for v in re.findall(r'`timestamp_ns` ([\d,]+)', sec)]
    issue, leg = known()
    m = make(BASE)
    m.push(blocks[0])
    slot = old.raw(m, 2)
    checks = [('times', t, [A.ts('2027-12-31T23:10'), A.ts('2028-01-01T09:30')]), ('issue', blocks[0], issue), ('leg', blocks[1], leg),
              ('crcs', crcs, [u(issue, 40, 4), u(leg, 40, 4)]), ('number', u(blocks[0], 32, 8), int(re.search(r'number is (\d+)', sec)[1])),
              ('word', u(slot, 60, 4), int(re.search(r'`card_word` `(0x[0-9a-f]+)`', sec)[1], 16)),
              ('left', u(slot, 56, 4), num(re.search(r'`card_left` ([\d,]*\d)', sec)[1])),
              ('message', blocks[2][:40], evidence_a.message(leg[84], leg[85], u(leg, 64, 4), u(leg, 68, 4), u(leg, 72, 4), u(leg, 24, 8), second=u(leg, 32, 8))),
              ('last eight', blocks[2][32:40], leg[32:40]), ('hash', blocks[2][40:], evidence_b.hmac256(blocks[2][:40], evidence_b.keyed(evidence_b.KEY))),
              ('value', blocks[2][40:48], blocks[1][88:96])]
    m = make(BASE)
    for r in (A.OPENACC(1, 100_000, 15, t[1] - 10 * H), A.CREDENTIAL(1, 1, t[0], 1, 3), blocks[1]):
        m.push(r)
    sent = [u(bytes(r), 32, 8) for r in m.egress]
    checks += [('emitted with its number', sent, [int(re.search(r'`secondary_value` (\d+)', sec)[1])]), ('one emitted', len(m.egress), 1), ('no dead letter', len(m.dlq), 0)]
    return len(checks), [(n, a if not isinstance(a, bytes) else a.hex(), b if not isinstance(b, bytes) else b.hex()) for n, a, b in checks if a != b]


SPECIAL = {'T29': f_pairs, 'T36': f_numbers, 'T37': f_records, 'T39': old.s_params, 'T40': f_bytes}
old.A, old.BASE, old.rows, old.records, old.sections, old.SPECIAL, old.when = A, BASE, rows, records, sections, SPECIAL, when
events, field, raw, stream = old.events, old.field, old.raw, old.stream


def example(sec, make):
    n, err = old.example(sec, make)
    name = sec.split('.')[0]
    if COUNTS and COUNTS.get(name) != n:
        err = err + [('values compared', n, 'stored', COUNTS.get(name))]
    return n, err


def wrong(sec, make):
    try:
        return bool(example(sec, make)[1])
    except Exception:                                       # a table that no longer reads is noticed too
        return True


STATE = r'(?<=` )−?\d+(?:,\d{3})*|0x[0-9a-f]+|(?<=: requests )\d+|(?<=: request )\d+|(?<= to )\d+(?= of)|(?<=, request )\d+|(?<=, )\d+(?= of|, |; | \||$)'


def raised(make):
    """Raises each number of a result by one, one at a time, and then deletes each row: the example must disagree every time."""
    n, silent, gone, kept = 0, [], 0, []
    for sec in sections():
        name = sec.split('.')[0]
        for line in re.finditer(r'^\| .* \|$', sec, re.M):
            if '---' in line[0]:
                continue
            state = re.match(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', line[0])
            lo, pattern = ((state.start(1), STATE) if state else (line[0].index('|', 1), r'\d+|dead') if name == 'T29' else
                           (line[0].index('|', 1), r'\d+|accepted|refused') if name in ('T36', 'T37', 'T39') else (0, None))
            for g in re.finditer(pattern, line[0][lo:]) if pattern else ():
                v = g[0]
                new = ({'accepted': 'refused', 'refused': 'accepted', 'dead': '4'}[v] if v.isalpha() else hex(num(v) + 1) if v.startswith('0x') else str(num(v) + 1))
                at = line.start() + lo + g.start()
                n += 1
                if not wrong(sec[:at] + new + sec[at + len(v):], make):
                    silent.append((name, line[0][:60], v))
            if line[0].startswith(('| When', '| —', '| | ')):
                continue
            gone += 1
            if not wrong(sec[:line.start()] + sec[line.end() + 1:], make):
                kept.append((name, line[0][:60]))
    return n, silent, gone, kept


if __name__ == '__main__':
    import tokens_check as c
    for make in (c.new_a, c.new_b):
        for s in sections():
            n, err = old.example(s, make)
            if err:
                print(make.__name__, s.split('\n')[0], n, *err, sep='\n   ')
    print({s.split('.')[0]: old.example(s, c.new_a)[0] for s in sections()})
