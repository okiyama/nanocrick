"""Checks the facts that the sentences of the second rate state, beside the tables that rate_check.py checks. Standard library only.

python3 -B rate_prose.py  1 every equation between backticks holds, with a division truncated;
                          2 every number of three digits or more in the sentences of an example with a stream stands in its tables, in
                            its line "Run", in the stated values or in an equation of it, and every one in a sentence of the design, the
                            decision or the leaves that names examples stands in one of these;
                          3 every example that a document names exists;
                          4 the table of wrong programs in second-rate-design.md section 10 is made of planted misreadings and names as
                            the finder of each an example that it breaks (that the invariants are silent on them is seen by rate_check.py
                            misreadings);
                          5 the table of planted images in proof-design.md section 26.4 is the one rate_check.py tries, and the table of
                            mutants in section 26.7 names every planted misreading, and nothing else, each with examples that
                            it breaks, every one of them; `T17-aimed` is played with its three stops, and an example that "is expected to
                            pass" is played without a stop and has to agree;
                          6 the settings in world-design.md section 24 are those of rate_world.py;
                          7 the bounds of second-rate-design.md section 5, and the value of the engine's line on the widest product;
                          8 the version has its number, and not a letter, in every document;
                          9 the requirement lines and the slot tables give the same bytes;
                          10 the account in which a purchase of the offer posts in the last two cycles has the numbers that the design and
                            the decision give it;
                          then raises every number of 1 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import rate_check as check
import rate_examples as ex
import rate_world as world
from rate_a import RV

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN, SPECS, DECISION = read('rules', 'second-rate-examples.md'), read('rules', 'second-rate-design.md'), read('rules', 'second-rate-specs.md'), read('decisions', 'second-rate.md')
PROOF, WORLD, ENGINE = (read(d, d + '-design.md') for d in ('proof', 'world', 'engine'))
section = lambda text, n: re.search(rf'\n## {n}\. .*?(?=\n## |\Z)', text, re.S)[0]
PROOF19, WORLD17, ENGINE13 = section(PROOF, 26), section(WORLD, 24), section(ENGINE, 20)


def ticked(text):
    return [t for l in text.split('\n') for t in l.split('`')[1::2]]


def sums(text):
    """The equations with numbers alone: [(text, [value of each side])]."""
    out = []
    for eq in ticked(text):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**').replace('/', '//')
        if '=' in plain and re.fullmatch(r'[-\d+*/()= ]+', plain):
            out.append((eq, [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]))   # digits and signs only
    return out


def equations(text):
    return [eq for eq, sides in sums(text) if len(set(sides)) > 1]


def loose(sec):
    """Numbers of a sentence that stand nowhere else in the example."""
    if '\nRun: ' not in sec:
        return []
    body = sec.split('\n')[1:]
    talk = [l for l in body if not l.startswith(('|', 'Run:', 'After the TICK at', '```', '- ')) and 'LEDGER:' not in l]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    known |= {num(n) for l in talk for eq in l.split('`')[1::2] if '=' in eq for n in re.findall(NUM, eq)}
    free = re.sub(r'`[^`]*=[^`]*`', '', '\n'.join(talk))
    return [n for n in re.findall(NUM, free) if num(n) > 99 and num(n) not in known | {3_650_000, 2027, 2028, 2029}]


def borrowed(text):
    """[(sentence, number)] of the sentences that name examples: the numbers of three digits or more that stand in none of these."""
    out, n = [], 0
    for line in text.split('\n'):
        for part in re.split(r'(?<=[.;:]) (?=[A-Z`"*])| \| ', line):
            of = [e for e in re.findall(r'(?<![\w-])T[1-9]\d*(?!\d)', part)]
            if not of or line.startswith('```'):
                continue
            known = {num(v) for e in of for v in re.findall(NUM, ex.named(e[1:]))}
            plain = re.sub(r'NC-GYM-[\w-]+|1026\.\w+|`[^`]*`\.?md|§[\d.]+', '', part)
            for v in re.findall(NUM, plain):
                n += num(v) > 99
                if num(v) > 99 and num(v) not in known | {3_650_000}:
                    out.append((part[:70], v))
    return out, n


BROKEN = {}
STOPS = {'T17-aimed': (51, 100, 214)}                       # the epochs that proof-design.md section 26.6 names as survivors


def broken(name, e, stopped=True):
    """Whether the misreading breaks an example, played as its line "Run" says, or without the ends of the process that it names, or in
    the lives of a kill run."""
    if (name, e, stopped) not in BROKEN:
        mod = check.plant(next(w[1:] for w in check.W if w[0] == name))
        make = lambda d: check.new_b(d, mod)
        sec = ex.named(e[1:].split('-')[0])
        if e in STOPS:
            d, recs, _ = ex.records(sec)
            at = check.five.d_ok(recs)
            at = [at[k - 1] for k in STOPS[e]]
            BROKEN[name, e, stopped] = check.lives(make, d, recs, at) != check.lives(check.new_b, d, recs, at)
        else:
            ex.RUNS.clear()
            sec = sec if stopped else re.sub(r' The process ends after .*', '', sec)
            BROKEN[name, e, stopped] = bool(ex.example(sec, make)[1])
            ex.RUNS.clear()
    return BROKEN[name, e, stopped]


def finders(name, text):
    """What is wrong in a cell that says which examples find a misreading."""
    head = re.split(r'T\d+ without a stop', text)[0]
    named = re.findall(r'\bT\d+(?:-aimed)?', head)
    out = [(name, e, 'does not break') for e in named if not broken(name, e)] + [(name, 'names no example')] * (not named)
    for e in re.findall(r'(T\d+) without a stop is run on it as well and is expected to pass', text):
        out += [(name, e, 'breaks without a stop')] * broken(name, e, False)
    return out


def rows(text, head):
    lines = text[text.index(head):].split('\n')[2:]
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in lines[:next((i for i, l in enumerate(lines) if not l.startswith('|')), None)]]


def late_purchase():
    """Both models play the account of second-rate-design.md section 14.1 with a TICK at every midnight -> the standard part and the
    offer's on the statement of 1 July, what posts and what is paid after it, what is left on the last day and the interest charged."""
    d, recs, _ = ex.records('T0: a purchase of the offer in its last two cycles\n\nRun: rate 3,650, `DAYS = 215` (`C = 9`). Offer: deferred, least 10,000, window 1, '
                            'further 6, at 1 Jan 09:00. Purchases: 60,000 at 10 Jan 12:00; 15,000 at 20 Jan 12:00, cleared 14 Jul 12:00; 20,000 at 5 Jun 12:00. Payments: '
                            + ', '.join(f'5,000 at 20 {m} 12:00' for m in ('Feb', 'Mar', 'Apr', 'May', 'Jun')) + ', 50,000 at 20 Jul 12:00.')
    recs = [world.put(r, (66, 2, 2_400)) if r[22] == 1 and r[20] == 1 else r for r in recs]      # the opening, at 24.00%
    a, b = check.new_a(d), check.new_b(d)
    assert check.differs(a, b, recs) is None and not a.dlq and not check.judged(d, recs)
    t, z, y, x = a.statement(0, 6), a.offer_statement(0, 6), a.statement(0, 7), a.offer_statement(0, 7)
    left = z.offer_balance + x.offer_purchases - x.offer_paid
    assert z.offer_balance + x.offer_purchases == y.payments and left == x.offer_purchases      # by the day of crediting nothing is left
    return t.new_balance - z.offer_balance, z.offer_balance, x.offer_purchases, y.payments, check.rate_a.charges(a, 0, 7)[2]


