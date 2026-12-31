"""Checks the facts that the sentences of version 14 state, beside the tables that credit_check.py checks. Standard library only.

python3 credit_prose.py   1 every equation between backticks holds, in the examples, the design and the decision;
                          2 every number of four digits or more in the sentences of an example stands in its tables, in the
                            stated values or in an equation of it;
                          3 the table of wrong programs in credit-balance-design.md section 11 has the values that the models give, and
                            no invariant is violated on the example;
                          4 each mutant in proof-design.md section 19.8 that has the name of a misreading breaks the case beside it,
                            and every misreading has a row but the two of a restart, which the table names as mutants of the memory;
                          5 the table of planted images in proof-design.md section 19.4 is the one credit_judge.py tries;
                          6 every example that a document of version 14 names exists;
                          then raises every number of 1, 2, 3 and 5 by one, one at a time: each has to be noticed.
python3 credit_prose.py rows   the rows of 3 and 4, made from the models
"""
import os
import re
import sys
import credit_check as check
import credit_examples as ex
import credit_judge as judge
import refunds_prose as nine

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM, num, equations = nine.NUM, nine.num, nine.equations
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
EXAMPLES, DESIGN, DECISION = read('rules', 'credit-balance-examples.md'), read('rules', 'credit-balance-design.md'), read('decisions', 'credit-balance.md')
PROOF = read('proof', 'proof-design.md')
PROOF14 = PROOF[PROOF.index('## 19. Rules Version 14'):]
SECS = ['## ' + s for s in ex.sections()]
name_of = lambda s: s.removeprefix('## ').split(':')[0]
plain = lambda s: s.replace('`', '').lower()
RULE = {plain(w[0]): w for w in judge.W}
SKIP = 'CX4', 'CB68'
SHOWN = {}
make = lambda what: (lambda d, mod=judge.plant(RULE[plain(what)][1:]): judge.new_b(d, mod))


def known(sec):
    """The sentences of an example, and the numbers that its tables, its line Run and its equations hold."""
    body = [l for l in sec.split('\n')[1:]]
    talk = '\n'.join(l for l in body if not l.startswith(('|', 'Run:')))
    have = {num(n) for l in body if l.startswith(('|', 'Run:')) for n in re.findall(NUM, l)}
    have |= {num(n) for t in nine.ticked(talk) if '=' in t for n in re.findall(NUM, t)}
    return talk, have | {2_500, 3_000, 4_100, 86_400, 100_000}  # the least minimum, the late fees, a day, the limit of the common run


def loose(sec):
    talk, have = known(sec)
    return [n for n in re.findall(NUM, re.sub(r'`[^`]*=[^`]*`', '', talk)) if ',' in n and num(n) not in have]


def breaks(what, name):
    """What example name shows of the misreading what."""
    if (plain(what), name) not in SHOWN:
        SHOWN[plain(what), name] = ex.example(next(s for s in ex.sections() if name_of(s) == name), make(what))[1]
    return SHOWN[plain(what), name]


def silent(what, name):
    got = ex.records(next(s for s in ex.sections() if name_of(s) == name))
    return not judge.judged(got[0], [e[0] for e in got[1]], onto=make(what))


def wrong_programs(text, quick=False):
    rows = re.findall(r'^\| ([^|]+) \| (C[BX]\d+) \| `(\w+)` ([\d,−]+) \| ([\d,−]+) \|$', text[text.index('## 11. '):text.index('## 12. ')], re.M)
    bad = [(rule, name) for rule, name, field, right, wrong in rows if plain(rule) not in RULE
           or not any(e[0][-1] == field and (e[2], e[4]) == (ex.num(wrong), ex.num(right)) for e in breaks(rule, name))
           or not quick and not silent(rule, name)]
    return bad or ([] if rows else ['no row'])


def mutants(text):
    rows = re.findall(r'^\| ([^|]+) \| (C[BX]\d+) \|$', text, re.M)
    mine = [r for r in rows if plain(r[0]) in RULE]
    return [r for r in mine if not breaks(*r)] + [r for r in RULE if 'restart' not in r and r not in {plain(a) for a, _ in mine}]


ROW = r'^\| (CB\d+), epoch (\d+) \| ([^|]+) \| ([\d, ]+) \| ([^|]+) \| ([\d,− ]+) \| ([\d,− ]+) \| (\w+) \|'
split = lambda s: [(-1 if x[0] == '−' else 1) * num(x.lstrip('−')) for x in s.split(', ')]
TABLES = {}


def table_at(name, epoch):
    if (name, epoch) not in TABLES:
        d, evs, _ = ex.records(next(s for s in ex.sections() if name_of(s) == name))
        m, n = check.new_a(d), 0
        for r, *_ in evs:
            m.push(r)
            n += r[22] == 0xFF
            if n == epoch:
                break
        TABLES[name, epoch] = check.table(m)
    return TABLES[name, epoch]


