"""Checks the documents of rules version 20 against the models, the world and themselves. Standard library only.

python3 entry_docs.py lines     every requirement line of the four leaves: ids unique, every cited id there, every id of version 20
                                cited by a design document, one "shall", no network's name in a specs file; each line that ends at
                                version 19 is bounded in its own words and has a counterpart that is there
python3 entry_docs.py facts     the numbers and names in the prose and tables of the documents, each worked out from code or runs
python3 entry_docs.py planted   changes each of these numbers and names in a copy of the text, one at a time: each is noticed
python3 entry_docs.py mutants   the table of mutants in proof-design.md section 19.6 is what `entry_check.py mutants` prints
python3 entry_docs.py changed COMMIT  every line of a specs file at COMMIT is here with its marker; prints the ids whose wording differs
"""
import collections
import importlib.util
import os
import re
import subprocess
import sys
import entry_check as c
import entry_examples as ex
import entry_world as w
import entry_a as A
from entry_a import u
spec = importlib.util.spec_from_file_location('docs_of_twelve', os.path.join(c.HERE, '..', 'tokens', 'tokens_docs.py'))
twelve = importlib.util.module_from_spec(spec)
spec.loader.exec_module(twelve)                             # its helpers alone are used: documents, told, planted, WORDS
documents, told, WORDS, comma = twelve.documents, twelve.told, twelve.WORDS, twelve.comma
NEW = {'RULES-ENTRY': (1, 57), 'ENGINE-OPS': (140, 148), 'ENGINE-TICK': (49, 49), 'ENGINE-SETTLE': (95, 98), 'ENGINE-RUN': (245, 249),
       'WORLD': (645, 677), 'PROOF': (1480, 1525)}
ENDS = r'`R` is (6|10|12) to 19|manifest is 12 to 19'
D, S, E, X = 'rules/entry-limits-design.md', 'rules/entry-limits-specs.md', 'rules/entry-limits-examples.md', 'rules/entry-limits-waiting-examples.md'
G, W_, P, R = 'engine/engine-design.md', 'world/world-design.md', 'proof/proof-design.md', 'rules/rules-design.md'
GS, WS, PS = 'engine/engine-specs.md', 'world/world-specs.md', 'proof/proof-specs.md'
LINE = r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$'
section = lambda text, head, end: text.split(head, 1)[1].split(end, 1)[0]


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(LINE, t, re.M)]
    text = {i: t for _, _, i, t in all_}
    err = [('twice', i) for i, n in collections.Counter(i for _, _, i, _ in all_).items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in new - set(text)]
    err += [('not in the ranges above', i) for i in text if any(i.startswith(k + '-') and int(i.rsplit('-', 1)[1]) > b for k, (_, b) in NEW.items())]
    names = '|'.join(sorted({i.split('-')[1] for i in text if i.startswith('RULES')}))
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in text]
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in text and 'ENGINE-' + m not in text]
        for k, sec in re.findall(r'`(?:\.\./)?(?:\w+/)?([\w-]+-design\.md)` §(\d+(?:\.\d+)?)', t):
            at = [v for n, v in docs.items() if n.endswith('/' + k)]    # documents of other nodes are not looked at
            err += [('no such section', f, k, sec)] * (bool(at) and not re.search(r'^#{2,3} %s[. ]' % re.escape(sec), at[0], re.M))
    own = docs[D]
    err += [('no such section of its own', n) for n in re.findall(r'(?<!` )§(\d+(?:\.\d+)?)', re.sub(r'`[^`]*\.md` (?:§[\d.]+(?: (?:to|and) )?)+', '', own)) if not re.search(r'^#{2,3} %s[. ]' % re.escape(n), own, re.M)]
    cited = {i for f, t in docs.items() if f.endswith('-design.md') for i in re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t)}
    cited |= {'RULES-ENTRY-' + n for n in re.findall(r'\b(\d{3}) ', section(own, '## 16. Specification Map', '## 17'))}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, t in all_:
        if i in new and (len(re.findall(r'\bshall\b', t)) != 1 or re.search(r'\b(should|might)\b', t) or mark != ' '):
            err.append(('form', i))
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    ended = {'PROOF-1470'}                                  # named in the prose of its part
    err += [('counterpart of PROOF-1470', '')] * ('`NC-GYM-CARD-PROOF-1470` ends at version 19, and its counterpart is `NC-GYM-CARD-PROOF-1516`' not in docs[PS])
    for f, prefix, head in ((S, 'RULES-', '## Lines that end at version 19'), (GS, '', '| Its counterpart where `R` is 20 or higher |')):
        table = re.search(r'\|---\|---\|\n((?:\|.*\n?)+)', docs[f][docs[f].index(head):])[1]
        for row in table.strip().split('\n'):
            left, right = ([m[12:] if m.startswith('NC-') else prefix + m for m in re.findall(r'`([A-Z-]+-\d+)`', cell)] for cell in row.split('|')[1:3])
            ended |= set(left)
            err += [('ends at 19 and does not say so', i) for i in left if not re.search(ENDS, text.get(i, ''))]
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 20', i) for i in right if i not in new]
    bounded = {i for i, t in text.items() if i not in new and re.search(ENDS, t)}
    err += [('bounded and in no table', i) for i in bounded ^ ended]
    print(len(all_), 'lines,', len(new), 'of version 20,', len(ended), 'end at version 19')
    return err


