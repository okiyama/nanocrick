"""Checks the documents of rules version 12 against the models, the world and themselves. Standard library only.

python3 tokens_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every id of version 12
                                cited by a design document, one "shall", no network's name in a specs file; each line that version 12
                                replaces ends below it in its own words and has a counterpart that is there
python3 tokens_docs.py facts    the numbers and names in the prose and tables of the documents, each worked out from code or runs
python3 tokens_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
import json
import os
import re
import sys
import tokens_a as A
import tokens_b
import tokens_check as c
import tokens_examples as ex
import tokens_world as w
from tokens_a import Model, number, u
ROOT = os.path.normpath(os.path.join(c.HERE, '../../../../docs/intent/gym/card-year'))
NEW = {'RULES-TOKEN': (1, 80), 'ENGINE-OPS': (123, 139), 'ENGINE-TICK': (47, 48), 'ENGINE-SETTLE': (94, 94), 'ENGINE-RUN': (240, 244),
       'WORLD': (602, 646), 'PROOF': (1434, 1479)}
FREE = {'RULES-TOKEN-' + n for n in ('036', '039', '074', '075')}   # numbers of version 12 that name no line
CLASH = (  # what an older line may not say and still hold at version 12: (leaf, words, the lines that may)
    ('engine', r'shall set `op_scratch\[1\]`', ('ENGINE-OPS-011', 'ENGINE-OPS-107')),  # 107 is a number that version 10 does not use
    ('engine', r'when `card\.network`, `card\.limit` and `card\.issuer` receive an `AUTH_DECIDE` leg', ()),
    ('engine', r'owned_slot_bytes = 0x0000_(?:00FF_0000_0000|0000_FFFF_FFFF)', ()),
    ('world', r'\b1 to 7\b', ('WORLD-507',)),               # which has ended at version 10 already
    ('world', r'shall write for parameters of rules version 10 the `ingress\.bin`', ()),
    ('rules', r'reserved bytes (?:[\d, to]*and )?(?:32|46|48) to 63 of an AUTH|bytes 32 to 63 of the AUTH', ()),
    ('rules', r'if a data record \(`status_flag = 0x01`\) passes every host check and has a `secondary_value`', ()))
ENDS = r'`R` is (6 to 11|10 or 11|11 or lower)'
BELOW = r'`R` is (6 to 9|6 to 11|10 or 11|11 or lower)'        # a line may have ended before version 12 already
WORDS = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen'.split()
D, S, E, P, W_, G, R = ('rules/tokens-design.md', 'rules/tokens-specs.md', 'rules/tokens-examples.md', 'proof/proof-design.md', 'world/world-design.md',
                        'engine/engine-design.md', 'rules/rules-design.md')
PS, WS, GS = 'proof/proof-specs.md', 'world/world-specs.md', 'engine/engine-specs.md'
FIELDS = {48: 'token_1', 52: 'token_2', 56: 'card_left', 60: 'card_word'}
comma = lambda v: format(v, ',')


def documents():
    return {os.path.relpath(os.path.join(d, f), ROOT): open(os.path.join(d, f), encoding='utf-8').read()
            for d, _, fs in os.walk(ROOT) for f in fs if f.endswith('.md')}


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', t, re.M)]
    text = {i: t for _, _, i, t in all_}
    err = [('twice', i) for i, n in collections.Counter(i for _, _, i, _ in all_).items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)} - FREE
    err += [('a number not in use', i) for i in FREE & set(text)]
    err += [('missing', i) for i in new - set(text)]
    names = '|'.join(sorted({i.split('-')[1] for i in text if i.startswith('RULES')}))
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in text]
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in text and 'ENGINE-' + m not in text]
        for k, section in re.findall(r'`(?:\.\./)?(?:\w+/)?(\w+-design\.md)` §(\d+(?:\.\d+)?)', t):
            at = [v for n, v in docs.items() if n.endswith('/' + k)]    # documents of other nodes are not looked at
            err += [('no such section', f, k, section)] * (bool(at) and not re.search(r'^#{2,3} %s[. ]' % re.escape(section), at[0], re.M))
    cited = {i for f, t in docs.items() if f.endswith('-design.md') for i in re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t)}
    cited |= {'RULES-TOKEN-' + n for n in re.findall(r'\b(\d{3}) ', docs[D].split('## 16. Specification Map')[1].split('## 17')[0])}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, t in all_:
        if i in new and (len(re.findall(r'\bshall\b', t)) != 1 or re.search(r'\b(should|might)\b', t) or mark != ' '):
            err.append(('form', i))
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    ended = set()
    for f, prefix, head in ((S, 'NC-GYM-CARD-RULES-', None), (GS, '', '| Its counterpart where `R` is 12 or higher |')):  # the lines that version 12 replaces
        table = docs[f][docs[f].index(head or '## Lines that end below version 12'):]
        table = re.search(r'\|---\|---\|\n((?:\|.*\n)+)', table)[1]
        for row in table.strip().split('\n'):
            left, right = ([(prefix + m)[12:] if not m.startswith('NC-') else m[12:] for m in re.findall(r'`([A-Z-]+-\d+)`', cell)] for cell in row.split('|')[1:3])
            ended |= set(left)
            err += [('replaced and does not end below 12', i) for i in left if not re.search(BELOW, text.get(i, ''))]
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 12', i) for i in right if i not in new]
    bounded = {i for i, t in text.items() if i not in new and re.search(ENDS, t)}
    err += [('bounded and in no table', i) for i in bounded - ended]
    table = docs[WS][docs[WS].index('## Rules version 12'):]    # the world's lines name versions one by one; the table lists its exceptions
    table = re.search(r'\|---\|---\|\n((?:\|.*\n)+)', table)[1]
    left, right = (set(re.findall(r'WORLD-\d+', ' '.join(row.split('|')[k] for row in table.strip().split('\n')))) for k in (1, 2))
    err += [('no counterpart', i) for i in right - new] + [('no such older line', i) for i in left - (set(text) - new)]
    older = {i: t for i, t in text.items() if i not in new | ended | left and not re.search(r'`R` (?:is|=) (?:[1-9]\b(?! or higher| to)|10 or 11|\d+ or lower|\d to \d\b)', t)}
    for leaf, words, may in CLASH:
        err += [('holds at version 12 and says otherwise', i) for f, _, i, t in all_ if f.startswith(leaf + '/') and i in older and i not in may and re.search(words, t)]
    print(len(all_), 'lines,', len(new), 'of version 12,', len(ended), 'end below it,', len(left), 'exceptions of the world leaf,', len(older), 'older ones hold at 12')
    return err


def facts():
    """[(document, pattern, the groups wanted)]"""
    out = []

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    base, m = ex.BASE, Model(**ex.BASE)
    for k in base:                                          # ---- the examples
        says(E, r'(?s)Common to all.*?`%s = ([\d,]+)`' % k, comma(base[k]))
    says(E, r'`(0x\w+)` is a device wallet token, active, good through month (\d); `(0x\w+)` is the same, ended', hex(A.word(1, 1, 3)), 3, hex(A.word(1, 2, 3)))
    # ---- sections 2 to 4
    says(D, r'Account 41 with `I = 4` belongs to issuer (\d) as its account (\d+)\. Its first token is `(\d+)`', 1 + 41 % 4, 41 // 4, number(41, 1, 4))
    say = number(41, 1, 4)
    says(D, r'\| 1 \| — \| (\d), which no card network uses', str(say)[0])
    says(D, r'`\(A − 1\) div I > ([\d,]+)`, is refused at the start', comma(A.MOST))
    says(D, r'With one issuer that happens above ([\d,]+) accounts; a run with (\w+) issuers or more never', comma(A.MOST + 1),
         WORDS[next(i for i in range(1, 99) if ((2**32 - 2) // 4 - 1) // i <= A.MOST)])   # four slots an account at least, and WORLD
    cred = A.CREDENTIAL(1, 3, 0, 7, 11, 901, 25_000)
    says(D, r'Category code (\d+), `domain_id` the AUTH slot', u(cred, 20, 2))
    says(D, r'`primary_value` is the limit of a virtual card in cents, 1 to ([\d,]*\d), when one is issued\. On every other `CREDENTIAL` it is ([\d,]*\d)', comma(A.MOST), u(A.CREDENTIAL(1, 1, 0), 24, 8) and comma(A.MOST))
    top = max(x for x in range(2**20 - 4, 2**20 + 4) if m.credential_ok(A.CREDENTIAL(1, 3, m.OPEN_NS, 7, 11, x, 25_000)))
    says(D, r'\| `4\.\.8` \| u32 \| `merchant` \| 0 to ([\d,]+) for kinds 2, 6 and 7', comma(top))
    says(D, r'a merchant beyond ([\d,]+) is accepted', comma(top))
    says(D, r'\| `2` \| u8 \| `last_month` \| 0 to (\d+) \|', max(x for x in range(256) if m.credential_ok(A.CREDENTIAL(1, 1, m.OPEN_NS, 1, x))))
    for off, name in FIELDS.items():
        owner = 'network' if off < 56 else 'issuer'
        says(D, r'\| (\d+) \| u32 \| `%s` \| (\w+) \|' % name, off, owner)
        says(G, r'pub fn %s\(&self\) -> \w+;\s+// (\d+)' % name, off)
    w0 = A.word(7, 2, 127, 2**20 - 1)
    says(D, r'\| 0 to (\d) \| kind \|', 2)
    says(D, r'\| 3, (\d) \| state \| 0 never issued, (\d) active, (\d) ended', 4, A.word(0, 1, 0) >> 3, A.word(0, 2, 0) >> 3)
    says(D, r'\| 5 to (\d+) \| last good month', (A.word(0, 0, 127)).bit_length() - 1)
    says(D, r'\| 12 to (\d+) \| merchant \|', w0.bit_length() - 1)
    # ---- section 5
    for name, code, who in (('DECLINED_CREDENTIAL', 9, 'this number'), ('DECLINED_CONTROL', 10, 'the number')):
        says(D, r'Code (\d+) is `%s`' % name, code)
        says(R, r'(?s)version 12 a number is tested.*?code (\d+), `%s`' % name, code)
        says(G, r'pub const %s: u8 = (\d+);' % name, code)
    codes = pairs()
    for part, name in enumerate(('In time', 'Late')):
        table = [r'\|', r'\d', r'\|[^|\n]*\|']
        want = codes[part]
        says(D, r'\| \| %s \| Code \| Said by \|\n\|---\|---\|---\|---\|\n' % name + ''.join(r'\| \d \|[^|\n]*\| (\d+) \|[^|\n]*\|\n' for _ in want), *want)
    titles = {s.split('.')[0]: s.split('\n')[0] for s in ex.sections()}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    for pattern, *words in ((r'cannot spend the same cent \((T\d+)\)', 'Two requests in one step'), (r'a late request and a refused leg use nothing \((T\d+), (T\d+), (T\d+)\)', 'A decline for credit', 'A forged request and', 'A virtual card and a late'),
                            (r'nobody asks for the merchant or the amount \((T\d+), (T\d+)\)', 'A forged request and', 'A virtual card and a late'), (r'with a wrong one it is a dead letter \((T\d+)\)', 'A bad token and a bad'),
                            (r'and is not counted \((T\d+), (T\d+), (T\d+)\)', 'The value covers', 'A bad token and a bad', 'A forged request and'),
                            (r'after its window has closed \((T\d+), (T\d+)\)', 'A repeat', 'overtaken'), (r'answered by nobody and uses nothing \((T\d+)\)', 'Beyond the log'),
                            (r'takes both back or neither \((T\d+)\)', 'Kills around'), (r'keeps the whole approval as spent \((T\d+)\)', 'A lower charge'),
                            (r'the hold goes \| the same \((T\d+)\)', 'A hold that ends'), (r'above its approval is \((T\d+)\)', 'A charge above'), (r'one hour for each one missing \((T\d+)\)', 'A step that is missing'),
                            (r'good until the next effective TICK \((T\d+)\)', 'Issued when its month'), (r"use a cardholder's limit up \((T\d+)\)", 'Refused numbers and'),
                            (r'`tokens-examples\.md` (T\d+) has the answer for every pair', 'Every pair'), (r'no limit, lock or single use applies \((T\d+)\)', 'is left out'), (r'nothing shows it \((T\d+)\)', 'Two legs with'),
                            (r'whether its number has ended or not \((T\d+)\)', 'ends between approval')):
        says(D, pattern, *named(*words))
    says(P, r'is one by the card itself \((T\d+)\)', *named('is left out'))
    says(P, r'Two legs with different numbers are noticed \| \*\*False\*\* \((T\d+)\)', *named('Two legs with'))
    says(P, r'both are code 7 \((T\d+)\)', *named('A virtual card and a late'))
    says(P, r'the limit binds approvals \((T\d+)\)', *named('A charge above'))
    # ---- masks and lists
    mask = lambda *spans: '0x%s' % '_'.join(re.findall('.{4}', '%016X' % sum(1 << i for a, b in spans for i in range(a, b))))
    net, iss = mask((32, 40), (48, 56)), mask((0, 32), (56, 64))
    says(G, r'\| `card\.network` \| `32\.\.40`, `0x0000_00FF_0000_0000` \| `32\.\.40` and `48\.\.56`, `(\w+)` \|', net)
    says(G, r'\| `card\.issuer` \| `0\.\.32`, `0x0000_0000_FFFF_FFFF` \| `0\.\.32` and `56\.\.64`, `(\w+)` \|', iss)
    says(G, r'also `48\.\.56` \| `0x0000_00FF_0000_0000`; at `R >= 12` `(\w+)`', net)
    says(G, r'also `56\.\.64` \| `0x0000_0000_FFFF_FFFF`; at `R >= 12` `(\w+)`', iss)
    says(GS, r'OPS-123\*\*[^\n]*owned_slot_bytes = (\w+)`', net)
    says(GS, r'OPS-124\*\*[^\n]*owned_slot_bytes = (\w+)`', iss)
    says(G, r'(?s)### 12\.6.*?RULES_VERSIONS: \[u32; (\d)\] = \[1, 2, 3, 4, 5, 6, 10, (\d+)\]', 8, 12)
    says(G, r'Credential = (\d+) \}', u(cred, 20, 2))
    rules = [int(x) for x in re.findall(r'^\| HR-T(\d+) \|', documents()[D], re.M)]
    says(R, r'HR-T1 to HR-T(\d+) in `tokens-design\.md`', max(rules) if rules == list(range(1, len(rules) + 1)) else 'a gap')
    # ---- the world
    says(W_, r'have these (\w+) \*credential settings\*', WORDS[len(w.LINES)])
    for name, key in w.LINES.items():
        says(W_, r'\| `%s` \| (\d+) \| `(\d+) … (\d+)` \|' % name, w.TOKENS[key], int(key == 'spread'), 366 if key == 'spread' else 1000)
        says(W_, r'(?s)### 16\.2.*?`%s = (\d+)`' % name, w.credentialed[key])
        says(WS, r'WORLD-609\*\*[^\n]*?`%s = (\d+)`' % name, w.credentialed[key])
    for doc, at in ((W_, r'(?s)### 16\.2.*?'), (WS, r'WORLD-609\*\*[^\n]*?')):
        says(doc, at + r'`forged_permille = (\d+)`', w.credentialed['forged'])
        for name, key in w.OTHER.items():
            says(doc, at + r'`%s = (\d+)`' % name, w.credentialed[key])
    recs, par, n = w.generate(w.credentialed)
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2]
    says(W_, r'It has ([\d,]+) records with ([\d,]+) requests, ([\d,]+) of them with a number; (\d+) numbers are issued and (\d+) ended by a record',
         comma(len(recs)), comma(len(asks)), comma(n['requests_numbered']), n['credentials_issued'], n['credentials_ended'])
    says(W_, r'The limit of a virtual card is `100 × \(1 \+ v\)`', )
    says(W_, r'`below\(M \+ 1\)`; `below\((\d+)\)`; `chance\(credential_ended_permille\)`', w.SPAN)
    added = sum(len(l) for _, l in w.additions(w.credentialed, n))
    says(W_, r'the lines of version 10, and (\w+) more\. The (\w+) settings stand directly after `(\w+)`', WORDS[added], WORDS[len(w.LINES)], 'forged_claim_permille')
    says(W_, r'one of version 12 (\w+) more than that', WORDS[added])
    says(W_, r'\*\*Version 12 additions\.\*\* (\w+) lines more', WORDS[added].capitalize())
    says(W_, r'(\w+) counts stand directly after `(\w+)` \([^)]*\): `(\w+)` and `(\w+)`, the `CREDENTIAL` records with action 1 and 2, and `(\w+)`', WORDS[len(w.COUNTS)].capitalize(), 'requests_forged_claimed', *w.COUNTS)
    for name, number_ in (('HOLDS', w.HOLDS), ('SHOWS', w.SHOWS)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number_)
    says(W_, r'and (\d+) and (\d+) those of version 12', w.HOLDS, w.SHOWS)
    says(W_, r'and version 12 the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says(W_, r'Version 12 has the (\d+) kinds of version 10 and (\w+) more', min(w.KINDS) - 1, WORDS[len(w.KINDS)])
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', max(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'\| 84 \| `\w+` \|[^\n]*`below\((\d+)\)`', w.OFFERS[84])
    says(PS, r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §16\.6', min(w.KINDS), max(w.KINDS))
    says(P, r'with one of the (\w+) kinds that version 10 does not have', WORDS[len(w.KINDS)])
    # ---- the proof
    streams = [n for n in titles if n not in ex.SPECIAL]
    ten = [n for n in streams if ex.stream(next(s for s in ex.sections() if s.startswith(n + '.')))[0]['R'] == 10]
    says(P, r'(T\d+), (T\d+), (T\d+), (T\d+) and (T\d+) are tables of pairs, legs, records, parameters and bytes', *sorted(ex.SPECIAL))
    says(P, r'one stream each, (T\d+) at rules version 10 and all others at 12, so the suite has \*\*(\d+) credential cases\*\*', *ten, len(streams))
    says(PS, r'fail if it ran other than (\d+) credential cases', len(streams))
    spans = [n for n in streams if 'T%02d' % (int(n[1:]) - 1) not in streams or 'T%02d' % (int(n[1:]) + 1) not in streams]
    says(PS, r'examples (T\d+) to (T\d+), (T\d+) to (T\d+) and (T\d+) of', *spans)
    for name, (slot, off, size, v), known, want in c.PLANTED:
        if want:
            d, recs = ex.stream(ex.named(name))
            x = Model(**d)
            for r in recs:
                x.push(r)
            show = comma if off == 56 else hex
            says(P, r'\| %s \| (\d), `(\w+)` \| `?([\w,]+)`? \| `?%s`? \| %s \| (VT\d) \|' % (name, show(v), {'': '—', 'the ingress': 'its ingress'}[known]),
                 slot, FIELDS[off], show(u(x.slot(slot).b, off, size)), want)
    return out


def pairs():
    """The codes of the two tables of section 5.2, row by row, by model A: each request has the fault of its row and those of all rows
    below it that can stand beside it. With a wrong value as well, each is a dead letter."""
    day = ex.A.ts('2028-01-01T09:30')

    def code(late, issuer=1, cls=0, good=True, opened=True, refused=False, used_up=False, control=False, poor=False, much=False):
        m = Model(**ex.BASE)
        t = m.OPEN_NS
        if opened:
            m.push(A.OPENACC(1, 100 if poor else 100_000, 15, t))
        if used_up:
            first = bytearray(A.DECIDE(1, m.P0, 1, day))
            first[84:86] = 3, 0
            m.push(A.LIMIT(1, 1, t))
            assert m.push(A.seal(bytes(first))).startswith('code')          # the one request that the limit allows
        if good and cls:
            assert m.push(A.CREDENTIAL(1, cls, t, {1: 1, 3: 4}[cls], 3, 0, A.MOST if cls == 1 else 10 if control else 50_000)) != 'dead'
            assert m.auth(0).b[48:64] != bytes(16)
        r = bytearray(A.DECIDE(1, m.P0 + used_up, 20_001 if much else 5_000, day, issuer=issuer, answer_ms=A.NEVER if late else 0))
        r[84], r[85] = {0: (2, 1) if refused else (3, 0), 1: (2, 1), 3: (6, 5 if refused else 0)}[cls]
        r = bytearray(A.carrying(A.seal(bytes(r)), cls))
        if cls == 1 or refused:
            r[88:96] = w.evidence_a.value(bytes(r))
            r[88] ^= refused
        said = m.push(A.seal(bytes(r)))
        return said.split()[-1] if said.startswith('code') else 'dead' if m.dlq else said
    below = dict(used_up=True, control=True, poor=True)
    time = [dict(issuer=9, cls=1, good=False, opened=False), dict(cls=1, good=False, opened=False), dict(cls=3, good=False, opened=False),
            dict(cls=3, opened=False, **below), dict(cls=3, **below), dict(cls=3, control=True, poor=True), dict(cls=3, poor=True), dict(cls=3)]
    late = [dict(issuer=9, cls=1, good=False), dict(cls=1, good=False, much=True), dict(cls=3, good=False, much=True), dict(cls=1, much=True), dict(cls=1)]
    assert {code(k, **{**x, 'refused': True}) for k, rows in enumerate((time, late)) for x in rows} == {'dead'}
    return [code(0, **x) for x in time], [code(1, **x) for x in late]


def mutants(docs):
    """The table of mutants names each misreading of tokens_check.py once, with an example that it breaks; those the invariants miss are marked."""
    table = docs[P].split('### 18.6 Mutants and allocations')[1].split('| Mutant | Caught by |')[1].split('\n\n')[0]
    rows = {k: (n, bool(miss)) for k, n, miss in re.findall(r'^\| (.*?) \| (T\d+)(\. The invariant checker misses it)? \|$', table, re.M)}
    worked = {c.ten.titled(what): (n, silent) for what, n, silent in c.mutants()}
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
                'T%02d' % (int(old[1:]) + 1) if re.fullmatch(r'T\d+', old) else hex(int(old, 16) + 1) if re.fullmatch(r'0x[0-9a-f]+', old) else old + 'x'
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
        err = told(docs, found) + mutants(docs)
    else:
        err = planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or ['lines'])[0]))
