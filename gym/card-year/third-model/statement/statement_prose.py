"""Checks the facts that the sentences of this version state, beside the tables that statement_check.py checks. Standard library only.

python3 -B statement_prose.py  1 every equation between backticks holds, with a division truncated;
                              2 every number of four digits or more in the sentences of an example stands in its tables, in its line
                                "Run" or in an equation of it;
                              3 every example that a document of the version names exists, and what the documents say of an example
                                (the lists CLAIMS and the page of J1) is what model A gives;
                              4 the table of wrong programs in statement-design.md section 11 is the list of planted misreadings on
                                which the invariants are silent, each with an example that it breaks;
                              5 the table of planted images in proof-design.md section 19.4 is the one statement_check.py tries, and
                                the table of mutants in section 19.7 names every planted misreading, each with an example it breaks;
                              6 the settings in world-design.md section 17.1 are those of statement_world.py;
                              then raises every number of 1 and of CLAIMS by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import statement_a as A
import statement_check as check
import statement_examples as ex
import statement_world as world

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN, DECISION = read('rules', 'statement-examples.md'), read('rules', 'statement-design.md'), read('decisions', 'statement-completeness.md')
PROOF, WORLD, ENGINE = (read(d, d + '-design.md') for d in ('proof', 'world', 'engine'))
PROOF = PROOF[PROOF.index('\n## 19. '):PROOF.index('\n## References')]
WORLD, ENGINE = WORLD[WORLD.index('\n## 17. '):], ENGINE[ENGINE.index('\n## 13. '):]


def named(name):
    return next(s for s in ex.sections() if s.startswith(name + ':'))


def sums(text):
    """The equations with numbers alone: [(text, [value of each side])]."""
    out = []
    for eq in [t for l in text.split('\n') for t in l.split('`')[1::2]]:
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('/', '//')
        if '=' in plain and re.fullmatch(r'[-\d+*/()= ]+', plain):
            out.append((eq, [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]))   # digits and signs only
    return out


def equations(text):
    return [eq for eq, sides in sums(text) if len(set(sides)) > 1]


def loose(sec):
    """Numbers of a sentence that stand nowhere else in the example. The examples without a line "Run" are read by statement_examples.py."""
    if '\nRun: ' not in sec:
        return []
    body = sec.split('\n')[1:]
    talk = [l for l in body if l and not l.startswith(('|', 'Run:', 'After the TICK at', 'On the page', 'At the end')) and 'totals of the year' not in l]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    known |= {num(n) for l in talk for eq in l.split('`')[1::2] for n in re.findall(NUM, eq)}
    free = re.sub(r'`[^`]*`', '', '\n'.join(talk))
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known | {4_100}]                # the repeat amount


def told(name):
    """Of an example: its model at the end."""
    par, recs, _ = ex.records(re.search(r'^Run: (.*)$', named(name), re.M)[1])
    m = A.Model(**par)
    for r in recs:
        m.push(r)
    return m


def value(m, what):
    kind, j, field = what
    if kind == 'due':                                       # what the cardholder ends with, beside another run
        return m.ledger(0).posted_balance - told(j).ledger(0).posted_balance
    if kind == 'lost':                                      # the same, with what was paid beyond it
        return value(m, ('due', j, 0)) + sum(m.statement(0, c).payments - told(j).statement(0, c).payments for c in range(4))
    if kind == 'back':
        return m.page(0, j).waived + m.page(0, j).fees_back + m.page(0, j).interest_back
    s = m.page(0, j) if kind == 'P' else m.statement(0, j) if kind == 'S' else None
    if kind == 'interest':
        return A.interest(m.statement(0, j).interest_sum, m.auth(0).rate)
    if kind == 'judge':
        return getattr(m.judge(0), field)[j]
    return getattr(s, field)


CLAIMS = [                                                  # a piece of a document, the example, and what each number in it is
    (DESIGN, 'J1: payment two days late, corrected on 5 March with its interest | 4,942 | 733', 'J1', [('back', 1, 0), ('due', 'J2', 0)]),
    (DESIGN, 'J3: the same, the fee alone | 2,500 | 3,205', 'J3', [('back', 1, 0), ('lost', 'J2', 0)]),
    (DESIGN, 'J4: the same, corrected a cycle later with all interest | 5,736', 'J4', [('back', 1, 0)]),
    (DESIGN, 'J5: corrected after a second fee | 9,042 | 1,078', 'J5', [('back', 1, 0), ('interest', 3, 0)]),
    (DESIGN, 'where 968 would', 'J6', [('interest', 3, 0)]),
    (DESIGN, 'right: 110 |', 'J5', [('due', 'J6', 0)]),
    (DESIGN, 'J39: corrected after the next due day | 8,174 | 888', 'J39', [('back', 1, 0), ('due', 'J38', 0)]),
    (DESIGN, 'whose minimum of 5,491 holds a fee, that gives 30 months', 'J1', [('S', 2, 'minimum_due'), ('P', 2, 'months')]),
    (DESIGN, '| S2 | 6,990 | 3,960 | 3,960 | met | 0 |', 'J17', [('S', 2, 'minimum_due'), ('judge', 2, 'required'), ('P', 2, 'counted'), ('judge', 3, 'kept')]),
    (DESIGN, '| S3 | 8,091 | 3,920 | 3,921 | met | 0 |', 'J17', [('S', 3, 'minimum_due'), ('judge', 3, 'required'), ('P', 3, 'counted'), ('judge', 4, 'kept')]),
    (DESIGN, '| S4 | 8,093 | 3,881 | 3,800 | missed | 3,000', 'J17', [('S', 4, 'minimum_due'), ('judge', 4, 'required'), ('P', 4, 'counted'), ('judge', 5, 'kept')]),
    (DECISION, '| N2 | 3,990 | 4,100 | required 3,960: met, no fee | 7,100 |', 'J12', [('P', 2, 'counted'), ('S', 3, 'late_fee'), ('judge', 2, 'required'), ('P', 1, 'fees_back')]),
    (DECISION, '| N3 | 3,959 | 4,100 | missed by one cent: 3,000, a first fee | 4,100 |', 'J13', [('P', 2, 'counted'), ('S', 3, 'late_fee'), ('judge', 3, 'kept'), ('P', 1, 'fees_back')]),
    (DECISION, '| 733, interest of the running cycle', 'J1', [('due', 'J2', 0)]),
    (DECISION, '| 1,078, of which 110', 'J5', [('interest', 3, 0), ('due', 'J6', 0)]),
    (DECISION, '| 888: the next cycle began charged', 'J39', [('due', 'J38', 0)]),
    (DECISION, 'leave 3,205 cents', 'J3', [('lost', 'J2', 0)]),
    (PROOF, 'S1 and S2, 0 and 3,960', 'J18', [('P', 1, 'counted'), ('P', 2, 'counted')]),
    (PROOF, 'give back 12,300 once', 'J18', [('P', 1, 'fees_back')])]


def claimed(piece, name, want, up=None):
    """Whether the numbers of the piece, without those that name a statement or an example, are the values."""
    got = [num(n) for n in re.findall(rf'(?<![\w])(?:{NUM})', re.sub(r'\b(on \d+ March|J\d+:|S\d\b|N\d\b)', '', piece))]
    if up is not None:
        got[up] += 1
    return got == want


def page_of_f1():
    """What the drawn pages of S2 and S3 of J1 say, against the figures of model A."""
    m, wrong = told('J1'), []
    drawn = DESIGN[DESIGN.index('STATEMENT OF ACCOUNT 1, CYCLE 2'):DESIGN.index('- **Prescribed words**')]
    cents = lambda t: num(t.replace('$', '').replace('.', '').replace('-', '')) * (-1 if '-' in t else 1)
    usd = r'(-?\$[\d,]+\.\d\d)'
    z, q, was = m.statement(0, 2), m.page(0, 2), m.statement(0, 1)
    time = A.figures(m, 0, 2)[0]
    i = A.interest(z.interest_sum, m.auth(0).rate)
    for text, want in ((rf'Minimum payment due\s+{usd}', z.minimum_due), (rf'New balance\s+{usd}', z.new_balance), (rf'Previous balance\s+{usd}', was.new_balance),
                       (rf'about [^,]*, {usd} in total', q.months_cost), (rf'merchant \d+  category \d+\s+{usd}', z.purchases),
                       (rf'Payments received in this period\s+{usd}', -z.payments), (rf'2028-02-25  late fee\s+{usd}', z.late_fee),
                       (rf'Interest Charge on purchases\s+{usd}', i), (rf'Total interest for this period\s+{usd}', i), (rf'Total fees for this period\s+{usd}', z.late_fee),
                       (rf'Balance Subject to Interest Rate\s+{usd}', z.interest_sum), (rf'2028 TO DATE   Total fees {usd}', z.late_fee), (rf'up to {usd}', 4_100)):
        got = re.search(text, drawn)
        if not got or cents(got[1]) != want:
            wrong.append((text, got and got[1], want))
    if f'about {time.replace("about ", "")}' not in drawn:
        wrong.append(('time', time))
    second, z, q = drawn[drawn.index('On the page of S3'):], m.statement(0, 3), m.page(0, 1)
    got = [cents(v) for v in re.findall(usd, second)]
    return wrong + ([] if got == [-z.payments, -q.fees_back, -q.interest_back] else [('S3', got)])


def breaks(name, examples):
    """The examples among those named that the misreading does not break."""
    mod = check.plant(next(w[1:] for w in check.W if w[0] == name))
    ex.RUNS.clear()
    left = []
    for e in examples:
        try:
            left += [] if ex.example(named(e), lambda d: check.new_b(d, mod))[1] else [e]
        except mod.Refused:
            pass
    ex.RUNS.clear()
    return left


def rows(text, head):
    lines = text[text.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next(i for i, l in enumerate(lines) if not l.startswith('|'))]]


def planted_row(e, day, before, ingress, edits, want):
    f = lambda v: f'{v:,}'.replace('-', '−')
    kind = {'P': 'P', 'S': 'S', 'L': 'LEDGER', 'A': 'AUTH'}
    cells = ', '.join(f"{kind[k[0]]}{k[1] if len(k) == 3 else ''} `{k[-1]}` {f(v)}" for k, v in edits.items())
    want = {'INV-002': 'V2', 'INV-030': 'V19', 'INV-031': 'V20', None: 'none', 'VM7+': 'none; with its ingress VM7'}.get(want, want)
    return [f'{e}, {day}', before or ('its ingress' if ingress else '—'), cells, want]


def main():
    bad = []

    def ask(what, wrong, n):
        print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]))
        bad.extend(wrong)
    docs = {'examples': EXAMPLES, 'design': DESIGN, 'decision': DECISION, 'proof': PROOF, 'world': WORLD, 'engine': ENGINE}
    ask('equations', [e for t in docs.values() for e in equations(t)], sum(len(sums(t)) for t in docs.values()))
    ask('examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {s.split(':')[0] for s in ex.sections()}
    quoted = {e for t in docs.values() for e in re.findall(r'(?<![\w-])J[1-9]\d*(?!\d)', t)}
    ask('examples named', sorted(quoted - have), len(quoted))
    values = [[value(told(name), w) for w in what] for _, _, name, what in CLAIMS]
    ask('sentences on an example', [p for (t, p, n, _), v in zip(CLAIMS, values) if p not in t or not claimed(p, n, v)], len(CLAIMS))
    ask('the drawn pages of J1', page_of_f1(), 2)
    names = {w[0]: w for w in check.W}
    table = rows(DESIGN, '| Wrong program | Shown by |')
    ask('wrong programs that pass every invariant', [(w, e) for w, by in table for e in
                                                     (breaks(w[0].lower() + w[1:], re.findall(r'J\d+', by)) if w[0].lower() + w[1:] in names else ['unknown'])], len(table))
    table, want = rows(PROOF, '| Image | Judged with | Planted | Reported |'), [planted_row(*p) for p in check.PLANTED]
    ask('planted images', [w for r, w in zip(table, want) if r != w] + ['another number of rows'] * (len(table) != len(want)), len(table))
    table = rows(PROOF, '| Mutant | Caught by |')
    ask('mutants', [(w, e) for w, by in table for e in (breaks(w[0].lower() + w[1:], re.findall(r'J\d+', by)[:1]) if w[0].lower() + w[1:] in names else ['unknown'])
                    if 'beside the table' not in w] + ['another number of rows'] * (len(table) != len(names)), len(table))
    s, q = WORLD, world.statement
    keys = dict(waived_permille='waive', held_up_permille='held_up', aware_permille='aware', aware_cent_permille='aware_cent')
    whole = s[s.index('**The set `statement`**'):].split('\n')[0]
    wrong = [k for k, v in keys.items() if f'`{k}` | {world.SHARES[v]} |' not in s or f'{k} = {q[v]}' not in whole]
    wrong += [k for k in world.iw.bearing if k != 'R' and q[k] != world.iw.bearing[k]]
    kinds = rows(WORLD, '| No. | Kind | Targets | Edit |')
    wrong += ['kinds'] * ([r[1].strip('`') for r in kinds] != list(world.KINDS) or [int(r[0]) for r in kinds] != list(range(73, 73 + len(kinds))))
    ask('settings and kinds of the world', wrong, 2 * len(keys) + len(world.iw.bearing) + len(kinds))
    runs = sum('\nRun: ' in s for s in ex.sections())
    ask('streams', [] if f'**{runs} statement streams**' in PROOF else [runs], 1)
    missed = tried = 0
    for t in docs.values():
        for eq, _ in sums(t):
            for m in re.finditer(NUM, eq):
                tried += 1
                if not equations('`' + eq[:m.start()] + f'{num(m[0]) + 1:,}' + eq[m.end():] + '`'):
                    missed += 1
                    print('not noticed:', eq, m[0])
    for (_, p, n, _), v in zip(CLAIMS, values):
        for k in range(len(v)):
            tried += 1
            missed += claimed(p, n, v, k)
    print('numbers raised in the equations and the sentences:', tried, 'not noticed', missed)
    return not bad and not missed


if __name__ == '__main__':
    sys.exit(not main())
