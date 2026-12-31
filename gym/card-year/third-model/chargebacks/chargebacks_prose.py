"""Checks the facts that the sentences of version 23 state, beside the tables that chargebacks_check.py checks. Standard library only.

python3 -B chargebacks_prose.py  1 every equation between backticks holds, with a division truncated;
                              2 every number of four digits or more in the sentences of an example stands in its tables, in its line
                                "Run", in the stated values or in an equation of it;
                              3 every example that a document of version 23 names exists;
                              4 the table of what can be contested (design section 5) and the table of due days (section 9.2);
                              5 the table of orderings (section 8), the examples with a refund and those in the positions of the banks,
                                each worked out here again from the rules of one purchase;
                              6 the table of planted images in proof-design.md section 20.4 is the one chargebacks_check.py tries;
                              7 the settings in world-design.md section 18.1 are those of chargebacks_world.py, and the counts;
                              then changes the facts of 1, 4, 5, 6 and 7 one at a time: each change has to be noticed.
python3 -B chargebacks_prose.py mutants
                              the table of mutants in section 20.7 names every planted misreading, with an example that it breaks, and the
                              table of chargebacks-design.md section 12.1 names misreadings that the example beside them shows."""
import os
import re
import sys
sys.dont_write_bytecode = True
import chargebacks_check as check
import chargebacks_examples as ex
import chargebacks_world as world
import disputes_prose as eleven
from chargebacks_money import CB, CLAIM, D, LOST, ORDERS, SILENCE, WON, Moves

LEAF, NUM, read, num, rows = (getattr(eleven, k) for k in ('LEAF', 'NUM', 'read', 'num', 'rows'))
DOCS = {'examples': read('rules', 'chargebacks-examples.md'), 'design': read('rules', 'chargebacks-design.md'),
        'decision': read('decisions', 'chargebacks.md'), 'refunds': read('rules', 'chargebacks-refunds-examples.md'),
        'acquirers': read('rules', 'chargebacks-acquirers-examples.md')}
for d, n in (('proof', 20), ('world', 18), ('engine', 14)):
    s = read(d, d + '-design.md')
    DOCS[d] = s[s.index(f'\n## {n}. '):]
val = lambda s: num(s.replace('−', '-').strip()) if re.fullmatch(r'−?[\d,]+', s.strip()) else None


def sums(text):
    """The equations with numbers alone, min and max among them: [(text, [value of each side])]."""
    out = []
    for eq in (t for l in text.split('\n') for t in l.split('`')[1::2]):
        plain = re.sub(r',(?=\d{3}(?!\d))', '', eq).replace('−', '-').replace('×', '*').replace('^', '**').replace('/', '//')
        if '=' in plain and re.fullmatch(r'(?:[-\d+*/()=, ]|min|max)+', plain):    # digits, signs, min and max only
            sides = [re.sub(r'\b0+(?=\d)', '', s) for s in plain.split('=')]
            if all(s.strip() for s in sides):
                out.append((eq, [eval(s, {'__builtins__': {}, 'min': min, 'max': max}) for s in sides]))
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
    return [n for n in re.findall(NUM, re.sub(r'`[^`]*=[^`]*`', '', '\n'.join(talk))) if ',' in n and num(n) not in known]


# -- 4: what can be contested, and the due days -------------------------------------------------------------------------------
def contested(table):
    """Case, approved, posted, account, contestable, example -> rows that the rule of section 5 does not give."""
    bad = []
    for r in table:
        case, stood, posted, account, told = r[0], val(r[1]), val(r[2]), r[3], val(r[4])
        room = re.search(r'([\d,]+) free', account)
        excess = 0 if 100 * posted <= 130 * stood else posted - stood
        late = {'late': posted, '2,000 in time, 18,000 late': 18_000, 'late and too much': posted}.get(case, 0)
        covered = 'past due' not in account or room and late <= num(room[1])
        after = 10_000 if case.startswith('final part 0') else 0
        want = posted if stood == 0 else max(excess, after, 0 if covered else late)
        if want != told:
            bad.append((r, want))
    return bad


