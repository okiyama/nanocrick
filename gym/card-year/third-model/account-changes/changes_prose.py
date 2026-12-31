"""Checks the facts that the sentences and tables of version 24 state, beside those that changes_check.py checks. Standard library
only.

python3 changes_prose.py   1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it;
                           3 the table of gaps in account-changes-design.md section 6.1, played on model A;
                           4 the three records of section 6.2: with every Q from 1 to 12 the stated number of records pins a limit,
                             and no smaller number does;
                           5 the table of wrong programs in section 11 has the values that the models give;
                           6 the table of planted images in proof-design.md section 18.4 is the one changes_check.py tries;
                           7 the tables of elements 2 and 3 of decisions/account-changes.md, under each of the rules they compare;
                           8 the figures of its appendix, by the calendar;
                           9 every example that a document of version 24 names exists;
                           then raises the numbers of 1, 2, 5, 6 and 8 by one, one at a time: each has to be noticed.
"""
import datetime
import itertools
import os
import re
import sys
import changes_check as check
import changes_examples as ex
import changes_a as A
sys.path.insert(0, os.path.join(check.HERE, '..', 'approval-parts'))
from parts_prose import NUM, equations, num, read, ticked

EXAMPLES, DESIGN = read('rules', 'account-changes-examples.md'), read('rules', 'account-changes-design.md')
SPECS, DECISION = read('rules', 'account-changes-specs.md'), read('decisions', 'account-changes.md')
PROOF = read('proof', 'proof-design.md')
part = lambda text, a, b=None: text[text.index(a):text.index(b, text.index(a)) if b else None]
PROOF18 = part(PROOF, '## 18. ', '\n## References')
S11, BRIDGE = part(DESIGN, '## 11. ', '## 12. '), part(DECISION, '## Appendix')
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
DAY = datetime.timedelta(1)


