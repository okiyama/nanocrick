"""Checks the facts that the sentences of version 14 state, beside the tables that credit_check.py checks. Standard library only.

python3 credit_prose.py   1 every equation between backticks holds, in the examples, the design and the decision;
                          2 every number of four digits or more in the sentences of an example stands in its tables, in the
                            stated values or in an equation of it;
                          3 the table of wrong programs in credit-balance-design.md section 11 has the values that the models give, and
                            no invariant is violated on the example;
                          4 each mutant in proof-design.md section 24.8 that has the name of a misreading breaks the case beside it,
                            and every misreading has a row but the two of a restart, which the table names as mutants of the memory;
                          5 the table of planted images in proof-design.md section 24.4 is the one credit_judge.py tries;
                          6 every example that a document of version 14 names exists;
                          7 every field that a requirement line of PAYOUT names with its width and byte, and every row of the slot
                            tables of design section 5, has the place that the model reads;
                          8 the bounds, defaults, marks, counts and yearly figures in FACTS are those that the models give;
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
PROOF14 = PROOF[PROOF.index('## 24. Rules Version 14'):]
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


def fields(specs, design):
    """The fields of the lines and of the slot tables that stand elsewhere in the model, and how many were read."""
    at, bad, n = check.credit_a.F, [], 0
    for line in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-(PAYOUT-\d+)\*\* — (.*)$', specs, re.M):
        for kind, name, bits, off in re.findall(r'`([A-Z]+)\.(\w+)` \(`[ui](\d+)` at byte (\d+)\)', line[1]):
            if kind not in at:                              # WORLD, whose fields the model reads by number
                continue
            n += 1
            if at[kind].get(name, (None, None))[:2] != (int(off), int(bits) // 8):
                bad.append((line[0], f'{kind}.{name}', int(off), int(bits)))
    for part, kind in zip(re.split(r'^### 5\.\d', design[design.index('### 5.1'):design.index('## 6. ')], flags=re.M)[1:], ('PAYOUT', 'PAYOUT', 'REFUND')):
        for off, bits, name in re.findall(r'^\| (\d+) \| u(\d+) \| `(\w+)` \|', part, re.M):
            n += 1
            if at[kind][name][:2] != (int(off), int(bits) // 8):
                bad.append(('design section 5', name, int(off), int(bits)))
    return bad if n > 200 else bad + [('fields read', n)]


def accepted(name, values):
    """The values of a run parameter that model A takes."""
    out = []
    for v in values:
        try:
            judge.new_a({**ex.BASE, name: v})
            out.append(v)
        except check.credit_a.Refused:
            pass
    return out


def last_day():
    """How many days after the credit a take-back is still accepted."""
    out = []
    for k in range(5):
        rows = f'| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | |\n| {10 + k} Jan 11:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | |\n'
        par, evs, plan = ex.records('X: a take-back\n\nRun: `R = 14`.\n\n| Record at | Record | Outcome |\n|---|---|---|\n' + rows)
        m = judge.new_a(par)
        for r, *_ in evs:
            m.push(r)
        out += [k] * (m.slot(17).state == 2)
    return max(out)


def facts():
    """The numbers of lines and sentences that no example table and no equation holds: (text, pattern, the values it has to have)."""
    line = lambda text, i: next(l for l in text.split('\n') if f'CARD-{i}** — ' in l)
    rules, world, proof = read('rules', 'credit-balance-specs.md'), read('world', 'world-specs.md'), read('proof', 'proof-specs.md')
    limit, credit, n = 100_000, judge.K, 1_024
    days, cycles = accepted('PAYOUT_DAYS', range(-1, 20)), accepted('PAYOUT_CYCLES', range(-1, 400))
    streams = len(ex.sections()) - sum(s.startswith(('CX1', 'CX4', 'CX5')) for s in ex.sections())
    last = max(int(name_of(s)[2:]) for s in ex.sections() if s.startswith('CB'))
    marks = [check.credit_a.TAKE_BACK_REFUSED.bit_length() - 1, check.credit_a.PAID_SINCE.bit_length() - 1]
    paid, both = 46 * (limit + credit) - credit, n * (limit + credit)
    t = table_at('CB23', 60)
    byte = lambda h, f: int.from_bytes(t[64 * h + f[0]:64 * h + f[0] + f[1]], 'little')
    F = check.credit_a.F
    end = [byte(h, F[k][f]) for h, k, f in ((17, 'REFUND', 'legs'), (17, 'REFUND', 'state'), (17, 'REFUND', 'marks'), (25, 'PAYOUT', 'state'), (25, 'PAYOUT', 'ended'),
                                            (27, 'PAYOUT', 'state'), (27, 'PAYOUT', 'marks'), (27, 'PAYOUT', 'day'), (27, 'PAYOUT', 'amount'), (3, 'LEDGER', 'posted_balance'))]
    interest = [2_400_000 * 24 // 36_500, 2_300_000 * 24 // 36_500]
    wanted = [
        (line(rules, 'RULES-PAYOUT-001'), r'`(\d+) \.\.= (\d+)`', [days[0], days[-1]]),
        (line(rules, 'RULES-PAYOUT-002'), r'neither (\d+) nor in `(\d+) \.\.= (\d+)`', [cycles[0], cycles[1], cycles[-1]]),
        (line(rules, 'RULES-PAYOUT-025'), r'bit (\d) for `TAKE_BACK_REFUSED` and bit (\d) for `PAID_SINCE`', marks),
        (line(rules, 'RULES-PAYOUT-102'), r'plus (\d+)', [last_day()]),
        (DESIGN, r'`PAYOUT_DAYS` \| `(\d+) \.\.= (\d+)` \| (\d+)', [days[0], days[-1], ex.BASE['PAYOUT_DAYS']]),
        (DESIGN, r'`PAYOUT_CYCLES` \| (\d+), or `(\d+) \.\.= (\d+)` \| (\d+)', [cycles[0], cycles[1], cycles[-1], ex.BASE['PAYOUT_CYCLES']]),
        (DESIGN, r'HR-C1 \| [^|]+ \| (\d+) calendar days', [ex.BASE['PAYOUT_DAYS']]),
        (DESIGN, r'bit (\d) `TAKE_BACK_REFUSED`, bit (\d) `PAID_SINCE`', marks),
        (DESIGN, r'46 × 5,100,000 − 5,000,000 = ([\d,]+)', [paid]), (DESIGN, r'N × 5,100,000 − 5,000,000 = ([\d,]+)', [both - credit]),
        (DESIGN, r'    N × 5,100,000 = ([\d,]+)', [both]), (DESIGN, r'four approvals, ([\d,]+) instead of ([\d,]+)', [4 * (limit + credit), 4 * (limit + credit) - credit]),
        (DESIGN, r'\| 24 days \| 2,400,000 \| ([\d,]+) \|\n\|[^|]+\| 2,300,000 \| ([\d,]+) \|', interest),
        (DECISION, r'year that can be repeated: ([\d,]+) are owed at the end when holds run out, and ([\d,]+) when', [paid, both]),
        (DECISION, r'reverses each of ([\d,]+) holds', [n]),
        (EXAMPLES, r'CB1 to CB(\d+) are runs', [last]), (PROOF14, r'CB1 to CB(\d+), CX2 and CX3', [last]), (PROOF14, r'\*\*(\d+) credit streams', [streams]),
        (line(proof, 'PROOF-1984'), r'CB1 to CB(\d+), .* other than (\d+) credit streams', [last, streams]), (proof, r'one of the (\d+) streams of `proof-design\.md` §24\.3', [streams]),
        (line(proof, 'PROOF-2011'), r'`legs` (\d+), `state` (\d+) and `marks` (\d+), slot 25 `state` (\d+) and `ended` (\d+), slot 27 `state` (\d+), `marks` (\d+), `day` ([\d,]+) and `amount` ([\d,]+), and slot 3 `posted_balance` (\d+)', end),
        (line(world, 'WORLD-1192'), r'0, (\d+) and 65,535', [1 + max(u for u in (check.credit_a.PAYOUT_REQUEST(25, 1, 0)[20], check.credit_a.TAKE_BACK(17, 1, 1, 0)[20]))])]
    bad = []
    for text, pattern, want in wanted:
        got = re.findall(pattern, text)
        got = [num(x) for x in (got[0] if got and isinstance(got[0], tuple) else got)]
        if got != want:
            bad.append((pattern, got, want))
    return bad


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
             'fields': fields(read('rules', 'credit-balance-specs.md'), DESIGN), 'facts': facts(),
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