def main():
    bad = []

    def ask(what, wrong, n):
        print(f"{what}: {n}, wrong {len(wrong)}", *map(str, wrong[:12]), flush=True)
        bad.extend(wrong)
    docs = {'examples': EXAMPLES, 'design': DESIGN, 'decision': DECISION, 'proof': PROOF19, 'world': WORLD17, 'engine': ENGINE13}
    ask('equations', [e for t in docs.values() for e in equations(t)], sum(len(sums(t)) for t in docs.values()))
    ask('examples with a number of its own in a sentence', [(s.split(':')[0], v) for s in ex.sections() for v in [loose(s)] if v], len(ex.sections()))
    have = {s.split(':')[0] for s in ex.sections()}
    looked = {k: borrowed(t) for k, t in docs.items() if k != 'examples'}
    ask('numbers taken from an example', [(k, *w) for k, (out, _) in looked.items() for w in out], sum(n for _, n in looked.values()))
    streams = [s.split(':')[0] for s in ex.sections() if '\nRun: ' in s]
    named = {e for t in docs.values() for e in re.findall(r'(?<![\w-])T[1-9]\d*(?!\d)', t)}
    ask('examples named', sorted(named - have) + ['number of offer streams'] * (len(streams) != 33 or 'the 33 offer streams' not in read('proof', 'proof-specs.md')), len(named))
    table, wrong = rows(DESIGN, '| Wrong program | What finds it |'), []
    names = {w[0]: w for w in check.W}
    low = lambda s: s[0].lower() + s[1:]
    for what, finder in table:
        wrong += [what] if low(what) not in names else finders(low(what), finder)
    ask('wrong programs that pass every invariant', wrong, len(table))
    table, wrong = rows(PROOF19, '| Image | Judged with | Planted | Reported |'), []
    for row, (e, day, before, ingress, edits, want) in zip(table, check.PLANTED):
        want = {'INV-030': 'V19', None: 'none'}.get(want, want)
        told = [(f, int(v.replace('−', '-').replace(',', ''))) for f, v in re.findall(r'`(\w+)` ([+−][\d,]+)', row[2])]
        if row[0] != f'{e}, {day}' or row[3] != want or (row[1] == 'its ingress') != ingress or row[2] != 'the same' and told != [(f, v) for (_, f), v in edits.items()]:
            wrong.append((row, want))
    ask('planted images', wrong + ['another number of rows'] * (len(table) != len(check.PLANTED)), len(table))
    table, wrong, told = rows(PROOF19, '| Mutant | Caught by |'), [], set()
    for what, by in table:
        if low(what) in names:
            told.add(low(what))
            wrong += finders(low(what), by)
        else:
            wrong.append((what, 'is not planted'))
    ask('mutants', wrong + sorted(set(names) - told), len(table))

    q, d = world.offers, world.OFFERS
    pairs = lambda b: ', '.join(f'({w:,}, {v:,})' for w, v in b)
    ways = lambda b, tick='`': ', '.join(f'({tick}{k}{tick}, {n})' for k, n in b)
    line = lambda name: next(l for l in WORLD17.split('\n') if l.startswith('| `' + name))
    said = [(f"| {d['OFFERS']} |", line('offers_per_account')), (f"| {d['offer']} |", line('offer_permille')), (f"| {d['deferred']} |", line('offer_deferred')),
            (f"| {d['zero']} |", line('offer_zero')), (f"| {d['rate_max']:,} |", line('offer_rate_max')), (f"| {d['offer_spread']} |", line('offer_spread')),
            ('| %d, %d |' % d['windows'], line('offer_window_min')), ('| %d, %d |' % d['further'], line('offer_further_min')), (pairs(d['least']), line('offer_least')),
            (ways(d['offer_payers']), line('offer_payers'))]
    whole = WORLD17[WORLD17.index('**The set `offers`**'):].split('\n')[0]
    said += [(v, whole) for v in (f"accounts = {q['accounts']}", 'end_date = 2028-10-31', f"offer_permille = {q['offer']}", f"offer_deferred_permille = {q['deferred']}",
                                  f"offer_spread_days = {q['offer_spread']}", f"offer_window_max = {q['windows'][1]}", f"offer_further_max = {q['further'][1]}",
                                  f"burst_permille = {q['burst']}", '`offer_least` ' + pairs(q['least']), ways(q['offer_payers']))]
    manifest = WORLD17[WORLD17.index('```\n') + 4:].split('```')[0]
    said += [(v, manifest) for v in (
        f"offers_per_account = {d['OFFERS']}\noffer_permille = {d['offer']}\noffer_deferred_permille = {d['deferred']}\noffer_zero_permille = {d['zero']}\n"
        f"offer_rate_max = {d['rate_max']}\noffer_spread_days = {d['offer_spread']}\n", 'offer_window_min = %d\noffer_window_max = %d\n' % d['windows'],
        'offer_further_min = %d\noffer_further_max = %d\n' % d['further'], 'offer_least = ' + ','.join(f'{w}:{v}' for w, v in d['least']) + '\n',
        'offer_payers = ' + ','.join(f'{k}:{n}' for k, n in d['offer_payers']) + '\n')]
    changed = {'R', 'OFFERS', 'end', 'accounts', 'offer', 'deferred', 'offer_spread', 'windows', 'further', 'offer_payers', 'burst', 'least'}
    wrong = [v for v, t in said if v not in t] + [k for k in q if k not in changed and q[k] != {**d, **world.iw.bearing}.get(k)]
    ask('settings of the world', wrong + ['end'] * (q['end'] != world.day('2028-10-31')), len(said) + len(q) - len(changed))

    known = late_purchase()
    wrong = [(k, v) for k, t in (('design', DESIGN), ('decision', DECISION)) for v in known if f'{v:,}' not in next((l for l in t.split('\n') if '6,266' in l), '')]
    ask('a purchase of the offer in its last two cycles', wrong, 2 * len(known))

    owed = 32 * 2_047 * 99_999_999                          # what 2,047 approvals of an account can post in 32 parts
    ask('bounds', [i for i, ok in enumerate((owed < 6.6 * 10**12, 48 * 31 == 1_488, owed * 1_488 < 9.9 * 10**15 < 2**63, 6.6 * 10**12 * 1_488 / 365 < 2.7 * 10**13,
                                             9_900_000_000_000_000 * 10_000 // 3_650_000 == 27_123_287_671_232, 9_900_000_000_000_000 * 10_000 > 2**63)) if not ok], 6)
    text = {**docs, 'specs': SPECS, 'rules': read('rules', 'rules-design.md'), 'rules specs': read('rules', 'rules-specs.md'), 'proof specs': read('proof', 'proof-specs.md'),
            'world specs': read('world', 'world-specs.md'), 'engine specs': read('engine', 'engine-specs.md'), 'card year': read('card-year-design.md')}
    wrong = [(k, t[max(0, m.start() - 30):m.end()]) for k, t in text.items() for m in re.finditer(r'\bRV\b', t)]
    ask('the number of the version', wrong + ['title'] * (f'(rules version {RV})' not in DESIGN.split('\n## ')[0]) + ['engine'] * (f'RULES_VERSION_OFFERS: u32 = {RV};' not in ENGINE13), len(text))
    wrong, n = [], 0
    for slot, head in (('OFFER', 'OFFER, one per account:'), ('OFFER_STATEMENT', 'OFFER_STATEMENT, one per account and cycle')):
        have = {}
        part = DESIGN[DESIGN.index(head):]
        for r in rows(part, '| Off | Type | Field |'):
            have[r[2].strip('`')] = (r[1], r[0])
        for f, t, b in re.findall(rf'`{slot}\.(\w+)` \(`(\w+)` at byte (\d+)', SPECS):
            n += 1
            wrong += [] if have.get(f) == (t, b) else [(slot, f, t, b)]
    ask('bytes named in the lines', wrong, n)
    missed = tried = 0
    for t in docs.values():
        for eq, _ in sums(t):
            for m in re.finditer(NUM, eq):
                up = eq[:m.start()] + f'{num(m[0]) + 1:,}' + eq[m.end():]
                tried += 1
                if not equations('`' + up + '`'):
                    missed += 1
                    print('not noticed:', eq, '->', up)
    print('numbers raised in the equations:', tried, 'not noticed', missed)
    return not bad


if __name__ == '__main__':
    sys.exit(not main())
