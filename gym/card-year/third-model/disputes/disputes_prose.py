"""Checks the facts that the sentences of version 11 state, beside the tables that disputes_check.py checks. Standard library only.

python3 -B disputes_prose.py  1 every equation between backticks holds, with a division truncated;
                              2 every number of four digits or more in the sentences of an example stands in its tables, in its line
                                "Run", in the stated values or in an equation of it;
                              3 every example that a document of version 11 names exists;
                              4 the table of last days in disputes-design.md section 5.4, and the bounds that sections 4.3 and 7 state;
                              5 the table of planted images in proof-design.md section 21.4 is the one disputes_check.py tries;
                              6 the settings in world-design.md section 19.1 are those of disputes_world.py;
                              7 the counts: dispute streams, mutation kinds, wrong programs that the tables name;
                              then changes the facts of 1, 4, 5 and 6 one at a time: each change has to be noticed.
python3 -B disputes_prose.py mutants
                              the table of mutants in section 21.7 names every planted misreading, with an example that it breaks, and the
                              table of disputes-design.md section 12.1 names misreadings that the example beside them shows."""
import datetime
import os
import re
import sys
sys.dont_write_bytecode = True
import disputes_a
import disputes_check as check
import disputes_examples as ex
import disputes_world as world

LEAF = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
DOCS = {'examples': read('rules', 'disputes-examples.md'), 'design': read('rules', 'disputes-design.md'),
        'decision': read('decisions', 'disputes.md'), 'refunds': read('rules', 'disputes-refunds-examples.md')}
for d, n in (('proof', 21), ('world', 19), ('engine', 15)):
    s = read(d, d + '-design.md')
    DOCS[d] = re.split(r'\n## ', s[s.index(f'\n## {n}. ') + 4:])[0]
DAY0 = datetime.date(1970, 1, 1)


def sums(text):
    """The equations with numbers alone: [(text, [value of each side])]."""
    out = []
    for eq in (t for l in text.split('\n') for t in l.split('`')[1::2]):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**').replace('/', '//')
        if '=' in plain and re.fullmatch(r'[-\d+*/()= ]+', plain):
            out.append((eq, [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]))   # digits and signs only
    return out


def equations(text):
    return [eq for eq, sides in sums(text) if len(set(sides)) > 1]


def loose(sec):
    """Numbers of a sentence that stand nowhere else in the example."""
    if '\nRun: ' not in sec:
        return []
    body = sec.split('\n')[1:]
    talk = [l for l in body if not l.startswith(('|', 'Run:', 'After the TICK at', '```', '- ')) and 'LEDGER at the end' not in l]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)} | {2_500, 3_000, 4_100}
    known |= {num(n) for l in talk for eq in l.split('`')[1::2] if '=' in eq for n in re.findall(NUM, eq)}
    free = re.sub(r'`[^`]*=[^`]*`', '', '\n'.join(talk))
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known]


def rows(text, head):
    lines = text[text.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next(i for i, l in enumerate(lines) if not l.startswith('|'))]]


def last_days(table):
    """Rows of the design's table that the rule does not give. A cell is a date, with a remark after a comma."""
    wrong = []
    for r in table:
        got = datetime.datetime.strptime(r[0], '%d %B %Y').date()
        end = lambda cell: datetime.datetime.strptime(f"{cell.split(',')[0]} {got.year}", '%d %B %Y').date()
        q = (got - DAY0).days
        e = got if got.day == 1 else datetime.date(got.year + got.month // 12, got.month % 12 + 1, 1)
        second = datetime.date(e.year + (e.month + 1) // 12, (e.month + 1) % 12 + 1, 1)
        want = [e, second, got + datetime.timedelta(90), DAY0 + datetime.timedelta(disputes_a.Model.resolve_by(q, 1))]
        if [end(c) for c in r[1:5]] != want:
            wrong.append((r, [f'{w:%d %B %Y}' for w in want]))
    return wrong


def images(table):
    wrong = [] if len(table) == len(check.PLANTED) else ['another number of rows']
    name = {'INV-002': 'V2', 'INV-004': 'V4', 'INV-030': 'V19'}
    for row, (e, day, before, ingress, edits, want) in zip(table, check.PLANTED):
        want = ', '.join(name.get(w, w) for w in want.split()) if want else 'none'
        told = sorted(num(n) for _, n in re.findall(r'`(\w+)` (%s)' % NUM, row[2]))
        if row[0] != f'{e}, {day}' or row[3] != want or row[1] != (' and '.join(x for x in (before, 'its ingress' if ingress else '') if x) or '—') or told != sorted(edits.values()):
            wrong.append((row, want))
    return wrong


def settings(text):
    d, q = world.DISPUTES, world.disputed
    whole = text[text.index('**The set `disputes`**'):].split('\n')[0]
    said = [(f"| `disputes_per_account` | {d['D']} |", text), (f"| `dispute_permille` | {d['claimed']} |", text),
            (f"| `missing_payment_permille` | {d['missing']} |", text), (f"| `verdict_weights` | {', '.join(map(str, d['verdicts']))} |", text),
            (f"disputes_per_account = {d['D']}\ndispute_permille = {d['claimed']}\nmissing_payment_permille = {d['missing']}\n"
             f"verdict_weights = {','.join(map(str, d['verdicts']))}\n", text),
            (f"`disputes_per_account = {q['D']}`", whole), (f"`dispute_permille = {q['claimed']}`", whole),
            (f"`missing_payment_permille = {q['missing']}`", whole), (f"`verdict_weights` {', '.join(map(str, q['verdicts']))}, and", whole)]
    same = [k for k, v in world.iw.bearing.items() if k != 'R' and q[k] != v]
    return [s for s, t in said if s not in t] + same


def breaks(name, example):
    mod = check.plant(next(w[1:] for w in check.W if w[0] == name))
    ex.RUNS.clear()
    try:
        return bool(ex.example(ex.named(example[1:]), lambda d: check.new_b(d, mod))[1])
    except (OverflowError, ValueError, IndexError, AssertionError):
        return True
    finally:
        ex.RUNS.clear()


def ask(bad, what, wrong, n):
    print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]))
    bad.extend(wrong)


