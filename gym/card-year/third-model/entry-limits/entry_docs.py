"""Checks the documents of rules version 20 against the models, the world and themselves. Standard library only.

python3 entry_docs.py lines     every requirement line of the four leaves: ids unique, every cited id there, every id of version 20
                                cited by a design document, one "shall", no network's name in a specs file; each line that ends at
                                version 19 is bounded in its own words and has a counterpart that is there
python3 entry_docs.py facts     the numbers and names in the prose and tables of the documents and in the requirement lines, each worked out from
                                code or runs, or held to the design document that says the same
python3 entry_docs.py planted   changes each of these numbers and names in a copy of the text, one at a time: each is noticed
python3 entry_docs.py mutants   the table of mutants in proof-design.md section 30.6 is what `entry_check.py mutants` prints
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
NEW = {'RULES-ENTRY': (1, 64), 'ENGINE-OPS': (421, 431), 'ENGINE-TICK': (271, 271), 'ENGINE-SETTLE': (301, 304), 'ENGINE-RUN': (491, 495),
       'WORLD': (1671, 1705), 'PROOF': (2391, 2439)}
NEXT = {'ENGINE-OPS': 451, 'ENGINE-SETTLE': 321, 'ENGINE-RUN': 511, 'WORLD': 1771, 'PROOF': 2471}    # where the block of the next version begins
ENDS = r'`R` is (6|10|12|17) to 19|`R` is 18 or 19|`R` is 19 or lower|manifest is 1[27] to 19'
D, S, E = 'rules/entry-limits-design.md', 'rules/entry-limits-specs.md', 'rules/entry-limits-examples.md'
G, W_, P, R = 'engine/engine-design.md', 'world/world-design.md', 'proof/proof-design.md', 'rules/rules-design.md'
Q = 'decisions/entry-limits.md'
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
    err += [('not in the ranges above', i) for i in text if any(i.startswith(k + '-') and b < int(i.rsplit('-', 1)[1]) < NEXT.get(k, 9999) for k, (_, b) in NEW.items())]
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
    ended = set()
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
    says(D, r'([\d,]+) a day with its example limits\. In the longest cycle of (\d+) days that is ([\d,]+), together ([\d,]+) cents, ([\d,.]+) dollars',
         comma(day), (month - got) // day, comma(month - got), comma(month), dollars(month))
    both, many = c.thief_at_a_close()
    says(D, r'([\d,]+) by points, and stand-in\'s ([\d,]+) on each side of midnight\. Together ([\d,]+) cents, ([\d,.]+) dollars, in (\d+) approvals', comma(close), comma(day), comma(both), dollars(both), many)
    says(Q, r'up to ([\d,.]+) in a cycle, and ([\d,.]+) within minutes', dollars(month), dollars(both))
    says(D, r'They bring the thief (\d+) cents', sum(u(r, 24, 8) == 1 for r in play('E04').egress))
    # ---- the numbers a stranger may send
    assert c.lockout()
    reach = A.WINDOW
    ends = lambda n: len(range(reach - 1, n, reach))
    says(D, r'its number is `network_next \+ (\d+)` or more', reach)
    says(D, r'may leap over at most (\w+) numbers\.\*\* `card\.network` drops one whose number is `network_next \+ (\d+)` or more \((E\d+), (E\d+)\)', WORDS[reach - 1], reach, *named('Sixteen numbers and one', 'The last number of the run'))
    says(D, r'is declined with code (\d+) when the window passes it', play('E36').approval(0, 17).response)
    says(D, r'among those that arrive after them \((E\d+)\)', *named("Sixteen of the cardholder's own"))
    says(D, r'with `N` 256 it takes (\d+) requests, with 2,048 it takes (\d+)\.', ends(256), ends(2_048))
    says(D, r'one for every (\w+) numbers that are left, within minutes[^\n]*\| (E\d+) \|', 'sixteen' if reach == 16 else reach, *named('What a stranger still'))
    says(D, r'one request with the last number of the run \| answered \| answered \| answered \| (E\d+) \|', *named('The last number of the run'))
    says(D, r'\| HR-E12 \| A request without a proof leaps over (\w+) numbers at most', WORDS[reach - 1])
    says(Q, r'That is (\d+) requests with the 256 numbers of a run by default, and (\d+) in a year', ends(256), ends(2_048))
    says(Q, r'numbers that are left: (\d+), or (\d+) in a year', ends(256), ends(2_048))
    says(Q, r'without a proof may leap over \| (\d+) \|', reach - 1)
    # ---- what an outage does to an honest cardholder, and a stranger to his own numbers
    lost = {(h, p): got for h, p, got in c.outages()}
    says(D, r'At 2,048 requests a year sixteen fall in ([\d.]+) days', round(16 * 366 / 2_048, 1))
    says(D, r'an outage of 24 hours brings (none) to the drop, one of 48 hours (\d+), and one of 96 hours (\d+), with (\d+) purchases dropped', 'none' if not lost[24, 61][0] else lost[24, 61][0], lost[48, 61][0], *lost[96, 61][:2])
    says(D, r'After an outage of 96 hours (\d+) of (\d+) such accounts get no answer', lost[96, 0][2], 400)
    fill = lambda k: c.chips(lambda m, h: range(1, k + 1) if h == 1 else ())[1]
    says(D, r'after (\d+) more purchases without an answer all is as before', fill(16))
    says(D, r'after (\d+) more purchases without an answer, (\d+) days at 2,048 a year', fill(100), round(fill(100) * 366 / 2_048))
    says(Q, r'silence that hour and the cardholder\'s (\d+) purchases after it', fill(16))
    says(Q, r'his next (\d+) purchases after that hour get no answer, by chip or phone either, which is (\d+) days', fill(100), round(fill(100) * 366 / 2_048))
    # ---- every order of one approval's legs
    o = c.orders()
    says(D, r'Of ([\d,]+) orders of the legs of one approval with up to two charges, the chosen rule leaves the right amount in (\d+) and the rejected one in (\d+)\. The chosen one is nearer to what was used in (\d+) and farther from it in (none), and it leaves too much in (\d+) and not in (\d+)\. It is not exact: (\d+) are wrong',
         comma(o['orders']), o['chosen', 'exact'], o['arrived', 'exact'], o['nearer'], o['farther'] or 'none', o['chosen', 'too much'], o['arrived', 'too much'], o['orders'] - o['chosen', 'exact'])
    # ---- options of the decision page
    sixty = c.taken([100_000] * 60)
    says(Q, r'They take ([\d,]+), and no division of the points brings ([\d,]+)', comma(sixty // 100), comma(base['ENTRY_POINTS'] * A.POINT // 100))
    assert got < base['ENTRY_POINTS'] * A.POINT
    # ---- the hard cap
    years = c.year()
    (n, x), _, (n30, x30), (n1, x1) = years
    assert years[0] == years[1]
    says(D, r'\*\*(\d+) approvals and ([\d,]+) dollars in a year of (\d+) days, as long as', n, comma(x // 100), 366)
    says(Q, r'takes (\d+) times the limit in a year without reversals', n)
    says(Q, r'\*\*([\d,]+) charged\*\*', comma(x // 100))
    (_, l12), (sum20, l20) = c.billed()
    says(D, r'are ([\d,]+) dollars on a card of 100', comma(sum20 // 100))
    says(D, r'with −([\d,]+) left; version 12 still has ([\d.]+) to give', comma(-l20 // 100), dollars(l12))
    says(Q, r'has no bound: ([\d,]+) dollars in an hour on a card of 100', comma(sum20 // 100))
    says(D, r'`1 \+ \(365 − 7\) div 8 = (\d+)` holds that end, and one more', 1 + (365 - 7) // 8)
    assert n == 1 + (365 - 7) // 8 + 1
    says(D, r'With holds of 30 days it is (\d+) approvals and ([\d,]+) dollars; with holds of 1 day, (\d+) and ([\d,]+)\.', n30, comma(x30 // 100), n1, comma(x1 // 100))
    says(D, r'exactly after 7 days would give at most (\d+)', -(-366 // 7))
    # ---- the answers: the table of section 4, from E13
    order = ['route', 'token', 'card number', 'not open', 'request limit', 'ceiling', 'control', 'funds']
    code = lambda *why: ex.pair(c.new_a, set(why))[0]
    want = []
    for i, k in enumerate(order):
        want.append(code(k))
        for b in order[i + 1:]:
            assert k == 'token' and b in ('card number', 'control') or code(k, b) == want[-1], (k, b)
    says(D, r'\| \| \| Code \| Tested by \|\n\|---\|---\|---\|---\|\n' + ''.join(r'\| \d+ \|[^|\n]*\| (\d+) \|[^|\n]*\|\n' for _ in range(9)), *want, code())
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
                            (r'on file reach it \((E\d+)\)', 'The most that'), (r'are past the stranger\'s \((E\d+)\)', 'A hundred requests'), (r'(E\d+) has the answer and the points', 'Every pair'),
                            (r'nothing of a virtual card \((E\d+)\)', 'Refused by a ceiling'), (r'counts the request\*\* \((E\d+)\)', 'The request limit'),
                            (r'which is right \((E\d+), first account\)', 'The charge comes first'), (r'20 are left and not 5 \((E\d+)\)', 'A step between'), (r'E24, second account; (E\d+)\)', 'A higher charge before'), (r'its amount moves all the same \((E\d+)\)', 'A card that has ended'),
                            (r'where a stop is reached \((E\d+)\)', 'The lowest value'), (r'limited like the card itself \((E\d+)\)', 'Tokens'), (r'authentication was confirmed \((E\d+)\)', 'A charge and an end')):
        says(D, pattern, *named(*words))
    says(D, r'the hold ends \| 150 \((E\d+)\)', *named('Legs that contradict'))
    rows = re.findall(r'AUTH 1: `card_left` ([\d,]+); AUTH 2: `card_left` ([\d,]+) \|', ex.named('E27'))    # the models hold the example to it
    says(D, r'the hold ends \| (\d+) \(E27\) \|\n\|[^\n]*\| (\d+) \(E27\) \|', *(int(v.replace(',', '')) // 100 for v in rows[-1]))
    for pattern, word in ((r'purchase of the cycle \((E\d+)\)', 'A hundred requests'), (r'contradict each other \| \*\*False\*\* \((E\d+)\)', 'Legs that'), (r'made good \| \*\*False\*\* \((E\d+)\)', 'No record leg'),
                          (r'by rule: (E\d+), and one charge above', 'A hold that ends'), (r'for as long as he goes on \((E\d+)\)', 'What a stranger still')):
        says(P, pattern, *named(word))
    # ---- lists
    says(G, r'(?s)### 24\.4.*?RULES_VERSIONS: \[u32; (\d+)\] = \[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, (\d+), 21\]', 20, 20)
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
        says(W_, r'(?s)### 28\.2.*?`%s = (\d+)`' % name, w.limited[key])
        says(WS, r'WORLD-1677\*\*[^\n]*?`%s = (\d+)`' % name, w.limited[key])
    differs = {k for k in w.limited if w.limited[k] != {**w.tw.credentialed, **w.ENTRY}.get(k)}
    assert differs <= {'R', *w.RUN.values(), *w.LINES.values(), *other.values()}, differs
    recs, par, n = w.generate(w.limited)
    fl = w.floor(w.limited)
    asks = sum(1 for r in recs if r[22] == 1 and u(r, 20, 2) == 2)
    says(W_, r'it has ([\d,]+) records with ([\d,]+) requests, (\d+) of them by thieves, and (\d+) requests get code 11', comma(len(recs)), comma(asks), n['requests_stolen'], fl['codes']['code 11'])
    added = sum(len(l) for _, l in w.additions(w.limited, n))
    says(W_, r'the lines of version 18, and (\w+) more, so that[^\n]*? The five run parameters stand directly after `(\w+)`[^\n]*?, the five settings directly after `(\w+)`',
         WORDS[added], *[a for a, _ in w.additions(w.limited, n)][:2])
    says(W_, r'\*\*Version 20 additions\.\*\* (\w+) lines more', WORDS[added].capitalize())
    says(W_, r'a version 20 manifest (\w+) more', WORDS[added])
    for name, number_ in (('THEFT', w.THEFT), ('TRIES', w.TRIES)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number_)
        says(WS, r'`%s`, number (\d+)' % name, number_)
    says(W_, r'(\d+) and (\d+), of version 20 worlds and higher', w.THEFT, w.TRIES)
    says(W_, r'version 20 the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    rows = len(re.findall(r'^\| \d+ \| `\w+` \|', documents()[W_], re.M))
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', rows)
    says(W_, r'the first (\d+) for 18, the first (\d+) for 20', rows - 9 - len(w.KINDS), rows - 9)    # nine are of version 21
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'\| 190 \|[^\n]*?\| (\d+) copies of both legs', w.FLOOD)
    says(W_, r'`([\d,]+) \+ i` as candidate', comma(w.FIRST_TRY))
    says(PS, r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §28\.6', min(w.KINDS), max(w.KINDS))
    late, marked, asked_, bare = w.reach(w.limited, 1)
    says(W_, r'Of its (\d+) targets in `limited`, (\d+) are clearings of marked approvals', late, marked)
    says(W_, r'Of its ([\d,]+) targets ([\d,]+) are claimed', comma(asked_), comma(bare))
    says(P, r'each of the (\w+) that version 18 does not have, applied three', WORDS[len(w.KINDS)])
    # ---- the proof
    streams = [n for n in titles if n not in ex.SPECIAL]
    older = [n for n in streams if ex.stream(ex.named(n))[0]['R'] == 12]
    says(P, r'(E\d+) and (E\d+) are tables of pairs and of parameters', *sorted(ex.SPECIAL))
    says(P, r'one stream each, (E\d+) at rules version 12 and all others at 20, so the suite has \*\*(\d+) entry cases\*\*', *older, len(streams))
    says(PS, r'fail if it ran other than (\d+) entry cases', len(streams))
    says(PS, r'examples (E\d+) to (E\d+), (E\d+) to (E\d+) and (E\d+) to (E\d+) of', *[n for n in streams if 'E%02d' % (int(n[1:]) - 1) not in streams or 'E%02d' % (int(n[1:]) + 1) not in streams])
    sign = lambda v, size: comma(v - (1 << 8 * size) if v >> 8 * size - 1 and size == 4 else v).replace('-', '−')
    fields = {(39, 1): 'entry_points', (56, 4): 'card_left', (1, 1): 'presentation', (49, 1): 'response'}
    for name, (slot, off, size, v), known, want in c.PLANTED:
        x = play(name)
        says(P, r'\| (%s) \| (%d), `(%s)` \| ([−\d,]+) \| (%s) \| %s \| (VE\d) \|' % (name, slot, fields[off, size], sign(v, 4), {'': '—', 'the ingress': 'its ingress'}[known]),
             name, slot, fields[off, size], sign(u(x.slot(slot).b, off, size), size), sign(v, 4), want)
    return out + requirements()


def requirements():
    """What the requirement lines of version 20 state: from the layouts and constants of the models, and from short runs of model A."""
    out = []
    docs = documents()
    text = {i: (f, t) for f, whole in docs.items() if f.endswith('-specs.md') for _, i, t in re.findall(LINE, whole, re.M)}
    new = ['%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)]

    def says(i, pattern, *want):
        i = 'RULES-ENTRY-' + i if i.isdigit() else i
        out.append((text[i][0], r'NC-GYM-CARD-%s\*\*[^\n]*?%s' % (i, pattern), tuple(str(x) for x in want)))
    # ---- from which version on, and every field with its type and place
    for i in new:
        t = text[i][1]
        for start, below in ((r'Where (?:the run parameter )?`R` is', '055'), (r'Where the rules version (?:of the manifest )?is', 'PROOF-2397 PROOF-2429 PROOF-2430')):
            if re.match(start + r' \d+ or', t):
                says(i, r'— ' + start + r' (\d+) or (\w+)', *((19, 'lower') if i.endswith(below) else (20, 'higher')))
            elif re.match(start + r' below', t):
                says(i, r'— ' + start + r' below (\d+)', 20)
        for k, g in enumerate(re.finditer(r'`(AUTH|APPROVAL|LEDGER)\.(\w+)` \(`(\w+)` at byte (\d+)\)', t)):
            o, size, sign = {**A.F[g[1]], 'token_1': (48, 4, 0), 'token_2': (52, 4, 0), 'card_word': (60, 4, 0)}[g[2]]
            says(i, r'(?:`(?:AUTH|APPROVAL|LEDGER)\.\w+` \(`\w+` at byte \d+\)[^\n]*?){%d}`(AUTH|APPROVAL|LEDGER)\.(\w+)` \(`(\w+)` at byte (\d+)\)' % k, g[1], g[2], 'ui'[bool(sign)] + str(8 * size), o)
        for k, g in enumerate(re.finditer(r'`(\w+)` \(`(u\d+)` at record byte (\d+)\)', t)):
            says(i, r'(?:`\w+` \(`u\d+` at record byte \d+\)[^\n]*?){%d}`\w+` \(`(u\d+)` at record byte (\d+)\)' % k,
                 *{'secondary_value': ('u64', 32), 'answer_ms': ('u32', 80), 'merchant': ('u32', 72), 'entry_mode': ('u8', 84), 'evidence': ('u8', 85)}[g[1]])
    # ---- the parameters
    base, H = ex.BASE, 3_600 * 10**9
    for i, words in (('001', r'is in `0 \.\.= ([\d,]+)` and `ENTRY_POINTS` is in `0 \.\.= (\d+)`'), ('002', r'is above ([\d,]+) or `ENTRY_POINTS` is above (\d+),'),
                     ('ENGINE-RUN-493', r'are at most ([\d,]+) and `ENTRY_POINTS` is at most (\d+),')):
        says(i, words, comma(A.MOST), 255)                  # facts() tries both sides of each
    # ---- one account, some requests: what is approved, what is used
    def play(*rows, card=None, limit=None, opened=True, **par):
        m = c.new_a({**base, 'N': 200, **par})
        if opened:
            m.push(A.OPENACC(1, par.pop('credit', 1_000_000), 15, m.OPEN_NS))
        if card:
            m.push(A.CREDENTIAL(1, 3, m.OPEN_NS, 4, 3, 0, card))
        if limit:
            m.push(A.LIMIT(1, limit, m.OPEN_NS))
        did = []
        for n, x, mode, *more in rows:
            r = A.DECIDE(1, m.P0 + n, x, m.START_NS, answer_ms=more[0] if more else 0, merchant=77, mcc=5411, issuer=1)
            r = A.carrying(r, 3) if card and mode > 3 else r
            did.append(m.push(A.shown(r, mode, 0, 'good' if mode == 1 else None)))
        return m, did
    says('006', r'cost of a limited request `1 \+ x div ([\d,]+)`, on integers that hold every such value up to ([\d,]+) exactly', comma(A.POINT), comma(A.cost(A.MOST)))
    top = base['ENTRY_MAX_ON_FILE']
    at, over = play((0, top, 5))[1] == ['code 1'], play((0, top + 1, 5))[1] == ['code 11']
    says('007', r'`x` is (.*?) it, the request shall (\w+) the entry test', 'greater than' if at and over else 'at least', 'fail' if over else 'pass')
    fits = play((0, 1, 5), (1, 1, 5), ENTRY_POINTS=2)[1] == ['code 1'] * 2 and play((0, 1, 5), (1, 10_000, 5), ENTRY_POINTS=2)[1][1] == 'code 11'
    says('009', r'before the record\) is (.*?) `ENTRY_POINTS`, the request shall (\w+)', 'greater than' if fits else 'at least', 'fail')
    says('010', r'to its ceiling and a sum equal to `ENTRY_POINTS` (\w+)', 'included' if at and fits else 'excluded')
    same, less = play((5, 1, 5), (6, 1, 5))[1][1] == 'code 1', play((5, 1, 5), (5 - 1, 1, 5))[1][1] == 'code 11'
    says('008', r'has `n (\S+) network_next`', '<' if same and less else '<=')
    says('011', r'also when `i >= (\d+)`', 16 if play(*[(n, 1, 5) for n in range(17)])[0].auth(0).entry_points == 17 else 'never')
    says('012', r'given response code (\d), (\d), (\d), (\d) or (\d+), or no code', *sorted((2, 3, 5, 9, A.DECLINED_CONTROL)))
    names = dict(ENTRY=A.DECLINED_ENTRY, CONTROL=A.DECLINED_CONTROL)
    shut = play((0, top + 1, 5), opened=False)[1] == ['code 3']
    says('016', r'`AUTH\.status` \(`u8` at byte 0\) is (\d) and the limit test takes the request as (\w+) the limit[^\n]*?use (\d+) \(`DECLINED_(\w+)`\)', int(shut),
         'within' if play((0, 1, 5), (1, top + 1, 5), limit=1)[1][1] == 'code 5' else 'above', names['ENTRY'], 'ENTRY')
    says('017', r'has kind (\d) or (\d) and a merchant other[^\n]*?use (\d+) \(`DECLINED_(\w+)`\)', A.REUSABLE_LOCKED, A.SINGLE_LOCKED, names['CONTROL'], 'CONTROL')
    says('018', r'response code \((\d), (\d), (\d) or (\d)\), an `x` equal to `card_left` (\w+)', 1, 2, 3, 5, 'included' if play((0, 100, 5), card=100)[1] == ['code 1'] else 'excluded')
    for i in ('019', '021', '022'):
        says(i, r'when response code (\d+) is', names['ENTRY'])
    says('020', r'gives \((\d+) to 7 or 9 to (\d+)\) into', 1, names['ENTRY'])
    says('037', r'for 0 to 7, 9, (\d+), 12 and 15, or as (\d+) `DECLINED_(\w+)`', names['CONTROL'], names['ENTRY'], 'ENTRY')
    says('045', r'as VF2 takes it, is (\d+),', names['ENTRY'])
    m = play((5, top + 1, 5))[0].auth(0)
    says('022', r'the greater of its value and `(n(?: \+ \d+)?)`', 'n + %d' % (m.window_next - 5) if m.window_next == m.network_next != 5 else 'n')
    # ---- the cycle, the mark, what comes back
    said = lambda name: c.played(c.new_a, *ex.stream(ex.named(name)))[0]
    says('024', r'`AUTH\.entry_points` \(`u8` at byte 39\) of `auth\(a\)` to (\d+)\.', c.played(c.new_a, *ex.stream(ex.named('E10').split('| 2 Jan 00:30')[0]))[0].auth(0).entry_points)
    says('026', r'that byte (\d+) is `AUTH\.entry_points`[^\n]*? and bytes (\d+) to (\d+) are `AUTH\.card_left`', 39, 56, 59)
    says('027', r'has bit (\d) clear[^\n]*?`entry_mode \+ (\d+) × code \+ (\d+) × result`[^\n]*?\(1 (\w+), 2 (\w+)\), plus (\d+) when the record carries a number of class (\d) and `APPROVAL\.(\w+)`',
         0, 8, 32, 'proven', 'claimed', A.MARK, A.CARD, 'posted')
    says('028', r'except bit (\d) of', A.MARK.bit_length() - 1)
    ended, posted = said('E21').auth(0).card_left, said('E19').auth(1).card_left
    says('029', r'with the outcome `(\w+)`, the (\w+) rule, the release rule or the (\w+) rule to a marked', 'OPEN', 'post' if posted == 4_000 else '-', 'expiry' if ended == 2_000 else '-')
    says('031', r'whose `APPROVAL\.state` \(`u8` at byte 48\) is not (\d) \(`PENDING`\)', A.PENDING)
    first = c.new_a({**base, 'HOLD_DAYS': 1, 'ENTRY_POINTS': 0})    # at the highest value the first approval gives back and the second takes more
    leg = lambda f, n, x, t: A.shown(A.carrying(f(1, first.P0 + n, x, t, merchant=77, mcc=5411, issuer=1), 3), 5, 0, None)
    t0 = first.START_NS
    for r in (A.OPENACC(1, A.MOST, 15, t0 - H), A.CREDENTIAL(1, 3, t0 - H, 4, 3, 0, A.MOST), leg(A.DECIDE, 0, 1, t0), leg(A.RECORD, 0, 5_000, t0), leg(A.DECIDE, 1, 1, t0), leg(A.RECORD, 1, 1, t0),
              A.TICK(t0 + H), A.CLEAR(1, first.P0 + 1, 9_000, t0 + 47 * H, issuer=1), A.TICK(t0 + 48 * H)):
        first.push(r)
    order = {A.MOST - 8_999: 'ascending', A.MOST - 4_001: 'descending'}[first.auth(0).card_left]
    says('032', r'first, in (\w+) request number, and then those of `ENTRY-029`, in (\w+) request number, one (\w+) for each approval, and after each addition replace a value below −([\d,]+) by −([\d,]+) and one above ([\d,]+) by ([\d,]+)\.',
         order, order, 'sum' if said('E42').auth(0).card_left == 99_995_898 else 'addition', comma(-A.LOWEST), comma(-A.LOWEST), comma(A.MOST), comma(A.MOST))
    says('034', r'when the state in it is (\d)', parts_state(said('E22')))
    says('ENGINE-SETTLE-303', r'store −([\d,]+) for a result below that and ([\d,]+) for one above', comma(-A.LOWEST), comma(A.MOST))
    says('ENGINE-SETTLE-302', r'in (\w+) order of request numbers, and then one (\w+) for each marked approval, in (\w+) order', order, 'sum', order)
    # ---- bytes and invariants
    says('038', r'of (\d) to (\d), 7 to (\d+) or 13 to 15 \(8, 13 and 14, which', 2, 5, names['ENTRY'])
    says('040', r'other than bytes (\d+) to (\d+) and (\d+) to (\d+) of an AUTH slot', 32, 45, 48, 63)
    says('041', r'and bytes (\d+) and (\d+) to (\d+) of AUTH slots', 39, 56, 59)
    says('042', r'has kind (\d) and at most ([\d,]+), and bit (\d) of', 0, comma(A.MOST), 7)
    says('051', r'zero but for byte (\d+) of every AUTH slot and the bytes that `PAYOUT-076` leaves out, so that an AUTH slot has no reserved byte', 39)
    says('058', r'when an accepted `AUTH_DECIDE` record is (out of reach), the card year shall change (no) byte', 'out of reach', 'no' if play((A.WINDOW, 1, 5))[1] == ['dropped'] else 'some')
    says('059', r'`n <= network_next \+ (\d+)`', A.WINDOW - 1)
    assert play((A.WINDOW - 1, 1, 5))[1] == ['code 1'] and play((A.WINDOW, 1, 1))[1] == ['unlogged']
    out.append((S, r'it is (not) proven, and `n >= network_next \+ (\d+)`', ('not', str(A.WINDOW))))
    says('062', r'log entry `i` shall be (\d), (\d) or (\d+) on a limited request only when it (\w+) the entry test, and (\d+) only on a limited request that (\w+) it, whose `AUTH\.status` \(`u8` at byte 0\) is (\d)',
         1, 2, names['CONTROL'], 'passes', names['ENTRY'], 'fails', 1)
    # ---- the engine
    says('ENGINE-OPS-422', r'set `op_scratch\[1\]` to (\d) where [^\n]*?has `op_scratch\[0\]` (\d),', 7, A.CLAIMED)
    says('ENGINE-OPS-423', r'has `op_scratch\[0\]` (\d),', A.CLAIMED)
    says('ENGINE-OPS-425', r'where `op_scratch\[1\]` is (\d), code (\d) for a virtual[^\n]*?otherwise code (\d) for an account[^\n]*?otherwise code (\d) where[^\n]*?otherwise code (\d+);', 7, 9, 3, 5, names['ENTRY'])
    says('ENGINE-OPS-426', r'logs code (\d+) for', names['ENTRY'])
    says('ENGINE-OPS-427', r'a number of class (\d) and `APPROVAL\.(\w+)`', A.CARD, 'posted')
    says('ENGINE-OPS-430', r'return `(\w+)` for an `AUTH_DECIDE` leg whose `op_scratch\[0\]` is (\d) and whose request number is `network_next \+ (\d+)` or more', 'DROP', A.CLAIMED, A.WINDOW)
    says('ENGINE-OPS-431', r'with `network_next \+ (\d+)`', A.WINDOW)
    out.append((G, r'\| (\d) \| routed and in time, and the entry limits refuse it', ('7',)))
    out.append((G, r'whose `op_scratch\[0\]` is (\d) and whose request number is `network_next \+ (\d+)` or more', (str(A.CLAIMED), str(A.WINDOW))))
    says('ENGINE-SETTLE-301', r'`response` (\d+) shall be noted, and be due, exactly when one with (\d+) is', names['ENTRY'], names['CONTROL'])
    # ---- the world: what the floor lines ask for is what the floor of the set counts
    fl = w.floor(w.limited)
    says('WORLD-1679', r'`entry_mode` (\d) at a merchant that sells online and (\d) elsewhere, `evidence` (\d)', *thief_modes(), 0)
    says('WORLD-1688', r'entry modes (\d), (\d), (\d) and (\d) a request', *sorted(int(k[-1]) for k, v in fl.items() if 'ceiling alone' in k and v))
    says('WORLD-1693', r'responses (\d), (\d), (\d) and (\d+) a request', *sorted(int(k.split()[-1]) for k, v in fl.items() if k.startswith('points used') and v))
    ends = {s: v for (s, _), v in fl['marked approvals at the end, state and flags'].items()}
    says('WORLD-1695', r'marked approval that is `(\w+)` and one that is `(\w+)`\.', 'CLEARED' if ends.get(2) else '-', 'EXPIRED' if ends.get(4) else '-')
    says('WORLD-1704', r'and have (\w+) the `card_left`', 'lowered')
    says('WORLD-1705', r'whose request number is `network_next \+ (\d+)`', A.WINDOW)
    assert all(fl[k] for k in ('the points alone, a thief', 'the points alone, another', 'approved after the close, on an account whose points had refused one', 'the network approves above the ceiling',
                               'the network approves with the points used up', 'proven and approved above every ceiling', 'proven and approved where the points refused one before, in one cycle',
                               'approved by a virtual card only because something came back')) and not fl['clearings behind the end of their hold'] + fl['requests out of reach']
    # ---- what the proof design says too
    P_, both = docs[P], lambda pattern: re.search(pattern, P_).groups()
    says('PROOF-2435', r'in the partitions `([\d,]+)` and `([\d,]+)`, [^\n]*?if one of these (\d) cases', *both(r'in the partitions `([\d,]+)` and `([\d,]+)` with verification on and off'), 2 * 2)
    says('PROOF-2405', r'under (\d+) seeds with (\d+) kills', *both(r'`limited`: (\d+) seeds with (\d+) kills'))
    says('PROOF-2416', r'the records of `([\w-]+)` and `([\w-]+)`, without', *both(r'\| `([\w-]+)` and `([\w-]+)`, without the requests that are out of reach'))
    says('PROOF-2416', r'§2\.1 at (\d),', *both(r'\| the (?:five) of the limits at (\d)'))
    says('PROOF-2401', r'with the count (\d+) for the kinds 188 to 193, (\d+) for (\d+) and (\d+) for (\d+)\.', 3, *both(r'kind 46 applied 150 times, and kind 18 applied (\d+) times'), 18, *both(r'kind 46 applied (\d+) times'), 46)
    for i, k in (('WORLD-1704', r'kind 46 applied (\d+) times'), ('WORLD-1705', r'kind 18 applied (\d+) times')):
        says(i, r'with the count (\d+) and no other kind', *both(k))
    says('PROOF-2421', r'an `entry_points` of (\d+), (\d+) and (\d+) for E18 and a `card_left` of ([\d,]+), ([\d,]+) and ([\d,]+) for E33', 0, 0, 2, '2,000', '2,000', '4,000')
    says('PROOF-2394', r'have the code (\d+),', names['ENTRY'])
    says('PROOF-2396', r'response code (\d+) as `DECLINED_(\w+)`', names['ENTRY'], 'ENTRY')
    # ---- the design: causes beside their codes, VE1, and the map
    causes = ('issuer named', 'a token that', 'a virtual card that is not good', 'account is not open', 'request limit is used up', 'entry test fails', 'another merchant than its own', 'credit available', 'otherwise')
    out.append((D, r'\| \| \| Code \| Tested by \|\n\|---\|---\|---\|---\|\n' + ''.join(r'\| \d+ \|[^|\n]*?(%s)\b[^|\n]*\| \d+ \|[^|\n]*\|\n' % '|'.join(causes) for _ in causes), causes))
    out.append((D, r'The amount left is at most ([\d,]+), and (\d) without', (comma(A.MOST), '0')))
    out.append((D, r'\*\*The amount left stays between −([\d,]+) and ([\d,]+)\.\*\*', (comma(-A.LOWEST), comma(A.MOST))))
    out.append((R, r'\| 39 \| u8 \| `entry_points` \| (\w), (\w) \|', ('I', 'S')))
    map_ = section(docs[D], '## 16. Specification Map', '## 17')
    for word, needle in MAP.items():
        want = next((i[-3:] for i in new if i.startswith('RULES') and re.search(needle, text[i][1])), None)
        assert re.search(r'\b\d{3} ' + re.escape(word), map_), word
        out.append((D, r'\b(\d{3}) %s(?=[,| ])' % re.escape(word), (want,)))
    return out


# what a line of the map in section 16 has to say, by the words that the map has for it
MAP = {'the cost': 'as the cost of a limited', 'above the ceiling': 'has a ceiling other than 0', 'overtaken': r'has `n < network_next`', 'too dear': r'`entry_points` \+ its cost', 'the points are added': 'shall add its cost',
       'code 11': r'use 11 \(', 'a control': r'use 10 \(', 'the credit decision': 'take the credit decision', 'the log entry': 'into log entry', 'what it leaves': 'write nothing to egress for the record and leave',
       'beyond the log': r'finds `i >= 16`', 'a close': r'\(`STMT-005`\)', 'the mark': r'plus 128', 'the use changes': 'less its use after', 'order and stops': 'after each addition replace',
       'it changes nothing': 'is out of reach, the card year shall change no byte', **{'VE%d' % n: r'\(VE%d\)' % n for n in range(1, 10)}, **{v: r'\(%s\)' % v for v in ('VT1', 'VT3', 'VT6', 'V13', 'VF1', 'VF3')}}


def parts_state(m):
    return A.parts(m.auth(1).card_word)[1]


def thief_modes():
    """The entry modes of a thief's requests, at merchants that sell online and at the others."""
    recs, _, _ = w.generate(w.limited)
    stolen = w.thieves(w.limited, recs)
    modes = collections.Counter(r[84] for r in recs if r[22] == 1 and u(r, 20, 2) == 2 and u(r, 68, 4) in stolen)
    assert set(modes) == {3, 6}, modes
    return 6, 3


def mutants(docs):
    """The table of mutants names each misreading of entry_check.py once, with an example that it breaks; those the invariants miss are marked."""
    table = section(docs[P], '### 30.6 Mutants and allocations', '### 30.7').split('| Mutant | Caught by |')[1].split('\n\n')[0]
    rows = {k: (n, bool(miss)) for k, n, miss in re.findall(r'^\| (.*?) \| (E\d+)(\. The invariant checker misses it)? \|$', table, re.M)}
    worked, last = {}, []
    for what, n, silent, told_ in c.mutants():
        worked[c.titled(what)] = n, silent
        last += [c.titled(what)] * (silent and not told_)
    print(len(worked), 'misreadings,', len(rows), 'rows of mutants')
    says = re.findall(r'"([^"]+)"', re.search(r'PROOF-2438\*\*(.*)', docs[PS])[1])
    err = [] if says == last else [('missed by VE7 to VE9 too', last, 'in the text', says)]
    return err + [('mutant', k, 'text', rows.get(k), 'worked out', worked.get(k)) for k in {**rows, **worked} if rows.get(k) != worked.get(k)]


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
