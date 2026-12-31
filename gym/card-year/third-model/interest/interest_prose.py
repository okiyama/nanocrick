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
                              8 the values that the requirement lines and sentences of `stated` repeat from the code or from an example;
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


def stated():
    """[(what, text, words that it has to hold)]: the words are made from the two divisions, the settings and the stream of E54."""
    lines = {m[1]: m[0] for f in (('rules', 'interest-specs.md'), ('proof', 'proof-specs.md'), ('world', 'world-specs.md'), ('engine', 'engine-specs.md'))
             for m in re.finditer(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\*.*$', read(*f), re.M)}
    n, out = lambda v: f'{v:,}'.replace('-', '−'), []

    def table(line, args, value):                           # "= (..), (..) or (..), ... shall ... 0, 1, 2 or 3 respectively"
        left, right = lines[line].split(' the card year shall ')
        cases = [tuple(int(x.replace(',', '').replace('−', '-')) for x in t.split(', ')) for t in re.findall(r'\(([−\d][−\d, ]*)\)', left[left.index(') = (') + 3:])]
        assert len(cases) == args[0] and all(len(c) == args[1] for c in cases), (line, cases)
        said = [n(value(*c)) for c in cases]
        out.append((line, right, ' ' + ', '.join(said[:-1]) + ' or ' + said[-1] + ' respectively'))
    table('RULES-INTEREST-043', (10, 2), check.interest_a.interest)
    table('RULES-INTEREST-055', (11, 3), check.interest_a.minimum8)
    for q, rate in ((999, 3_650), (1_000, 3_650), (364, 10_000), (365, 10_000), (3_649_999, 1), (3_650_000, 1)):
        out.append(('RULES-INTEREST-043', lines['RULES-INTEREST-043'], f'({n(q)}, {n(rate)})'))      # the pairs on both sides of a cent
    for b, i in ((163_200, 868), (163_200, 869)):
        out.append(('RULES-INTEREST-055', lines['RULES-INTEREST-055'], f'({n(b)}, 0, {i})'))
    far = 46 * 10**17
    out.append(('ENGINE-TICK-075', lines['ENGINE-TICK-075'], f'of {n(far)} and an `AUTH.rate` of 10,000, `Settlement` shall add {n(check.interest_a.interest(far, 10_000))} to'))
    out.append(('RULES-INTEREST-032', lines['RULES-INTEREST-032'], '`(z.new_balance − LEDGER.cycle_payments) × (z.due_day + 1 − z.cut_day)`'))
    streams = sum('\nRun: ' in s for s in ex.sections())
    out += [('streams', PROOF8, f'**{streams} interest streams**'), ('streams', lines['PROOF-1564'], f'other than {streams} interest streams'),
            ('streams', read('proof', 'proof-specs.md'), f'one of the {streams} streams of §18.3')]
    cost = n(check.interest_a.interest(200_000 * 30, 2_400))
    out += [('a balance of 200,000 at 24%', DESIGN, f'would cost {cost} in a cycle of 30 days'), ('a balance of 200,000 at 24%', DECISION, f'costs {cost} cents in 30 days'),
            ('growth', DESIGN, 'by less than 25,000 over the 3,660 days'), ('E25', DESIGN, 'a statement of 33,450 has a minimum of `334 + 2,500 + 950 = 3,784`'),
            ('bytes', DECISION, 'LEDGER bytes 40 to 47 and 57, STATEMENT bytes 56 to 63'), ('denominator', ENGINE8, 'RATE_DENOMINATOR: i64 = 3_650_000;')]
    b, i, told = 200_000, 0, []                             # at 24%, the minimum paid on the 20th; a cycle runs from the 2nd to the 1st
    for days, before in ((31, 0), (29, 18), (31, 18)):      # `before`: days before the payment that count; grace ends in the first cycle, which charges the unpaid part alone
        least = check.interest_a.minimum8(b, 0, i)
        i = check.interest_a.interest(b * before + (b - least) * (days - before), 2_400)
        b += i - least
        told.append(n(b))
    out.append(('minimum payments', DECISION, f'go to {told[0]}, then {told[1]} and {told[2]} |'))
    r = ex.Run(check.new_a, *ex.records(re.search(r'^Run: (.*)$', ex.named(54), re.M)[1]), [T(d) for d in (24, 25, 28)])
    at = [n(r.get(3, 'interest_sum', T(d))) for d in (24, 25, 28)]
    z = r.statement(0, 1)
    q, i, new, flags = r.get(z, 'interest_sum'), r.texts[0][1][2], r.get(z, 'new_balance'), r.get(z, 'flags')
    out += [('E54', PROOF8, f'the sum goes from {at[0]} to {at[1]} once'), ('E54', PROOF8, f'go on from {at[2]} and'), ('E54', PROOF8, f'charge {n(i)} once'),
            ('E54', PROOF8, f'sum of daily balances {q}, interest {i}, interest this year {i}, interest accrues until paid PAST_DUE'),
            ('PROOF-1578', lines['PROOF-1578'], f'`interest_sum` {n(q)}, `new_balance` {n(new)} and `flags` {flags}')]
    out += [('kind 80', t, '10,001, 32,768' + w) for t, w in ((WORLD8, ', 65,535'), (lines['WORLD-734'], ' and 65,535'))]
    out += [('concerns', lines['WORLD-700'], '`RATE`, number 19,'), ('concerns', lines['WORLD-702'], '`LAPSE`, number 20,')]
    return out


T = lambda d: ex.m_start() + (d - 1) * ex.DAY_NS            # the TICK at 00:00 of the d-th of January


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
    said = stated()
    ask('values repeated in lines and sentences', [(what, words) for what, t, words in said if words not in t], len(said))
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
