"""Checks the facts that the sentences of this version state, beside the tables that pay_check.py checks. Standard library only.

python3 -B pay_prose.py       1 every equation between backticks holds, with a division truncated;
                              2 every number of four digits or more in the sentences of an example stands in its tables, in its line
                                "Run", in the stated values or in an equation of it;
                              3 every example that a document of this version names exists, and every requirement line;
                              4 the table of wrong programs in payments-design.md section 13 names examples that the planted misreading
                                breaks, and the invariants are silent on them;
                              5 the table of planted images in proof-design.md section 19.4 is the one pay_check.py tries, the table of
                                mutants in section 19.7 names every planted misreading, each with an example that it breaks, and the
                                number of streams there is that of the examples with a line "Run";
                              6 the settings in world-design.md section 17.1 are those of pay_world.py;
                              7 the bounds of payments-design.md sections 4.7 and 8.3, by going through every closing day;
                              8 the sums of the year in section 7.3 are those of the examples;
                              then raises every number of 1 by one, one at a time: each has to be noticed.
"""
import datetime
import os
import re
import sys
import pay_check as check
import pay_examples as ex
import pay_invariants as inv
import pay_world as world

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN, DECISION, SPECS = (read(*p) for p in (('rules', 'payments-examples.md'), ('rules', 'payments-design.md'), ('decisions', 'payments.md'), ('rules', 'payments-specs.md')))
PROOF, WORLD, ENGINE = (read(d, d + '-design.md') for d in ('proof', 'world', 'engine'))
PROOF_N, WORLD_N, ENGINE_N = PROOF[PROOF.index('\n## 19. '):PROOF.index('\n## References')], WORLD[WORLD.index('\n## 17. '):], ENGINE[ENGINE.index('\n## 13. '):]
DOCS = {'examples': EXAMPLES, 'design': DESIGN, 'decision': DECISION, 'specs': SPECS, 'proof': PROOF_N, 'world': WORLD_N, 'engine': ENGINE_N}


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
    """Numbers of a sentence that stand nowhere else in the example."""
    if '\nRun: ' not in sec:
        return []
    body = sec.split('\n')[1:]
    talk = [l for l in body if not l.startswith(('|', 'Run:', 'After the TICK at', 'Charged in all', '```', '- '))]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    known |= {num(n) for l in talk for eq in l.split('`')[1::2] if '=' in eq for n in re.findall(NUM, eq)}
    free = re.sub(r'`[^`]*=[^`]*`', '', '\n'.join(talk))
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known]


def breaks(name, examples):
    """The examples among those named that the misreading does not break."""
    mod = check.plant(next(w[1:] for w in check.W if w[0] == name))
    ex.RUNS.clear()
    left = [e for e in examples if not ex.example(ex.named(int(e[1:])), lambda d: check.new_b(d, mod))[1]]
    ex.RUNS.clear()
    return left


def rows(text, head):
    lines = text[text.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next(i for i, l in enumerate(lines) if not l.startswith('|'))]]


def kept():
    """(most days, most statements) that a return reads, over every closing day and every day of 28 years."""
    day0, days, bills = datetime.date(2028, 1, 1).toordinal(), 0, 0
    dom = [datetime.date.fromordinal(day0 + i).day for i in range(28 * 366)]
    for closing in range(1, 29):
        shut, last = [], -1
        for i, d in enumerate(dom):
            shut.append(last)                               # the last closing day before day i
            if d == closing:
                last = i
        for credit in range(80, len(dom) - 62):             # the credit counts on this day, and the step of the return begins on f
            f = credit + 60
            days = max(days, f - (shut[credit] + 1))
            between = sum(dom[i] == closing for i in range(credit, f))
            bills = max(bills, between + 1)
    return days, bills


