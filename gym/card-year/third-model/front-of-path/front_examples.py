"""Reads front-of-path-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The reader of ../stand-in/standin_examples.py is loaded a second time under a name of its own and given the records of version 10.
F13 (the 36 combinations), F14 (malformed legs), F30 (bytes) and F31 (parameters) have forms of their own. COUNTS holds how many
values each example compares, so that a row that is deleted is noticed as well as one that is changed."""
import importlib.util
import os
import re
import front_a as A
import evidence_a
import evidence_b
from front_a import NEVER, u

HERE = os.path.dirname(os.path.abspath(__file__))
EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/front-of-path-examples.md')
spec = importlib.util.spec_from_file_location('examples_of_version_10', os.path.join(HERE, '..', 'stand-in', 'standin_examples.py'))
old = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old)
BASE = {**old.BASE, 'R': 10}
num, when, given, H, plain_rows = old.num, old.when, old.given, old.H, old.rows
WORDS = {'chip': (1, 0), 'contactless': (2, 0), 'swipe': (3, 0), 'keyed': (4, 0), 'on file': (5, 0), 'online without a result': (6, 1),
         'online confirmed': (6, 2), 'online': (6, 0)}
COUNTS = {'F01': 51, 'F02': 43, 'F03': 30, 'F04': 32, 'F05': 38, 'F06': 42, 'F07': 22, 'F08': 20, 'F09': 25, 'F10': 12, 'F11': 19,
          'F12': 18, 'F13': 148, 'F14': 32, 'F15': 49, 'F16': 26, 'F17': 40, 'F18': 15, 'F19': 23, 'F20': 15, 'F21': 16, 'F22': 25,
          'F23': 66, 'F24': 18, 'F25': 22, 'F26': 21, 'F27': 45, 'F28': 12, 'F29': 16, 'F30': 21, 'F31': 6, 'F32': 42, 'F33': 17,
          'F34': 48, 'F35': 30}


