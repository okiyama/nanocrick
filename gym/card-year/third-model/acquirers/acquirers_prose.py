"""Checks the facts that the sentences of version 19 state, beside the tables that acquirers_check.py checks. Standard library only.

python3 acquirers_prose.py   1 every equation between backticks holds, in the examples, the design and the decision;
                             2 every number of four digits or more in the sentences of an example stands in its tables, in the
                               stated values or in an equation of it;
                             3 each mutant in proof-design.md section 19.7 that has the name of a misreading breaks the case
                               beside it, and no misreading is left out;
                             4 the table of planted images in proof-design.md section 19.4 is the one acquirers_judge.py tries;
                             5 every example that a document of version 19 names exists;
                             6 rules that stand in the design or the specs file as a formula, a bound, a code or a sign are what
                               model A does: the signs of design section 7.2, the bound of `Q`, the slots of a bank, code 4, the
                               day that is closed, and the three CRCs of ACQUIRER-016 to 018;
                             then raises every number of 1, 2 and 4 by one, one at a time: each has to be noticed. For 6 it turns
                             each sign over and raises each number that it reads.

Read by nobody but a person: sentences that name a bank or an outcome in words ("bank 3 is owed", "the cardholder pays twice"),
the money in the tables of the decision, and every requirement line that 6 does not name.
"""
import os
import re
import sys
import acquirers_check as check
import acquirers_examples as ex
import acquirers_judge as judge
import refunds_prose as nine
from acquirers_a import DAY_NS, F, Model, Refused, crc, u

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
    rows = re.findall(r'^\| (RQ\d+), epoch (\d+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \| (V\w+(?:, V\w+)*) \|', text, re.M)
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
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, edits, inv.replace(',', '')) != want:
            bad.append((name, epoch, field, 'planted'))
        if any(int.from_bytes(t[64 * h + o:64 * h + o + n], 'little') != v for (h, o, n), v in was.items()):
            bad.append((name, epoch, field, 'right'))
    return bad


