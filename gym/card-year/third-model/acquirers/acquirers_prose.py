"""Checks the facts that the sentences of version 19 state, beside the tables that acquirers_check.py checks. Standard library only.

python3 acquirers_prose.py   1 every equation between backticks holds, in the examples, the design and the decision;
                             2 every number of four digits or more in the sentences of an example stands in its tables, in the
                               stated values or in an equation of it;
                             3 each mutant in proof-design.md section 19.7 that has the name of a misreading breaks the case
                               beside it, and no misreading is left out;
                             4 the table of planted images in proof-design.md section 19.4 is the one acquirers_judge.py tries;
                             5 every example that a document of version 19 names exists;
                             then raises every number of 1, 2 and 4 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import acquirers_check as check
import acquirers_examples as ex
import acquirers_judge as judge
import refunds_prose as nine
from acquirers_a import F

NUM, num, equations, prose, loose, noticed, plain = nine.NUM, nine.num, nine.equations, nine.prose, nine.loose, nine.noticed, nine.plain
EXAMPLES, DESIGN = nine.read('rules', 'acquirers-examples.md'), nine.read('rules', 'acquirers-design.md')
SPECS, DECISION = nine.read('rules', 'acquirers-specs.md'), nine.read('decisions', 'acquirers.md')
PROOF = nine.read('proof', 'proof-design.md')
PROOF = PROOF[PROOF.index('## 19. Rules Version 19'):]
RULE = {plain(w[0]): w for w in judge.W}
NOT_PLANTED = 'Settlement writes `day_net` as it should and closes the day with a sum kept in its own memory'
TABLES = {}


def section(name):
    return next(s for s in ex.sections() if judge.name_of(s) == name)


def mutants(text):
    rows, bad = re.findall(r'^\| ([^|]+) \| (RQ\d+) \|$', text, re.M), []
    for what, name in rows:
        w = RULE.get(plain(what))
        mod = w and judge.plant(w[1:])
        if not w or not ex.example(section(name), lambda d: check.new_b(d, mod))[1]:
            bad.append((what, name))
    return bad + [('left out', r) for r in RULE if r not in {plain(a) for a, _ in rows}] + ([] if NOT_PLANTED in text else [NOT_PLANTED])


def played(name, epoch):
    """The model at a barrier of an example, and its table."""
    if (name, epoch) not in TABLES:
        d, evs, _ = ex.records(section(name))
        m, n = check.new_a(d), 0
        for r, *_ in evs:
            m.push(r)
            n += r[22] == 0xFF
            if n == epoch:
                break
        TABLES[name, epoch] = m, check.table(m)
    return TABLES[name, epoch]


def images(text):
    signed = lambda s: -num(s[1:]) if s[0] == '−' else num(s)
    rows = re.findall(r'^\| (RQ\d+), epoch (\d+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| (V\w+) \|', text, re.M)
    bad = [] if len(rows) == len(judge.PLANTED) else [len(rows)]
    for (name, epoch, beside, slots, field, right, wrong, inv), want in zip(rows, judge.PLANTED):
        early = re.fullmatch(r'epoch (\d+)', beside)
        m, t = played(name, int(epoch))
        groups = [[int(x) for x in re.findall(r'\d+', p)] for p in slots.split(';')]
        fields = [re.findall(r'`(\w+)`', p) or [int(x) for x in re.findall(r'\d+', p)] for p in field.split(';')]
        fields = [f or fields[i - 1] for i, f in enumerate(fields)]                             # "the same"
        values = [[[signed(x) for x in re.findall(rf'−?(?:{NUM})', p)] for p in c.split(';')] for c in (right, wrong)]
        edits, was = {}, {}
        for hs, fs, r, w in zip(groups, fields, *values):       # of several slots, each has one value for all fields
            for i, h in enumerate(hs):
                for j, f in enumerate(fs):
                    o, n = F[m.kind(h)][f][:2] if isinstance(f, str) else (f, 1)
                    k = i if len(hs) > 1 else j
                    edits[h, o, n], was[h, o, n] = w[k] % 2**(8 * n), r[k] % 2**(8 * n)
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, edits, inv) != want:
            bad.append((name, epoch, field, 'planted'))
        if any(int.from_bytes(t[64 * h + o:64 * h + o + n], 'little') != v for (h, o, n), v in was.items()):
            bad.append((name, epoch, field, 'right'))
    return bad


def names(*texts):
    have = {judge.name_of(s) for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\bRQ\d{1,2}\b', t) if n not in have]


def judged_images(text):
    try:
        return images(text)
    except (StopIteration, KeyError, IndexError) as e:          # a raised number that names no slot or example
        return [repr(e)]


def main():
    secs = ['## ' + s for s in ex.sections()]
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION) for e in equations(t)],
             'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)],
             'mutants': mutants(PROOF), 'planted images': images(PROOF), 'names': names(DESIGN, EXAMPLES, DECISION, SPECS, PROOF)}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []
    for text in [DESIGN, DECISION, *secs]:
        spots = [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                 if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))]
        n += len(spots)
        silent += noticed(text, equations, spots)
    for sec in secs:
        talk, _ = prose(sec)
        ticks = [k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)]
        spots = [m.span() for m in re.finditer(NUM, talk) if ',' in m.group() and not any(a <= m.start() < b for a, b in ticks)]
        rest = '\n'.join(l for l in sec.split('\n') if l.startswith(('|', 'After the TICK of', '`statement(')))
        n += len(spots)
        silent += noticed(talk, lambda t: loose('x\n' + t + '\n' + rest), spots)
    spots = [(m.start(k) + x.start(), m.start(k) + x.end()) for m in re.finditer(
             r'^\| RQ\d+, epoch (\d+) \| [^|]+ \| ([^|]+) \| [^|]+ \| ([^|]+) \| ([^|]+) \| V', PROOF, re.M) for k in (1, 2, 3, 4)
             for x in re.finditer(NUM, m.group(k))]
    n += len(spots)
    silent += noticed(PROOF, judged_images, spots)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