DERIVED = {'N1': {21_184}, 'N17': {99_999_999 // 100}, 'L4': {25_000 - 20_000}, 'L23': {70_000 - 60_000}, 'N6': {65_535}, 'L16': {3_000},
           'X1': {2**32 - 1, 1 + 16_582_886 * 259}}         # numbers of a sentence that follow from the tables by one step, and two bounds


def spoken(sec):
    """The sentences of an example, and the numbers that its tables, stated values and equations hold."""
    body = [l for l in sec.split('\n')[1:] if not l.startswith('Run:')]
    talk = [l for l in body if not l.startswith(('|', 'Starts:', 'At the end, slot', 'Asked after', '`statement('))]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    talk = '\n'.join(talk)
    return talk, known | {num(n) for eq in ticked(talk) if '=' in eq for n in re.findall(NUM, eq)} | DERIVED.get(sec[3:].split(':')[0], set())


def loose(sec):
    talk, known = spoken(sec)
    return [n for n in re.findall(NUM, re.sub(r'`[^`]*=[^`]*`', '', talk)) if ',' in n and num(n) not in known]


# -- numbers of changes, on model A ---------------------------------------------------------------------------------
def run(windows, Q=8):
    """Model A with one open account; windows: a list of lists of (number, value). Gives (limit, {number: state}) at the end."""
    m = A.Model(**{**ex.BASE, 'A': 1, 'Q': Q})
    m.push(A.OPENACC(1, 100_000, 28, m.OPEN_NS))
    step = 3_600 * A.NS
    m.push(A.TICK(m.START_NS))
    for i, w in enumerate(windows):
        for j, v in w:
            m.push(A.CHANGE(1, m.G0 + j, 1, v, m.START_NS + i * step))
        m.push(A.TICK(m.START_NS + (i + 1) * step))
    return m.auth(0).credit_limit, {j: m.change(0, j).state for j in range(Q) if m.change(0, j).legs & 1}


def gaps():
    """Section 6.1: the outcome of each order of arrival."""
    one = lambda *js: [[(j, 1_000 + j)] for j in js]
    held, taken, over, refused = 1_000, A.APPLIED, A.OVERTAKEN, A.REFUSED
    want = [('| 0, 1 | 1 holds', one(0, 1), held + 1, {0: taken, 1: taken}), ('| 1, 0 | 1 holds, 0 is overtaken', one(1, 0), held + 1, {1: taken, 0: over}),
            ('| 1 alone; 2 alone | taken', one(1), held + 1, {1: taken}), ('2 alone', one(2), held + 2, {2: taken}),
            ('| 3 alone | refused', one(3), 100_000, {3: refused}), ('| 0, 4, 1 | 4 is refused; 1 holds', one(0, 4, 1), held + 1, {0: taken, 4: refused, 1: taken}),
            ('| 0, then 4 and 1 in one window | both are taken, 4 holds', [[(0, 1_000)], [(4, 1_004), (1, 1_001)]], held + 4, {0: taken, 1: over, 4: taken}),
            ('| 0, 4, 5, 6 | 4, 5 and 6 are refused', one(0, 4, 5, 6), held, {0: taken, 4: refused, 5: refused, 6: refused}),
            ('After 1 has come, 7 is taken', one(0, 4, 5, 6, 1, 7), held + 7, {0: taken, 1: taken, 4: refused, 5: refused, 6: refused, 7: taken})]
    return [words for words, w, limit, states in want if words not in DESIGN or run(w) != (limit, states)]


def pinned(Q, sent):
    """No later record of the issuer changes the limit that the records `sent` have set, whatever number it has."""
    first = [[(j, 7) for j in sent]]
    return run(first, Q)[0] == 7 and all(run(first + [[(k, 9)] for k in ks], Q)[0] == 7 for ks in [range(Q), range(Q - 1, -1, -1)])


def hostile():
    m = re.search(r'\*\*To pin a limit for the rest of the run, three records\*\*, the numbers 2, 5 and 7.*?`Q / 3` records, rounded up', DESIGN, re.S)
    bad = [] if m and pinned(8, (2, 5, 7)) else ['2, 5, 7']
    for Q in range(1, 13):
        k = -(-Q // 3)
        if not any(pinned(Q, s) for s in itertools.combinations(range(Q), k)):
            bad.append((Q, k, 'not enough'))
        if any(pinned(Q, s) for s in itertools.combinations(range(Q), k - 1)):
            bad.append((Q, k - 1, 'is enough'))
    return bad


# -- wrong programs and planted images ------------------------------------------------------------------------------
SHOWN, TABLES = {}, {}
ROW = r'^\| ([^|]+) \| ([NOLRX]\d+) \| ([^|]+) \| (−?[\d,]+) \| (−?[\d,]+) \|$'


def wrong_programs(text):
    """Rows of section 11 whose wrong value the planted model does not show, or whose right value is not that of the example."""
    bad, rows = [], re.findall(ROW, text, re.M)
    for rule, name, field, right, wrong in rows:
        what = next((w[0] for w in check.W if w[0].lower() == rule.strip().lower()), None)
        if what is None:
            bad.append(rule)
            continue
        if (what, name) not in SHOWN:
            mod = check.plant(next(w[1:] for w in check.W if w[0] == what))
            SHOWN[what, name] = ex.example(next(s for s in ex.sections() if s.split(':')[0] == name), lambda d: check.new_b(d, mod))[1]
        f = re.search(r'`(\w+)`', field).group(1)
        if not any(f in str(e) and num(wrong.replace('−', '-')) in e and num(right.replace('−', '-')) in e for e in map(flat, SHOWN[what, name])):
            bad.append((rule, name, field, right, wrong, SHOWN[what, name][:3]))
    return bad


def flat(e):
    out = []
    for x in e if isinstance(e, (tuple, list)) else [e]:
        out += flat(x) if isinstance(x, (tuple, list)) else [x]
    return out


def images(text):
    rows = re.findall(r'^\| ([NLR]\d+), epoch (\d+) \| ([^|]+) \| (\d+)(?: and (\d+))? \| ([^|]+) \| (\w+) \|', text, re.M)
    bad = []
    for (name, epoch, beside, slot, other, cells, inv), want in zip(rows, check.PLANTED):
        if (name, int(epoch)) not in TABLES:
            d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
            m, n = check.new_a(d), 0
            for r, *_ in evs:
                m.push(r)
                n += r[22] == 0xFF
                if n == int(epoch):
                    break
            TABLES[name, int(epoch)] = check.table(m)
        t, said, early = TABLES[name, int(epoch)], {}, re.fullmatch(r'epoch (\d+)', beside)
        ok = (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, inv.replace('V13', 'INV-013')) == (*want[:4], want[5])
        for h, group in zip((slot, other), cells.split('; ')):
            found = re.findall(r'(?:`(\w+)`|byte (\d+)) ([\d,]+) \(([\d,]+)\)', group)
            for f, at, new, right in found:
                o, size = (int(at), 1) if at else next((o, s) for (s2, o, s), _ in want[4].items() if s2 == int(h) and o in offsets(f))
                said[int(h), o, size] = num(new)
                ok &= int.from_bytes(t[64 * int(h) + o:64 * int(h) + o + size], 'little') == num(right)
        if not ok or said != want[4]:
            bad.append((name, epoch, cells))
    return bad if len(rows) == len(check.PLANTED) else bad + [len(rows)]


NAMED = {'legs': (0,), 'state': (48,), 'day': (52,), 'old_value': (56,), 'next_request': (60,), 'credit_limit': (24,), 'open_to_buy': (8,), 'cycle_requests': (42,), 'limit_next': (44,)}
offsets = NAMED.__getitem__


# -- the decision page ----------------------------------------------------------------------------------------------
def rule(which, windows):
    """The limit under one of the rules that the decision compares. windows as in run()."""
    limit, got, done, top = 100_000, {}, set(), -1
    for w in windows:
        new = sorted((j, v) for j, v in w if j not in got)
        got.update(new)
        if which == 'last':
            for _, v in new:
                limit = v
        elif which == 'in turn':
            while top + 1 in got:
                top += 1
                limit = got[top]
        elif which == 'highest':
            limit = got[max(got)] if got else limit
        elif which == 'waits':                              # taken once no more than two lower numbers are missing
            for j in sorted(got):
                if j not in done and sum(k not in got for k in range(top + 1, j)) <= 2:
                    done.add(j)
                    if j > top:
                        top, limit = j, got[j]
    return limit


def elements():
    one = lambda *c: [[x] for x in c]
    a, b = (0, 50_000), (1, 90_000)
    bad = [] if [[rule(r, w) for r in ('last', 'in turn')] + [run(w)[0]] for w in (one(a, b), one(b, a), [[b, a]], one(b))] == \
        [[90_000] * 3, [50_000, 90_000, 90_000], [90_000] * 3, [90_000, 100_000, 90_000]] else ['element 2']
    slip = one((0, 90_000), (7, 1), (1, 80_000))
    first = one((3, 60_000), (0, 90_000), (1, 80_000), (2, 70_000))
    lost = one((0, 90_000), (4, 1), (5, 2), (6, 3))
    rows = [[rule('highest', w), run(w)[0], rule('waits', w)] for w in (slip, first, lost)]
    bad += [] if rows == [[1, 80_000, 80_000], [60_000, 70_000, 60_000], [3, 90_000, 90_000]] else ['element 3', rows]
    bad += [] if rule('waits', slip + one((4, 75_000))) == 1 and run(slip + one((4, 75_000)))[0] == 75_000 else ['element 3, months later']
    return bad


def due(z):
    want = z.day + 23 if z.day <= 5 else z.day - 5
    d = z + 22 * DAY
    while d.day != want:
        d += DAY
    return d


def moved(z, new, first, w=None):
    """The bridge: the first new cycle day from `first` on that comes after the due day w and lies in a later month than z."""
    d = max(first, (w or due(z)) + DAY)
    while d.day != new or (d.year, d.month) == (z.year, z.month):
        d += DAY
    return d


def bridge():
    n, spans, dues, long, two = 0, set(), set(), 0, 0
    z = datetime.date(2027, 1, 1)
    while z.year < 2030:
        if z.day <= 28:
            dues.add((due(z) - z).days)
            last = z + 27 * DAY
            while last.day != z.day:
                last += DAY
            for new in range(1, 29):
                for i in range(1, (last - z).days + 1) if new != z.day else ():
                    d = moved(z, new, z + i * DAY)
                    apart = d.year * 12 + d.month - z.year * 12 - z.month
                    n, long, two = n + 1, long + ((d - z).days > 45), two + (apart == 2)
                    spans.add((d - z).days)
                    if apart > 2:
                        two = -10**9
        z += DAY
    return n, min(spans), max(spans), round(long * 100 / n), round(two * 100 / n), min(dues), max(dues)


FIGURES = bridge()
date = lambda s, y=2028: datetime.date(int((re.findall(r'\d{4}', s) or [y])[0]), MON[re.search('[A-Z][a-z]{2}', s).group()], int(re.search(r'\d+', s).group()))


def appendix(text):
    n, lo, hi, long, two, d0, d1 = FIGURES
    day = datetime.date
    cents = lambda *legs: sum(b * d for b, d in legs) * 24 // 36_500            # cents and days at 24% a year
    a = cents((47_500, 31))                                                     # after the payment of 2,500, a full cycle
    stay, move = cents((47_500 + a, 4), (100_000, 20)), cents((47_500 + a, 4), (100_000, 36))
    want = [f'{n:,} cases', f'has {lo} to {hi} days, and more than 45 in {long}% of the cases', f'no statement in {two}% of the cases',
            f'again {d0} to {d1} days after', f'19 September, {(moved(day(2028, 7, 20), 19, day(2028, 8, 20)) - day(2028, 7, 20)).days} days',
            f'1 June, {(moved(day(2027, 3, 6), 1, day(2027, 3, 12), day(2027, 5, 1)) - day(2027, 3, 6)).days} days',
            f'statement of {47_500 + a:,} is paid', f'with {stay:,} cents of interest', f'with {move:,} cents. The move costs {move - stay:,} cents']
    bad = [w for w in want if w not in text]
    for closed, told, new, long_way in ((day(2028, 1, 20), day(2028, 1, 25), 5, '5 Mar, 45 days'), (day(2028, 1, 20), day(2028, 1, 22), 25, '25 Feb, 36 days'),
                                        (day(2028, 1, 1), day(2028, 1, 5), 28, '28 Feb, 58 days'), (day(2028, 1, 6), day(2028, 1, 9), 1, '1 Mar, 55 days')):
        d = moved(closed, new, told)
        if f'{d.day} {d:%b}, {(d - closed).days} days' != long_way or long_way not in text:
            bad.append(long_way)
    for closed, w in (('20 Jan', '15 Feb'), ('1 Jan', '24 Jan'), ('6 Jan', '1 Feb')):
        if f'Closed {closed}, due {w}' not in text or due(date(closed)) != date(w):
            bad.append((closed, w))
    return bad


def names(*texts):
    have = {s.split(':')[0] for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\b((?:N|O|L|R|X)\d{1,2})\b(?!-aimed)', t) if n not in have]


def noticed(text, judge, spots):
    return [(text[max(0, a - 30):b + 10], text[a:b]) for a, b in spots if not judge(text[:a] + f'{num(text[a:b]) + 1:,}' + text[b:])]


def main():
    secs = ['## ' + s for s in ex.sections()]
    drop = lambda t: re.sub(r'^\| R\d+, in part \|', '', t, flags=re.M)         # claims of the proof leaf have names of the same form
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION, PROOF18) for e in equations(t)],
             'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)], 'gaps': gaps(), 'hostile streams': hostile(),
             'wrong programs': wrong_programs(S11), 'planted images': images(PROOF18), 'elements 2 and 3': elements(),
             'appendix': appendix(BRIDGE), 'names': names(DESIGN, SPECS, EXAMPLES, drop(PROOF18))}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []

    def tried(text, judge, spots):
        nonlocal n
        n += len(spots)
        silent.extend(noticed(text, judge, spots))
    for text in [DESIGN, *secs]:
        tried(text, equations, [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                                if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))])
    for sec in secs:
        talk, _ = spoken(sec)
        rest = '\n'.join(l for l in sec.split('\n')[1:] if l not in talk.split('\n'))
        inside = [k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)]
        tried(talk, lambda t, head=sec.split('\n')[0]: loose(head + '\n' + t + '\n' + rest), [m.span() for m in re.finditer(NUM, talk)
                                                               if ',' in m.group() and not any(a <= m.start() < b for a, b in inside)])
    tried(S11, wrong_programs, [m.span(k) for m in re.finditer(ROW, S11, re.M) for k in (4, 5) if '−' not in m.group(k)])
    tried(PROOF18, images, [k.span(i) for m in re.finditer(r'^\| [NLR]\d+, epoch \d+ \|.*$', PROOF18, re.M)
                            for k in re.compile(r'(?:`\w+`|byte \d+) ([\d,]+) \(([\d,]+)\)').finditer(PROOF18, m.start(), m.end()) for i in (1, 2)])
    spots = [m.span(1) for w in (r'(828,576) cases', r'has (\d+) to', r'to (\d+) days, and', r'than 45 in (\d+)%', r'statement in (\d+)%', r'September, (\d+) days',
                                 r'June, (\d+) days', r'statement of (48,468)', r'with (1,442)', r'with (2,494)', r'costs (1,052)', r'Mar, (45) days', r'Feb, (36) days',
                                 r'Feb, (58) days', r'Mar, (55) days') for m in [re.search(w, BRIDGE)]]
    tried(BRIDGE, appendix, spots)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