def names(*texts):
    have = {judge.name_of(s) for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\bRQ\d{1,2}\b', t) if n not in have]


def line(specs, n):
    return re.search(rf'ACQUIRER-{n:03}\*\* — (.*)', specs).group(1)


def value(formula, **par):
    """What a formula of the documents gives: names, digits, +, -, × and brackets only."""
    f = formula.replace('−', '-').replace('×', '*').replace(',', '').replace('Y0', '(1 + A * (2 + C + N + F))').replace('^', '**')
    assert re.fullmatch(r'[A-Zaiq\d+*() -]+', f), formula
    return eval(f, {'__builtins__': {}}, par)


def accepted(**par):
    try:
        return bool(Model(**par))
    except Refused:
        return False


def moved(name, epoch, before):
    """What a stretch of an example books: (issuer 1, the acquirers and the unassigned bank together)."""
    now, old = ([p.position for p in played(name, e)[0].parties()] if e else [0] * 8 for e in (epoch, before))
    i = played(name, epoch)[0].I
    return now[0] - old[0], sum(now[i:]) - sum(old[i:])


def stated(design, specs):
    """The rules of 6 that the model does not follow."""
    bad = []
    signs = re.findall(r'^\| a step (posts|credits) .*\| `([+−])[dx]` \| `([+−])[dx]` to', design, re.M)
    real = [(w, *('+' if x > 0 else '−' for x in moved(*at))) for w, at in (('posts', ('RQ1', 2, 0)), ('credits', ('RQ20', 6, 5)))]
    if signs != real:
        bad.append(('signs', signs, real))
    for what, text in (('design 3', design), ('ACQUIRER-001', line(specs, 1)), ('ACQUIRER-003', line(specs, 3))):
        bound = num(re.search(r'`1 \.\.= ([\d,]+)`', text).group(1))
        if not accepted(Q=bound) or accepted(Q=bound + 1) or accepted(Q=0) or not accepted(Q=1):
            bad.append(('bound of Q', what, bound))
    m = played('RQ1', 2)[0]
    par = dict(A=m.A, C=m.C, N=m.N, F=m.F, I=m.I, Q=m.Q)
    rows = dict(zip(('issuer', 'acquirer', 'unassigned'), re.findall(r'^\| `(Y0 [^`=.]+)` \| PARTY of', design, re.M)))
    eight = line(specs, 8)
    lines = dict(issuer=re.search(r'issuer_party\(i\) = ([^`]+)`', eight).group(1), acquirer=re.search(r'acquirer_party\(q\) = ([^`]+)`', eight).group(1))
    counts = [re.search(r'`slot_count = ([^`]+)`', t).group(1) for t in (design, line(specs, 7))]
    at = lambda p: next(h for h in range(m.slot_count) if m.slot(h) is p)
    for i in range(1, m.I + 1):
        bad += [('issuer slot', f) for f in (rows['issuer'], lines['issuer']) if value(f, i=i, **par) != at(m.issuer(i))]
    for q in range(1, m.Q + 2):
        fs = [lines['acquirer'], rows['acquirer'] if q <= m.Q else rows['unassigned']]
        bad += [('acquirer slot', f) for f in fs if value(f, q=q, **par) != at(m.acquirer(q))]
    bad += [('slot_count', f) for f in counts if value(f, **par) != m.slot_count]
    codes = [int(re.search(p, t).group(1)) for p, t in ((r'`AUTH_DECIDE` \| answered with code (\d)', design), (r'gets code (\d), `DECLINED_NO_ROUTE`', design),
                                                       (r'response code (\d) \(`DECLINED_NO_ROUTE`\)', line(specs, 24)))]
    if set(codes) != {played('RQ44', 2)[0].slot(10).response}:
        bad.append(('code', codes))
    day = re.search(r'`S / DAY_NS − (\d)`', line(specs, 40)).group(1)
    m, t = played('RQ1', 2)
    if m.issuer(1).last_day != m.slot(0).last_settle_ns // DAY_NS - int(day):
        bad.append(('closed day', day))
    for n in (16, 17, 18):
        said, text = re.search(r'record_crc32 = 0x(\w{8})` for the 128-byte record `([^`]+)`', line(specs, n)).groups()
        r = bytes.fromhex(text) + bytes(16)
        if len(r) != 128 or crc(r) != int(said, 16) or u(r, 40, 4) != int(said, 16):
            bad.append(('crc', n))
    return bad


def tried(design, specs):
    try:
        return stated(design, specs)
    except (AttributeError, AssertionError, ValueError, KeyError, NameError) as e:       # a formula that no longer reads
        return [repr(e)]


def turned():
    """Each sign and number that `stated` reads, changed one at a time -> (how many, those that nobody notices)."""
    n, silent = 0, []
    spots = [(DESIGN, r'^\| a step (?:posts|credits) .*\| `([+−])[dx]` \| `([+−])[dx]` to'), (DESIGN, r'`1 \.\.= ([\d,]+)`'), (DESIGN, r'^\| `(Y0 [^`=.]+)` \| PARTY of'),
             (DESIGN, r'`slot_count = ([^`]+)`'), (DESIGN, r'`AUTH_DECIDE` \| answered with code (\d)'), (DESIGN, r'gets code (\d), `DECLINED_NO_ROUTE`')]
    spots += [(line(SPECS, k), p) for k, p in ((1, r'`1 \.\.= ([\d,]+)`'), (3, r'`1 \.\.= ([\d,]+)`'), (7, r'`slot_count = ([^`]+)`'), (8, r'_party\(\w\) = ([^`]+)`'),
                                              (24, r'response code (\d) \('), (40, r'`S / DAY_NS − (\d)`'))]
    for text, pattern in spots:
        for m in re.finditer(pattern, text, re.M):
            for k in range(1, m.re.groups + 1):
                for x in re.finditer(rf'[+−]|{NUM}', m.group(k)):
                    a, b = m.start(k) + x.start(), m.start(k) + x.end()
                    new = {'+': '−', '−': '+'}.get(x.group()) or f'{num(x.group()) + 1:,}'
                    edited = text[:a] + new + text[b:]
                    n += 1
                    if not (tried(edited, SPECS) if text is DESIGN else tried(DESIGN, SPECS.replace(text, edited))):
                        silent.append((x.group(), text[max(0, a - 30):b + 20]))
    return n, silent


def judged_images(text):
    try:
        return images(text)
    except (StopIteration, KeyError, IndexError) as e:          # a raised number that names no slot or example
        return [repr(e)]


def main():
    secs = ['## ' + s for s in ex.sections()]
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION) for e in equations(t)],
             'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)],
             'mutants': mutants(PROOF), 'planted images': images(PROOF), 'names': names(DESIGN, EXAMPLES, DECISION, SPECS, PROOF),
             'rules': stated(DESIGN, SPECS)}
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
    k, quiet = turned()
    print(k, 'signs and numbers of rules changed;', len(quiet), 'not noticed', *quiet, sep='\n  ')
    return not silent and not quiet and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
