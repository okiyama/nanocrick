"""Checks the documents of rules version 21 against the models, the world and themselves. Standard library only.

python3 numbers_docs.py lines    every requirement line of the four leaves: ids unique, every cited id and section there, every id of
                                 version 21 cited by a design document, one "shall", no network's name in a specs file; each line that
                                 ends at version 20 is bounded in its own words and has a counterpart that is there
python3 numbers_docs.py facts    the numbers and names in the prose and tables of the documents, each worked out from code or runs
python3 numbers_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
import json
import os
import re
import sys
import numbers_a as A
import numbers_check as c
import numbers_examples as ex
import numbers_invariants as inv
import numbers_kills as kills
import numbers_mutations as mu
import numbers_world as w
from numbers_a import u
ROOT = os.path.normpath(os.path.join(c.HERE, '../../../../docs/intent/gym/card-year'))
NEW = {'RULES-NUMBER': (1, 50), 'ENGINE-OPS': (451, 454), 'ENGINE-SETTLE': (321, 335), 'ENGINE-RUN': (511, 526), 'WORLD': (1771, 1805), 'PROOF': (2471, 2529)}
ENDS = r'`?R`? is (12 to 20|17 to 20|20 or lower|20 and no higher)|rules version of the manifest is 20 or lower'
WORDS = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen'.split()
D, S, E, P, W_, G, R, C = ('rules/card-numbers-design.md', 'rules/card-numbers-specs.md', 'rules/card-numbers-examples.md', 'proof/proof-design.md',
                           'world/world-design.md', 'engine/engine-design.md', 'rules/rules-design.md', 'decisions/card-numbers.md')
PS, WS, GS = 'proof/proof-specs.md', 'world/world-specs.md', 'engine/engine-specs.md'
FIRST = [*range(1, 65), *range(95, 106)]                   # the kinds that every world with a presentation has targets for
BELOW, LATE, ENTRY = 183, 10, 4                            # the kinds of version 20; those of version 17; those of version 20 that need no ceiling
comma = lambda v: format(v, ',')


def documents():
    return {os.path.relpath(os.path.join(d, f), ROOT): open(os.path.join(d, f), encoding='utf-8').read()
            for d, _, fs in os.walk(ROOT) for f in fs if f.endswith('.md')}


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', t, re.M)]
    text = {i: t for _, _, i, t in all_}
    err = [('twice', i) for i, n in collections.Counter(i for _, _, i, _ in all_).items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in new - set(text)]
    names = '|'.join(sorted({i.split('-')[1] for i in text if i.startswith('RULES')}))
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in text]
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in text and 'ENGINE-' + m not in text]
        for k, section in re.findall(r'`(?:\.\./)?(?:\w+/)?([\w-]+-design\.md)` §(\d+(?:\.\d+)?)', t):
            at = [v for n, v in docs.items() if n.endswith('/' + k)]    # documents of other nodes are not looked at
            err += [('no such section', f, k, section)] * (bool(at) and not re.search(r'^#{2,3} %s[. ]' % re.escape(section), at[0], re.M))
    for f, head in ((D, None), (W_, '## 29. '), (G, '## 25. '), (P, '## 31. ')):     # sections of the document itself, in what is new of it
        part = docs[f][docs[f].index(head) if head else 0:]
        bare = re.sub(r'`[^`\n]*\.md` (?:§[\d.]+(?:, | and | to )?)+', '', part)
        err += [('no such section here', f, s) for s in set(re.findall(r'§(\d+(?:\.\d+)?)', bare)) if not re.search(r'^#{2,3} %s[. ]' % re.escape(s), docs[f], re.M)]
    cited = {i for f, t in docs.items() if f.endswith('-design.md') for i in re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t)}
    cited |= {'RULES-NUMBER-' + n for n in re.findall(r'\b(\d{3}) ', docs[D].split('## 18. Specification Map')[1].split('## 19')[0])}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, t in all_:
        if i in new and (len(re.findall(r'\bshall\b', t)) != 1 or re.search(r'\b(should|might)\b', t) or mark != ' '):
            err.append(('form', i, len(re.findall(r'\bshall\b', t))))
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    ended = {m for f in (S, GS, PS) for l in docs[f].split('\n') if 'end at version 20' in l.lower() or 'ends at version 20' in l.lower() for m in re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)`(?=.*(?:end|counterpart))', l)}
    for f, prefix, head in ((S, 'NC-GYM-CARD-RULES-', 'Lines that end at version 20'), (GS, '', '21 or higher |')):
        at = docs[f].find(head)
        if at < 0:
            err.append(('no table of lines that end', f))
            continue
        table = re.search(r'\|---\|---\|\n((?:\|.*\n)+)', docs[f][at:])[1]
        for row in table.strip().split('\n'):
            left, right = ([(prefix + m)[12:] if not m.startswith('NC-') else m[12:] for m in re.findall(r'`([A-Z-]+-\d+)`', cell)] for cell in row.split('|')[1:3])
            ended |= set(left)
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 21', i) for i in right if i not in new]
    ended -= new
    err += [('ends at 20 and does not say so', i) for i in ended if not re.search(ENDS, text.get(i, ''))]
    bounded = {i for i, t in text.items() if i not in new and re.search(ENDS, t)}
    err += [('bounded and in no table', i) for i in bounded ^ ended]
    print(len(all_), 'lines,', len(new), 'of version 21,', len(ended), 'end at version 20')
    return err


def facts():
    """[(document, pattern, the groups wanted)]"""
    out = []

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    titles = {s.split('.')[0]: s for s in ex.sections()}
    streams = [n for n in titles if n not in ex.SPECIAL]
    # ---- the design of the rules
    one = A.entry(1, 0, ex.DRAWN[1, 0], 1, 0, 1, 0)
    says(D, r'at most four entries for each account, `(\d+) × A` bytes', 4 * len(one))
    says(D, r'The length is a multiple of (\d+) and at most `(\d+) × A`', len(one), 4 * len(one))
    says(D, r'no multiple of (\d+) or above `(\d+) × A` \| refuses', len(one), 4 * len(one))
    says(C, r'changes (\w+) fields of a request, and no other byte', 'four')
    rules = [int(x) for x in re.findall(r'^\| HR-N(\d+) \|', documents()[D], re.M)]
    says(R, r'HR-N1 to HR-N(\d+) in `card-numbers-design\.md`', max(rules) if rules == list(range(1, len(rules) + 1)) else 'a gap')
    says(D, r'answers "invalid card number", value|answered with "invalid card number", value (\d+)', 14)
    twelve = ex.twelve(c.new_a)
    says(D, r'\| (T\d+), (T\d+), (T\d+), (T\d+), (T\d+), (T\d+) \| A request with a number that was never issued', *[n for n, err in twelve.items() if err and n not in ('T09', 'T27')])
    says(D, r'\| (T\d+) \| The request with a number that was never issued has a wrong value', *[n for n, err in twelve.items() if err and n == 'T09'])
    says(D, r'\| (T\d+) \| The one row with a second token', *[n for n, err in twelve.items() if err and n == 'T27'])
    # ---- examples
    for slot in (1, 2, 5, 8, 9, 101):
        mine = [ex.DRAWN[slot, cls] for cls in range(4) if (slot, cls) in ex.DRAWN]
        says(E, r'\n\| %d \| (\d+) \| ' % (slot - 1) + r' \| '.join([r'(\d{16})'] * len(mine)), 1 + (slot - 1) % (150 if slot > 5 else ex.BASE['I']), *mine)
    unbound = A.entry(1, 0, ex.DRAWN[1, 0], 1, 0, 0, 0)
    says(D, r'\| `(\d+)` \| 1 when the number was bound', next(i for i in range(32) if one[i] != unbound[i]))
    says(S, r'1 when the creation bound its number and 0 when it did not \(`u8` at byte (\d+)\)', next(i for i in range(32) if one[i] != unbound[i]))
    says(D, r'allows (\d+) requests a month\. A stranger tries (\d+) numbers that do not exist\. The cardholder still has (\d+)', 2, 50, 2)
    says(R, r'\| (\d+) \| version 20 and `card-numbers-design\.md` §3 to §6', 21)
    # ---- the engine
    size, most = len(one), 4 * len(one)
    says(G, r'It returns (\d+) times the number of entries', size)
    says(GS, r'SETTLE-326\*\*[^\n]*shall be (\d+) times the number of entries', size)
    for i in ('SETTLE-330', 'RUN-524'):
        says(GS, i + r'\*\*[^\n]*no multiple of (\d+) or above `(\d+) × A`', size, most)
    says(G, r'`slab_write_offset` is no multiple of (\d+) or above `(\d+) × A`', size, most)
    says(G, r'read `L` bytes from offset (\d+)', 0)
    says(G, r'\| `CARD-E-NUMBERS` \| (\d+) \| At `R >= 21`', 65)
    says(G, r'\| `CARD-E-NUMBERS` \| (\d+) \| `numbers\.bin` is shorter', 65)
    for i in ('SETTLE-330', 'SETTLE-335', 'RUN-515'):
        says(GS, i + r'\*\*[^\n]*`CARD-E-NUMBERS` \(exit code (\d+)\)', 65)
    says(GS, r'RUN-514\*\*[^\n]*`CARD-E-SINK-MISSING` \(exit code (\d+)\)', 65)
    says(G, r'(?s)### 25\.6.*?RULES_VERSIONS: \[u32; (\d+)\] = \[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, (\d+)\]', 20, 21)
    says(G, r'NUMBERS_ENTRY: usize = (\d+)', len(one))
    says(GS, r'A line that names no value of `R` holds for all (\w+)\.', 'nineteen')
    # ---- the world
    p = w.resolved
    says(W_, r'\| `early_number_permille` \| (\d+) \| `0 … ([\d,]+)` \|', 50, 1000)
    says(W_, r'with `rules_version = 21`, `early_number_permille = (\d+)`', p['early'])
    says(WS, r'WORLD-1778\*\*[^\n]*?`early_number_permille = (\d+)`', p['early'])
    recs, par, n = w.generate(p)
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2]
    m, behind = A.Model(**par), None
    for r in recs:
        first = not m.committed
        m.push(r)
        behind = m.committed // 32 if first and m.committed else behind
    entries = len(m.disk) // 32
    says(W_, r'it has ([\d,]+) records with ([\d,]+) requests\. Of these (\d+) find no account, (\d+) of them drawn by the new setting\. The file has (\d+) entries at the end, (\d+) of them behind the first CHECKPOINT',
         comma(len(recs)), comma(len(asks)), n['requests_unresolved'], n['requests_early'], entries, entries - behind)
    says(P, r'`resolved` has (\d+) barriers', sum(r[22] == 0xFF for r in recs))
    f = w.floor(p)
    half = 10**8 // 2                                       # up to there every second draw of eight digits is free
    says(W_, r'More than ([\d,]+) accounts at one issuer', comma(half))
    says(WS, r'WORLD-1776\*\*[^\n]*`\(accounts − 1\) div issuers` above ([\d,]*\d)', comma(half - 1))
    floor5 = 'five' if f['tried before its creation, both behind one commit'] >= 5 else 'fewer'
    says(WS, r'WORLD-1779\*\*[^\n]*at least (\w+) numbers', floor5)
    says(W_, r'\(`NC-GYM-CARD-WORLD-1779`\) \| (\w+) numbers or more', floor5)
    spoilt, _, i = w.mutated(p, recs, 197)
    says(W_, r'The request number becomes `([^`]*)` \|', 'N' if u(spoilt[i], 68, 4) == p['N'] else 'another')
    says(W_, r'(\w+) rules versions\.\*\*', 'Twenty')
    says(W_, r'finds a target for each \(`NC-GYM-CARD-WORLD-(\d+)`\)', 1803 if mu.together() else 'no')
    says(WS, r'find a target for each of the (\d+) kinds', len(mu.KINDS) + LATE + ENTRY)
    for name, number_ in (('DIGITS', w.DIGITS), ('EARLY', w.EARLY)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number_)
        says(WS, r'concern `%s`, number (\d+)' % name, number_)
    says(W_, r'and (\d+) and (\d+), of version 21 worlds only', w.DIGITS, w.EARLY)
    says(W_, r'and version 21 the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says(W_, r'Version 21 has the (\d+) kinds of version 20 and (\w+) more', BELOW, WORDS[len(w.KINDS)])
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', BELOW + len(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'a version 21 manifest (\w+) more \(§29\.4\)', WORDS[sum(len(l) for _, l in w.additions(p, n))])
    says(PS, r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §29\.6', min(w.KINDS), max(w.KINDS))
    says(P, r'with one of the (\w+) kinds that only version 21 has', WORDS[len(w.KINDS)])
    # ---- the proof
    d, recs = kills.aimed()
    says(P, r'vectors\.json`: (\d+) records and (\w+) CHECKPOINTs', len(recs), WORDS[sum(r[22] == 0xFF for r in recs)])
    says(P, r'so the suite has \*\*(\d+) numbers cases\*\*', len(streams))
    says(PS, r'fail if it ran other than (\d+) numbers cases', len(streams))
    says(P, r'every bit of a committed file of (\w+) entries is changed as well: (\d+) starts', 'three', 3 * 8 * len(one))
    says(P, r'the index `d2 mod (\d+)`, since a restore can have (\w+) calls more, (\d+) in all', 24, 'five', 17 + 5)
    says(PS, r'planned `restore` kill `d2 mod (\d+)`, counted', 24)
    says(P, r'\| (\d+), (\d+) \| `numbers` \|', 10, 11)
    says(PS, r'(\d+) and (\d+) `numbers`, 12', 10, 11)
    says(P, r'A write is whole when `d3` is even and torn after `\(d3 >> (\d+)\) mod length`', 1)
    says(PS, r'PROOF-2504\*\*[^\n]*`\(d3 >> (\d+)\) mod length`', 1)
    says(PS, r'killed in the `write_at` of the token\'s entry after (\d+) bytes', 17)
    says(P, r'the token\'s entry, after (\d+) bytes', 17)
    says(PS, r'number file of (\w+) entries, for each of its (\d+) bits', 'three', 3 * 8 * len(one))
    says(PS, r'a number file of (\d+), (\d+) and (\d+) bytes and a committed length of (\d+), and the fifth with (\d+) bytes and a committed length of (\d+)', 32 + 17, 64, 64, 32, 64, 64)
    table = documents()[P].split('\n## 31. ')[1].split('| Planted | Judged with | Reported |')[1].split('\n\n')[0].split('\n')[2:]
    want = [('' if known == '—' else known, got) for _, known, got, _ in c.planted_rows()]
    known = [('' if row.split('|')[2].strip() == 'egress' else {'egress, ingress': 'its ingress', 'egress, the image before': 'the image before'}[row.split('|')[2].strip()],
              row.split('|')[3].strip().replace(',', '')) for row in table]
    for k, (a, b) in enumerate(zip(known, want)):
        cells = [re.escape(x) for x in table[k].split('|')]
        says(P, (re.escape(table[k - 1]) + '\n' if k else '') + r'\|'.join(cells[:3]) + r'\| ([^|]*) \|', b[1].replace(' ', ', ') if a[0] == b[0] else 'another')
    if len(known) != len(want):
        says(P, r'(rows)', 'as many rows as planted files')
    return out


def kinds(docs):
    """What the tables of the kinds 1 to 64 and 95 to 105 name under "Breaks" is what numbers_mutations.py holds each application to."""
    err, w21 = [], docs[W_].split('**The kinds 1 to 64 and 95 to 105 at this version**')[1].split('**The kinds 65 to 94')[0]
    def numbers(cell):
        return [k for a, b in re.findall(r'(\d+)(?: to (\d+))?', cell) for k in range(int(a), int(b or a) + 1)]
    readings = [numbers(row.split('|')[2]) for row in w21.split('| Reading | Kinds |')[1].split('\n\n')[0].strip().split('\n')[1:]]
    if sorted(k for r in readings for k in r) != FIRST:
        err.append(('the readings are not of each kind once', readings))
    own = {k: set(re.findall(r'W\d+', row.split('|')[4])) for row in re.findall(r'^\| \d.*\|$', w21, re.M) for k in numbers(row.split('|')[1])}
    if sorted(own) != readings[2]:
        err.append(('the second table has other kinds', sorted(own)))
    old = {int(k): set(re.findall(r'W\d+', b)) for k, b in re.findall(r'^\| (\d+) \| `\w+` \|.*\| ([^|]*) \|$', docs[W_].split('## 29. ')[0], re.M) if int(k) in FIRST}
    for k in FIRST:
        want = set(mu.FIXED[k].split()) if k in mu.FIXED else {14: {'W9', 'W40', 'W11'}, 15: set()}.get(k)
        want = {'W14', 'W28'} if k == 19 else want           # W28 where the request was proven
        got = own.get(k) if own.get(k) and k < 95 else old.get(k)
        got = got and got - {'W23', 'W24', 'W25', 'W26', 'W27'}     # of versions 7 to 9, whose records the model does not have
        if want is not None and k != 15 and got != want:
            err.append(('kind', k, 'text', got, 'judged', want))
    print(len(old), 'kinds of the versions before,', len(own), 'with a reading of their own')
    return err


def mutants(docs):
    """The table of mutants names each misreading of numbers_check.py once, with an example that it breaks; those the invariants miss are marked."""
    table = docs[P].split('### 31.8 Mutants and allocations')[1].split('| Mutant | Caught by |')[1].split('\n\n')[0]
    rows = {k: (n, bool(miss)) for k, n, miss in re.findall(r'^\| (.*?) \| (N\d+)(\. VN1 to VN6 miss it)? \|$', table, re.M)}
    worked = {c.twelve.ten.titled(what): (n, bool(silent)) for what, n, silent in c.mutants()}
    print(len(worked), 'misreadings,', len(rows), 'rows of mutants')
    return [('mutant', k, 'text', rows.get(k), 'worked out', worked.get(k)) for k in {**rows, **worked} if rows.get(k) != worked.get(k)]


def told(docs, found):
    err = []
    for doc, pattern, want in found:
        got = re.search(pattern, docs[doc])
        if not got or got.groups() != want:
            err.append((doc, pattern[:80], 'text', got and got.groups(), 'worked out', want))
    return err


def planted(docs, found):
    n, silent = 0, []
    for doc, pattern, want in found:
        got = re.search(pattern, docs[doc])
        for k in range(1, len(want) + 1):
            a, b = got.span(k)
            old = got[k]
            new = format(int(old.replace(',', '')) + 1, ',' if ',' in old else 'd') if re.fullmatch(r'[\d,]+', old) else \
                'T%02d' % (int(old[1:]) + 1) if re.fullmatch(r'T\d+', old) else old + 'x'
            n += 1
            if not told({**docs, doc: docs[doc][:a] + new + docs[doc][b:]}, [(doc, pattern, want)]):
                silent.append((doc, pattern[:60], old))
    print(n, 'numbers and names changed, one at a time;', len(silent), 'not noticed')
    return silent


def main(cmd):
    docs = documents()
    if cmd == 'lines':
        err = lines(docs)
    elif cmd == 'facts':
        found = facts()
        print(len(found), 'places,', sum(len(f[2]) for f in found), 'numbers and names')
        err = told(docs, found) + kinds(docs) + mutants(docs)
    else:
        err = planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or ['lines'])[0]))
