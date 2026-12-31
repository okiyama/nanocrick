"""Reads entry-limits-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The reader of ../tokens/tokens_examples.py is loaded a second time under a name of its own and given the records of version 20.
E13 (every pair of reasons) and E35 (parameters) have forms of their own.  COUNTS holds how many values each example compares, so that
a row that is deleted is noticed as well as one that is changed."""
import importlib.util
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in')]
import entry_a as A
from entry_a import u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/entry-limits-examples.md')
spec = importlib.util.spec_from_file_location('examples_of_version_20', os.path.join(HERE, '..', 'tokens', 'tokens_examples.py'))
twelve = importlib.util.module_from_spec(spec)
spec.loader.exec_module(twelve)
old = twelve.old                                            # the reader of version 6 under them all
BASE = {**twelve.BASE, 'R': 20, 'ENTRY_MAX_SWIPED': 50_000, 'ENTRY_MAX_KEYED': 20_000, 'ENTRY_MAX_ON_FILE': 100_000, 'ENTRY_MAX_ONLINE': 50_000, 'ENTRY_POINTS': 100}
num, rows, H = old.num, old.rows, old.H
COUNTS = {'E01': 52, 'E02': 31, 'E03': 24, 'E04': 227, 'E05': 31, 'E06': 22, 'E07': 25, 'E08': 28, 'E09': 11, 'E10': 26, 'E11': 51, 'E12':
          19, 'E13': 242, 'E14': 16, 'E15': 23, 'E16': 15, 'E17': 13, 'E18': 15, 'E19': 44, 'E20': 28, 'E21': 29, 'E22': 27, 'E23': 23,
          'E24': 30, 'E25': 22, 'E26': 77, 'E27': 22, 'E28': 8, 'E29': 19, 'E30': 19, 'E31': 23, 'E32': 26, 'E33': 14, 'E34': 15, 'E35': 12, 'E36': 72, 'E37': 38, 'E38': 42, 'E39': 48,
          'E40': 17, 'E41': 20, 'E42': 22, 'E43': 22, 'E44': 15, 'E45': 21, 'E46': 38}


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['E' + s for s in re.split(r'^### E', re.sub(r'^## .*\n', '', text(), flags=re.M), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


single = twelve.records


def records(cell, t, m, last):
    many = re.match(r'(requests|`CLEARING`s) (\d+) to (\d+): account (\d+), ([\d,]*\d) each(.*)$', cell)
    if not many:
        return single(cell, t, m, last)
    what, lo, hi, acc, x, rest = many.groups()
    one = 'request: account %s, request %d, %s%s' if what == 'requests' else '`CLEARING` account %s, request %d, %s%s'
    return [r for n in range(int(lo), int(hi) + 1) for r in single(one % (acc, n, x, rest), t, m, last)]


def grids(sec):
    """The two tables of E13: [(row, column, value or None)] each."""
    out = []
    for block in re.findall(r'(?:^\|.*\n)+', sec, re.M):
        lines = [[c.strip() for c in l.strip('|\n').split('|')] for l in block.split('\n') if l and '---' not in l]
        assert [l[0] for l in lines[1:]] == lines[0][1:]
        out.append([(line[0], head, None if v == '—' else v if v == 'dead' else int(v)) for line in lines[1:] for head, v in zip(lines[0][1:], line[1:])])
    return out


def pair(make, why):
    """The code of one request to which all the reasons in `why` apply, or "dead" when it does not arrive, and the points it uses."""
    t = A.ts('2028-01-01T09:30')
    m = make({**BASE, 'ENTRY_POINTS': 1 if 'points' in why else 100, 'ENTRY_MAX_ON_FILE': 50 if 'ceiling' in why else 100_000})
    card = why & {'card number', 'control'}
    if 'not open' not in why:
        m.push(A.OPENACC(1, 50 if 'funds' in why else 100_000, 15, t - 10 * H))
    if 'request limit' in why:
        m.push(A.LIMIT(1, 1, t - 10 * H))
    if card:
        m.push(A.CREDENTIAL(1, 3, t - 10 * H, 4, 3, 0, 50 if 'control' in why else 1_000_000))
    if 'card number' in why:
        m.push(A.CREDENTIAL(1, 3, t - 10 * H))
    earlier = 5 if 'overtaken' in why else 0
    r = A.DECIDE(1, 7 + earlier, 1, t, merchant=77, mcc=5411, issuer=1)
    m.push(A.shown(r, 4, 0, None) if 'points' in why else A.shown(r))
    before = old.raw(m, 1)[39]
    r = A.DECIDE(1, 8, 100, t, merchant=77, mcc=5411, issuer=2 if 'route' in why else 1)
    if card or 'token' in why:
        r = A.carrying(r, 3 if card else 1)
    m.push(A.shown(r, 5, 0, b'\7' * 8 if 'presentation' in why else None))
    return 'dead' if m.dlq else u(old.raw(m, 1), 16, 8) >> 4 & 15, old.raw(m, 1)[39] - before


def f_pairs(sec, make):
    err, n = [], 0
    for k, cells in enumerate(grids(sec)):
        for a, b, want in cells:
            never = 'token' in (a, b) and bool({a, b} & {'card number', 'control'})
            got = None if never else pair(make, {a, b})[k]
            n += 1
            if got != want:
                err.append((('code', 'points')[k], a, b, got, want))
    return n, err


SPECIAL = {'E13': f_pairs, 'E35': old.s_params}
old.A, old.BASE, old.records, old.sections, old.SPECIAL = A, BASE, records, sections, SPECIAL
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


def raised(make):
    """Raises each number of a result by one, one at a time, and then deletes each row: the example must disagree every time."""
    n, silent, gone, kept = 0, [], 0, []
    for sec in sections():
        name = sec.split('.')[0]
        for line in re.finditer(r'^\| .* \|$', sec, re.M):
            if '---' in line[0]:
                continue
            state = re.match(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', line[0])
            lo, pattern = ((state.start(1), twelve.STATE) if state else (line[0].index('|', 1), r'\d+|dead') if name == 'E13' else
                           (line[0].index('|', 1), r'accepted|refused') if name == 'E35' else (0, None))
            for g in re.finditer(pattern, line[0][lo:]) if pattern else ():
                v = g[0]
                new = ({'accepted': 'refused', 'refused': 'accepted', 'dead': '4'}[v] if v.isalpha() else hex(num(v) + 1) if v.startswith('0x') else str(num(v) + 1).replace('-', '−'))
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
    import entry_check as c
    print({s.split('.')[0]: old.example(s, c.new_a)[0] for s in sections()})