def due_days(table):
    """Statement, paid, contested, without the rule, with it. One percent or 2,500 is the minimum, and grace asks for all."""
    def told(balance, paid, off):
        ask = balance - off
        least = min(ask, 2_500)
        fee = min(least, 3_000) if paid < least else 0
        return ([f'late fee {fee:,}'] if fee else []) + (['grace lost'] if paid < ask else [])
    bad = []
    for r in table:
        a = [val(re.match(r'[\d,]+', x)[0]) for x in r[:3]]
        for cell, off in ((r[3], 0), (r[4], a[2])):
            want, cell = told(a[0], a[1], off), cell.replace(', by one cent', '')
            fee = [x for x in cell.split(', ') if x.startswith('late fee')]
            grace = [x for x in cell.split(', ') if x.startswith('grace')]
            if fee != [x for x in want if x.startswith('late')] or grace and grace[0] != ('grace lost' if 'grace lost' in want else 'grace kept'):
                bad.append((r, want))
    return bad


# -- 5: one purchase and the banks ----------------------------------------------------------------------------------------
def orderings(table, beside=40):
    """The rows of section 8. Balance, asked, bank, issuer after the events of `Moves`; asked by the rules of the due test: less the
    refunds without their debits, less what the disputes take off, less what CHARGEBACK-078 leaves out beside them."""
    bad, name, said = [], '', {}
    for r in table:
        name = r[0].strip('*') or name
        said.setdefault(name, []).append(r)
    bad += [k for k in set(ORDERS) ^ set(said)]
    for name, told in said.items():
        line, m, denied = [], Moves(60), 0
        for e in ORDERS.get(name, []):
            claims, credit = sum(m.claims.values()), m.dispute_credit
            getattr(m, e[0])(*e[1:])
            if e[0] == 'verdict':                           # what was not credited is held back until the next cut all the same
                denied += claims - sum(m.claims.values()) - (m.dispute_credit - credit)
            contest = sum(c[0] for c in m.cbs.values() if not c[1])
            held = min(sum(m.claims.values()) + denied, m.left)
            silent = m.standing + m.debits - m.dispute_credit
            off = m.dispute_credit + held + silent + min(max(held, contest), m.left) - held
            line.append(tuple(map(str, (m.owes + beside, 60 + beside - m.refunds + m.debits - off, m.bank, m.bank - m.owes))))
        at = -1
        for r in told:                                      # a row may sum up several events: it is a later one with its values
            want = tuple(x.replace('−', '-') for x in r[2:6])
            at = next((i for i in range(at + 1, len(line)) if line[i] == want and (r is not told[-1] or i == len(line) - 1)), None)
            if at is None:
                bad.append((name, r, line))
                break
    return bad


def after(events, posted=60_000):
    m = Moves(posted)
    for e in events:
        getattr(m, e[0])(*e[1:])
    return m


K = 1_000
CLAIM_, WON_, D_, CB_, QUIET = ('claim', 1, 60 * K), ('verdict', 1, 60 * K), ('charge_back', 1, 60 * K, True), ('charge_back', 1, 60 * K), ('end', 1, 0)
BACK = lambda x: ('refund', x)
REFUNDS = {'BR1': [[CLAIM_], [WON_], [BACK(60 * K)], [D_]], 'BR2': [[CLAIM_, WON_], [D_], [BACK(60 * K)], [('end', 1, 60 * K)], None, [QUIET]],
           'BR3': [[CB_], [BACK(20 * K)], [QUIET]], 'BR5': [[CLAIM_], [BACK(60 * K)], [WON_]],
           'BR6': [[CB_], [CLAIM_], [BACK(20 * K)], [WON_], [QUIET]]}


