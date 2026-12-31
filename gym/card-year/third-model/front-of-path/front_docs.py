"""Checks the documents of rules version 10 against the models, the world and themselves. Standard library only.

python3 front_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every id of version 10
                               cited by a design document, one "shall", no network's name in a specs file; each line that ends at
                               version 9 is bounded in its own words and has a counterpart that is there
python3 front_docs.py facts    the numbers and names in the prose and tables of the documents, each worked out from code or runs
python3 front_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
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
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in new - set(text)]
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
            err += [('ends at 9 and does not say so', i) for i in left if not re.search(r'`R` is (6 to 9|9 or lower)', text.get(i, ''))]
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 10', i) for i in right if i not in new]
    bounded = [i for i, t in text.items() if i not in new and re.search(r'`R` is (6 to 9|9 or lower)', t)]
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
    # ---- section 5
    kinds = {'chip that is proven': (1, 0, 1), 'contactless card': (2, 0, 1), 'claimed swipe': (3, 0, 2), 'confirmed online checkout': (6, 2, 1), 'chip with a wrong value': (1, 0, 3)}
    for name, (mode, online, res) in kinds.items():
        says(D, r'A chip that is proven is \d+[^\n]*?%s (\d+)' % name if name != 'chip that is proven' else r'A chip that is proven is (\d+)', mode + 8 * online + 32 * res)
    says(D, r'(\w+) forged requests of 20,000 and one of 10,000 would use up the ([\d,]+) cents', 'Two', comma(base['STANDIN_DAY_SUM']))
    # the examples that the text names, by words of their titles
    titles = {s.split('.')[0]: s.split('\n')[0] for s in ex.sections()}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    for row, *words in ((r'\*\*Request limit\*\*, version 5', 'counted by the request limit', 'use the limit up as well'), ('— at a limit that is used up', 'Presentation, request limit, funds'),
                        (r'\*\*Stand-in\*\*, version 6', 'and a late issuer', 'limits are used up', "nothing of the network's", 'Overtaken and forged'),
                        ('— an advice for a refused request', 'An advice for a refused'), ('— a request beyond the log', 'Beyond the log'), (r'\*\*Expiry\*\*, version 4', 'A hold that ends'),
                        (r'\*\*Clearing\*\*, every version', 'A clearing for a refused'), (r'\*\*A stop\*\*, every version', 'A stop between the legs')):
        n = named(*words)
        says(D, r'\| %s \|[^\n]*\| %s \|\n' % (row, ', '.join([r'(F\d+)'] * len(n))), *n)
    says(D, r'is not claimed \(example (F\d+)\)', *named('Legs that differ'))
    says(D, r'with their messages and values \(example (F\d+)\)', *named('Known bytes'))
    says(P, r'can tell it from a genuine one \((F\d+)\)', *named('step down'))
    says(P, r'count toward a request limit \((F\d+)\)', *named('counted by the request limit'))
    # ---- the world
    accepted = '0 … 1000'
    says(W_, r'have these (\w+) settings beside those of §2.4 to §2.8', WORDS[len(w.LINES)])
    for name, key in w.LINES.items():
        says(W_, r'\| `%s` \| (\d+) \| `([^`]+)` \|' % name, w.FRONT[key], accepted)
        says(W_, r'\n%s = (\d+)\n' % name, w.FRONT[key])
        says(W_, r'(?s)### 18\.2.*?`%s = (\d+)`' % name, w.presented[key]) if name != 'online_permille' else says(W_, r'and these settings [^:]*: `online_permille = (\d+)`', w.presented[key])
    recs, par, n = w.generate(w.presented)
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2]
    says(W_, r'It has ([\d,]+) records with ([\d,]+) requests, (\d+) of them forged and (\d+) of these refused', comma(len(recs)), comma(len(asks)), n['requests_forged'], sum(result(r) == 3 for r in asks))
    says(W_, r'One request in (\w+) is forged', WORDS[round(len(asks) / n['requests_forged'])])
    added = sum(len(l) for _, l in w.additions(w.presented, n))
    says(W_, r'the lines of versions 2 to 6, and (\w+) more\. The (\w+) settings stand directly after `(\w+)`', WORDS[added], WORDS[len(w.LINES)], 'advice_delay_max_s')
    says(W_, r'A version 10 manifest has (\w+) lines more than one of version 6', WORDS[added])
    says(W_, r'(\w+) counts stand directly after `(\w+)` \([^)]*\): `(\w+)`, `(\w+)`, the forged requests that were written, and `(\w+)`', WORDS[len(w.COUNTS)].capitalize(), 'advices_beyond_range', *w.COUNTS)
    for name, number in (('SELLS_ONLINE', w.SITE), ('PRESENTATION', w.PRESENTATION), ('FORGERY', w.FORGERY)):
        says(W_, r'\| `%s` \| (\d+) \|' % name, number)
    says(W_, r'The concerns (\d+) to (\d+) are those of version 10', w.SITE, w.FORGERY)
    says(W_, r'Version 10 adds the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    says(W_, r'Version 10 has the (\d+) kinds of version 6 and (\w+) more', min(w.KINDS) - 1, WORDS[len(w.KINDS)])
    says(W_, r'(?:the first (?=\d+ those of 10\b)|MUTATION_KINDS: \[&str; )(\d+)', max(w.KINDS))     # by name once a later version adds kinds
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
        if k in w.OFFERS:
            says(W_, r'\| %d \| `\w+` \|[^\n]*`(?:v = )?below\((\d+)\)`' % k, w.OFFERS[k])
    says('proof/proof-specs.md', r'For each of the mutation kinds (\d+) to (\d+) of `world-design\.md` §18\.6', min(w.KINDS), max(w.KINDS))
    says(P, r'with one of the (\w+) kinds that version 6 does not have', WORDS[len(w.KINDS)])
    # ---- the engine
    says(G, r'\| `op_scratch\[0\]` \| Meaning \|\n\|---\|---\|\n\| (\d) \| (\w+) \|\n\| (\d) \| (\w+) \|\n\| (\d) \| (\w+) \|', front_a.PROVEN, 'proven', front_a.CLAIMED, 'claimed', front_a.REFUSED, 'refused')
    says(G, r'DECLINED_PRESENTATION: u8 = (\d+);', front_a.DECLINED_PRESENTATION)
    for n, name in enumerate(('CHIP', 'CONTACTLESS', 'SWIPE', 'KEYED', 'ON_FILE', 'ONLINE'), 1):
        says(G, r'pub const %s: u8 = (\d);' % name, n)
    # ---- the proof
    streams = [n for n in titles if n not in ex.SPECIAL]
    six = [n for n in streams if ex.stream(next(s for s in ex.sections() if s.startswith(n + '.')))[0]['R'] == 6]
    says(P, r'(F\d+), (F\d+), (F\d+) and (F\d+) are tables of legs, bytes and parameters', *sorted(ex.SPECIAL))
    says(P, r'one stream each, (F\d+) at rules version 6 and all others at 10, so the suite has \*\*(\d+) front cases\*\*', *six, len(streams))
    says('proof/proof-specs.md', r'fail if it ran other than (\d+) front cases', len(streams))
    says('proof/proof-specs.md', r'examples F01 to (F\d+) and (F\d+) to (F\d+) of', 'F12', 'F15', 'F29')
    whole = c.json.load(open(os.path.join(c.HERE, 'vectors.json'), encoding='utf-8'))
    says(P, r'the (\d+) messages and values of', len(whole['values']))
    says('proof/proof-specs.md', r'each of the (\d+) messages in the list `values`', len(whole['values']))
    rows = P, r'\| %s \| (\d), `(\w+)` \| (\d+) \| %d \| %s \| (VF\d) \|'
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
            says(P, rows[1] % (name + (', at the listed CHECKPOINT' if name == 'F27' else ''), v, {'': '—', 'well formed': 'the kind `well-formed`', 'the ingress': 'its ingress'}[known]),
                 slot, {1: 'presentation', 49: 'response'}[off], u(x.slot(slot).b, off, size), want)
    return out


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
    else:
        err = planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or ['lines'])[0]))