OFFSET = {'credit_limit': 24, 'open_to_buy': 8, 'posted_balance': 0, 'new_balance': 16}


def images(text):
    rows = re.findall(ROW, text, re.M)
    bad = []
    for (name, epoch, beside, slots, field, right, wrong, inv), want in zip(rows, judge.PLANTED):
        early = re.fullmatch(r'epoch (\d+)', beside)
        edits, names = list(want[4].items()), re.findall(r'`(\w+)`', field)
        kind = lambda s: 'REFUND' if 17 <= s <= 24 else 'PAYOUT'
        slots = split(slots) * (len(edits) if ', ' not in slots else 1)
        at = [OFFSET.get(f) if f in OFFSET else check.credit_a.F[kind(s)][f][0] for f, s in zip(names, slots)] or [int(field.split()[-1])]
        full = lambda v, size: v % 2 ** (8 * size)
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, inv) != (*want[:4], want[5]) \
                or sorted((s, o, v % 2**64) for s, o, v in zip(slots, at, split(wrong))) != sorted((s, o, v) for (s, o, _), v in edits):
            bad.append((name, epoch, field))
            continue
        t = table_at(name, int(epoch))
        size = {(s, o): w for (s, o, w), _ in edits}
        if [int.from_bytes(t[64 * s + o:64 * s + o + size[s, o]], 'little') for s, o in zip(slots, at)] != [v % 2**64 for v in split(right)]:
            bad.append((name, epoch, field, right))
    return bad if len(rows) == len(judge.PLANTED) else bad + [len(rows)]


def names(*texts):
    have = {name_of(s) for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\b(C[BX]\d{1,2})\b', t) if n not in have]


def noticed(text, judge_, spots):
    out = []
    for a, b in spots:
        new = f'{num(text[a:b]) + 1:,}'
        if not judge_(text[:a] + new + text[b:]):
            out.append((text[max(0, a - 30):b + 10], new))
    return out


def rows():
    """For each misreading the first example that shows it, and the first of three on which no invariant is violated."""
    for what, *_ in judge.W:
        first, quiet, tried = None, None, 0
        for s in ex.sections():
            n = name_of(s)
            if n in SKIP or not breaks(what, n):
                continue
            first, tried = first or n, tried + 1
            if tried <= 3 and silent(what, n):
                e = breaks(what, n)[0]
                quiet = f'{n} | {e[0]} right {e[4]} wrong {e[2]}'
                break
        print(what, '|', first, '|', quiet, flush=True)
    return True


def main():
    design11 = DESIGN[DESIGN.index('## 11. '):DESIGN.index('## 12. ')]
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION) for e in equations(t)],
             'numbers in sentences': [(name_of(s), loose(s)) for s in SECS if loose(s)],
             'wrong programs': wrong_programs(DESIGN), 'mutants': mutants(PROOF14), 'planted images': images(PROOF14),
             'names': names(DESIGN, EXAMPLES, DECISION, read('rules', 'credit-balance-specs.md'), PROOF14)}
    for k, v in found.items():
        print(f'{k}:', v or 'right', flush=True)
    n, missed = 0, []
    for text in [DESIGN, DECISION, *SECS]:
        spots = [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                 if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))]
        n += len(spots)
        missed += noticed(text, equations, spots)
    for sec in SECS:
        talk, _ = known(sec)
        spots = [m.span() for m in re.finditer(NUM, talk) if ',' in m.group() and not any(a <= m.start() < b for a, b in
                 (k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)))]
        rest = '\n'.join(l for l in sec.split('\n') if l.startswith(('|', 'Run:')))
        n += len(spots)
        missed += noticed(talk, lambda t: loose('x\n' + t + '\n' + rest), spots)
    spots = [m.span(k) for m in re.finditer(r'^\| [^|]+ \| C[BX]\d+ \| `\w+` −?([\d,]+) \| −?([\d,]+) \|$', design11, re.M) for k in (1, 2)]
    n += len(spots)
    missed += noticed(design11 + '## 12. ', lambda t: wrong_programs(t, True), spots)
    spots = [(m.start(g) + k.start(), m.start(g) + k.end()) for m in re.finditer(ROW, PROOF14, re.M) for g in (2, 4, 6, 7) for k in re.finditer(NUM, m.group(g))]
    n += len(spots)
    missed += noticed(PROOF14, images, spots)
    print(n, 'numbers raised by one;', len(missed), 'not noticed', *missed[:20], sep='\n  ')
    return not missed and not any(found.values())


if __name__ == '__main__':
    sys.exit(not (rows() if sys.argv[1:] == ['rows'] else main()))