def refund_tables(text):
    bad, sec = [], {s.split(':')[0]: s for s in re.split(r'^## (?=BR\d)', text, flags=re.M)[1:]}
    for name, plan in REFUNDS.items():
        done, got = [], []
        for step in plan:
            if step is None:                                # the other way: without the last event
                done.pop()
                continue
            done += step
            m = after(done)
            contest = sum(c[0] for c in m.cbs.values() if not c[1])
            off = min(max(contest, sum(m.claims.values())), m.left)
            got.append([m.owes + 40 * K, m.owes + 40 * K - off, m.bank, m.bank - m.owes])
        told = [[val(c) for c in r[1:5]] for r in rows(sec[name], '| Event |')]
        if told != got:
            bad.append((name, told, got))
    for r in rows(sec['BR4'], '| Refund |'):
        x = val(r[0]) or 0
        m = after([CB_, ('end', 1, 25 * K)] + ([BACK(x)] if x else []))
        if [val(c) or 0 for c in r[1:]] != [m.debits, m.owes + 40 * K, m.bank, m.bank - m.owes]:
            bad.append(('BR4', r, m.debits, m.owes, m.bank))
    for r in rows(sec['BR7'], '| Refund |'):
        m = after([('claim', 1, 30 * K), ('verdict', 1, 30 * K), BACK(val(r[0]))])
        if [val(c) for c in r[1:]] != [m.debits, m.refunds + m.standing]:
            bad.append(('BR7', r, m.debits))
    return bad


BANKS = {'BQ1': (3, 0, [('buy',), CLAIM_, D_, ('end', 1, 25 * K)]), 'BQ2': (4, 0, [('buy',), CB_, QUIET]),
         'BQ4': (3, 3, [('buy',), CB_, BACK(20 * K), QUIET]), 'BQ5': (3, 1, [('buy',), D_, BACK(60 * K), QUIET])}


def bank_tables(text):
    """Positions of issuer 1 and of the banks: what the figure of section 10 changes by is moved to the bank of the purchase, but a
    refund, which is booked to the bank of its own merchant."""
    bad, sec = [], {s.split(':')[0]: s for s in re.split(r'^## (?=BQ\d)', text, flags=re.M)[1:]}
    for name, (bank, other, plan) in BANKS.items():
        head = re.search(r'^\| Event \|.*$', sec[name], re.M)[0]
        cols = [c.strip() for c in head.strip('|').split('|')][1:]
        pos = {'Issuer 1': -100 * K, 'Bank 1': 40 * K, f'Bank {bank}': 60 * K}
        m = Moves(60 * K)
        if name in ('BQ1', 'BQ5'):                          # the purchase is disputed and upheld
            m.claim(1, 60 * K)
            m.verdict(1, 60 * K)
        table = rows(sec[name], '| Event |')
        if len(table) != len(plan):
            bad.append((name, 'rows'))
        for r, e in zip(table, plan):
            was = m.bank
            if e[0] == 'refund':
                getattr(m, e[0])(*e[1:])
                pos[f'Bank {other}'] = pos.get(f'Bank {other}', 0) - e[1]
                pos['Issuer 1'] += e[1]
                was -= e[1]
            elif e[0] not in ('buy', 'claim'):
                getattr(m, e[0])(*e[1:])
            pos[f'Bank {bank}'] = pos.get(f'Bank {bank}', 0) + m.bank - was
            pos['Issuer 1'] -= m.bank - was
            want = [sum(pos.values()) if c == 'Sum' else pos.get(c, 0) for c in cols]
            if [val(c) for c in r[1:]] != want:
                bad.append((name, r, want))
    nets = [[val(c) for c in r[2:]] for r in rows(sec['BQ3'], '| Behind the step of |')]
    if nets != [[-100 * K, 60 * K], [60 * K, -60 * K], [0, 0]]:
        bad.append(('BQ3', nets))
    return bad