def facts():
    """[(document, pattern, the groups wanted)]"""
    out = []

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    base = ex.BASE
    titles = {s.split('.')[0]: s.split('\n')[0] for s in ex.sections()}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    play = lambda n: c.played(c.new_a, *ex.stream(ex.named(n)))[0]
    # ---- the parameters and what a purchase costs
    for name, key in w.RUN.items():
        v = w.ENTRY[key]
        assert v == base[name.upper()]
        top = 255 if key == 'points' else A.MOST
        says(E, r'(?s)Common to all.*?`%s = ([\d,]+)`' % name.upper(), comma(v))
        says(W_, r'\| `%s` \| ([\d,]+) \| ' % name, comma(v))
        says(D, r'\| `%s` \| ([\d,]+) \| ' % name.upper(), comma(v))
        A.Model(**{**base, name.upper(): top})
        try:
            A.Model(**{**base, name.upper(): top + 1})
        except Exception as e:
            assert str(e) == name.upper(), e
        else:
            raise SystemExit(name + ': one above the bound is accepted')
    says(D, r'`ENTRY_MAX_SWIPED` \| 50,000 \| 0 to ([\d,]+) \|', comma(A.MOST))
    says(D, r'`ENTRY_POINTS` \| 100 \| 0 to (\d+) \|', 255)
    says(D, r'fails \|\n\| 3 \| points are limited and the points used plus `1 \+ x div ([\d,]+)`', comma(A.POINT))
    says(D, r'a request of 999,999\.99 dollars costs ([\d,]+) points', comma(A.cost(A.MOST)))
    # ---- the bound
    got, one, close, month = c.figures()
    assert got == one
    dollars = lambda cents: '%s.%02d' % (comma(cents // 100), cents % 100)
    says(D, r'at most ([\d,.]+) dollars between two closes', dollars(got))
    says(D, r'nine purchases at most ([\d,]+); ten bring at most `1,000,000 − (\d+)`', comma(9 * base['ENTRY_MAX_ON_FILE']), 1_000_000 - got)
    says(D, r'The most is ([\d,]+) cents', comma(got))
    says(D, r'([\d,]+) before it and ([\d,]+) after it, ([\d,]+) within minutes', comma(got), comma(got), comma(close))
    day = base['STANDIN_DAY_SUM']
    says(D, r'([\d,]+) a day with its example limits\. In the longest cycle of (\d+) days that is ([\d,]+), together ([\d,]+) cents, about ([\d,]+) dollars',
         comma(day), (month - got) // day, comma(month - got), comma(month), comma(round(month / 100, -2).__trunc__()))
    says(D, r'bring him (\d+) cents in one window', 64 // 4)
    # ---- the hard cap
    years = c.year()
    (n, x), _, (n30, x30), (n1, x1) = years
    assert years[0] == years[1]
    says(D, r'\*\*(\d+) approvals and ([\d,]+) dollars in a year of (\d+) days\*\*', n, comma(x // 100), 366)
    says(D, r'`1 \+ \(365 − 7\) div 8 = (\d+)` holds that end, and one more', 1 + (365 - 7) // 8)
    assert n == 1 + (365 - 7) // 8 + 1
    says(D, r'With holds of 30 days it is (\d+) approvals and ([\d,]+) dollars; with holds of 1 day, (\d+) and ([\d,]+)\.', n30, comma(x30 // 100), n1, comma(x1 // 100))
    says(D, r'exactly after 7 days would give at most (\d+)', -(-366 // 7))
    # ---- the answers: the table of section 4, from E13
    order = ['route', 'token', 'card number', 'not open', 'presentation', 'request limit', 'ceiling', 'control', 'funds']
    code = lambda *why: ex.pair(c.new_a, set(why))[0]
    want = []
    for i, k in enumerate(order):
        want.append(code(k))
        for b in order[i + 1:]:
            assert k == 'token' and b in ('card number', 'control') or code(k, b) == want[-1], (k, b)
    says(D, r'\| \| \| Code \| Tested by \|\n\|---\|---\|---\|---\|\n' + ''.join(r'\| \d+ \|[^|\n]*\| (\d+) \|[^|\n]*\|\n' for _ in range(10)), *want, code())
    for doc in (D, R):
        says(doc, r'code (\d+), `DECLINED_ENTRY`', A.DECLINED_ENTRY)
    says(G, r'pub const DECLINED_ENTRY: u8 = (\d+);', A.DECLINED_ENTRY)
    # ---- what comes back: the table of section 5.2, and the stops
    left = lambda n, slot=1: play(n).slot(slot).card_left
    says(D, r'\| charged 60 \| (\d+) \| (E\d+) \|', left('E19', 2) // 100, *named('A lower charge'))
    says(D, r'\| charged 105 \| −(\d+); no cent', -left('E20', 2) // 100)
    says(D, r'charged 60 \| (\d+): nothing says which number was used \| (E\d+) \|', left('E29') // 100, *named('No record leg'))
    for lo in (D, GS):
        says(lo, r'−(2,147,483,648)', comma(-A.LOWEST))
    top = 99_999_999
    low = top - 23 * top
    says(D, r'−([\d,]+) would read as \+([\d,]+)\.', comma(-low), comma(low + 2**32))
    for pattern, *words in ((r'does not hinder a cheaper one after it \((E\d+)\)', 'One point too many'), (r'taken in wider numbers \((E\d+)\)', 'A cost above'),
                            (r'it is declined \((E\d+)\)', 'A number that was passed'), (r'the account is not open \((E\d+)\)', 'Declined, and the points'),
                            (r'outside these limits\*\* \((E\d+)\)', 'A late issuer'), (r'nothing else does \((E\d+)\)', 'The close of a cycle'), (r'are in the image \((E\d+)\)', 'A kill between'),
                            (r'on file reach it \((E\d+)\)', 'The most that'), (r'confirmed online purchase go on \((E\d+)\)', 'A hundred requests'), (r'(E\d+) has the answer and the points', 'Every pair'),
                            (r'nothing of a virtual card \((E\d+)\)', 'Refused by a ceiling'), (r'counts the request\*\* \((E\d+)\)', 'The request limit'),
                            (r'which is right \((E\d+), first account\)', 'The charge comes first'), (r'its amount moves all the same \((E\d+)\)', 'A card that has ended'),
                            (r'where a stop is reached \((E\d+)\)', 'The lowest value'), (r'limited like the card itself \((E\d+)\)', 'Tokens'), (r'authentication was confirmed \((E\d+)\)', 'A charge and an end')):
        says(D, pattern, *named(*words))
    says(D, r'the hold ends \| 150 \((E\d+)\)', *named('Legs that contradict'))
    rows = re.findall(r'AUTH 1: `card_left` ([\d,]+); AUTH 2: `card_left` ([\d,]+) \|', ex.named('E27'))    # the models hold the example to it
    says(D, r'the hold ends \| (\d+) \(E27\) \|\n\|[^\n]*\| (\d+) \(E27\) \|', *(int(v.replace(',', '')) // 100 for v in rows[-1]))
    for pattern, word in ((r'purchase of the cycle \((E\d+)\)', 'A hundred requests'), (r'contradict each other \| \*\*False\*\* \((E\d+)\)', 'Legs that'), (r'made good \| \*\*False\*\* \((E\d+)\)', 'No record leg'),
                          (r'by rule: (E\d+), and one charge above', 'A hold that ends')):
        says(P, pattern, *named(word))
    # ---- lists
    says(G, r'(?s)### 13\.4.*?RULES_VERSIONS: \[u32; (\d+)\] = \[1, 2, 3, 4, 5, 6, 10, 12, (\d+)\]', 9, 20)
    says(G, r'PRESENTATION_VIRTUAL_CARD: u8 = (\w+);', '0x%x' % A.MARK)
    says(G, r'pub fn entry_points\(&self\) -> u8;\s+// (\d+)', 39)
    house = [int(x) for x in re.findall(r'^\| HR-E(\d+) \|', documents()[D], re.M)]
    says(R, r'HR-E1 to HR-E(\d+) in `entry-limits-design\.md`', max(house) if house == list(range(1, len(house) + 1)) else 'a gap')
    # ---- the world
    says(W_, r'have five run parameters more, and (\w+) settings', WORDS[len(w.LINES)])
    bounds = dict(stolen_permille=(0, 1000), stolen_large_permille=(0, 1000), stolen_requests_max=(1, 200), stolen_gap_max_s=(1, 86_400), reusable_limit_factor=(1, 10))
    for name, key in w.LINES.items():
        says(W_, r'\| `%s` \| (\d+) \| `(\d+) … ([\d,]+)` \|' % name, w.ENTRY[key], bounds[name][0], comma(bounds[name][1]) if bounds[name][1] > 9_999 else bounds[name][1])
    other = {k: v for k, v in (('hold_days', 'hold'), ('uncleared_permille', 'uncleared'), ('number_misuse_permille', 'misuse'), ('credential_ended_permille', 'ended'), ('number_use_permille', 'use'))}
    for name, key in {**w.RUN, **w.LINES, **other}.items():
        says(W_, r'(?s)### 17\.2.*?`%s = (\d+)`' % name, w.limited[key])
        says(WS, r'WORLD-651\*\*[^\n]*?`%s = (\d+)`' % name, w.limited[key])
    differs = {k for k in w.limited if w.limited[k] != {**w.tw.credentialed, **w.ENTRY}.get(k)}
    assert differs <= {'R', *w.RUN.values(), *w.LINES.values(), *other.values()}, differs
    recs, par, n = w.generate(w.limited)
    fl = w.floor(w.limited)
    asks = sum(1 for r in recs if r[22] == 1 and u(r, 20, 2) == 2)
    says(W_, r'It has ([\d,]+) records with ([\d,]+) requests, (\d+) of them by thieves; (\d+) requests get code 11', comma(len(recs)), comma(asks), n['requests_stolen'], fl['codes']['code 11'])
    added = sum(len(l) for _, l in w.additions(w.limited, n))
    says(W_, r'the lines of version 12, and (\w+) more\. The five run parameters stand directly after `(\w+)`, the five settings directly after `(\w+)`',
         WORDS[added], *[a for a, _ in w.additions(w.limited, n)][:2])
    says(W_, r'\*\*Version 20 additions\.\*\* (\w+) lines more', WORDS[added].capitalize())
    says(W_, r'and one of version 20 again (\w+) more', WORDS[added])
    for name, number_ in (('THEFT', w.THEFT), ('TRIES', w.TRIES)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number_)
        says(WS, r'`%s`, number (\d+)' % name, number_)
    says(W_, r'and (\d+) and (\d+) those of version 20', w.THEFT, w.TRIES)
    says(W_, r'and version 20 the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says(W_, r'Version 20 has the (\d+) kinds of version 12 and (\w+) more', min(w.KINDS) - 1, WORDS[len(w.KINDS)])
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', max(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'\| 87 \|[^\n]*?\| (\d+) copies of both legs', w.FLOOD)
    says(W_, r'`([\d,]+) \+ i` as candidate', comma(w.FIRST_TRY))
    says(PS, r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §17\.6', min(w.KINDS), max(w.KINDS))
    says(P, r'with one of the (\w+) kinds that version 12 does not have', WORDS[len(w.KINDS)])
    # ---- the proof
    streams = [n for n in titles if n not in ex.SPECIAL]
    older = [n for n in streams if ex.stream(ex.named(n))[0]['R'] == 12]
    says(P, r'(E\d+) and (E\d+) are tables of pairs and of parameters', *sorted(ex.SPECIAL))
    says(P, r'one stream each, (E\d+) at rules version 12 and all others at 20, so the suite has \*\*(\d+) entry cases\*\*', *older, len(streams))
    says(PS, r'fail if it ran other than (\d+) entry cases', len(streams))
    says(PS, r'examples (E\d+) to (E\d+) and (E\d+) to (E\d+) of', *[n for n in streams if 'E%02d' % (int(n[1:]) - 1) not in streams or 'E%02d' % (int(n[1:]) + 1) not in streams])
    sign = lambda v, size: comma(v - (1 << 8 * size) if v >> 8 * size - 1 and size == 4 else v).replace('-', '−')
    fields = {(39, 1): 'entry_points', (56, 4): 'card_left', (1, 1): 'presentation', (49, 1): 'response'}
    for name, (slot, off, size, v), known, want in c.PLANTED:
        x = play(name)
        says(P, r'\| (%s) \| (%d), `(%s)` \| ([−\d,]+) \| (%s) \| %s \| (VE\d) \|' % (name, slot, fields[off, size], sign(v, 4), {'': '—', 'the ingress': 'its ingress'}[known]),
             name, slot, fields[off, size], sign(u(x.slot(slot).b, off, size), size), sign(v, 4), want)
    return out


def mutants(docs):
    """The table of mutants names each misreading of entry_check.py once, with an example that it breaks; those the invariants miss are marked."""
    table = section(docs[P], '### 19.6 Mutants and allocations', '### 19.7').split('| Mutant | Caught by |')[1].split('\n\n')[0]
    rows = {k: (n, bool(miss)) for k, n, miss in re.findall(r'^\| (.*?) \| (E\d+)(\. The invariant checker misses it)? \|$', table, re.M)}
    worked = {c.titled(what): (n, silent) for what, n, silent in c.mutants()}
    print(len(worked), 'misreadings,', len(rows), 'rows of mutants')
    return [('mutant', k, 'text', rows.get(k), 'worked out', worked.get(k)) for k in {**rows, **worked} if rows.get(k) != worked.get(k)]


def changed(docs, commit):
    err, n = [], 0
    now = {i: (mark, t) for f, text in docs.items() if f.endswith('-specs.md') for mark, i, t in re.findall(LINE, text, re.M)}
    for f in (f for f in docs if f.endswith('-specs.md')):
        got = subprocess.run(['git', '-C', twelve.ROOT, 'show', commit + ':./' + f], capture_output=True)
        for mark, i, t in re.findall(LINE, got.stdout.decode(), re.M):
            n += 1
            if i not in now or now[i][0] != mark:
                err.append(('gone, or with another marker', i))
            elif now[i][1] != t:
                print('  ', i)
    print(n, 'lines at', commit)
    return err


def main(cmd, *arg):
    docs = documents()
    if cmd == 'lines':
        err = lines(docs)
    elif cmd == 'facts':
        found = facts()
        print(len(found), 'places,', sum(len(f[2]) for f in found), 'numbers and names')
        err = told(docs, found)
    elif cmd in ('mutants', 'changed'):
        err = globals()[cmd](docs, *arg)
    else:
        err = twelve.planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main(*(sys.argv[1:] or ['lines'])))
