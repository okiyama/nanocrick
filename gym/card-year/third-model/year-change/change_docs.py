"""Checks the documents of a changed year against the models, the world and themselves. Standard library only.

python3 change_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every new id cited by a
                                design document and not yet marked as built, one "shall", no network's name in a specs file; and
                                what each new or bounded line says of refusals against change_outcomes.txt
python3 change_docs.py bounded COMMIT  the lines that COMMIT has too: none is gone, none has another marker, and those with other words
                                are the ones that BOUNDED names; prints each before and after
python3 change_docs.py facts    the numbers and names in prose, tables and requirement lines that this file lists, each worked out from
                                code or runs.  What it does not list it does not see: a sentence without a number, and most lines
                                of the engine, world and proof leaves.  Makes the three changed years, which takes minutes
python3 change_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
import os
import re
import subprocess
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import change_a as A
import change_check as c
import change_dirs as dirs
import change_examples as ex
import change_world as w
import standin_docs as six
from standin_a import F
from standin_docs import documents, place, planted, told

NEW = {'RULES-SWITCH': (54, 93), 'ENGINE-TICK': (51, 55), 'ENGINE-RUN': (240, 258), 'WORLD': (554, 571), 'PROOF': (1393, 1445)}
# the numbers up to here are kept for this landing: one that is used and not in NEW was added without this file; what lies above belongs to others
KEPT = {'RULES-SWITCH': 110, 'ENGINE-TICK': 60, 'ENGINE-RUN': 270, 'WORLD': 590, 'PROOF': 1450}
BOUNDED = '''RULES-SETTLE-005 RULES-STANDIN-051 RULES-STANDIN-070 RULES-STANDIN-072 RULES-STANDIN-073 RULES-STANDIN-078
ENGINE-TICK-003 ENGINE-TICK-004 ENGINE-TICK-041 ENGINE-TICK-042 ENGINE-TICK-043 ENGINE-TICK-045 ENGINE-RUN-045 ENGINE-RUN-054
ENGINE-RUN-211 ENGINE-RUN-213 ENGINE-RUN-214 ENGINE-RUN-224 WORLD-214 PROOF-537 PROOF-754 ENGINE-RUN-056 ENGINE-RUN-071 WORLD-088 WORLD-091 WORLD-212 WORLD-222 PROOF-056
PROOF-057 PROOF-061 PROOF-065 PROOF-174 PROOF-194 PROOF-195 PROOF-221 PROOF-425 PROOF-427 PROOF-429 PROOF-983 PROOF-994 PROOF-995
PROOF-1021 PROOF-1341 PROOF-1344 PROOF-1345'''.split()
LINE = re.compile(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', re.M)
D, E, S = 'rules/year-change-design.md', 'rules/year-change-examples.md', 'rules/mid-year-rule-specs.md'
WORLD, PROOF = 'world/world-design.md', 'proof/proof-design.md'


def requirements(docs):
    return [(f, *m.groups()) for f, t in docs.items() if f.endswith('-specs.md') for m in LINE.finditer(t)]


def new_ids():
    return {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}


TOKEN = re.compile(r"""(?<=exit\ code\ )\d+ | (?<=exit\ )\d+ | (?<=exit\ with\ )\d+ | (?<=[(,]\ )\d\d(?=[),])(?!,\ \d+(?:,\ \d+)*\ (?:or|and)\ \d) | (?<=\()\d\d(?=\)) | (?<=and\ )\d\d(?=\ where)
    | (?:CARD|NC)-E-[A-Z-]+ | `card-year\ run\ --fresh` | (?<=`card-year\ )\w+(?=`) | `--fresh` | restoring\ the\ images | (?:predecessor|change)_\w+
    | shall\ (?:not\ )?\w+ | \b(?:no|nothing|not|neither|without|unchanged|except)\b""", re.X)


def outcomes(docs):
    """What each line of this landing, new or bounded, says of refusals: exit codes, code names, commands, the ten lines, the verb and
    each negation, in their order, against change_outcomes.txt.  That file was read against the design by hand: it holds a line to
    what was agreed and cannot say that the agreement is right."""
    want = dict(l.rstrip('\n').split(' | ') for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'change_outcomes.txt'), encoding='utf-8'))
    got = {i: ' '.join(m[0].strip('`').replace(' ', '_') for m in TOKEN.finditer(text)) for _, _, i, text in requirements(docs)
           if i in new_ids() or i in BOUNDED}
    return [('says something else than change_outcomes.txt', i, '\n      there:', want.get(i), '\n      here: ', got.get(i))
            for i in sorted(set(want) | set(got)) if want.get(i) != got.get(i)], got


def lines(docs):
    all_ = requirements(docs)
    ids = collections.Counter(i for _, _, i, _ in all_)
    new, err = new_ids(), [('twice', i) for i, n in ids.items() if n > 1]
    err += [('missing', i) for i in sorted(new - set(ids))]
    err += [('above the range', i) for i in ids for k, e in KEPT.items() if re.fullmatch(k + r'-\d+', i) and NEW[k][1] < int(i.rsplit('-', 1)[1]) <= e]
    names = '|'.join(sorted({i.split('-')[1] for i in ids if i.startswith('RULES')}))
    cited = set()
    for f, t in docs.items():
        full = re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t)
        short = ['RULES-' + m for m in re.findall(r'`((?:%s)-\d{3})`' % names, t)]
        err += [('cited and not there', f, m) for m in full if m not in ids]
        err += [('cited and not there', f, m) for m in short if m not in ids and m.replace('RULES', 'ENGINE', 1) not in ids]
        if f.endswith('-design.md'):
            cited |= set(full)
    table = docs[D].split('## 13. Requirement Lines')[1].split('## 14')[0]
    for a, b in re.findall(r'\b(\d{3})(?: to (\d{3}))?', table):
        cited |= {'RULES-SWITCH-%03d' % n for n in range(int(a), int(b or a) + 1)}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, text in all_:
        if i in new and (len(re.findall(r'\bshall\b', text)) != 1 or re.search(r'\b(should|may|might)\b', text) or mark != ' '):
            err.append(('form', i))
        if re.search(r'(?i)mastercard|\bvisa\b|discover card|american express', text):
            err.append(('a network is named', i))
    there = {s.split('.')[0] for s in ex.sections()}
    err += [('no such example', f, m) for f in docs if 'mid-year' not in f for m in re.findall(r'\bJ\d\d\b', docs[f]) if m not in there]
    err += [('left open', f, m) for f, t in docs.items() for m in re.findall(r'PLACEHOLDER|LIMITS_AT|STANDIN_AT|NOON_AT|\bPINS\b|FLOORS|ASSEMBLED', t)]
    print(len(all_), 'lines,', len(new), 'of a changed year')
    return err + outcomes(docs)[0]


def bounded(docs, commit):
    old = {}
    for f in docs:
        if f.endswith('-specs.md'):
            got = subprocess.run(['git', '-C', six.ROOT, 'show', '%s:./%s' % (commit, f)], capture_output=True, text=True)
            old.update({i: (mark, text) for mark, i, text in LINE.findall(got.stdout)})
    now = {i: (mark, text) for _, mark, i, text in requirements(docs)}
    err = [('gone', i) for i in old if i not in now]
    err += [('another marker', i) for i in old if i in now and old[i][0] != now[i][0]]
    other = [i for i in old if i in now and old[i][1] != now[i][1]]
    err += [('changed and not named, or named and unchanged', i) for i in sorted(set(other) ^ set(BOUNDED))]
    err += [('new in the text and not in the ranges', i) for i in sorted(set(now) - set(old) - new_ids())]
    for i in other:
        print('\n%s [%s]\n  before: %s\n  after:  %s' % (i, now[i][0], old[i][1], now[i][1]))
    print('\n', len(old), 'lines of', commit, 'compared,', len(other), 'with other words')
    return err


def facts():
    """[(document, pattern with groups, the values that belong there)]"""
    docs, out, comma = documents(), [], lambda v: format(v, ',')

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))

    def each(doc, pattern, wanted):
        found = list(re.finditer(pattern, docs[doc]))
        assert found, (doc, pattern)
        out.extend((doc, pattern, tuple(map(str, wanted(g))), i, len(found)) for i, g in enumerate(found))
    # fields with type and byte in the new lines of the rules
    at = docs[S].index('SWITCH-054**')
    field = r'`(AUTH|APPROVAL|LEDGER|WORLD)\.(\w+)` \(`([iu]\d+)` at byte (\d+)\)'
    n = len(re.findall(field, docs[S][:at]))
    found = list(re.finditer(field, docs[S]))
    out.extend((S, field, (g[1], g[2], 'iu'[not F[g[1]][g[2]][2]] + str(8 * F[g[1]][g[2]][1]), str(F[g[1]][g[2]][0])), i, len(found))
               for i, g in enumerate(found) if i >= n)
    # the pairs: the table of the design, the lines, the engine leaf
    (a, b), (p, q) = A.PAIRS
    for x, y in A.PAIRS:
        says(D, r'\| (%d) to (%d) \| \*\*(yes)\*\*' % (x, y), x, y, 'yes')
    says(D, r'\| `PRIOR_R` \| [^|]*\| (\d) where `R` is (\d), (\d) where `R` is (\d) \|', a, b, p, q)
    says(D, r'HR-X1 \| [^|]*\| (\d) to (\d) and (\d) to (\d), once', a, b, p, q)
    says(S, r'SWITCH-057\*\*[^\n]*any two values but (\d) and (\d), or (\d) and (\d),', a, b, p, q)
    says('engine/engine-design.md', r'the pair of versions is (\d) and (\d) or (\d) and (\d) \(', a, b, p, q)
    says('proof/proof-specs.md', r'PROOF-1434\*\*[^\n]*any two but (\d) and (\d) or (\d) and (\d),', a, b, p, q)
    assert sum(' | **yes** | ' in l for l in docs[D].splitlines()) == len(A.PAIRS)
    # the limits that late repeats can use up
    base = dirs.STANDIN
    says(D, r'at most `STANDIN_DAY_SUM` cents and `STANDIN_DAY_COUNT` approvals, ([\d,]+) cents and (\w+) with', comma(base['STANDIN_DAY_SUM']),
         six.WORDS[base['STANDIN_DAY_COUNT']])
    # the misreadings that pass every invariant
    says(D, r'\*\*(\w+) misreadings that pass every invariant\.\*\*', six.WORDS[len(c.SILENT)].capitalize())
    for name in c.SILENT:
        pairs = next(x[1:] for x in c.W if x[0] == name)
        g = re.search(r'\n- \*%s\* \((J\d+)\)' % re.escape(name), docs[D])
        shown = g and c.broken(ex.named(g[1]), lambda d, mod=c.plant(pairs): c.new_b(d, mod))
        says(D, r'\n- \*(%s)\* \((J\d+)\)' % re.escape(name), name, g[1] if shown else 'an example that breaks')
    assert set(c.SILENT) <= {x[0] for x in c.W}
    # the examples of the suites
    names = [s.split('.')[0] for s in ex.sections() if s.split('.')[0] not in ex.SPECIAL]
    n, runs = len(names), [a for a, b in zip(names, ['', *names]) if not b or int(a[1:]) != int(b[1:]) + 1]
    runs = [x for a in runs for x in (a, names[(names.index(runs[runs.index(a) + 1]) if a != runs[-1] else n) - 1])]
    says(PROOF, r'the suite fails when it ran another number than \*\*(\d+)\*\*', n)
    says(PROOF, r'\*\*The worked examples\.\*\* (J\d+) to (J\d+) and (J\d+) to (J\d+) of', *runs)
    says('proof/proof-specs.md', r'PROOF-1415\*\*[^\n]*examples (J\d+) to (J\d+) and (J\d+) to (J\d+) of[^\n]*another number than (\d+)\.', *runs, n)
    refused = []
    for sec in ex.sections():
        if sec.split('.')[0] in ex.SPECIAL:
            continue
        par, recs = ex.stream(sec)
        ok = c.accepted(recs)
        e = next(i for i in ok if c.u(recs[i], 0, 8) == par['CHANGE_EPOCH'])
        m = c.new_a(par)
        ticks = [i for i, r in enumerate(recs) if m.push(r).startswith('tick') and i > e] or [len(recs)]
        shut = dirs.closed(c.played(c.new_a, par, recs[:e + 1]).table(), par['A'])
        assert not any(e < i < ticks[0] for i in ok), sec[:3]
        if ticks[0] == len(recs) or par['R'] == 6 and not shut:
            refused.append(sec.split('.')[0])
    says(PROOF, r'For (\w+) examples no command makes the second directory: (J\d+), (J\d+), (J\d+) and (J\d+) change[^,]*, and in (J\d+) no TICK', six.WORDS[len(refused)], *sorted(refused, key=lambda j: j == 'J13'))
    # code names and exit codes: the table of the engine leaf against every new line and the text of section 5.8
    engine = docs['engine/engine-design.md']
    codes = dict(re.findall(r'^\| `((?:CARD|NC)-E-[A-Z-]+)` \| (\d+) \|', engine, re.M))
    for f in ('engine/engine-specs.md', 'proof/proof-specs.md'):
        at = docs[f].index({'e': 'ENGINE-RUN-240**', 'p': 'PROOF-1393**'}[f[0]])
        pat = r'`(CARD-E-[A-Z-]+)`(?: \(exit code |, exit code )(\d+)\)'
        hits = list(re.finditer(pat, docs[f]))
        out.extend((f, pat, (g[1], codes[g[1]]), i, len(hits)) for i, g in enumerate(hits) if g.start() > at)
    pat = r'exit (\d+) with `(%s)`' % '|'.join(codes)
    each('proof/proof-specs.md', pat, lambda g: (codes[g[2]], g[2]))
    # who is levelled, by both models: a planted "open accounts alone" breaks J05
    alone = c.broken(ex.named('J05'), lambda d, mod=c.plant(next(x[1:] for x in c.W if x[0] == 'only open accounts are levelled')): c.new_b(d, mod))
    says(S, r'SWITCH-064\*\*[^\n]*of every account, (open or not), to its', 'open or not' if alone else 'open')
    says('engine/engine-specs.md', r'ENGINE-TICK-051\*\*[^\n]*of every account, (open or not), to that', 'open or not' if alone else 'open')
    # the mutants of the proof leaf that are misreadings here: the example of the row breaks
    for row, what in MUTANTS.items():
        g = re.search(r'\n\| %s \| (J\d+) \|\n' % re.escape(row), docs[PROOF])
        assert g, row
        pairs = next(x[1:] for x in c.W if x[0] == what)
        shown = c.broken(ex.named(g[1]), lambda d, mod=c.plant(pairs): c.new_b(d, mod))
        says(PROOF, r'\| %s \| (J\d+) \|' % re.escape(row), g[1] if shown else 'an example that breaks')
    # the ten lines, wherever they stand in order
    t = docs[WORLD].split('### 6.4 The successor manifest')[1]
    assert re.findall(r'^((?:predecessor|change)_\w+) = ', t, re.M) == list(dirs.BLOCK) == list(w.BLOCK)
    assert re.findall(r'`((?:predecessor|change)_\w+)`', docs['world/world-specs.md'].split('WORLD-555**')[1].split('\n')[0]) == list(dirs.BLOCK)
    # a hash tree of the engine: the value that its design states for an empty table of 1,000,000 slots
    assert dirs.root(bytes(64 * 10**6)) == re.search(r'slot_count` 1,000,000[^\n]*`(\w{64})`', open(os.path.join(
        six.ROOT, '../../core/state/state-design.md'), encoding='utf-8').read())[1]
    # the changed years
    for name, (p, epoch, off) in w.FIXTURES.items():
        old, new, one, two, block, par = w.year(p, epoch, off)
        k = w.cut(new, epoch) + 1
        assert old[:k] == new[:k], name
        day = p['start'] + (epoch - 1 if not off else (epoch - 1) * p['P'] // 86_400)
        when = w.five.E0 + w.five.datetime.timedelta(days=day)
        says(WORLD, r'\| `%s` \| [^|]*\| (\d+), (\d+) (\w+)[^|]*\| ([\d,]+) of ([\d,]+) \|' % name, epoch, when.day, when.strftime('%B'), comma(k), comma(len(new)))
        says(PROOF, r'\| `%s` \| [^|]*?of (\d+) (\w+)(?: at noon)?, (\d+) \(' % name, when.day, when.strftime('%B'), epoch)
        if not off:
            for which, recs, text in (('first', old, one), ('successor', new, two)):
                says(WORLD, r'\| `%s` \| %s \| `(\w{64})` \| `(\w{64})` \|' % (name, which), w.sha(b''.join(recs)), text[-65:-1])
            says('proof/proof-specs.md', r'`%s` shall have as its first run[^\n]*stopped at epoch (\d+)' % name, epoch)
            says('world/world-specs.md', r'WORLD-569\*\*[^\n]*`%s` and the epoch (\d+)' % name[8:], epoch)
        if name == 'changed-standin':
            for key, v in block:
                says(WORLD, r'\n%s = (\w+)\n' % key, v)
        f = w.floor(new, par)
        above = w.depends(new, par)[0] if off else ()
        row = r'\n\| `%s` \| ' % name + r' \| '.join([r'([\d,]+)'] * len(FLOOR)) + r' \|\n'
        says(PROOF, row, *(comma(f.get(x, 0) if x != 'above' else len(above)) for x in FLOOR))
    return out


FLOOR = ('requests after E', 'late requests after E', 'a request limit half used at E', 'refused at a limit that was half used at E, in the same cycle',
         'a hold open at E that is cleared later', 'a hold open at E that expires later', 'a late fee of the running cycle at E', 'above')

MUTANTS = {'Settlement levels at the first effective TICK alone': 'only a settlement step levels, the first after the change',
           'Settlement does not level': 'nothing is levelled', 'Settlement levels open accounts alone': 'only open accounts are levelled',
           'Settlement levels one of the two bytes': 'only one byte of the number is levelled',
           '`levels` is true in a year from 4 to 5': 'a change from 4 to 5 levels as well',
           'The second part takes the tag of the first': 'the second part keeps the tag of the first',
           'The second part applies the older version up to its first CHECKPOINT': 'the new rules begin at the CHECKPOINT after E',
           '`card.network` does not compare the number of approvals before the first TICK': 'in the stretch the number of approvals is not compared'}


def main(cmd, *arg):
    docs = documents()
    if cmd == 'facts':
        found = facts()
        print(len(found), 'places,', sum(len(f[2]) for f in found), 'numbers and names')
        err = told(docs, found)
    else:
        err = {'lines': lambda: lines(docs), 'bounded': lambda: bounded(docs, *arg), 'planted': lambda: planted(docs, facts())}[cmd]()
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main(*(sys.argv[1:] or ['lines'])))