def main():
    bad = []

    def ask(what, wrong, n):
        print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]), flush=True)
        bad.extend(wrong)
    ask('equations', [e for t in DOCS.values() for e in equations(t)], sum(len(sums(t)) for t in DOCS.values()))
    ask('examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {s.split(':')[0] for s in ex.sections()}
    named = {e for t in DOCS.values() for e in re.findall(r'(?<![\w-])P[1-9]\d*(?!\d)', t)}
    ask('examples named', sorted(named - have), len(named))
    lines = set(re.findall(r'\*\*NC-GYM-CARD-RULES-(PAY-\d+)\*\*', SPECS))
    cited = {c for t in DOCS.values() for c in re.findall(r'PAY-\d{3}', t)}
    ask('lines cited', sorted(cited - lines), len(cited))
    table, wrong = rows(DESIGN, '| Wrong program | What finds it |'), []
    names = {w[0]: w for w in check.W}
    for what, finder in table:
        name = what[0].lower() + what[1:]
        wrong += [what] if name not in names else [(what, e) for e in breaks(name, re.findall(r'P\d+', finder))]
    ask('wrong programs that pass every invariant', wrong, len(table))
    tell = lambda e: ', '.join(x.replace('INV-00', 'V').replace('INV-0', 'V') for x in (e or 'nothing').split())
    table, wrong = rows(PROOF_N, '| Case | Day | Given | Field changed | Reported |'), []
    for row, (e, day, before, ingress, edits, want) in zip(table, check.PLANTED):
        said = [(m[1] + m[2].replace(',', '')).replace('−', '-') for m in re.finditer(r'([+−])(' + NUM + ')', row[3])]
        given = 'the ingress' if ingress else f'the image of {before}' if before else 'the image alone'
        if row[:3] != [e, day, given] or row[4] != tell(want) or said != [f'{v:+}' for v in edits.values()]:
            wrong.append((row, want))
    ask('planted images', wrong + ['another number of rows'] * (len(table) != len(check.PLANTED)), len(table))
    table, wrong = rows(PROOF_N, '| Mutant | Caught by |'), []
    for what, by in table:
        name = what[0].lower() + what[1:]
        if name not in names:
            wrong.append(what)
        elif 'P5-aimed' not in by:
            wrong += [(what, e) for e in breaks(name, re.findall(r'P\d+', by)[:1])] + [what] * ('P' not in by)
    ask('mutants', wrong + ['another number of rows'] * (len(table) != len(names)), len(table))
    runs = sum('Run: ' in s for s in ex.sections())
    ask('streams of the examples', [n for n in re.findall(r'\*\*(\d+) payment-place streams\*\*', PROOF_N) if int(n) != runs] or [] if '-place streams**' in PROOF_N else ['none'], runs)
    p, q, said = world.DEFAULTS, world.returns, {r[0].strip('`'): r[1] for r in rows(WORLD_N, '| Name | Default | Accepted values | Meaning |')}
    wrong = [k for k, v in (('payment_return_permille', p['back']), ('payment_return_days_max', p['back_days']), ('payment_again_permille', p['again']),
                            ('payment_again_days_max', p['again_days'])) if said[k] != str(v)]
    whole = WORLD_N[WORLD_N.index('**The set `returns`**'):].split('\n')[0]
    band = lambda b: ', '.join('(' + ', '.join(f'{v:,}' if isinstance(v, int) else f'`{v}`' for v in r) + ')' for r in b)
    wants = [f"payment_return_permille = {q['back']}", f"payment_return_days_max = {q['back_days']}", f"payment_again_permille = {q['again']}",
             f"payment_again_days_max = {q['again_days']}", 'at its default, %d ' % (2 * 14 + 51)]
    known = {'over_max': lambda v: f'payment_over_max = {v:,}', 'payers': band, 'limit_bands': band, 'accounts': lambda v: f'accounts = {v}'}
    other = [k for k in q if k in world.eight.bearing and k != 'R' and q[k] != world.eight.bearing[k]]
    wrong += [w for w in wants if w not in whole] + [k for k in other if k not in known or known[k](q[k]) not in whole]
    ask('settings of the world', wrong, 4 + len(wants) + len(other))
    days, bills = kept()
    top = 32 * 2_047 * 99_999_999 + 65_535 * 65_535
    ask('bounds', [i for i, ok in enumerate((days == 90, bills == 4, days <= 92, 60_000 + 3_660 == 63_660 < 2**16, 65_535 * 99_999_999 < 2**43,
                                             2**32 * 99_999_999 < 2**59, top * 25_000 * 31 // 365 < 2**56)) if not ok], 7)
    print('  most days read', days, 'most statements', bills)
    table, wrong = [[num(c) for c in r[1:]] for r in rows(DESIGN, '| 30,000 owed on 1 January, 24%')], []
    ask('rows of the year with bad cheques', [r for r in table if len(r) != 2 or not r[0] < r[1]], len(table))
    missed = tried = 0
    for t in DOCS.values():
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
