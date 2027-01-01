"""Checks the documents of rules version 17 against the models, the world and themselves. Standard library only.

python3 complete_docs.py lines   every requirement line of the four leaves: ids unique, every cited id there, every id of version
                                 17 cited by a design document, one "shall", no network's name in a specs file; each older line that ends at 16
                                 is in a table of the version 17 part of its leaf, with a counterpart that is there
python3 complete_docs.py facts   the numbers in the prose and tables that this file lists, each worked out from code or runs. What it
                                 does not list it does not see: a sentence without a number, a word in a line that turns its
                                 meaning, a figure of a source, and most requirement lines of engine, world and proof
python3 complete_docs.py planted  changes each of these numbers in a copy of the text, one at a time: each is noticed
"""
import collections
import re
import sys
import complete_check as c
import complete_examples as ex
import complete_world as w
import standin_docs as six
from complete_a import CHECKPOINT, COUNTS, DECIDE, F, NEVER, NEW, OPENACC, SUMS, TICK, V, Model, day_of, ts, u  # noqa: F401
from standin_docs import ROOT, documents, planted, told

OWN = {'RULES-STANDIN': (92, 179), 'ENGINE-OPS': (351, 367), 'ENGINE-TICK': (221, 224), 'ENGINE-SETTLE': (261, 266), 'ENGINE-RUN': (441, 449),
       'WORLD': (1421, 1485), 'PROOF': (2191, 2233)}
TO_16 = r'(?:`R`|rules version(?: of the manifest)?) is (?:\d+ to 16|16 or lower)\b'      # how an older line ends below version 17
AT_16 = TO_16 + r'|`R` is 16(?:,| and `OFFERS`)'                                       # or holds at 16 and at no later one
TABLES = ((None, 'NC-GYM-CARD-RULES-', '| Line | Its counterpart where `R` is 17 or higher |'), ('engine/engine-specs.md', '', '| Line | Its counterpart where `R` is 17 or higher |'),
          ('world/world-specs.md', '', '| Line | Its counterpart at rules version 17 |'))
LINE = r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$'
R_, D_, S_, X_ = 'rules/stand-in-complete-design.md', 'decisions/stand-in-complete.md', 'rules/stand-in-complete-specs.md', 'rules/stand-in-complete-examples.md'
comma = lambda v: format(v, ',')


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    every = [(f, *m) for f, t in specs.items() for m in re.findall(LINE, t, re.M)]
    ids = collections.Counter(i for _, _, i, _ in every)
    err = [('twice', i) for i, n in ids.items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in OWN.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in sorted(new - set(ids))]
    names = '|'.join(sorted({i.split('-')[1] for i in ids if i.startswith('RULES')}))
    cited = set()
    for f, t in docs.items():
        full = set(re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t))
        short = {'RULES-' + m for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'ENGINE-' + m not in ids}
        err += [('cited and not there', f, m) for m in sorted(full | short) if m not in ids]
        if f.endswith('-design.md'):
            cited |= full | short
    for a, b in re.findall(r'\b(\d{3})\b(?: to (\d{3})\b)?', docs[R_].split('## 21. Specification Map')[1].split('\n## ')[0]):
        cited |= {'RULES-STANDIN-%03d' % n for n in range(int(a), int(b or a) + 1)}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    for f, mark, i, text in every:
        if i in new and (len(re.findall(r'\bshall\b', text)) != 1 or re.search(r'\b(should|may|might)\b', text) or mark != ' '):
            err.append(('form', i))
    for f in (S_, R_, X_):
        err += [('version', f, m) for m in re.findall(r'`R` is 17(?! or higher| to 19| and `LEDGER.opening_day`)[^.;]{0,30}', docs[f]) if 'every run parameter that' not in m]   # STANDIN-096
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    err += [('left open', f, m) for f, t in docs.items() if '-complete' in f or f.count('/') == 1 and 'stand-in' not in f for m in re.findall(r'@\w+@', t)]
    text = {i: t for _, _, i, t in every}
    ended = set()                                           # the lines that version 17 replaces, by the tables of the three leaves and the head of the fourth
    for f, prefix, head in TABLES:
        part = docs[f or S_][docs[f or S_].index(head):].split('\n\n')[0].strip()
        for row in part.split('\n')[2:]:
            left, right = ([(prefix + m)[12:] if not m.startswith('NC-') else m[12:] for m in re.findall(r'`([A-Z-]+-\d+)`', cell)] for cell in row.split('|')[1:3])
            ended |= set(left)
            err += [('no such older line', i) for i in left if i not in text or i in new]
            err += [('no counterpart', row)] * (not right) + [('counterpart not of version 17', i) for i in right if i not in new]
            if f != 'world/world-specs.md':                 # the lines of the world leaf name versions one by one
                err += [('replaced and does not end below 17', i) for i in left if not re.search(AT_16, text.get(i, ''))]
    head = re.search(r'`NC-GYM-CARD-PROOF-(\d+)` to `NC-GYM-CARD-PROOF-(\d+)` and `NC-GYM-CARD-PROOF-(\d+)` end at version 16', docs['proof/proof-specs.md'])
    ended |= {'PROOF-%d' % n for n in (*range(int(head[1]), int(head[2]) + 1), int(head[3]))}
    bounded = {i for i, t in text.items() if i not in new and re.search(TO_16, t)}
    err += [('bounded and in no table', i) for i in sorted(bounded - ended)] + [('in a table and not bounded', i) for i in sorted(ended - bounded) if not i.startswith('WORLD') and not re.search(AT_16, text.get(i, ''))]
    print(len(every), 'lines,', len(new), 'of version 17;', len(ended), 'older lines end below it')
    return err


