"""Checks the documents of rules version 6 against the models, the world and themselves. Standard library only.

python3 standin_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every id of version 6
                                 cited by a design document, one "shall", no network's name in a specs file
python3 standin_docs.py facts    the numbers and names in the prose and tables of the documents, each worked out from code or runs
python3 standin_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
import os
import re
import sys
import standin_check as c
import standin_examples as ex
import standin_world as w
from standin_a import CHECKPOINT, Model, u
ROOT = os.path.normpath(os.path.join(c.HERE, '../../../../docs/intent/gym/card-year'))
LEAVES = 'rules', 'engine', 'world', 'proof'
NEW = {'RULES-STANDIN': (1, 91), 'ENGINE-OPS': (79, 99), 'ENGINE-TICK': (39, 45), 'ENGINE-SETTLE': (89, 92), 'ENGINE-RUN': (228, 234),
       'WORLD': (465, 535), 'PROOF': (1318, 1375)}
WORDS = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen'.split()


def documents():
    return {os.path.relpath(os.path.join(d, f), ROOT): open(os.path.join(d, f), encoding='utf-8').read()
            for d, _, fs in os.walk(ROOT) for f in fs if f.endswith('.md')}


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', t, re.M)]
    ids = collections.Counter(i for _, _, i, _ in all_)
    err = [('twice', i) for i, n in ids.items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in new - set(ids)]
    err += [('above the range', i) for i in ids for k, (a, b) in NEW.items() if re.fullmatch(k + r'-\d+', i) and int(i[-4:].strip('-')) > b]
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in ids]
        names = '|'.join(sorted({i.split('-')[1] for i in ids if i.startswith('RULES')}))
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in ids and 'ENGINE-' + m not in ids]
    cited = set()
    for f, t in docs.items():
        if f.endswith('-design.md'):
            cited |= set(re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t))
    named = docs['rules/stand-in-design.md'].split('## 16. Specification Map')[1].split('## 17')[0]
    cited |= {'RULES-STANDIN-' + n for n in re.findall(r'\b(\d{3}) ', named)}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, text in all_:
        if i in new:
            if len(re.findall(r'\bshall\b', text)) != 1 or re.search(r'\b(should|may|might)\b', text) or mark != ' ':
                err.append(('form', i))
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    print(len(all_), 'lines,', len(new), 'of version 6')
    return err


def noon():
    """`standin` with a CHECKPOINT after each TICK that has none: barriers, those with a counter above 0, those on which an answer depends."""
    recs, par, _ = w.generate(w.standin)
    out, e = [], 0
    for r in recs:
        mark = r[22] == 0xFF
        e += mark or r[22] == 0xFC and u(r, 8, 8) // 10**6 % w.DAY > 0
        out += [CHECKPOINT(e, u(r, 8, 8))] if mark else [r]
        if r[22] == 0xFC and u(r, 8, 8) // 10**6 % w.DAY:
            out.append(CHECKPOINT(e, u(r, 8, 8)))
    m, above, needed = Model(**par), 0, 0

    def again(zero):
        z = Model(**par)
        for h, s in m.slots.items():
            z.slot(h).b[:] = s.b
        for a in range(m.A) if zero else ():
            z.auth(a).b[32:36], z.auth(a).b[38] = bytes(4), 0
        return z
    for i, r in enumerate(out):
        m.push(r)
        if r[22] == 0xFF and any(m.auth(a).standin_count for a in range(m.A)):
            above += 1
            x, y, differ = again(False), again(True), False
            for q in out[i + 1:]:
                differ |= x.push(q) != y.push(q) and q[22] == 1
                if q[22] == 0xFF:
                    break
            needed += differ
    return sum(r[22] == 0xFF for r in out), above, needed


def facts():
    """[(document, pattern, the groups wanted)]"""
    out = []
    comma = lambda v: format(v, ',')

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    D, E, P, W_ = 'rules/stand-in-design.md', 'rules/stand-in-examples.md', 'proof/proof-design.md', 'world/world-design.md'
    base, m = ex.BASE, Model(**ex.BASE)
    says(E, r'Then `C = (\d+)` and `slot_count = (\d+)`: WORLD 0; AUTH (\d+), (\d+); LEDGER (\d+), (\d+); STATEMENT (\d+), (\d+); APPROVAL (\d+) to (\d+) for account 0 and (\d+) to (\d+) for account 1',
         m.C, m.slot_count, 1, 2, 3, 4, 5, 6, m.P0, m.P0 + m.N - 1, m.P0 + m.N, m.slot_count - 1)
    says(E, r'has slot `(\d+) \+ n`', m.P0)
    for k in ('A', 'DAYS', 'N', 'I', 'R', 'RUN_TAG', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', *c.NAMES):
        if k in base:
            says(E, r'(?s)Common to all.*?`%s = ([\d,]+)`' % k, comma(base[k]))
    # who answers on which day, counted from the runs
    played = {}
    for s in ex.sections():
        n = s.split('.')[0]
        if n not in ex.SPECIAL:
            par, recs = ex.stream(s)
            x = Model(**par)
            for r in recs:
                x.push(r)
            played[n] = par, recs, x

    def day(n, iso):                                        # approvals by the network with a time of that day
        par, recs, x = played[n]
        t = ex.A.ts(iso)
        return sum(r[22] == 1 and r[20] == 2 and t <= u(r, 8, 8) < t + 86_400 * 10**9 and x.slot(u(r, 68, 4)).response == 6 for r in recs)
    for n, text, iso in (('S46', '2 January', '2028-01-02T00:00:00'), ('S47', '1 January', '2028-01-01T00:00:00')):
        says(E, r'(?s)### %s\..*?(\w+) approvals carry times of %s, with a limit of (\w+)' % (n, text), WORDS[day(n, iso)].capitalize(), WORDS[played[n][0]['STANDIN_DAY_COUNT']])
    x = played['S62'][2]
    says(E, r'There are (\w+) statements for each account here, so the APPROVAL slots of account 0 begin at (\d+)', WORDS[x.C], x.P0)
    asked = [(u(r, 68, 4) - played['S65'][2].P0) % 300 for r in played['S65'][1] if r[22] == 1 and r[20] == 2]
    top = next(q for q in asked if q > 16)                  # the first request beyond the log
    says(E, r'Request (\d+) leaves (\d+) numbers out', top, top - sum(q < top for q in set(asked[:asked.index(top)])))
    added = sum(len(l) for _, l in w.additions({**w.old.limits, **w.STANDIN, 'R': 6}, [], dict(advices=0, advices_beyond_range=0)))
    says(E, r'the (\w+) lines that version 5 does not have', WORDS[added])
    # the rules design
    for k, d in (('STANDIN_TIMER_MS', 'timer'), ('STANDIN_MAX_AMOUNT', 'max_amount'), ('STANDIN_DAY_SUM', 'day_sum'), ('STANDIN_DAY_COUNT', 'day_count')):
        lo, hi = w.ACCEPTED[k.lower()]
        says(D, r'\| `%s` \| [^|]* \| `(\d+) \.\.= ([\d,]+)` \| ([\d,]+) \|' % k, lo, comma(hi), comma(w.STANDIN[d]))
        says(W_, r'\| `%s` \| ([\d,]+) \| `(\d+) … ([\d,]+)`' % k.lower(), comma(w.STANDIN[d]), lo, comma(hi))
    s = w.STANDIN
    says(D, r'HR-S2 [^\n]*\| ([\d,]+) ms', comma(s['timer']))
    says(D, r'HR-S3 \| Limits \| ([\d,]+) cents for one approval, ([\d,]+) cents and (\w+) approvals', comma(s['max_amount']), comma(s['day_sum']), WORDS[s['day_count']])
    says('decisions/stand-in.md', r'a timer of ([\d,]+) ms, an approval of at most ([\d,]+) cents, and at most ([\d,]+) cents and (\w+) approvals',
         comma(s['timer']), comma(s['max_amount']), comma(s['day_sum']), WORDS[s['day_count']])
    titles = {n: s.split('\n')[0] for s in ex.sections() for n in [s.split('.')[0]]}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    for row, *words in ((r'\*\*Request limit\*\*, version 5', "the network's answer stands", 'declines uses one up'),       # section 7
                        ('— on a request that is not routed', 'wrong issuer number at a limit'), ('— on a repeat', 'from before the limit'),
                        ('— beyond the log', 'Beyond the log and under a limit'), (r'\*\*Expiry\*\*, version 4', 'never advised waits'),
                        ('— an advice after that day', 'after the day on which the hold'), ('— a clearing after the end of an advised hold', 'hold that has ended'),
                        (r'\*\*Late fee\*\*, version 3', 'late fee'), (r'\*\*Payments out of turn\*\*, version 3', 'payment out of turn'),
                        (r'\*\*A stop\*\*, every version', 'A stop in the middle', "both parties' books open")):
        n = named(*words)
        says(D, r'\| %s \|[^\n]*\| %s \|\n' % (row, ', '.join([r'(S\d+)'] * len(n))) if row.startswith('—') or 'stop' in row else
             r'\| %s[^\n]*\| %s \|\n' % (row, ', '.join([r'(S\d+)'] * len(n))), *n)
    says(D, r'a UTC day meets at most two sets of limits \(example (S\d+)\)', *named('Two sets of limits'))
    says(D, r'It uses the new counters \(example (S\d+)\)', *named('behind the TICK that closed'))
    says(D, r'whose answer depends on the counters \(example (S\d+)\)', *named('A stop in the middle'))
    says(D, r'says nothing about these (\w+) bytes', WORDS[4 + 1])
    # the world design
    says(W_, r'version 6 (\w+) more, after those', WORDS[len(w.KINDS)])
    says(W_, r'and a version 6 manifest (\w+) more\. A mutated', WORDS[added])
    says(W_, r'and (\w+) more\. (\w+) are parameter lines, directly after `request_limit_spread_days`', WORDS[added], WORDS[len(w.LINES)].capitalize())
    says(W_, r'Version 6 adds the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', max(w.KINDS))
    # the proof design
    streams = [n for n in (s.split('.')[0] for s in ex.sections()) if n not in ex.SPECIAL]
    says(P, r'S44, S45 and S66 are about parameters.*?The other \*\*(\d+)\*\* are one stream each, (S\d+) at rules version 5', len(streams), *[n for n in streams if played[n][0]['R'] == 5])
    says('proof/proof-specs.md', r'fail if it ran other than (\d+) stand-in cases', len(streams))
    all_, above, needed = noon()
    says(P, r'find (\d+) of its (\d+) barriers with a counter above 0, and (\d+) on which an answer depends', above, all_, needed)
    says(P, r'`hostile-standin` and one for each of the (\w+) new mutation kinds', WORDS[len(w.KINDS)])
    parts = 2**3
    says(P, r'and 18 for each of the seven others, (\d+) in all', 6 + (parts - 1) * 18)
    says(P, r'\| `matrix` \| `standin`, (\d+) cells', parts + 1 + 16)
    says('proof/proof-specs.md', r'its \*cases\* are the (\d+) of `proof-design\.md` §11\.4, of which (\d+) run below', 7 * 2 * 2 + 2 * 4, 7 * 2 * 2)
    d, recs = ex.stream(ex.named('S41'))
    x = Model(**d)
    for r in recs:
        x.push(r)
        if r[22] == 0xFF:
            break
    a = x.auth(0)
    says(P, r'Its image has `standin_sum` ([\d,]+) and `standin_count` (\d+)', comma(a.standin_sum), a.standin_count)
    for name, (slot, off, size, v), ingress, want in c.PLANTED:
        if slot == 1:
            field = {32: '`standin_sum`', 36: '`network_next`', 38: '`standin_count`', 39: 'reserved byte 39'}[off]
            says(P, r'\| %s \| ([\d,]+) \| %s \| (\w+) \| (\w+) \|' % (field, comma(v)), comma(u(x.slot(slot).b, off, size)), 'yes' if ingress else 'no', want.replace('INV-013', 'V13'))
    return out


def mutants(docs):
    """The table of stand-in mutants names each misreading of standin_check.py, with an example that it breaks."""
    t = docs['proof/proof-design.md'].split('Stand-in has these mutants')[1].split('\n\n')[1]
    rows = {k[0].upper() + k[1:]: n for k, n in re.findall(r'^\| (.*?) \| (S\d+)', t.replace('| `network_next`', '| network_next').replace('| `window_next`', '| window_next'), re.M)}
    err = [('mutant without a row', x[0]) for x in c.W if x[0][0].upper() + x[0][1:] not in rows]
    for what, *pairs in c.W:
        n = rows.get(what[0].upper() + what[1:])
        if n and not c.broken(ex.named(n), lambda d, mod=c.plant(pairs): c.new_b(d, mod)):
            err.append(('passes the example named', what, n))
    print(len(c.W), 'misreadings,', len(rows), 'rows that name an example')
    return err


def told(docs, found):
    err = []
    for doc, pattern, want in found:
        got = re.search(pattern, docs[doc])
        if not got or got.groups() != want:
            err.append((doc, pattern[:70], 'text', got and got.groups(), 'worked out', want))
    return err


def planted(docs, found):
    n, silent = 0, []
    for doc, pattern, want in found:
        got = re.search(pattern, docs[doc])
        for k in range(1, len(want) + 1):
            a, b = got.span(k)
            old = got[k]
            new = format(int(old.replace(',', '')) + 1, ',' if ',' in old else 'd') if re.fullmatch(r'[\d,]+', old) else \
                'S%d' % (int(old[1:]) + 1) if re.fullmatch(r'S\d+', old) else old + 'x'
            n += 1
            if not told({**docs, doc: docs[doc][:a] + new + docs[doc][b:]}, [(doc, pattern, want)]):
                silent.append((doc, old))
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