# -- 6 and 7 --------------------------------------------------------------------------------------------------------------
SLOT = dict(x=41, l=3, a=1, d=25, p=9)
INV = {'INV-002': 'V2', 'INV-004': 'V4', 'INV-031': 'V20'}


def told_row(p):
    """One row of the table of planted images from an entry of chargebacks_check.PLANTED."""
    name, day, before, ingress, edits, want = p
    more = 2 if ex.records(ex.named(name[2:]))[0]['DAYS'] >= 61 else 0      # a third statement for each account
    by = {}
    for (slot, f), v in edits.items():
        n = SLOT[slot[0]] + (more if slot[0] in 'xdp' else 0)
        by.setdefault(n, []).append(f'`{re.sub(r"_(\\d)$", r"[\\1]", f)}` {v:,}')
    return [f'{name}, {day}', 'its ingress' if ingress else before or '—', '; '.join(f'slot {n} ' + ', '.join(x) for n, x in by.items()),
            ', '.join(INV.get(w, w) for w in want.split()) if want else 'none']


def planted_table():
    return '| Image | Judged with | Planted | Reported |\n|---|---|---|---|\n' + '\n'.join('| ' + ' | '.join(told_row(p)) + ' |' for p in check.PLANTED)


def images(table):
    want = [told_row(p) for p in check.PLANTED]
    return [(a, b) for a, b in zip(table, want) if a != b] + ([] if len(table) == len(want) else ['another number of rows'])


FLAG = dict(ground='irregular_permille', tip='tip_permille', charge='chargeback_permille', answer='answer_permille', partly='answer_part_permille',
            H='chargebacks_per_account', D='disputes_per_account', claimed='dispute_permille', SEND_DAYS='chargeback_send_days',
            ANSWER_DAYS='chargeback_answer_days', TIP_PERCENT='chargeback_tip_percent')


def settings(text):
    bad = []
    plain = {**world.CHARGEBACKS, **world.OWN}
    for k, v in plain.items():
        bad += [k] * (f'| `{FLAG[k]}` | {v} |' not in text) + [k + ' line'] * (f'\n{FLAG[k]} = {v}\n' not in text)
    whole = text[text.index('**The set `chargebacks`**'):].split('\n')[0]
    lo, hi = world.contested['limit_bands'][0][1:]
    here = {k: v for k, v in world.contested.items() if k in FLAG and v != {**world.dw.disputed, **plain}.get(k)}
    bad += [k for k, v in here.items() if f'`{FLAG[k]} = {v}`' not in whole]
    bad += [s for s in re.findall(r'`(\w+) = \d+`', whole) if s != 'rules_version' and s not in [FLAG[k] for k in here]]
    bad += ['limit_bands'] * (f'({world.contested["limit_bands"][0][0]}, {lo:,}, {hi:,})' not in whole)
    changed = {k for k in world.dw.disputed if world.contested[k] != world.dw.disputed[k]}
    return bad + sorted(changed - set(FLAG) - {'R', 'limit_bands'})


def breaks(name, example):
    make = check.planted_card(check.plant(next(w[1:] for w in check.W if w[0] == name)))
    ex.RUNS.clear()
    try:
        return bool(ex.example(ex.named(example[2:]), make)[1])
    except check.BROKEN:
        return True
    finally:
        ex.RUNS.clear()


def ask(bad, what, wrong, n):
    print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]))
    bad.extend(wrong)


def mutants():
    bad, names = [], [w[0] for w in check.W]
    low = lambda t: [(r[0][0].lower() + r[0][1:], r[1]) for r in t]
    of = low(rows(DOCS['proof'], '| Mutant | Caught by |'))
    ask(bad, 'misreadings without a row', [n for n in names if n not in dict(of)], len(names))
    ask(bad, 'mutants', [r for r in of if r[0] in names and not breaks(r[0], re.search(r'RB\d+', r[1])[0])], len(of))
    silent = low(rows(DOCS['design'], '| Wrong program | Shown by |'))
    ask(bad, 'wrong programs that pass every invariant', [r for r in silent if r[0] not in names or not breaks(r[0], re.search(r'RB\d+', r[1])[0])], len(silent))
    return not bad