def approved(R, days, step=True, **par):
    """days: for each day a list of amounts that the network must answer, None for an answer in time -> the sums approved a day."""
    d = {**ex.BASE, 'N': 128, 'DAYS': 12, 'R': R, **par}
    m, out, n = Model(**d), [], 0
    m.push(OPENACC(1, 99_000_000, 28, m.OPEN_NS))
    m.push(TICK(m.START_NS))
    for k, asked in enumerate(days):
        got, at = 0, m.START_NS + k * w.DAY * 10**6 + 9 * ex.H
        for j, x in enumerate(asked):
            r = m.push(DECIDE(1, m.P0 + n, x or 1, at + j * 10**9, answer_ms=0 if x is None else NEVER, issuer=1))
            got += x or 0 if r == 'code 6' else 0
            n += 1
        out.append(got)
        m.push(TICK(m.START_NS + (k + 1) * w.DAY * 10**6))
    return out


_floor = []


def floor():
    if not _floor:
        made = w.generate(w.standin_days)
        quiet = {**w.standin_days, 'answer_lost': 0, 'report_lost': 0, 'advice_s': 1, 'end': w.day('2028-02-29')}
        _floor.extend((made, w.floor(w.standin_days, made), w.floor(quiet)))
    return _floor


def facts():
    out = []

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    par = {**ex.BASE, **NEW}
    sums, counts = [par[k] for k in SUMS], [par[k] for k in COUNTS]
    # parameters
    says(R_, r'`STANDIN_DAY4_SUM` \| ' + ', '.join([r'([\d,]+?)'] * 4) + r' \|', *map(comma, sums))
    says(R_, r'`STANDIN_DAY4_COUNT` \| ' + ', '.join([r'(\d+)'] * 4) + r' \|', *counts)
    says(R_, r'\| HR-S21 \|[^|]*\| ' + ', '.join([r'([\d,]+?)'] * 4) + ' cents and ' + ', '.join([r'(\d+)'] * 4), *map(comma, sums), *counts)
    says(R_, r'The version\'s number is (\d+)', V)
    # figures of requirement lines
    def takes(n):
        try:
            return bool(Model(**{**ex.BASE, **dict.fromkeys(COUNTS, n)}))
        except Exception:
            return False
    most = max(n for n in range(40) if takes(n))
    says(S_, r'lies outside `0 \.\.= (\d\d)`, then', most)
    says(S_, r'<= COUNT\(4\) <= (\d+)`', most)
    says(S_, r'state in that manifest ([\d,]+) for a missing `STANDIN_DAY2_SUM`, `STANDIN_DAY3_SUM` or `STANDIN_DAY4_SUM` and (\d+) for', comma(sums[1]), counts[1])
    record = c.complete_a.LATE(1, 7, 20_000, ex.when('1 Jan 09:30:09'), seq=1_010, merchant=77, mcc=5411, issuer=1)
    says(S_, r'with `record_crc32 = (0x[0-9A-F]{8})`', '0x%08X' % u(record, 40, 4))
    says(S_, r'bit 2 for `AFTER_END`, bit 3 for `UNMATCHED` and bit (\d) for `UNREPORTED`', c.complete_a.UNREPORTED.bit_length() - 1)
    says('world/world-design.md', r'`outage_max_s` may be up to ([\d,]+), which is five days', comma(5 * 86_400))
    says('world/world-specs.md', r'rules version 17, 18, 20 or 21, when applying mutation kind `unknown_kind`[^\n]*of 0, (\d+) and 65,535', V + 1)
    runs = r'`standin-answers` and `standin-days`(?: under|:) (\d) seeds with (\d+) kills each'
    says('proof/proof-specs.md', runs, *re.search(runs, documents()['proof/proof-design.md']).groups())
    # bytes
    says(R_, r'\| LEDGER \| `(\d+)\.\.(\d+)` \| `block_first`', F['LEDGER']['block_first'][0], sum(F['LEDGER']['block_first'][:2]))
    says(R_, r'\| WORLD \| `(\d+)\.\.(\d+)` \| `standin_breaks`', F['WORLD']['standin_breaks'][0], sum(F['WORLD']['standin_breaks'][:2]))
    # section 9: what a silence allows
    three = [[20_000] * 3] * 5
    says(R_, r'approved \(S89\) \| ' + r' \| '.join([r'([\d,]+)'] * 5) + r' \|', *map(comma, approved(V, three)))
    says(R_, r'each day \(version 6\) \| ' + r' \| '.join([r'([\d,]+)'] * 5) + r' \|', *map(comma, approved(6, three)))
    fill = [[20_000, 20_000, 10_000, 5_000, 5_000, 5_000, 5_000, 5_000]] * 10
    most, daily = (approved(v, fill, STANDIN_DAY_COUNT=31, **{k: 31 for k in COUNTS[1:]}) for v in (V, 6))
    says(R_, r'Ten silent days allow at most `[\d, +]+= ([\d,]+)`, where a limit for each day allows ([\d,]+)', comma(sum(most)), comma(sum(daily)))
    slow = [[x for _ in range(4) for x in (20_000, None)]]
    says(R_, r'The count to midnight allows ([\d,]+)', comma(sum(approved(V, slow))))
    after = [[20_000, 20_000, None]] + [[20_000] * 3] * 3
    says(R_, r'The next three days have ([\d,]+) between them', comma(sum(approved(V, after)[1:])))
    says(R_, r'with requests of 20,000 that is ([\d,]+)\.', comma(sum(approved(V, [[20_000, 20_000]] + [[20_000] * 3] * 3)[1:])))
    big = dict(STANDIN_MAX_AMOUNT=99_999)
    quiet = approved(V, [[1], [], [], [74_999, 1], [50_000, 1]], **big)
    assert approved(V, [[1], [], [], [75_000], []], **big)[3] == 0
    says(R_, r'has ([\d,]+) left for that day, and day 5 has its own ([\d,]+): ([\d,]+) in two days', *map(comma, (quiet[3], quiet[4], sum(quiet[3:]))))
    says(R_, r'use what day 4 left, ([\d,]+)\. After it they use a new day 1, ([\d,]+)\. That one UTC day has ([\d,]+), where ([\d,]+) is its limit',
         comma(sums[3] - 1), comma(sums[0]), comma(sums[3] - 1 + sums[0]), comma(sums[0]))
    says(R_, r'it would be ([\d,]+), the figure of version 6\. In number, the excess is at most `(\d+) − 1 = (\d+)`', comma(sums[0] - 1), counts[3], counts[3] - 1)
    # the examples of version 6
    played = ex.older(c.new_a)[0]
    changed = ex.table()
    says(R_, r'The (\d+) examples of `stand-in-examples\.md` that play a stream[^.]*but for (\d+) of them', played, len(changed))
    says(R_, r'The other (\d+) hold as printed', played - len(changed))
    amount = [k for k in changed if 'another amount' in ex.six.named(k).lower() or k in ('S35', 'S39')]
    says(R_, r'when a block ends \(([S\d, ]+)\)\. In two a report names another amount than the record \(([S\d, ]+)\)',
         ', '.join(sorted(set(changed) - {'S35', 'S39'}, key=lambda s: int(s[1:]))), 'S35, S39')
    assert {'S35', 'S39'} <= set(amount)
    says(R_, r'Of (\d+) wrong programs planted in a model', len(c.W))
    # the decision page: the chosen option and version 6
    usd = lambda v: '$' + comma(v // 100)
    for row, days in (('Four silent days, each \\$200, \\$200, \\$200', three[:4]), ('Ten silent days, the same', three * 2), ('One day, four times \\$200, an answer in time after each', slow),
                      ('Monday \\$200, \\$200, then an answer in time; Tuesday to Thursday silent, each \\$200, \\$200, \\$200', after),
                      ('Day 1: \\$20\\. Day 4: four times \\$200\\. Day 5: three times \\$200', [[2_000], [], [], [20_000] * 4, [20_000] * 3])):
        says(D_, r'\| %s \| (\$[\d,]+) \|[^\n]*\| \*\*(\$[\d,]+)\*\* \|' % row, usd(sum(approved(6, days))), usd(sum(approved(V, days))))
    # the world
    W_, Q = 'world/world-design.md', w.standin_days
    for n, k in w.SETTINGS.items():
        lo, hi = w.ACCEPTED[n]
        says(W_, r'\| `%s` \| ([\d,]+) \| `(\d+) … ([\d,]+)`' % n, comma(w.DEFAULTS[k]), lo, comma(hi))
    for n, k in (('late_answer_lost_permille', 'answer_lost'), ('advice_lost_permille', 'report_lost')):
        says(W_, r'\| `%s` \| (\d+) \| `(\d+) … (\d+)`' % n, w.DEFAULTS[k], *w.ACCEPTED[n])
    value = dict(standin_day_sum='day_sum', standin_day_count='day_count', answer_slow_permille='slow_permille', answer_slow_max_ms='slow', outage_permille='outage_permille',
                 outage_max_s='outage_s', advice_delay_max_s='advice_s', late_answer_lost_permille='answer_lost', advice_lost_permille='report_lost', approvals_per_account='N', **w.SETTINGS)
    changes = {k for k in Q if Q[k] != {**w.DEFAULTS, **w.six.standin, 'R': V, **NEW}.get(k)} | {'answer_lost', 'report_lost'}
    assert changes <= {*value.values(), 'end', 'classes'}, changes - {*value.values()}
    the_set = r'\*\*The set `standin-days`\*\*[^\n]*?'
    for n, k in value.items():
        says(W_, the_set + r'`%s = (\d+)`' % n, Q[k])
    (made, got, still), at = floor(), lambda k: got.get(k, 0)
    says(W_, the_set + r'It has ([\d,]+) records', comma(len(made[0])))
    by = lambda text: [at(text % k) for k in (1, 2, 3, 4)]
    says(W_, r'\| 1 \| (\d+) on day 1, (\d+), (\d+) and (\d+) \|', *by('approved by the network on day %d of a block'))
    says(W_, r'start again each day approve \([^|]*\| (\d+) \| (\d+) \|', w.FLOOR['refused by the block, approved by a limit that starts again each day'], at('refused by the block, approved by a limit that starts again each day'))
    says(W_, r'limits of day 1 refuse \([^|]*\| (\d+) \| (\d+) \|', w.FLOOR['approved by the block, refused by the limits of day 1'], at('approved by the block, refused by the limits of day 1'))
    says(W_, r'and after day 4 \([^|]*\| 1 \| (\d+), (\d+), (\d+) and (\d+) \|', *by('a block ends after an answer in time on day %d')[:3], at('a block ends after day 4'))
    says(W_, r'stands on day 2, 3 and 4 \([^|]*\| (\d+) \| (\d+), (\d+) and (\d+) \|', w.FLOOR['at a barrier a block on day 2'], *by('at a barrier a block on day %d')[1:])
    says(W_, r'late yes in its window \([^|]*\| 1 \| (\d+) \|', at('refused by the issuer only because of a late yes in its window'))
    says(W_, r'comes after the mark \([^|]*\| 5; 1 \| (\d+); (\d+) \|', at('report of a refusal'), at('report after the mark'))
    says(W_, r'ends with a difference \([^|]*\| 1 \| (\d+) \|', at('breaks'))
    says(W_, r'the oracle counts (\d+) breaks with its silences', still['breaks'])
    says(W_, r'\| `LATE_LOSS` \| (\d+) \|', 38)
    says(W_, r'Kinds (\d+) to (\d+) come after those of version 16', min(w.KINDS), max(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| (\d+) \| `%s` \|' % name, k)
    # the proof leaf
    P_ = 'proof/proof-design.md'
    names = [s.split('.')[0] for s in ex.sections()]
    says(P_, r'The examples (S\d+) to (S\d+) of `\.\./rules/stand-in-complete-examples\.md`', names[0], names[-1])
    says(P_, r'The other \*\*(\d+)\*\* are one stream each, S118 at rules version 6', len(names) - len(ex.SPECIAL))
    assert set(ex.SPECIAL) == {'S119', 'S120', 'S121'}
    says('proof/proof-specs.md', r'a number of day cases other than (\d+),', len(names) - len(ex.SPECIAL))
    says(P_, r'The (\d+) examples of `\.\./rules/stand-in-examples\.md` that play a stream at version 6', played)
    table = docs_table(documents()[P_])
    mine = [(n, slot, off, v, 'yes' if known else 'no', want.replace('INV-013', 'V13')) for n, _, (slot, off, _, v), known, want in c.PLANTED if want]
    assert len(table) == len(mine), (len(table), len(mine))
    for (cells, line), (n, slot, off, v, known, want) in zip(table, mine):
        shown = v if off != 38 else None
        if shown is None:
            day, count = day_of(v >> 5), v & 31
            planted_ = 'day %d%s, %d' % (day, ' marked' * (v >> 5 > 4), count)
        else:
            planted_ = comma(v)
        assert (cells[0], cells[3], cells[4]) == (n, planted_, known) and ' and '.join(sorted(cells[5].split(' and '))) == ' and '.join(sorted(want.split())), (cells, n, planted_, known, want)
    return out


def docs_table(text):
    part = text.split('### 27.4 Invariants')[1].split('### 27.5')[0]
    return [([x.strip() for x in l.strip('|').split('|')], l) for l in part.split('\n') if re.match(r'\| S\d+ ', l)]


MUTANTS = {  # a mutant of the proof leaf: how the misreading of complete_check.py begins that is the same mistake
    'A late yes counts after a refusal': 'a late yes is taken although', "A late no takes the network's approval away": 'a late no takes',
    'A second late yes reserves twice': 'a second late yes', 'A late yes reserves nothing': 'a late yes reserves nothing',
    'A late answer of another issuer counts': 'a late answer from any issuer', 'A late answer is taken on an account that is not open': 'a late yes needs no open',
    'A late answer does not look at the request limit': 'a late answer does not look at the request', 'A late answer is counted for the request limit': 'a late answer uses up',
    'A late yes for exactly what is left is refused': 'a late yes for exactly', '`card.issuer` compares with `open_to_buy` alone': 'a late answer leaves the credit reserved',
    'The hold of a late yes waits for the report': 'the hold of a late yes', 'The late answer marks the block': 'a late yes ends the block',
    'The limits of day 1 hold on every day': 'the limits of day 1', 'An answer in time ends the count at once': 'an answer in time ends the count',
    'An answer in time marks nothing': 'an answer in time ends nothing', 'A repeat in time marks': 'a repeat in time',
    'The mark is lost at a refusal by the issuer': 'only an approval in time', 'A block ends after three days': 'a block has three', 'A block does not end after day 4': 'a block never ends',
    'A step over two days moves the block by one': 'a step that closes two', 'The first request of a block is taken from each window anew': 'the first request of a block',
    'The comparison leaves out an approval that the same step changed': 'the comparison leaves out', 'The mark takes the place of `NO_APPROVAL`': 'the mark takes the place',
    'The comparison looks at the number alone': 'only the numbers', 'The credit left is read without its sign for a late answer': 'a late answer reads the credit left', "The sixteenth log entry is out of a late answer's reach": 'the sixteenth entry',
    'The place in the log is taken modulo 16 for a late answer': 'the place in the log', '`answer_ms` of a late answer is read': 'a late answer that states an answer time',
    'A late answer stamped before the last step is passed over': 'a late answer stamped', 'A late yes for more than the request is refused': 'a late yes for more than',
    'A late yes above `STANDIN_MAX_AMOUNT` is refused': 'a late yes above the greatest', 'A cleared approval counts as reported': 'a cleared approval', 'A late yes is no part of the comparison': 'an approval known by a late yes is no part',
    'A clearing overwrites the mark': 'a clearing takes', 'A report takes the mark back': 'a report takes', 'The amount of a report is not compared': 'the amount in a report'}


def mutants(docs):
    """Each mutant of the proof leaf that is a misreading of complete_check.py too breaks the example its row names."""
    part = docs['proof/proof-design.md'].split('### 27.5 Mutants')[1].split('### 27.6')[0]
    rows, err = dict(re.findall(r'^\| (.*?) \| .*?\b(S\d+)\b', part, re.M)), []
    for what, begins in MUTANTS.items():
        plant = next(p for name, *p in c.W if name.startswith(begins))
        mod = c.plant(plant)
        if what not in rows or not c.broken(ex.named(rows[what]), lambda d: c.new_b(d, mod)):
            err.append(('a mutant that its example does not show', what, rows.get(what)))
    print(len(rows), 'mutants,', len(MUTANTS), 'played on the example of their row')
    return err


def main(cmd, *arg):
    docs = documents()
    if cmd == 'lines':
        err = lines(docs)
    else:
        found = facts()
        if cmd == 'facts':
            print(len(found), 'places,', sum(len(f[2]) for f in found), 'numbers')
            err = told(docs, found) + mutants(docs)
        else:
            err = planted(docs, found)
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main(*(sys.argv[1:] or ['lines'])))
