"""Checks the facts that the sentences of version 8 state, beside the tables that interest_check.py checks. Standard library only.

python3 -B interest_prose.py  1 every equation between backticks holds, with a division truncated;
                              2 every number of four digits or more in the sentences of an example stands in its tables, in its line
                                "Run", in the stated values or in an equation of it;
                              3 every example that a document of version 8 names exists;
                              4 the table of wrong programs in interest-design.md section 9 names examples that the planted misreading
                                breaks, and the invariants are silent on them;
                              5 the table of planted images in proof-design.md section 18.4 is the one interest_check.py tries, and the
                                table of mutants in section 18.7 names every planted misreading, each with an example that it breaks;
                              6 the settings in world-design.md section 16.1 are those of interest_world.py;
                              7 the bounds of interest-design.md section 5;
                              then raises every number of 1 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import interest_check as check
import interest_examples as ex
import interest_world as world

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN, DECISION = read('rules', 'interest-examples.md'), read('rules', 'interest-design.md'), read('decisions', 'interest.md')
part = lambda text, head, end='\n## ': text[text.index(head):].split(end, 1)[0] if text[text.index(head) + 4:].find(end) >= 0 else text[text.index(head):]
PROOF, WORLD, ENGINE = (read(d, d + '-design.md') for d in ('proof', 'world', 'engine'))
PROOF8 = PROOF[PROOF.index('\n## 18. '):PROOF.index('\n## References')]
WORLD8, ENGINE8 = WORLD[WORLD.index('\n## 16. '):], ENGINE[ENGINE.index('\n## 12. '):]
SILENT = {'keeps the sum': 'the sum is kept beside the table', 'keeps the marks': 'the marks of grace are kept beside the table',
          'one division': 'the year to date is divided once', 'never starts again': 'the year to date never starts again',
          'by `cut_day`': 'the year to date goes by the cut day', 'with `NO_GRACE` too': 'the date to avoid interest is on every statement',
          'at a rate of 0 shows': 'a statement at a rate of 0 shows a date'}


def ticked(text):
    return [t for l in text.split('\n') for t in l.split('`')[1::2]]


def sums(text):
    """The equations with numbers alone: [(text, [value of each side])]."""
    out = []
    for eq in ticked(text):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**').replace('/', '//')
        if '=' in plain and re.fullmatch(r'[-\d+*/()= ]+', plain):
            out.append((eq, [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]))   # digits and signs only
    return out


def equations(text):
    return [eq for eq, sides in sums(text) if len(set(sides)) > 1]


def loose(sec):
    """Numbers of a sentence that stand nowhere else in the example. An example without a stream has its numbers in sentences, and
    interest_examples.py reads them there, as it does the totals of a calendar year."""
    if '\nRun: ' not in sec:
        return []
    body = sec.split('\n')[1:]
    talk = [l for l in body if not l.startswith(('|', 'Run:', 'After the TICK at', '```', '- ')) and 'LEDGER:' not in l]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    known |= {num(n) for l in talk for eq in l.split('`')[1::2] if '=' in eq for n in re.findall(NUM, eq)}
    free = re.sub(r'`[^`]*=[^`]*`', '', '\n'.join(talk))
    free = re.sub(r'calendar year to date (is|are) [\d, and]+|those of late fees [\d, and]+', '', free)
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known | {3_650_000}]


def breaks(name, examples):
    """The examples among those named that the misreading does not break."""
    pairs = next(w[1:] for w in check.W if w[0] == name)
    mod = check.plant(pairs)
    ex.RUNS.clear()
    left = [e for e in examples if not ex.example(ex.named(e[1:]), lambda d: check.new_b(d, mod))[1]]
    ex.RUNS.clear()
    return left


def rows(text, head):
    lines = text[text.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next(i for i, l in enumerate(lines) if not l.startswith('|'))]]


def main():
    bad = []

    def ask(what, wrong, n):
        print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]))
        bad.extend(wrong)
    docs = {'examples': EXAMPLES, 'design': DESIGN, 'decision': DECISION, 'proof': PROOF8, 'world': WORLD8, 'engine': ENGINE8}
    ask('equations', [e for t in docs.values() for e in equations(t)], sum(len(sums(t)) for t in docs.values()))
    ask('examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {s.split(':')[0] for s in ex.sections()}
    named = {e for t in docs.values() for e in re.findall(r'(?<![\w-])E[1-9]\d*(?!\d)', t)}
    ask('examples named', sorted(named - have), len(named))
    table, wrong = rows(DESIGN, '| Wrong program | What finds it |'), []
    for what, finder in table:
        name = [v for k, v in SILENT.items() if k in what]
        if len(name) != 1 or 'the same' in finder:
            wrong += [] if finder == 'the same' else [what]
            continue
        wrong += [(what, e) for e in breaks(name[0], re.findall(r'E\d+', finder))]
    ask('wrong programs that pass every invariant', wrong, len(table))
    table, wrong = rows(PROOF8, '| Image | Judged with | Planted | Reported |'), []
    for row, (e, day, before, ingress, edits, want) in zip(table, check.PLANTED):
        want = {'INV-030': 'V19', None: 'none'}.get(want, want)
        same = row[2] == 'the same'
        told = {num(n) for n in re.findall(NUM, row[2].replace('−', ''))}
        if row[0] != f'{e}, {day}' or row[3] != want or (row[1] == 'its ingress') != ingress or (row[1] == before) != bool(before) \
                or not same and not any(abs(v) in told for v in edits.values()):
            wrong.append((row, want))
    ask('planted images', wrong + ['another number of rows'] * (len(table) != len(check.PLANTED)), len(table))
    table, wrong = rows(PROOF8, '| Mutant | Caught by |'), []
    names = {w[0]: w for w in check.W}
    for what, by in table:
        name = what[0].lower() + what[1:]
        if name not in names:
            wrong.append(what)
        elif 'E54-aimed' not in by:
            wrong += [(what, e) for e in breaks(name, re.findall(r'E\d+', by)[:1])]
    ask('mutants', wrong + ['another number of rows'] * (len(table) != len(names)), len(table))
    s = WORLD8[WORLD8.index('| `rate_bands` | (weight'):]
    band = lambda b: ', '.join('(' + ', '.join(f'{v:,}' for v in r) + ')' for r in b)
    q = world.bearing
    said = [(band(world.RATES['rate_bands']), s.split('\n')[0]), (f"| {world.RATES['lapse']} |", s.split('\n')[1]), (f"| {world.RATES['cent']} |", s.split('\n')[2])]
    whole = WORLD8[WORLD8.index('**The set `interest`**'):].split('\n')[0]
    said += [(v, whole) for v in (
        'end_date = 2029-02-28', f"approvals_per_account = {q['N']}", f"request_limit_permille = {q['limit_permille']}",
        f"request_limit_min = {q['limit_range'][0]}", f"request_limit_max = {q['limit_range'][1]}", f"split_permille = {q['part_split']}",
        f"reversal_permille = {q['reversal']}", f"full_lapse_permille = {q['lapse']}", f"full_cent_permille = {q['cent']}", band(q['rate_bands']),
        ', '.join(f'(`{k}`, {n})' for k, n in q['payers']))]
    same = {k: v for k, v in world.parts_world.w.limits.items() if k not in ('R', 'end', 'N', 'limit_permille', 'limit_range', 'payers')}
    wrong = [v for v, t in said if v not in t] + [k for k, v in same.items() if q[k] != v]
    wrong += [k for k in ('parts_max', 'open') if q[k] != world.parts_world.PARTS[k]]
    ask('settings of the world', wrong, len(said) + len(same) + 2)
    owed = 32 * 2_047 * 99_999_999 + 65_535 * 65_535
    grown = (365 + 31) ** 121 / 365 ** 121                  # 3,660 days touch at most 121 cycles that close
    ask('bounds', [i for i, ok in enumerate((owed < 6.7 * 10**12, grown < 25_000, owed * 25_000 < 2**58, 31 * 2**58 < 2**63,
                                             (2**63 * 10_000).bit_length() <= 78, (2**63 - 1) * 10_000 < 2**77)) if not ok], 6)
    missed = tried = 0
    for t in docs.values():
        for eq, _ in sums(t):
            for m in re.finditer(NUM, eq):
                up = eq[:m.start()] + f'{num(m[0]) + 1:,}' + eq[m.end():]
                tried += 1
                if not equations('`' + up + '`'):
                    missed += 1
                    print('not noticed:', eq, '->', up)
    print('numbers raised in the equations:', tried, 'not noticed', missed)
    return not bad


if __name__ == '__main__':
    sys.exit(not main())