def mutants():
    bad = []
    table, names = rows(DOCS['proof'], '| Mutant | Caught by |'), [w[0] for w in check.W]
    of = [(r[0][0].lower() + r[0][1:], r[1]) for r in table]
    ask(bad, 'misreadings without a row', [n for n in names if n not in dict(of)], len(names))
    ask(bad, 'mutants', [r for r in of if r[0] in names and not breaks(r[0], re.search(r'E\d+', r[1])[0])], len(of))
    table = [(r[0][0].lower() + r[0][1:], r[1]) for r in rows(DOCS['design'], '| Wrong program | Shown by |')]
    ask(bad, 'wrong programs that pass every invariant', [r for r in table if r[0] not in names or not breaks(r[0], re.search(r'E\d+', r[1])[0])], len(table))
    return not bad


def main():
    bad = []
    ask(bad, 'equations', [e for t in DOCS.values() for e in equations(t)], sum(len(sums(t)) for t in DOCS.values()))
    ask(bad, 'examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {s.split(':')[0] for s in ex.sections()}
    named = {e for t in DOCS.values() for e in re.findall(r'(?<![\w-])E[1-9]\d*(?!\d)', t)}
    ask(bad, 'examples named', sorted(named - have), len(named))
    head = '| Cycle day 1, received on |'
    dates, planted = rows(DOCS['design'], head), rows(DOCS['proof'], '| Image | Judged with | Planted | Reported |')
    ask(bad, 'last days', last_days(dates), len(dates))
    months = max((s := DAY0 + datetime.timedelta(d)) and (lambda e: (e.year - s.year) * 12 + e.month - s.month + 1)(s + datetime.timedelta(3_659))
                 for d in range(1, 60_001, 1))
    ask(bad, 'bounds', [i for i, ok in enumerate((months == 122, 122 * 65_535 < 2**32, 3_660 + 90 < 2**16)) if not ok], 3)
    ask(bad, 'planted images', images(planted), len(planted))
    ask(bad, 'settings of the world', settings(DOCS['world']), 9)
    streams = sum('| Time | Record |' in s for s in ex.sections())
    ask(bad, 'counts', [k for k, ok in ((streams, f'**{streams} dispute streams**' in DOCS['proof']),
                                        ('kinds', len(rows(DOCS['world'], '| No. | Kind | Targets |')) == 10)) if not ok], 2)
    tried = missed = 0

    def try_one(noticed, what):
        nonlocal tried, missed
        tried += 1
        if not noticed:
            missed += 1
            print('not noticed:', what)
    for t in DOCS.values():
        for eq, _ in sums(t):
            for m in re.finditer(NUM, eq):
                by = re.match(r' / (%s)' % NUM, eq[m.end():])   # what a division truncates hides a step of one
                up = eq[:m.start()] + f'{num(m[0]) + (num(by[1]) if by else 1):,}' + eq[m.end():]
                try_one(equations('`' + up + '`'), eq + ' -> ' + up)
    for i, r in enumerate(dates):
        for j in range(1, 5):
            day = re.match(r'\d+', r[j])[0]
            other = [*r[:j], str(int(day) % 28 + 1) + r[j][len(day):], *r[j + 1:]]
            try_one(last_days([other]), other)
    for i, r in enumerate(planted):
        for m in re.finditer(r'(?<=` )(%s)' % NUM, r[2]):
            other = [r[0], r[1], r[2][:m.start()] + f'{num(m[0]) + 1:,}' + r[2][m.end():], r[3]]
            try_one(images(planted[:i] + [other] + planted[i + 1:]), other)
        try_one(images(planted[:i] + [[*r[:3], 'DV1' if r[3] != 'DV1' else 'none']] + planted[i + 1:]), r)
    w = DOCS['world']
    a, b = w.index('### 19.1'), w.index('What the oracle shows')
    for m in re.finditer(r'(?<=\| )\d+(?= \|)|(?<=per_account = )\d+|(?<=permille = )\d+', w[a:b]):
        try_one(settings(w[:a + m.start()] + str(int(m[0]) + 1) + w[a + m.end():]), w[a + m.start() - 30:a + m.end()])
    print('facts changed one at a time:', tried, 'not noticed', missed)
    return not bad and not missed


if __name__ == '__main__':
    sys.exit(not (mutants() if sys.argv[1:] == ['mutants'] else main()))
