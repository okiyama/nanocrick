"""Checks the facts that the sentences of version 9 state, beside the tables that refunds_check.py checks. Standard library only.

python3 refunds_prose.py   1 every equation between backticks holds, in the examples, the design and the decision;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it;
                           3 the table of wrong programs in refunds-design.md section 9 has the values that the models give;
                           4 each mutant in proof-design.md section 18.7 that has the name of a misreading breaks the case beside it;
                           5 the table of planted images in proof-design.md section 18.4 is the one refunds_judge.py tries;
                           6 every example that a document of version 9 names exists;
                           7 the table of what is left of a purchase in refunds-design.md section 7.7 has the values of both models;
                           then raises every number of 1, 2, 3 and 5 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import refunds_check as check
import refunds_examples as ex
import refunds_judge as judge

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN = read('rules', 'refunds-examples.md'), read('rules', 'refunds-design.md')
DECISION, INTEREST = read('decisions', 'refunds.md'), read('rules', 'refunds-interest-examples.md')
PROOF = read('proof', 'proof-design.md')
PROOF9 = PROOF[PROOF.index('## 18. Rules Version 9'):]
DESIGN7 = DESIGN[DESIGN.index('### 7.7 '):DESIGN.index('## 8. ')]
plain = lambda s: s.replace('`', '').lower()
RULE = {plain(w[0]): w for w in judge.W}


def ticked(text):
    return [t for l in text.split('\n') for t in l.split('`')[1::2]]


def equations(text):
    """Texts of equations with numbers alone that do not hold."""
    bad = []
    for eq in ticked(text):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**')
        if '=' in plain and re.fullmatch(r'[-\d+*= ]+', plain):
            sides = [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]  # digits and signs only
            if len(set(sides)) > 1:
                bad.append(eq)
    return bad


def prose(sec):
    """The sentences of an example and the numbers its tables, stated values and equations hold."""
    body = [l for l in sec.split('\n')[1:] if not l.startswith('Run:')]
    talk = '\n'.join(l for l in body if not l.startswith(('|', 'After the TICK of', '`statement(')))
    known = {num(n) for l in body if l not in talk.split('\n') for n in re.findall(NUM, l)}
    known |= {num(n) for eq in ticked(talk) if '=' in eq for n in re.findall(NUM, eq)}
    return talk, known | {3_000, 4_100, 86_400}  # the late fees, a day


def loose(sec):
    talk, known = prose(sec)
    free = re.sub(r'`[^`]*=[^`]*`', '', talk)
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known]


def breaks(what, name):
    """What example name shows of the misreading what."""
    what = plain(what)
    if (what, name) not in SHOWN:
        mod = judge.plant(RULE[what][1:])
        sec = next(s for s in ex.sections() if s.split(':')[0] == name)
        SHOWN[what, name] = ex.example(sec, lambda d: check.new_b(d, mod))[1]
    return SHOWN[what, name]


SHOWN = {}


def wrong_programs(text):
    """Rows of section 9 of the design whose values are not what the example states and the planted model shows."""
    rows = re.findall(r'^\| ([^|]+) \| (R[FX]\d+) \| `(\w+)` ([\d,−]+) \| ([\d,−]+) \|$', text[text.index('## 9. '):text.index('## 10. ')], re.M)
    bad = [(rule, name) for rule, name, field, right, wrong in rows if plain(rule) not in RULE
           or not any(e[0][-1] == field and (e[2], e[4]) == (ex.num(wrong), ex.num(right)) for e in breaks(rule, name))]
    return bad or ([] if rows else ['no row'])


def mutants(text):
    rows = [(a, b) for a, b in re.findall(r'^\| ([^|]+) \| (R[FX]\d+) \|$', text, re.M)]
    return [r for r in rows if plain(r[0]) not in RULE or not breaks(*r)] or [r for r in RULE if r not in {plain(a) for a, _ in rows}]


def images(text):
    rows = re.findall(r'^\| (RF\d+), epoch (\d+) \| ([^|]+) \| (\d+) \| ([^|]+) \| ([\d, ]+) \| ([\d, ]+) \| (\w+) \|', text, re.M)
    bad, split = [], lambda s: [num(x) for x in s.split(', ')]
    for (name, epoch, beside, slot, field, right, wrong, inv), want in zip(rows, judge.PLANTED):
        early = re.fullmatch(r'epoch (\d+)', beside)
        kind = check.refunds_a.F['REFUND' if int(slot) >= 17 else 'APPROVAL']
        at = [kind[f][0] for f in re.findall(r'`(\w+)`', field)] or [int(field.split()[-1])]
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, inv) != (*want[:4], want[5]) \
                or [(int(slot), o, v) for o, v in zip(at, split(wrong))] != [(s, o, v) for (s, o, _), v in want[4].items()]:
            bad.append((name, epoch, field))
            continue
        if (name, int(epoch)) not in TABLES:
            d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
            m, n = check.new_a(d), 0
            for r, *_ in evs:
                m.push(r)
                n += r[22] == 0xFF
                if n == int(epoch):
                    break
            TABLES[name, int(epoch)] = check.table(m)
        t = TABLES[name, int(epoch)]
        if [int.from_bytes(t[64 * s + o:64 * s + o + w], 'little') for s, o, w in want[4]] != split(right):
            bad.append((name, epoch, field, right))
    return bad if len(rows) == len(judge.PLANTED) else bad + [len(rows)]


TABLES = {}


def lefts(text):
    """Rows of the table of section 7.7 of the design whose value is not that of both models."""
    rows, bad = re.findall(r'^\| (RF\d+) \| (\d+ \w+ \d\d:\d\d) \| (\d+) \| ([\d,]+) \|', text, re.M), []
    for name, at, slot, want in rows:
        d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
        for make in (check.new_a, check.new_b):
            m = make(d)
            for r, t, _ in evs:
                if t <= ex.when(at):
                    m.push(r)
            if m.left_after_refunds(0, int(slot)) != num(want):
                bad.append((name, at, slot, want))
    return bad or ([] if rows else ['no row'])


def names(*texts):
    have = {s.split(':')[0] for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\b(R[FX]\d{1,2})\b', t) if n not in have]


def noticed(text, judge, spots):
    """Numbers at the spots that can be raised by one without the judge seeing it."""
    out = []
    for a, b in spots:
        new = f'{num(text[a:b]) + 1:,}'
        if not judge(text[:a] + new + text[b:]):
            out.append((text[max(0, a - 30):b + 10], new))
    return out


def main():
    secs = ['## ' + s for s in ex.sections()]
    interest = ['## ' + s for s in re.split(r'^## ', INTEREST, flags=re.M)[1:]]
    design9 = DESIGN[DESIGN.index('## 9. '):DESIGN.index('## 10. ')]
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION, INTEREST) for e in equations(t)],
             'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)],
             'wrong programs': wrong_programs(DESIGN), 'mutants': mutants(PROOF9), 'planted images': images(PROOF9), 'left after refunds': lefts(DESIGN7),
             'names': names(DESIGN, EXAMPLES, DECISION, INTEREST, read('rules', 'refunds-specs.md'), PROOF9)}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []
    for text in [DESIGN, DECISION, *secs, *interest]:
        spots = [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                 if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))]
        n += len(spots)
        silent += noticed(text, equations, spots)
    for sec in secs:
        talk, _ = prose(sec)
        spots = [m.span() for m in re.finditer(NUM, talk) if ',' in m.group() and not any(a <= m.start() < b for a, b in
                 (k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)))]
        rest = '\n'.join(l for l in sec.split('\n') if l.startswith(('|', 'After the TICK of', '`statement(')))
        n += len(spots)
        silent += noticed(talk, lambda t: loose('x\n' + t + '\n' + rest), spots)
    rows = [m.span(k) for m in re.finditer(r'^\| [^|]+ \| R[FX]\d+ \| `\w+` ([\d,]+) \| ([\d,]+) \|$', design9, re.M) for k in (1, 2)]
    n += len(rows)
    silent += noticed(design9 + '## 10. ', wrong_programs, rows)
    rows = [m.span(k) for m in re.finditer(r'^\| RF\d+, epoch (\d+) \| [^|]+ \| (\d+) \| [^|]+ \| ([\d,]+) \| ([\d,]+) \|', PROOF9, re.M) for k in (1, 2, 3, 4)]
    n += len(rows)
    silent += noticed(PROOF9, images, rows)
    rows = [m.span(1) for m in re.finditer(r'^\| RF\d+ \| \d+ \w+ [\d:]+ \| \d+ \| ([\d,]+) \|', DESIGN7, re.M)]
    n += len(rows)
    silent += noticed(DESIGN7, lefts, rows)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