def main():
    bad = []
    ask(bad, 'equations', [e for t in DOCS.values() for e in equations(t)], sum(len(sums(t)) for t in DOCS.values()))
    ask(bad, 'examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {x for t in DOCS.values() for x in re.findall(r'^## ((?:RB|BR|BQ)\d+):', t, re.M)}
    named = {e for t in DOCS.values() for e in re.findall(r'\b(?:RB|BR|BQ)\d+\b', t)}
    ask(bad, 'examples named', sorted(named - have), len(named))
    facts = {'contested': (contested, rows(DOCS['design'], '| Case | Approved |')), 'due days': (due_days, rows(DOCS['design'], '| Statement | Paid |')),
             'orderings': (orderings, rows(DOCS['design'], '| Ordering | Event |')),
             'planted images': (images, rows(DOCS['proof'], '| Image | Judged with |'))}
    for what, (f, t) in facts.items():
        ask(bad, what, f(t), len(t))
    ask(bad, 'examples with a refund', refund_tables(DOCS['refunds']), 7)
    ask(bad, 'examples in the positions of the banks', bank_tables(DOCS['acquirers']), 5)
    ask(bad, 'settings of the world', settings(DOCS['world']), 11)
    streams = sum('| Time | Record |' in s for s in ex.sections())
    ask(bad, 'counts', [k for k, ok in ((streams, f'**{streams} chargeback streams**' in DOCS['proof']),
                                        ('kinds', len(rows(DOCS['world'], '| No. | Kind | Targets |')) == 12)) if not ok], 2)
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
                if 'min' not in eq and 'max' not in eq:         # there a change may leave the value
                    try_one(equations('`' + up + '`'), eq + ' -> ' + up)
    up = lambda c, m: c[:m.start()] + f'{num(m[0]) + 1:,}' + c[m.end():]
    for what, cols in (('contested', (4,)), ('due days', (3, 4)), ('orderings', (2, 3, 4, 5)), ('planted images', (2,))):
        f, t = facts[what]
        for i, r in enumerate(t):
            for j in cols:
                for m in re.finditer(r'(?<![\w\[`])' + f'(?:{NUM})' + r'(?![\w\]])', r[j]):
                    try_one(f(t[:i] + [[*r[:j], up(r[j], m), *r[j + 1:]]] + t[i + 1:]), (what, r, j))
    for f, t in ((refund_tables, DOCS['refunds']), (bank_tables, DOCS['acquirers'])):
        for line in re.finditer(r'^\| .*\d.*$', t, re.M):
            if '|---' in line[0] or 'Issuer 1 |' in line[0]:
                continue
            i = line.start() + line[0].index('|', 2)
            for m in re.finditer(r'(?<=\| )(?:−?)(%s)(?= \|)' % NUM, t[i:line.end()]):
                a, b = i + m.start(1), i + m.end(1)
                try_one(f(t[:a] + f'{num(m[1]) + 1:,}' + t[b:]), line[0])
    w = DOCS['world']
    for m in re.finditer(r'(?<=permille` \| )\d+|(?<=permille = )\d+|(?<=per_account = )\d+|(?<=_days = )\d+|(?<=_percent = )\d+', w):
        if '= 16' in w[m.start() - 3:m.end()]:              # the default of the places follows from disputes_per_account
            continue
        try_one(settings(w[:m.start()] + str(int(m[0]) + 1) + w[m.end():]), w[m.start() - 30:m.end()])
    print('facts changed one at a time:', tried, 'not noticed', missed)
    return not bad and not missed


if __name__ == '__main__':
    if sys.argv[1:] == ['table']:
        print(planted_table())
        sys.exit()
    sys.exit(not (mutants() if sys.argv[1:] == ['mutants'] else main()))