def rows(sec):
    """The rows of the first table of an example; "refused" is the outcome of a leg that becomes a dead letter."""
    return [r[:2] + ['dead letter, reason 11'] if len(r) == 3 and r[2] == 'refused' else r for r in plain_rows(sec)]


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['F' + s for s in re.split(r'^### F', re.sub(r'^## .*\n', '', text(), flags=re.M), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def presented(cell, rec):
    """The record with the presentation that the cell names."""
    if 'no presentation' in cell:
        return rec
    word = next(w for w in ('online without a result', 'online confirmed', 'on file', 'online', 'contactless', 'chip', 'swipe', 'keyed')
                if ', ' + w in cell)
    mode, online = WORDS[word]
    r = bytearray(rec)
    r[84], r[85] = mode, online << 1 | (A.natural(mode, online) and 'without a value' not in cell)
    if not r[85] & 1:
        return A.seal(r)
    like = bytearray(r)
    if ', category' in cell:
        like[76:78] = (5411).to_bytes(2, 'little')
    g = re.search(r'with the value for ([^,|]+?)(?:,|$)', cell)
    value = None
    if g:
        what = g[1].strip()
        v = [num(x) for x in re.findall(r'[\d,]*\d', what)]
        if what.endswith('cents'): like[24:32] = v[0].to_bytes(8, 'little')
        elif what.startswith('merchant'): like[72:76] = v[0].to_bytes(4, 'little')
        elif what.startswith('account slot'): like[64:68] = v[0].to_bytes(4, 'little')
        elif what.startswith('approval slot'): like[68:72] = v[0].to_bytes(4, 'little')
        elif what == 'contactless': like[84] = 2
        elif what.startswith('authentication'): like[85] = v[0] << 1 | 1
        else:
            assert what == 'the online label', what
            value = evidence_a.tag(evidence_a.message(mode, r[85], u(r, 64, 4), u(r, 68, 4), u(r, 72, 4), u(r, 24, 8), label='online'))
    value = bytearray(value or evidence_a.value(bytes(like)))
    if 'wrong value' in cell: value[0] ^= 1
    if 'wrong last byte' in cell: value[7] ^= 1
    if 'wrong last bit' in cell: value[7] ^= 128
    r[88:96] = value
    return A.seal(r)


plain = old.records


def records(cell, t, m, last):
    if m.R < 10 and 'presentation' in cell or not re.match(r'request:|sixteen|`AUTH_', cell):
        return plain(cell, t, m, last)
    got = []
    category, each = re.search(r', category (\d+)', cell), re.match(r'sixteen requests.* ([\d,]+) each', cell)
    for kind, r in plain(cell, t, m, last):
        if category:
            r = A.seal(r[:76] + int(category[1]).to_bytes(2, 'little') + r[78:])
        if each:
            r = A.seal(r[:24] + num(each[1]).to_bytes(8, 'little') + r[32:])
        got.append((kind, presented(cell, r)))
    return got


def f_table(sec, make):
    """Each of the 36 combinations on a leg of its own: the word, and the byte."""
    tables = [[[c.strip().strip('*').strip('`') for c in l.strip('|').split('|')] for l in b.split('\n') if l and '---' not in l]
              for b in re.findall(r'(?:^\|.*\n)+', sec, re.M)]
    err, n = [], 0
    for wrong in (False, True):                             # and once more with a value that is wrong
        m = make({**BASE, 'N': 40})
        t = A.ts('2028-01-01T09:30')
        for mode in range(1, 7):
            for ev in range(6):
                app = 7 + 6 * (mode - 1) + ev
                r = bytearray(A.RECORD(1, app, 100, t, merchant=77, mcc=5411, issuer=1))
                r[84], r[85] = mode, ev
                if ev & 1:
                    r[88:96] = evidence_a.value(bytes(r))
                    r[88] ^= wrong
                m.push(A.seal(r))
                got = old.raw(m, app)[1]
                word = 'refused' if m.dlq and m.dlq[-1][68:72] == r[68:72] else {1: 'proven', 2: 'claimed'}[got >> 5]
                want = tables[0][mode + 1][ev + 1], tables[1][mode][ev + 1]
                want = ('refused', '—') if wrong and want[0] == 'proven' else want
                n += 2
                if (word, str(got or '—')) != want:
                    err.append((mode, ev, wrong, word, got, want))
    heads = [[int(re.sub(r'\D', '', c)) for c in row[1:]] for row in (tables[0][1], tables[1][0])] + [[int(r[0].split()[0]) for r in tab] for tab in (tables[0][2:], tables[1][1:])]
    n += 4
    if heads != [list(range(6)), list(range(6)), list(range(1, 7)), list(range(1, 7))]:
        err.append(('heads', heads))
    return n, err


def f_malformed(sec, make):
    err = []
    t = A.ts('2028-01-01T09:30')
    for cell, out in rows(sec):
        for build, sent in ((A.DECIDE, True), (A.RECORD, False)):
            m = make(BASE)
            m.push(A.OPENACC(1, 100_000, 15, t - 10 * H))
            r = bytearray(build(1, 7, 100, t, merchant=77, mcc=5411, issuer=1))
            r[84] = 3
            for off, v in re.findall(r'(\d+) is (\d+)', cell):
                r[int(off)] = int(v)
            m.push(A.seal(r))
            got = ('dead letter, reason %d' % u(m.dlq[0], 46, 2) if m.dlq else 'emitted' if m.egress else 'stored')
            want = out if sent or out.startswith('dead') else 'stored'
            if got != want or m.dlq and m.dlq[0][45]:
                err.append((cell, build.__name__, got, want))
    return 2 * len(rows(sec)), err


def f_bytes(sec, make):
    blocks = [re.sub(r'\s|\(twice\)', '', b) for b in re.findall(r'```\n(.*?)```', sec, re.S)]
    crcs = [int(c, 16) for c in re.findall(r'`(0x[0-9A-F]{8})`', sec)]
    key = bytes.fromhex(re.search(r'`EVIDENCE_KEY` is `([0-9a-f ]+)`', sec)[1])
    t = [num(v) for v in re.findall(r'`timestamp_ns` ([\d,]+)', sec)]
    checks = [('key', key, evidence_a.KEY), ('key, by hand', key, evidence_b.KEY), ('times', t, [A.ts('2028-01-01T09:30'), A.ts('2028-01-01T09:45')])]
    good = [A.shown(A.DECIDE(1, 7, 15_000, t[0], seq=1_008, merchant=77, mcc=5411, issuer=1)),
            A.shown(A.DECIDE(2, 30, 4_250, t[1], answer_ms=NEVER, seq=1_010, merchant=901, mcc=5942, issuer=2), 6, 2)]
    for i, r in enumerate(good):
        rec, both = bytes.fromhex(blocks[2 * i]) + bytes(16), bytes.fromhex(blocks[2 * i + 1])
        checks += [('record', rec, r), ('crc', crcs[i], u(r, 40, 4)), ('length', len(both), 72),
                   ('value', both[40:48], rec[88:96]), ('value, by hand', evidence_b.value(rec), rec[88:96]),
                   ('hash', both[40:], evidence_b.hmac256(both[:40], evidence_b.keyed(key))),
                   ('message', both[:40], evidence_a.message(rec[84], rec[85], u(rec, 64, 4), u(rec, 68, 4), u(rec, 72, 4), u(rec, 24, 8)))]
        m = make(BASE)
        m.push(A.OPENACC(1 + i, 100_000, 15, t[0] - 10 * H))
        m.push(rec)
        checks += [('one emitted', len(m.egress), 1), ('no dead letter', len(m.dlq), 0)]
    return len(checks), [(n, a if not isinstance(a, bytes) else a.hex(), b if not isinstance(b, bytes) else b.hex()) for n, a, b in checks if a != b]


SPECIAL = {'F13': f_table, 'F14': f_malformed, 'F30': f_bytes, 'F31': old.s_params}
old.A, old.BASE, old.rows, old.records, old.sections, old.SPECIAL = A, BASE, rows, records, sections, SPECIAL
events, plain_field, raw, stream = old.events, old.field, old.raw, old.stream


def field(m, g, h, name):
    """These models have no rules of version 7: where a clearing has come, its one final part sets bit 3 of `legs` too."""
    v = plain_field(m, g, h, name)
    return v | 8 if name == 'legs' and v & 2 else v


old.field = field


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


def raised(make):
    """Raises each number of a result by one, one at a time, and then deletes each row: the example must disagree every time."""
    n, silent, gone, kept = 0, [], 0, []
    for sec in sections():
        name = sec.split('.')[0]
        for line in re.finditer(r'^\| .* \|$', sec, re.M):
            if '---' in line[0]:
                continue
            state = re.match(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', line[0])
            if state:
                lo, pattern = state.start(1), r'(?<=` )−?\d+(?:,\d{3})*|0x[0-9a-f]+|(?<=: requests )\d+|(?<=: request )\d+|(?<= to )\d+(?= of)|(?<=, )\d+(?= of|, |; | \||$)'
            elif name == 'F13':
                lo, pattern = 0, r'(?<=\| )\d+(?= |$)|proven|claimed|refused'
            elif name in ('F14', 'F31'):
                lo, pattern = line[0].index('|', 1), r'\d+|emitted|accepted|refused'
            else:
                lo, pattern = 0, None
            for g in re.finditer(pattern, line[0][lo:]) if pattern else ():
                v = g[0]
                new = ({'proven': 'claimed', 'claimed': 'refused', 'refused': 'claimed' if name == 'F13' else 'accepted', 'emitted': 'dropped',
                        'accepted': 'refused'}[v] if v.isalpha() else hex(num(v) + 1) if v.startswith('0x') else str(num(v) + 1))
                at = line.start() + lo + g.start()
                n += 1
                if not wrong(sec[:at] + new + sec[at + len(v):], make):
                    silent.append((name, line[0][:60], v))
            if line[0].startswith('| When') or line[0].startswith('| —'):
                continue
            gone += 1
            if not wrong(sec[:line.start()] + sec[line.end() + 1:], make):
                kept.append((name, line[0][:60]))
    return n, silent, gone, kept


if __name__ == '__main__':
    import front_check as c
    for make in (c.new_a, c.new_b):
        for s in sections():
            n, err = example(s, make)
            if err:
                print(s.split('\n')[0], n, *err, sep='\n   ')
    print({s.split('.')[0]: old.example(s, c.new_a)[0] for s in sections()})
