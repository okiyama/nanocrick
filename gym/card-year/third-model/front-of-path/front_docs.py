"""Checks the documents of rules version 10 against the models, the world and themselves. Standard library only.

python3 front_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every id of version 10
                               cited by a design document, one "shall", no network's name in a specs file; each line that ends at
                               version 9 is bounded in its own words and has a counterpart that is there
python3 front_docs.py facts    the numbers and names in the prose and tables of the documents, each worked out from code or runs, and
                               those of the requirement lines that requirements() lists
python3 front_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
python3 front_docs.py false    makes false sentences of the requirement lines by rule (a number is one higher, the bound on R is 9, a word
                               is turned round) and counts, leaf by leaf, how many of them the facts notice; what is left, reading guards
"""
import collections
import json
import os
import re
import sys
import evidence_a
import evidence_b
import front_a
import front_check as c
import front_examples as ex
import front_world as w
from front_a import Model, natural, result, u
ROOT = os.path.normpath(os.path.join(c.HERE, '../../../../docs/intent/gym/card-year'))
GONE = {'RULES-FRONT': {23, 24, *range(26, 30), *range(31, 38), 44, 45, 50, 52, 53}, 'ENGINE-OPS': {*range(168, 173), 175}}   # numbers not in use
NEW = {'RULES-FRONT': (1, 55), 'ENGINE-OPS': (161, 183), 'ENGINE-TICK': (101, 101), 'ENGINE-SETTLE': (161, 161), 'ENGINE-RUN': (321, 325),
       'WORLD': (851, 916), 'PROOF': (1681, 1738)}
WORDS = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen'.split()
D, S, E, P, W_, G = ('rules/front-of-path-design.md', 'rules/front-of-path-specs.md', 'rules/front-of-path-examples.md', 'proof/proof-design.md',
                     'world/world-design.md', 'engine/engine-design.md')
MODES = 'chip', 'contactless', 'swipe', 'keyed', 'card on file', 'online checkout'
comma = lambda v: format(v, ',')


def documents():
    return {os.path.relpath(os.path.join(d, f), ROOT): open(os.path.join(d, f), encoding='utf-8').read()
            for d, _, fs in os.walk(ROOT) for f in fs if f.endswith('.md')}


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', t, re.M)]
    text = {i: t for _, _, i, t in all_}
    err = [('twice', i) for i, n in collections.Counter(i for _, _, i, _ in all_).items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1) if n not in GONE.get(k, ())}
    err += [('missing', i) for i in new - set(text)]
    err += [('not in use and there', i) for i in ('%s-%03d' % (k, n) for k, v in GONE.items() for n in v) if i in text]
    err += [('names code 8', f) for f, t in docs.items() if re.search(r'DECLINED_PRESENTATION', t)]
    names = '|'.join(sorted({i.split('-')[1] for i in text if i.startswith('RULES')}))
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in text]
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in text and 'ENGINE-' + m not in text]
    cited = {i for f, t in docs.items() if f.endswith('-design.md') for i in re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t)}
    cited |= {'RULES-FRONT-' + n for n in re.findall(r'\b(\d{3}) ', docs[D].split('## 15. Specification Map')[1].split('## 16')[0])}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, t in all_:
        if i in new and (len(re.findall(r'\bshall\b', t)) != 1 or re.search(r'\b(should|may|might)\b', t.replace('except that `card.network` may write', '')) or mark != ' '):
            err.append(('form', i))
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    ended = 0
    for f, prefix in ((S, 'NC-GYM-CARD-RULES-'), ('engine/engine-specs.md', '')):   # the tables of the lines that end at version 9
        table = docs[f][docs[f].index('| Its counterpart where `R` is 10 or higher |'):].split('\n\n')[0]
        for row in table.strip().split('\n')[2:]:
            left, right = ([(prefix + m)[12:] for m in re.findall(r'`([A-Z-]+-\d+)`', cell)] for cell in row.split('|')[1:3])
            ended += len(left)
            err += [('ends at 9 and does not say so', i) for i in left if not re.search(r'`R` is (6 to 9|9 or lower|9,)', text.get(i, ''))]
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 10', i) for i in right if i not in new]
    bounded = [i for i, t in text.items() if i not in new and re.search(r'`R` is (6 to 9|9 or lower|9,)', t)]
    err += [('bounded and in no table', len(bounded), ended)] * (len(bounded) != ended)
    print(len(all_), 'lines,', len(new), 'of version 10,', ended, 'end at version 9')
    return err


def facts():
    """[(document, pattern, the groups wanted)]"""
    out = []

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    base, m = ex.BASE, Model(**ex.BASE)
    # ---- the examples
    for k in base:
        says(E, r'(?s)Common to all.*?`%s = ([\d,]+)`' % k, comma(base[k]))
    says(E, r'Slots are WORLD 0; AUTH (\d+), (\d+); LEDGER (\d+), (\d+); STATEMENT (\d+), (\d+); APPROVAL (\d+) to (\d+) for account 0 and (\d+) to (\d+) for',
         1, 2, 3, 4, 5, 6, m.P0, m.P0 + m.N - 1, m.P0 + m.N, m.slot_count - 1)
    says(E, r'has slot `(\d+) \+ n`, and of account 1 slot `(\d+) \+ n`', m.P0, m.P0 + m.N)
    for words, mode, online in (('online', 6, 0), ('online without a result', 6, 1), ('online confirmed', 6, 2)):
        says(E, r'\| %s \| (\d) \| (\d) \| (\w+) \|' % words, mode, online << 1 | natural(mode, online), 'correct' if natural(mode, online) else 'none')
    says(E, r'\| chip, contactless \| (\d), (\d) \| (\d) \|', 1, 2, 1)
    says(E, r'\| swipe, keyed, on file \| (\d), (\d), (\d) \| (\d) \|', 3, 4, 5, 0)
    # ---- section 2 and 3
    for n, name in enumerate(MODES, 1):
        says(D, r'\| u8 \| `entry_mode` \|[^|]*?(\d) %s' % name, n)
    good = {(o, e): v for o in range(1, 7) for e in range(6) for v in [('proven', 'claimed', 'refused')[front(o, e) - 1]]}
    count = collections.Counter(good.values())
    refused = count['refused']
    says(D, r'There are (\d+) combinations [^.]*\. (\w+) can be proven and (\w+) can be claimed\. The other (\d+) are refused whatever the value is: the (\w+) that can be proven, without their value, and (\d+) that',
         len(good), WORDS[count['proven']].capitalize(), WORDS[count['claimed']], refused, WORDS[count['proven']], len(w.CONTRADICTIONS))
    says(W_, r'offers the (\d+) contradictions', len(w.CONTRADICTIONS))
    # ---- section 4
    says(D, r'over a message of (\d+) bytes', len(evidence_a.message(1, 1, 2, 7, 77, 100)))
    evidence_a.LABEL.update(zero=bytes(8), ones=b'\xff' * 8)
    plain = dict(mode=0, evidence=0, account_slot=0, approval_slot=0, merchant=0, amount=0, second=0, counter=0, label='zero')
    for name, what, big in (('`entry_mode`', 'mode', 255), ('`evidence`', 'evidence', 255), ('record bytes 86 and 87', 'counter', 65535), ('`account_slot`', 'account_slot', 2**32 - 1),
                            ('`approval_slot`', 'approval_slot', 2**32 - 1), ('`merchant`', 'merchant', 2**32 - 1), ('`primary_value`', 'amount', 2**63 - 1),
                            ('`secondary_value`', 'second', 2**63 - 1), ('the label', 'label', 'ones')):
        hit = [i for i, b in enumerate(evidence_a.message(**{**plain, what: big})) if b]
        says(D, r'\| (\d+) \| (\d+) \| %s' % name, hit[0], len(hit))
    says(D, r'the (\d+) ASCII bytes `([^`]+)`', len(evidence_a.KEY), evidence_a.KEY.decode())
    says(G, r'pub const EVIDENCE_KEY: \[u8; (\d+)\] = \*b"([^"]+)"', len(evidence_b.KEY), evidence_b.KEY.decode())
    for f in (S, E):
        says(f, r'`EVIDENCE_KEY`[^`]*`((?:[0-9a-f]{2})+ (?:[0-9a-f]{2})+)`', evidence_b.KEY[:20].hex() + ' ' + evidence_b.KEY[20:].hex())
    r = front_a.shown(front_a.DECIDE(1, 7, 100, ex.A.ts('2028-01-01T09:30'), merchant=77, mcc=5411, issuer=1))
    was = evidence_b.blocks
    evidence_b.value(r)
    kept = evidence_b.blocks - was
    evidence_b.hmac256(bytes(40), evidence_b.keyed(evidence_b.KEY))
    whole = evidence_b.blocks - was - kept
    longest = max(n for n in range(200) if len(padded(n)) <= 64)
    says(D, r'One value takes (\w+) blocks, or (\w+) when the two', WORDS[whole], WORDS[kept])
    says(D, r'\((\d+) bytes would be the limit\)', longest)
    says(D, r'an authorization costs (\w+) values, (\w+) blocks', WORDS[2], WORDS[2 * kept])
    says(G, r'A value then takes (\w+) blocks', WORDS[kept])
    says(P, r'asks for (\w+) evidence values, (\w+) blocks', WORDS[2], WORDS[2 * kept])
    keys = {(len(k) > 64) - (len(k) < 64) for k, _, _ in c.rfc4231()}
    says(P, r'for keys (\w+) and (\w+) than a block, and for messages of up to (\d+) bytes', *('shorter', 'longer') if keys == {-1, 1} else keys, max(len(t) for _, t, _ in c.rfc4231()))
    # ---- section 5
    kinds = {'chip that is proven': (1, 0, 1), 'contactless card': (2, 0, 1), 'claimed swipe': (3, 0, 2), 'confirmed online checkout': (6, 2, 1)}
    for name, (mode, online, res) in kinds.items():
        says(D, r'A chip that is proven is \d+[^\n]*?%s (\d+)' % name if name != 'chip that is proven' else r'A chip that is proven is (\d+)', mode + 8 * online + 32 * res)
    says(D, r'(\w+) forged requests of 20,000 and one of 10,000 would use up the ([\d,]+) cents', 'Two', comma(base['STANDIN_DAY_SUM']))
    # the examples that the text names, by words of their titles
    titles = {s.split('.')[0]: s.split('\n')[0] for s in ex.sections()}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    for row, *words in ((r'\*\*Request limit\*\*, version 5', 'counted by the request limit', 'use the limit up as well'), ('— at a limit that is used up', 'Before the request limit'),
                        (r'\*\*Stand-in\*\*, version 6', 'and a late issuer', 'limits are used up', "nothing of the network's", 'Overtaken and forged'),
                        ('— an advice for a refused request', 'An advice for a refused'), ('— a request beyond the log', 'Beyond the log'), (r'\*\*Expiry\*\*, version 4', 'A hold that ends'),
                        (r'\*\*Clearing\*\*, every version', 'A clearing for a refused'), (r'\*\*A stop\*\*, every version', 'A stop between the legs')):
        n = named(*words)
        says(D, r'\| %s \|[^\n]*\| %s \|\n' % (row, ', '.join([r'(F\d+)'] * len(n))), *n)
    says(D, r'as if nothing had come before \(example (F\d+)\)', *named('number that was refused'))
    for row, forged, claimed in (('sixteen requests in one window', 'Sixteen forged', 'Sixteen typed'), ('one request with the last number of the run', 'A forged request with the last', 'A typed request with the last'),
                                 ('as many requests as the request limit allows', 'counted by the request limit', 'use the limit up')):
        says(D, r'\| %s \|[^|\n]*\((F\d+)\) \|[^|\n]*\((F\d+)\) \|' % row, *named(forged), *named(claimed))
    says(D, r'with their messages and values \(example (F\d+)\)', *named('Known bytes'))
    says(P, r'can tell it from a genuine one \((F\d+)\)', *named('step down'))
    says(P, r'silence the account until the next settlement step \((F\d+)\), one with the last request number does so for the rest of the run \((F\d+)\), and a request limit can be used up \((F\d+)\)',
         *named('Sixteen typed'), *named('A typed request with the last'), *named('use the limit up'))
    # ---- the world
    accepted = '0 … 1000'
    says(W_, r'have these (\w+) settings beside those of §2\.4 to §2\.8, §15\.1, §16\.1 and §17\.1', WORDS[len(w.LINES)])
    for name, key in w.LINES.items():
        says(W_, r'\| `%s` \| (\d+) \| `([^`]+)` \|' % name, w.FRONT[key], accepted)
        says(W_, r'\n%s = (\d+)\n' % name, w.FRONT[key])
        says(W_, r'(?s)### 18\.2.*?`%s = (\d+)`' % name, w.presented[key]) if name != 'online_permille' else says(W_, r'and these settings [^:]*: `online_permille = (\d+)`', w.presented[key])
    recs, par, n = w.generate(w.presented)
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2]
    says(W_, r'It has ([\d,]+) records with ([\d,]+) requests, (\d+) of them forged and (\d+) of these refused, so (\d+) dead letters', comma(len(recs)), comma(len(asks)), n['requests_forged'], *(k * sum(result(r) == 3 for r in asks) for k in (1, 2)))
    says(W_, r'One request in (\w+) is forged', WORDS[round(len(asks) / n['requests_forged'])])
    added = sum(len(l) for _, l in w.additions(w.presented, n))
    says(W_, r'the 57 lines of versions 2 to 9, and (\w+) more, so that a well-formed one of version 10 has (\d+) lines\. The (\w+) settings stand directly after `(\w+)`', WORDS[added], 104 + added, WORDS[len(w.LINES)], w.AFTER[0])
    says(W_, r'a version 10 manifest (\w+) more \(§18\.4\)', WORDS[added])
    says(W_, r'(\w+) counts stand directly after `(\w+)` \([^)]*\): `(\w+)`, `(\w+)`, the forged requests that were written, and `(\w+)`', WORDS[len(w.COUNTS)].capitalize(), w.AFTER[1], *w.COUNTS)
    for name, number in (('SELLS_ONLINE', w.SITE), ('PRESENTATION', w.PRESENTATION), ('FORGERY', w.FORGERY)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number)
    says(W_, r'in §17\.2, and (\d+) to (\d+), of version 10 worlds only', w.SITE, w.FORGERY)
    says(W_, r'version 10 the kinds (\d+) to (\d+), in §18\.6', min(w.KINDS), max(w.KINDS))
    says(W_, r'Version 10 has the (\d+) kinds of version 9 and (\w+) more, (\d+) in all', min(w.KINDS) - 1, WORDS[len(w.KINDS)], max(w.KINDS))
    says(W_, r'(?:the first (?=\d+ those of 10\b)|MUTATION_KINDS: \[&str; )(\d+)', max(w.KINDS))     # by name once a later version adds kinds
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
        if k in w.OFFERS:
            says(W_, r'\| %d \| `\w+` \|[^\n]*`(?:v = )?below\((\d+)\)`' % k, w.OFFERS[k])
    says('proof/proof-specs.md', r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §18\.6', min(w.KINDS), max(w.KINDS))
    says(P, r'with one of the (\w+) kinds that version 9 does not have', WORDS[len(w.KINDS)])
    # ---- the engine
    says(G, r'\| `op_scratch\[0\]` \| Meaning \|\n\|---\|---\|\n\| (\d) \| (\w+) \|\n\| (\d) \| (\w+) \|', front_a.PROVEN, 'proven', front_a.CLAIMED, 'claimed')
    for n, name in enumerate(('CHIP', 'CONTACTLESS', 'SWIPE', 'KEYED', 'ON_FILE', 'ONLINE'), 1):
        says(G, r'pub const %s: u8 = (\d);' % name, n)
    # ---- the proof
    streams = [n for n in titles if n not in ex.SPECIAL]
    six = [n for n in streams if ex.stream(next(s for s in ex.sections() if s.startswith(n + '.')))[0]['R'] == 6]
    says(P, r'(F\d+), (F\d+), (F\d+) and (F\d+) are tables of legs, bytes and parameters', *sorted(ex.SPECIAL))
    says(P, r'one stream each, (F\d+) at rules version 6 and all others at 10, so the suite has \*\*(\d+) front cases\*\*', *six, len(streams))
    says('proof/proof-specs.md', r'fail if it ran other than (\d+) front cases', len(streams))
    says('proof/proof-specs.md', r'examples F01 to (F\d+), (F\d+) to (F\d+) and (F\d+) to (F\d+) of', 'F12', 'F15', 'F29', 'F32', 'F35')
    whole = c.json.load(open(os.path.join(c.HERE, 'vectors.json'), encoding='utf-8'))
    says(P, r'the (\d+) messages and values of', len(whole['values']))
    says('proof/proof-specs.md', r'each of the (\d+) messages in the list `values`', len(whole['values']))
    where = {(7, 1): 'presentation', (7, 49): 'response', (1, 36): 'network_next'}
    for name, (slot, off, size, v), known, want in c.PLANTED:
        if want:
            d, recs = ex.stream(ex.named(name))
            x = Model(**d)
            for r in recs:
                if name == 'F27' and r[22] == 0xFF:
                    break
                x.push(r)
            if name != 'F27':
                x.push(front_a.CHECKPOINT(1, u(recs[-1], 8, 8)))
            says(P, r'\| %s \| (\d), `(\w+)` \| (\d+) \| %d \| %s \| (V[FS]\d(?:, V[FS]\d)*) \|' % (name + (', at the listed CHECKPOINT' if name == 'F27' else ''), v, 'its ingress' if known else '—'),
                 slot, where[slot, off], u(x.slot(slot).b, off, size), want)
    return out + requirements(m, r)


def requirements(m, r):
    """What the requirement lines of version 10 state, from the layouts, the message, runs of the model and the generator's tables."""
    out, F = [], front_a.F
    specs = {k: v for k, v in documents().items() if k.endswith('-specs.md')}
    text = {i: (f, t) for f, whole in specs.items() for i, t in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', whole, re.M)}

    def says(i, pattern, *want):
        out.append((text[i][0], r'NC-GYM-CARD-%s\*\*[^\n]*?%s' % (i, pattern), tuple(str(x) for x in want)))
    new = ['%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1) if n not in GONE.get(k, ())]
    # ---- from which version on: each line that begins with it
    for i in new:
        t, low = text[i][1], i in ('RULES-FRONT-054', 'ENGINE-OPS-176')
        if re.match(r'Where `R` is \d+ to', t):                   # a line that a later version replaces
            says(i, r'— Where `R` is (\d+) to (\d+),', 10, 19 if i == 'ENGINE-OPS-173' else 16)
        elif re.match(r'Where the run parameter `R` is \d+ to', t):
            says(i, r'— Where the run parameter `R` is (\d+) to (\d+),', 10, 12 if i in ('RULES-FRONT-005', 'RULES-FRONT-010') else 19)
        elif re.match(r'Where (?:the run parameter )?`R` is 10,', t):
            says(i, r'— Where (?:the run parameter )?`R` is (\d+),', 10)
        elif re.match(r'Where (?:the run parameter )?`R` is', t):
            says(i, r'— Where (?:the run parameter )?`R` is (\d+) or (\w+)', *((9, 'lower') if low else (10, '11') if '`R` is 10 or 11' in t else (10, 'higher')))
        elif re.match(r'Where the rules version (?:of the manifest )?is \d+ or (?:higher|11)', t):
            says(i, r'— Where the rules version (?:of the manifest )?is (\d+) or (\w+)', 10, '11' if ' is 10 or 11' in t else 'higher')
        elif re.match(r'Where the (?:manifest\'s )?rules version (?:of the manifest )?is', t):
            says(i, r"— Where the (?:manifest's )?rules version (?:of the manifest )?is (not |none of |below |)(\d+)", 'none of ' if i == 'WORLD-895' else 'below ' if i.startswith('PROOF') and ' is below ' in t else '', 10)
    # ---- every field that stands with its type and place
    build = front_a.DECIDE(0x01020304, 0x05060708, 0x1112, 0x2122232425262728, answer_ms=0x31323334, issuer=0x4142, merchant=0x51525354, mcc=0x6162)
    at = lambda v, n, first=64: build.index(v.to_bytes(n, 'little'), first)
    record = {'account_slot': ('u32', at(0x01020304, 4)), 'approval_slot': ('u32', at(0x05060708, 4)), 'merchant': ('u32', at(0x51525354, 4)), 'mcc': ('u16', at(0x6162, 2)),
              'issuer': ('u16', at(0x4142, 2)), 'answer_ms': ('u32', at(0x31323334, 4)), 'entry_mode': ('u8', 84), 'evidence': ('u8', 85), 'record_crc32': ('u32', 40),
              'category_code': ('u16', 20)}
    for i in new:
        if not i.startswith('RULES'):
            continue
        for k, g in enumerate(re.finditer(r'`(AUTH|APPROVAL)\.(\w+)` \(`(u\d+|i\d+)` at byte (\d+)\)', text[i][1])):
            o, size, sign = F[g[1]][g[2]] if g[2] in F[g[1]] else (None, 0, 0)
            says(i, r'(?:`(?:AUTH|APPROVAL)\.\w+` \(`\w+` at byte \d+\)[^\n]*?){%d}`(AUTH|APPROVAL)\.(\w+)` \(`(\w+)` at byte (\d+)\)' % k, g[1], g[2], 'ui'[bool(sign)] + str(8 * size), o)
        for k, g in enumerate(re.finditer(r'`(\w+)` \(`(u\d+)` at record byte (\d+)\)', text[i][1])):
            says(i, r'(?:`\w+` \(`u\d+` at record byte \d+\)[^\n]*?){%d}`(\w+)` \(`(u\d+)` at record byte (\d+)\)' % k, g[1], *record[g[1]])
    # ---- the form of a leg
    good = front_a.shown(front_a.DECIDE(1, m.P0, 100, 1), front_a.SWIPE, 0, None)
    form = lambda off, v, base=good: front_a.formed(base[:off] + bytes([v]) + base[off + 1:])
    modes, over = [v for v in range(256) if form(84, v)], [v for v in range(256) if not form(85, v)]
    says('RULES-FRONT-006', r'is none of (\d), (\d), (\d), (\d), (\d) and (\d), then', *modes)
    says('RULES-FRONT-007', r'is greater than (\d+), because its authentication code is (\d) or one of its bits (\d) to (\d) is set', over[0] - 1, over[0] >> 1, 3, 7)
    zeros = [o for o in range(84, 128) if not form(o, 1) and o not in (84, 85)]
    spans = [o for o in zeros if o - 1 not in zeros or o in (88, 96)] , [o for o in zeros if o + 1 not in zeros or o in (87, 95)]
    for i, k in (('RULES-FRONT-008', 0), ('RULES-FRONT-009', 1), ('RULES-FRONT-010', 2)):
        says(i, r'non-zero byte among record bytes (\d+) to (\d+)', spans[0][k], spans[1][k])
    says('RULES-FRONT-005', r'(\d+) bytes that must be zero \(record bytes (\d+) to (\d+)\), `evidence_value` \((\d+) bytes, record bytes (\d+) to (\d+)\) and (\d+) bytes that must be zero \(record bytes (\d+) to (\d+)\)',
         *(x for k in range(3) for x in (spans[1][k] - spans[0][k] + 1, spans[0][k], spans[1][k])))
    # ---- refused: what the model does with one
    par = dict(ex.BASE, STANDIN_TIMER_MS=2_000)
    x, bad = Model(**par), front_a.shown(front_a.DECIDE(1, m.P0, 100, ex.A.ts('2028-01-01T09:30')), front_a.CHIP, 0, bytes(8))
    was = x.table()
    did = x.push(bad)
    reason, op = x.dlq[-1][46], x.dlq[-1][45]
    for i in ('RULES-FRONT-006', 'RULES-FRONT-007', 'RULES-FRONT-008', 'RULES-FRONT-009', 'RULES-FRONT-010', 'RULES-FRONT-025'):
        says(i, r'shall (dead-letter) it with `dlq_reason = (\d+)` and `dlq_op_index = (\d+)`', 'dead-letter' if did.startswith('dead') else did, reason, op)
    says('RULES-FRONT-030', r'every byte of every slot (\w+) and write (\w+) to egress', 'unchanged' if x.table() == was else 'changed', 'something' if x.egress else 'nothing')
    same = not any(c.silenced(*streams_at_10(seed)) for seed in range(6))
    says('RULES-FRONT-038', r'shall produce (\w+) slots at every barrier, (\w+) egress, and dead letters that are (\w+)', *['equal' if same else 'other'] * 3)
    says('RULES-FRONT-011', r'is well formed and is (\w+) or (\w+), the card year shall (accept) it', 'proven', 'claimed', 'accept')
    says('ENGINE-OPS-162', r'shall return `(\w+)` for an authorization leg that fails [^\n]*?, `(\w+)` for an authorization leg that is (\w+) or (\w+),', 'REJECT', 'PASS', 'proven', 'claimed')
    says('ENGINE-OPS-167', r'is well formed and (\w+), `card\.edge` shall return `(\w+)`', 'refused', 'REJECT' if did == 'dead 11' else did)
    says('ENGINE-OPS-163', r'set `op_scratch\[(\d)\]` to (\d) where the leg is (\w+) and to (\d) where it is (\w+)', 0, front_a.PROVEN, 'proven', front_a.CLAIMED, 'claimed')
    says('ENGINE-OPS-173', r'bits (\d) to (\d), bits (\d) and (\d) of its `evidence` in bits (\d) and (\d) and, in bits (\d) and (\d), `op_scratch\[(\d)\]` where that is (\d) or (\d) and (\d) otherwise', 0, 2, 1, 2, 3, 4, 5, 6, 0, 1, 2, 3)
    says('ENGINE-OPS-183', r'`legs` has bit (\d) set, it shall leave byte (\d) of the slot (\w+)', 0, F['APPROVAL']['presentation'][0], 'unchanged')
    says('ENGINE-OPS-161', r'`owned_slot_bytes = (\d+)` and `owned_scratch_bytes = (\d+)`, the mask of `op_scratch\[(\d)\]`', 0, 1, 0)
    # ---- the message
    base = front_a.shown(front_a.DECIDE(1, m.P0, 100, 1))
    fields = lambda q: evidence_a.message(q[84], q[85], u(q, 64, 4), u(q, 68, 4), u(q, 72, 4), u(q, 24, 8), u(q, 32, 8), u(q, 86, 2))
    goes = {}
    for o in range(128):
        a, b = fields(base), fields(base[:o] + bytes([base[o] ^ 1]) + base[o + 1:])
        hit = [k for k in range(8, 40) if a[k] != b[k]]
        if hit:
            goes[hit[0]] = o
    says('RULES-FRONT-012', r'these (\d+) bytes: (\d+) to (\d+) the label of `FRONT-013`; (\d+) to (\d+) record bytes (\d+) to (\d+) [^;]*; (\d+) to (\d+) record bytes (\d+) to (\d+) [^;]*; (\d+) to (\d+) record bytes (\d+) to (\d+)',
         len(fields(base)), 0, 7, 8, 11, goes[8], goes[11], 12, 23, goes[12], goes[23], 24, 39, goes[24], goes[39])
    covered = sorted(goes.values())
    first = [o for o in covered if o - 1 not in covered]
    says('RULES-FRONT-015', r'agree in record bytes (\d+) to (\d+), (\d+) to (\d+) and (\d+) to (\d+), and', *(y for o in first for y in (o, next(k for k in range(o, 129) if k + 1 not in covered))))
    marks = [o for o in range(88, 128) if evidence_a.value(base) != evidence_a.value(base[:88] + bytes(8) + base[96:o] + bytes([base[o] ^ 1]) + base[o + 1:]) and o > 95]
    says('RULES-FRONT-015', r'where `R` is 13 or higher in (\d+) to (\d+), whatever', marks[0], marks[-1])
    says('RULES-FRONT-013', r'the bytes `([0-9a-f ]+)` \(ASCII `(\w+)`\) when its `entry_mode` \(`u8` at record byte 84\) is (\d) and `([0-9a-f ]+)` \(ASCII `(\w+)`\)',
         evidence_a.LABEL['online'].hex(' '), 'ONLINE', evidence_a.ONLINE, evidence_a.LABEL['card'].hex(' '), 'CARD')
    says('RULES-FRONT-014', r'the first (\d+) bytes, in their order', len(evidence_a.value(base)))
    says('RULES-FRONT-016', r'record bytes (\d+) to (\d+) equal its evidence value in all (\d+) bytes', 88, 95, len(evidence_a.value(base)))
    # ---- proven and claimed, over all 36 combinations
    got = {k: [(o, e >> 1) for o in range(1, 7) for e in range(6) if front(o, e) == k] for k in (1, 2)}
    cards = lambda k: [o for o, on in got[k] if o != 6]
    says('RULES-FRONT-019', r'`entry_mode` \(`u8` at record byte 84\) (\d) or (\d) with authentication code (\d) or `entry_mode` (\d) with authentication code (\d), the card year shall take its result as (\d) \((\w+)\)',
         *cards(1), 0, *got[1][-1], front_a.PROVEN, 'proven')
    says('RULES-FRONT-020', r'`entry_mode` \(`u8` at record byte 84\) (\d), (\d) or (\d) with authentication code (\d) or `entry_mode` (\d) with authentication code (\d) or (\d), the card year shall take its result as (\d) \((\w+)\)',
         *cards(2), 0, 6, *[on for o, on in got[2] if o == 6], front_a.CLAIMED, 'claimed')
    says('RULES-FRONT-021', r'result as (\d) \((\w+)\), also when its evidence value is (\w+)', front_a.REFUSED, 'refused', 'correct' if front(3, 1) == 3 else 'wrong')
    says('RULES-FRONT-046', r'a mode `m` of (\d) to (\d), bits (\d) to (\d) a code `c` of (\d) to (\d), bits (\d) to (\d) a result `r` of (\d) or (\d) and bit (\d) zero, where `r = 1` only with `m` (\d) or (\d) and `c = (\d)` or with `m = (\d)` and `c = (\d)`, and `r = 2` only with `m` (\d) to (\d) and `c = (\d)` or with `m = (\d)` and `c` (\d) or (\d)',
         1, 6, 3, 4, 0, 2, 5, 6, 1, 2, 7, *cards(1), 0, *got[1][-1], cards(2)[0], cards(2)[-1], 0, 6, *[on for o, on in got[2] if o == 6])
    says('RULES-FRONT-040', r'`entry_mode \+ (\d+) × code \+ (\d+) × result`, [^\n]*?result \((\d) (\w+), (\d) (\w+)\), so that bit (\d) is', 8, 32, 1, 'proven', 2, 'claimed', 7)
    for i, w_ in (('RULES-FRONT-041', 'unchanged'), ('RULES-FRONT-042', 'unchanged')):
        says(i, r'`APPROVAL\.presentation` \(`u8` at byte 1\)(?: of every approval)? (\w+)[,.]', w_)
    A_, P_, L_ = F['AUTH'], F['APPROVAL'], F['LEDGER']
    end = lambda k, t=A_: t[k][0] + t[k][1] - 1
    says('RULES-FRONT-043', r'those that `REFUND-028` names for `R = (\d)` and, for an `AUTH_RECORD`, byte (\d),', 9, P_['presentation'][0])
    says('RULES-FRONT-047', r'shall have the code (\d+) or (\d+),', 0, 15)
    says('RULES-FRONT-049', r'shall each be at (\w+) `m \+ (\d)`', 'most', 1)
    says('RULES-FRONT-001', r'`R` is (\d+) and every other run parameter is in the range that `REFUND-003` gives for `R = (\d)`', 10, 9)
    says('RULES-FRONT-003', r'record bytes (\d+) to (\d+) of these records are zero [^\n]*? the first is run with `R = (\d+)` and the second with `R = (\d)`', 84, 95, 10, 9)
    says('RULES-FRONT-004', r'run with `R = (\d)` in place of (\d)', 5, 9)
    # ---- the engine
    says('ENGINE-OPS-177', r'with (\w+) calls of the compression function', 'two')
    says('ENGINE-OPS-164', r'returns `(\w+)`, it shall leave every byte of the record and of the addressed slot (\w+)', 'REJECT', 'unchanged')
    says('ENGINE-OPS-176', r'shall (\w+) byte (\d) of an APPROVAL slot or `op_scratch\[(\d)\]`', 'write', 1, 0)
    says('ENGINE-RUN-322', r'give byte (\d) of an APPROVAL slot as the field `(\w+)` at rules version (\d+)', 1, 'presentation', 10)
    says('ENGINE-RUN-323', r'accept parameters with `R` = (\d+) exactly when it accepts them with `R` = (\d)', 10, 9)
    # ---- the world
    codes = dict(zip(('SELLS_ONLINE', 'PRESENTATION', 'FORGERY'), (w.SITE, w.PRESENTATION, w.FORGERY)))
    for i, name in (('WORLD-860', 'SELLS_ONLINE'), ('WORLD-861', 'PRESENTATION'), ('WORLD-865', 'FORGERY')):
        says(i, r'concern `(\w+)`, number (\d+)', name, codes[name])
    for i in ('WORLD-866', 'WORLD-867'):
        says(i, r'`(\w+)` stream \(concern (\d+)\)', 'FORGERY', w.FORGERY)
    for name, key in w.LINES.items():
        says('WORLD-859', r'`%s = (\d+)`' % name, w.presented[key])
    says('WORLD-866', r'`entry_mode` (\d) where the merchant sells online and (\d) where it does not, and `evidence` and `evidence_value` (\d)', front_a.ONLINE, front_a.SWIPE, 0)
    says('WORLD-869', r'zero in their payload bytes `(\d+)\.\.(\d+)`', 18, 64)
    says('WORLD-892', r'the payload bytes `(\d+)\.\.(\d+)` of a request', 84 - 64, 96 - 64)
    says('WORLD-874', r'each of the kinds (\d+) to (\d+) and (\d+) to (\d+) once', 1, 64, min(w.KINDS), max(w.KINDS))
    says('PROOF-1690', r'each of the mutation kinds (\d+) to (\d+) and (\d+) to (\d+) of', 1, 64, min(w.KINDS), max(w.KINDS))
    says('WORLD-870', r'but for payload bytes `(\d+)\.\.(\d+)`', 84 - 64, 96 - 64)
    says('WORLD-871', r'if the reference model [^\n]*? does (not) dead-letter [^\n]*?`NC-GYM-CARD-WORLD-(\d+)` writes, [^\n]*?exit code (\d+)', 'not', 867, 70)
    recs, _, n = w.generate(w.presented)
    dead = len(played_dead(recs))
    says('WORLD-872', r'shall be (\w+) the difference of the manifest\'s `requests_forged` and its `requests_forged_claimed`, each with reason (\d+) and operator index (\d)',
         {2: 'twice'}.get(dead // (n['requests_forged'] - n['requests_forged_claimed'])), reason, op)
    says('WORLD-891', r'non-zero payload byte among (\d+), (\d+) and `(\d+)\.\.(\d+)` of an authorization leg', 86 - 64, 87 - 64, 96 - 64, 64)
    says('WORLD-893', r'an `entry_mode` outside (\d) to (\d), an `evidence` above (\d)', modes[0], modes[-1], over[0] - 1)
    says('WORLD-896', r'that it returns for rules version (\d) and after them the kinds (\d+) to (\d+)', 9, min(w.KINDS), max(w.KINDS))
    for i in ('WORLD-897', 'WORLD-911'):
        says(i, r'one of the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says('WORLD-899', r'kind from (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says('WORLD-900', r'`v = below\((\d+)\)` and invert bit `v mod (\d)` of payload byte `(\d+) \+ v / (\d)`', w.OFFERS[95], 8, 24, 8)
    says('WORLD-902', r'clear bit (\d) of `evidence` and set `evidence_value` to (\d)', 0, 0)
    says('WORLD-903', r'leave `entry_mode` (\d) as it is and set any other to (\d)', front_a.ONLINE, front_a.SWIPE)
    says('WORLD-907', r'the `below\((\d+)\)`-th', len(w.CONTRADICTIONS))
    says('WORLD-908', r'the `below\((\d)\)`-th, from 0, of: byte (\d+) to (\d+), (\d+) and (\d+); byte (\d+) to (\d+), (\d+) and (\d+)', w.OFFERS[103], 20, 0, 7, 255, 21, 6, 8, 128)
    says('WORLD-910', r'with `entry_mode` (\d) and `evidence` (\d) where the request has the mode (\d) or (\d), and (\d) and (\d) otherwise', 6, 5, 5, 6, 1, 1)
    says('WORLD-915', r'dead-lettered the changed `(\w+)` leg, with reason (\d+)', 'AUTH_RECORD', reason)
    for i in ('WORLD-912', 'WORLD-914'):
        says(i, r'dead-lettered (both) [^\n]*?with reason (\d+)', 'both', reason)
    says('WORLD-916', r'`presentation` with the result (\d)', front_a.PROVEN)
    # ---- the proof
    for i, flag in (('PROOF-1681', '--rules-version'), ('PROOF-1683', '--rules-version')):
        says(i, r'`%s (\d+)`' % flag, 10)
    says('PROOF-1684', r'and (\w+) for the code (\d)', 'none', 8)
    says('PROOF-1685', r'has the result (\d), named `(\w+)`, the number of those with the result (\d), named `(\w+)`, and the number of dead-lettered [^\n]*?, named `(\w+)`', 1, 'proven', 2, 'claimed', 'refused')
    says('PROOF-1691', r'the mutation kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says('PROOF-1711', r'For each of the (\d+) bits [^\n]*?a dead letter with reason (\d+) and operator index (\d)', 64, reason, op)
    says('PROOF-1709', r'test cases (\d) to (\d) of RFC 4231', 1, 7)
    says('PROOF-1715', r'`op_scratch\[0\]` set to (\d), to (\d), to (\d) and to (\d+), [^\n]*?bits (\d) and (\d) of `presentation`, which must be (\d)', 0, 3, 4, 255, 5, 6, 3)
    d, recs = ex.stream(ex.named('F27'))
    x = Model(**d)
    for q in recs:
        x.push(q)
        if q[22] == 0xFF:
            break
    log = x.auth(0).decision_log
    says('PROOF-1717', r'holds log entry (\d) for request 0, log entry (\d) for request 1 and `legs` (\d) in the APPROVAL slots (\d) and (\d), and names (\w+) dead letter', log & 15, log >> 4 & 15, x.approval(0, 0).legs | x.approval(0, 1).legs, x.P0, x.P0 + 1, WORDS[len(x.dlq)])
    says('PROOF-1727', r'the planted values (\d+) and (\d+) of', *[p[1][3] for p in c.PLANTED if not p[3]])
    # ---- the two records in full, and every version number and exit code that a line names
    for i in ('RULES-FRONT-017', 'RULES-FRONT-018'):
        b = bytes.fromhex(re.search(r'record bytes `([0-9a-f ]{100,})`', text[i][1])[1]) + bytes(32)
        assert len(b) == 128 and front_a.formed(b) and result(b) == front_a.PROVEN and front_a.seal(b) == b
        says(i, r'account (\d+) for request \d+ \(account slot (\d+), approval slot (\d+)\) with ([\d,]+) cents', u(b, 64, 4) - 1, u(b, 64, 4), u(b, 68, 4), comma(u(b, 24, 8)))
        says(i, r'for request (\d+) \(', (u(b, 68, 4) - 7) % 20)
        says(i, r'`sequence_id` ([\d,]+), `timestamp_ns` ([\d,]+) [^\n]*?, merchant (\d+), category (\d+), issuer (\d+), `answer_ms` ([\d,]+),', *(comma(u(b, o, n)) for o, n in ((0, 8), (8, 8))),
             u(b, 72, 4), u(b, 76, 2), u(b, 78, 2), comma(u(b, 80, 4)))
        says(i, r'followed by (\d+) zero bytes, with `record_crc32 = 0x([0-9A-F]+)`', 32, '%08X' % u(b, 40, 4))
    names = r'(?:rules versions?|set_rules_version\(|--rules-version|--apply-rules|RecordKind::all\(|`R` is|`R` = |`R = |R = |value other than|for|gives at|is not(?= \d\d)) ?(\d+)(?![\d,.%]| (?:zero|bytes|times))'
    for i in new:
        t, exits = text[i][1], (65 if 'manifest reader' in text[i][1] else 70 if 'reference model' in text[i][1] else 1 if 'digests of the programs' in text[i][1] else 64)
        for pattern, right in ((names, {5, 6, 9, 10}), (r'(?:exit code|exit) (\d+)', {exits})):
            for k, g in enumerate(re.finditer(pattern, t)):
                if int(g[1]) < 13 or pattern != names:
                    says(i, '(?:' + pattern.replace('(\\d+)', '\\d+') + r'[^\n]*?){%d}' % k + pattern, g[1] if int(g[1]) in right else sorted(right))
    says('PROOF-1703', r'other than (\d+) front cases', len([s for s in ex.sections() if s.split('.')[0] in FRONT_CASES]))
    says('PROOF-1710', r'each of the (\d+) messages', len(json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'vectors.json')))['values']))
    says('WORLD-909', r'invert bit (\d) of payload byte (\d+)', 0, 88 - 64)
    says('WORLD-880', r'each of the (\w+) combinations', WORDS[len(got[1]) + len(got[2])])
    says('WORLD-882', r'a refused (\w+)', 'request')
    says('PROOF-1696', r'under (\d+) seeds with (\d+) kills', 3, 25)
    says('PROOF-1727', r'values (\d+) and', 68)
    return out


FRONT_CASES = ['F%02d' % n for n in (*range(1, 13), *range(15, 30), *range(32, 36))]


def streams_at_10(seed):
    """The seed-th random stream of version 10."""
    return [(d, recs) for d, recs in (c.streams.make(s) for s in range(20)) if d['R'] == 10][seed]


def played_dead(recs):
    m = Model(**w.generate(w.presented)[1])
    for r in recs:
        m.push(r)
    return m.dlq


TURNS = (('unchanged', 'changed'), ('dead-letter it', 'accept it'), ('`REJECT`', '`PASS`'), ('refused', 'claimed'), ('proven', 'claimed'), (' equal ', ' other '), ('at most', 'at least'), ('nothing', 'something'))


def false(docs, found):
    """Each requirement line of version 10 made false by rule, one place at a time."""
    by = collections.defaultdict(list)
    for doc, pattern, want in found:
        g = re.match(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', pattern)
        if g:
            by[g[1]].append((doc, pattern, want))
    made, seen, bare = collections.Counter(), collections.Counter(), collections.defaultdict(list)
    for f, t in docs.items():
        for g in re.finditer(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)\*\* — (.*)$', t, re.M) if f.endswith('-specs.md') else ():
            leaf, n, line = g[1], int(g[2]), g[3]
            if leaf not in NEW or not NEW[leaf][0] <= n <= NEW[leaf][1]:
                continue
            i, plain = '%s-%03d' % (leaf, n), re.sub(r'§[\d.]+|(?:[A-Z]+-)+\d+|\d{4}-\d\d-\d\dT[\d:]+Z|`[0-9a-f ]{20,}`|RFC \d+', lambda q: '~' * len(q[0]), line)
            lies = [('number', q.start(), q.end(), format(int(q[0].replace(',', '')) + 1, ',' if ',' in q[0] else 'd')) for q in re.finditer(r'(?<![\w.,])\d[\d,]*(?!\w)(?<!,)', plain)]
            lies += [('word', q.start(), q.end(), b) for a, b in TURNS for q in re.finditer(re.escape(a), plain)]
            caught = 0
            for kind, a, b, new in lies:
                bad = '- [ ] **NC-GYM-CARD-%s** — %s' % (i, line[:a] + new + line[b:])
                hit = bool(by[i]) and bool(told({**docs, f: bad}, by[i]))
                made[leaf.split('-')[0], kind] += 1
                seen[leaf.split('-')[0], kind] += hit
                caught += hit
            if not caught:
                bare[leaf].append('%03d' % n)
    for k in sorted(made):
        print('  ', *k, 'false', made[k], 'noticed', seen[k])
    for leaf, ns in bare.items():
        print('   by reading alone', leaf, len(ns), 'lines:', ' '.join(ns))
    print(sum(made.values()), 'false sentences made by rule,', sum(seen.values()), 'noticed')
    return []


def front(mode, ev):
    """What a leg with this mode, this evidence byte and a correct value proves."""
    r = bytearray(front_a.DECIDE(1, 7, 100, ex.A.ts('2028-01-01T09:30'), merchant=77, mcc=5411, issuer=1))
    r[84], r[85] = mode, ev
    if ev & 1:
        r[88:96] = evidence_a.value(bytes(r))
    return result(bytes(r))


def padded(n):
    return bytes(n) + b'\x80' + bytes((55 - n) % 64) + bytes(8)


def mutants(docs):
    """The table of mutants names each misreading of front_check.py once, with an example that it breaks; those the invariants miss are marked."""
    table = docs[P].split('### 20.7 Mutants and allocations')[1].split('| Mutant | Caught by |')[1].split('\n\n')[0]
    rows = {k: (n, bool(miss)) for k, n, miss in re.findall(r'^\| (.*?) \| (F\d+)(\. The invariant checker misses it)? \|$', table, re.M)}
    worked = {c.titled(what): (n, silent) for what, n, silent in c.mutants()}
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
                'F%02d' % (int(old[1:]) + 1) if re.fullmatch(r'F\d+', old) else old + 'x'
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
    elif cmd == 'false':
        err = false(docs, facts())
    elif cmd == 'mutants':
        rows = c.mutants()
        print(*('| %s | %s%s |' % (c.titled(what), n, '. The invariant checker misses it' * silent) for what, n, silent in rows), sep='\n')
        return True
    else:
        err = planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or ['lines'])[0]))
