"""Checks the facts that the sentences and tables of version 18 state, beside those that openings_check.py checks. Standard
library only.

python3 openings_prose.py  1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it, and every day number is that of the date behind it;
                           3 the ten pairs of account-openings-design.md section 5.3 and its counts over all pairs, by the calendar;
                           4 the table of wrong programs in section 11 has the values that the models give;
                           5 the table of planted images in proof-design.md section 28.4 is the one openings_check.py tries;
                           6 the openings of the default settings in world-design.md section 26.1 are those of openings_world.py;
                           7 every example that a document of version 18 names exists;
                           8 the formulas of the requirement lines on the two days, the number of openings streams, the survivors of
                             R5-aimed, the dates and shares that design and decision state for a statement that is left out, and the
                             sixth statement of a short first cycle are those of the calendar, the examples and openings_check.py;
                           then raises every number of 1 to 6 by one, one at a time: each has to be noticed.
"""
import collections
import datetime
import os
import re
import sys
import openings_check as check
import openings_examples as ex
import openings_world as world
sys.path.insert(0, os.path.join(check.HERE, '..', 'approval-parts'))
from parts_prose import NUM, equations, num, read, ticked

EXAMPLES, DESIGN = read('rules', 'account-openings-examples.md'), read('rules', 'account-openings-design.md')
SPECS, DECISION = read('rules', 'account-openings-specs.md'), read('decisions', 'account-openings.md')
PROOF, WORLD = read('proof', 'proof-design.md'), read('world', 'world-design.md')
PROOF_SPECS = read('proof', 'proof-specs.md')
part = lambda text, a, b=None: text[text.index(a):text.index(b, text.index(a)) if b else None]
PROOF18 = part(PROOF, '## 28. ', '\n## References')
S53, S11, W161 = part(DESIGN, '### 5.3 ', '### 5.4 '), part(DESIGN, '## 11. ', '## 12. '), part(WORLD, '### 26.1 ', '### 26.2 ')
EPOCH = datetime.date(1970, 1, 1)
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
WRONG = {'sets the credit limit anew': 'a repeated opening sets the limit', 'instead of adding': 'the opening sets the open-to-buy to the limit',
         'decided again': 'a request declined before the opening is decided again', 'No request is approved until': 'no purchase before the account is found',
         'to the wrong issuer': 'a request to the wrong issuer is answered before the account is found', 'may pass the credit limit': 'a request before the account is found may pass the limit',
         'judged by the full limit': 'a request before the account is found is judged by the full limit', 'adds its limit': 'a repeated opening adds its limit until the next step',
         'gives back the holds': 'a repeated opening forgets the holds of the window until the next step'}   # words of a row of section 11: the misreading of openings_check.py


def spoken(sec):
    """The sentences of an example and the numbers its tables, stated values and equations hold."""
    body = [l for l in sec.split('\n')[1:] if not l.startswith('Run:')]
    talk = [l for l in body if not l.startswith(('|', 'After the TICK of', 'At the CHECKPOINT of', '`statement('))]
    known = {num(n) for l in body if l not in talk for n in re.findall(NUM, l)}
    talk = '\n'.join(talk)
    return talk, known | {num(n) for eq in ticked(talk) if '=' in eq for n in re.findall(NUM, eq)} | {3_000}     # the first late fee


def loose(sec):
    talk, known = spoken(sec)
    return [n for n in re.findall(NUM, re.sub(r'`[^`]*=[^`]*`', '', talk)) if ',' in n and num(n) not in known]


def day_numbers(text):
    bad = []
    for n, d, m, y in re.findall(r'(\d\d,\d{3}) \((\d+) ([A-Z][a-z]{2})(?: (\d{4}))?\)', text):
        year = int(y) if y else 2027 if m == 'Dec' else 2028
        if num(n) != (datetime.date(year, MON[m], int(d)) - EPOCH).days:
            bad.append((n, d, m))
    return bad


def first_cycle(opened, cycle):
    """By the calendar alone: the first closing day, the day of the cut and the due day."""
    d = opened + datetime.timedelta(1)
    while d.day != cycle:
        d += datetime.timedelta(1)
    due = d + datetime.timedelta(22)
    while due.day != (cycle + 23 if cycle <= 5 else cycle - 5):
        due += datetime.timedelta(1)
    return d, d + datetime.timedelta(1), due


def date(s):
    d, m, y = re.fullmatch(r'(\d+) (\w{3})(?: (\d{4}))?', s).groups()
    return datetime.date(int(y or 2028), MON[m], int(d))


def ten(text):
    rows = re.findall(r'^\| (\d+ \w{3}(?: \d{4})?) \| (\d+) \| (\d+) \| ([^|]+) \| (\d+) \| ([^|]+) \| ([^|]+) \| (\d+) \|$', text, re.M)
    bad = []
    for o, cycle, field, close, days, cut, due, gap in rows:
        try:
            z, k, w = first_cycle(date(o), int(cycle))
            ok = (z, k, w) == tuple(map(date, (close, cut, due))) and int(days) == (z - date(o)).days and int(gap) == (w - k).days \
                and int(field) == (date(o) - datetime.date(2028, 1, 1)).days + 2
        except ValueError:                                  # a date that does not exist
            ok = False
        bad += [] if ok else [(o, cycle)]
    return bad if len(rows) == 10 else bad + [len(rows)]


LENGTHS, GAPS = collections.Counter(), collections.Counter()
for i in range(367):
    for c in range(1, 29):
        o = datetime.date(2027, 12, 31) + datetime.timedelta(i)
        z, k, w = first_cycle(o, c)
        LENGTHS[(z - o).days] += 1
        GAPS[(w - k).days] += 1


def counts(text):
    """The sentences on all pairs."""
    m = re.search(r'Over the (\d+) days of 2028 and the day before it, each with the (\d+) cycle days, there are ([\d,]+) pairs\. Each length from 1 to '
                  r'(\d+) occurs (\d+) times, (\d+) occurs (\d+) times, (\d+) occurs (\d+) times and (\d+) occurs (\d+) times', text)
    g = re.search(r'in ([\d,]+) of the pairs (\d+), in ([\d,]+) of them (\d+), in ([\d,]+) of them (\d+) and in ([\d,]+) of them (\d+)', text)
    span = re.search(r'\*\*Length\.\*\* (\d+) to (\d+) days', text), re.search(r'it is (\d+) to (\d+) days after it', text)
    if not (m and g and all(span)):
        return ['sentence']
    v, w = [num(x) for x in m.groups()], [num(x) for x in g.groups()]
    said = {**{n: v[4] for n in range(1, v[3] + 1)}, v[5]: v[6], v[7]: v[8], v[9]: v[10]}
    return [x for x, ok in (('days', v[:3] == [366, 28, sum(LENGTHS.values())]), ('lengths', said == dict(LENGTHS) and v[3:10:2] == list(range(v[3], v[3] + 4))),
                            ('to the due day', dict(zip(w[1::2], w[::2])) == dict(GAPS)),
                            ('least and most', [tuple(map(int, s.groups())) for s in span] == [(min(c), max(c)) for c in (LENGTHS, GAPS)])) if not ok]


SHOWN, TABLES = {}, {}


def wrong_programs(text):
    """Rows of section 11 whose wrong value is not what the planted model shows, or whose right value is not that of the example."""
    bad, rows = [], re.findall(r'^\| ([^|]+) \| ([FCRPX]\d+) \| `(\w+)` ([\d,]+) \| (−?[\d,]+) \|$', text, re.M)
    for rule, name, field, right, wrong in rows:
        what = next((v for k, v in WRONG.items() if k in rule), None)
        if what is None:
            bad.append(rule)
            continue
        if (what, name) not in SHOWN:
            mod = check.plant(next(w[1:] for w in check.W if w[0] == what))
            SHOWN[what, name] = ex.example(next(s for s in ex.sections() if s.split(':')[0] == name), lambda d: check.new_b(d, mod))[1]
        if not any(e[0][-1] == field and (e[2], e[4]) == (num(wrong.replace('−', '-')), num(right)) for e in SHOWN[what, name]):
            bad.append((rule, name, field, right, wrong))
    return bad if len(rows) == len(WRONG) else bad + [len(rows)]


def images(text):
    rows = re.findall(r'^\| ([FCRPX]\d+), epoch (\d+) \| ([^|]+) \| slot (\d+), ([^|]+) \| ([\d,]+) \| ([\d,]+) \| (\w+) \|', text, re.M)
    bad = []
    for (name, epoch, beside, slot, field, right, wrong, inv), want in zip(rows, check.PLANTED):
        off = 30 if '`opening_day`' in field else 46 if '`stated_day`' in field else int(re.search(r'\d+', field).group())
        early = re.fullmatch(r'epoch (\d+)', beside)
        (h, o, size), v = next(iter(want[4].items()))
        if (name, int(epoch)) not in TABLES:
            d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
            m, n = check.new_a(d), 0
            for r, *_ in evs:
                m.push(r)
                n += r[22] == 0xFF
                if n == int(epoch):
                    break
            TABLES[name, int(epoch)] = m.table()
        t = TABLES[name, int(epoch)]
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, int(slot), off, num(wrong), inv.replace('V13', 'INV-013')) \
                != (*want[:4], h, o, v, want[5]) or int.from_bytes(t[64 * h + o:64 * h + o + size], 'little') != num(right):
            bad.append((name, epoch, field))
    return bad if len(rows) == len(check.PLANTED) else bad + [len(rows)]


def spread():
    p = {**world.w.SLICE, **world.OPENINGS, 'end': world.day('2028-12-31')}
    q = collections.Counter()
    for a in range(p['accounts']):
        t = world.opening(p, a, p['cycle_day'][0] + world.D(p['seed'], 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        q[t if t is None else (t // world.DAY - p['start']) * 4 // 366] += 1
    return [q[k] for k in range(4)]


QUARTERS = spread()


def default_world(text):
    m = re.search(r'(\d+) accounts open late, (\d+), (\d+), (\d+) and (\d+) in the four quarters', text)
    return [] if m and [int(x) for x in m.groups()] == [sum(QUARTERS), *QUARTERS] else [QUARTERS]


def formula(line, pattern):
    """The expression between backticks that the pattern finds in a requirement line, as a function of its names."""
    text = re.search(pattern, re.search(r'OPEN-%s\*\* — (.*)' % line, SPECS)[1])[1]
    code = compile(text.replace('−', '-').replace('/', '//'), line, 'eval')
    return lambda **v: eval(code, {}, v)


def lines():
    """The formulas of OPEN-003, -005, -011, -012, -015, -017 and -027, each at both sides of its bounds."""
    day, first, bad = check.DAY_NS, 21_184, set()
    write = formula('027', r'to `(timestamp_ns / DAY_NS [^`]+)`')
    end, said, begun = (formula('005', p) for p in (r'smaller of `([^`]+)`', r'greater of `([^`]+)`', r'and `(last_settle_ns [^`]+)`, with'))
    f = formula('005', r'set `opening_day` to `([^`]+)`')
    late, early = formula('011', r'satisfies `([^`]+)`'), formula('012', r'closed day `d` with `([^`]+)` for')
    counted = formula('017', r'the days `d` with `([^`]+)`')
    span = formula('015', r'for which `([^`]+)`, and which')
    top = formula('003', r'within `0 \.\.= ([^`]+)`')
    for i in (0, 1, 2, 59, 60):
        for S, last in ((first + i) * day, first + i - 1), ((first + i) * day + 1, first + i), ((first + i + 1) * day - 1, first + i):
            for p, lo in (0, 0), ((first + i - 1) * day, first + i - 1), ((first + i - 1) * day - 1, first + i - 2):
                for M in range(first - 1, first + i + 3):
                    if 0 < p < first * day:
                        continue
                    D = sorted((lo, M, last))[1]
                    said_day = write(timestamp_ns=M * day + day - 1, DAY_NS=day, START_DAY=first)
                    got = min(end(S=S, DAY_NS=day), max(said(START_DAY=first, stated_day=said_day), begun(last_settle_ns=p, DAY_NS=day)))
                    v = f(D=got, START_DAY=first)
                    bad |= {'005'} if (got, v) != (D, D - first + 2) else set()
                    bad |= {'027'} if said_day != M - first + 2 else set()
                    for d in (D - 1, D, D + 1):
                        bad |= {'011'} if late(d=d, START_DAY=first, opening_day=v) != (d > D) else set()
                        bad |= {'012'} if early(d=d, START_DAY=first, opening_day=v) != (d <= D) else set()
                        bad |= {'015'} if span(p=p, DAY_NS=day, d=d, START_DAY=first, opening_day=v) != (lo <= d <= D) else set()
                        for closed in (D - first, D - first + 1, D - first + 2):
                            bad |= {'017'} if counted(d=d, START_DAY=first, opening_day=v, days_closed=closed) != (D < d < first + closed) else set()
    return sorted(bad) + ([] if top(DAYS=60) == 61 else ['003'])


def survivors(text):
    """What R5-aimed says beside the CHECKPOINTs of the example R5."""
    said = [int(x) for x in re.findall(r'^\| (?:right after|when the handler)[^|]* \| (\d+) \|', text, re.M)]
    _, evs, _ = ex.records(next(s for s in ex.sections() if s.startswith('R5')))
    at = [t for _, t, what in evs if what == 'checkpoint']
    before = lambda t: sum(x < t for x in at)
    noon, close = ex.when('10 Jan 15:00'), ex.when('11 Feb 00:00')
    first = before(noon)
    return [] if said == [first, first, first + 1, before(close)] else [said, first, before(close)]


def stated():
    """Sentences that carry a number, a date or a share."""
    streams = str(len(ex.sections()) - 2)
    share = ['%.2f' % (100 * a / b) for a, b in map(check.shares, (1, 24, 72))]
    opened, day = datetime.date(2028, 1, 9), datetime.date(2028, 1, 10)
    sixth = datetime.date(2028, 6, 10)
    say = lambda d: f'{d.day} {d:%B}'
    z, _, w = first_cycle(day, 10)
    y, _, v = first_cycle(opened, 10)
    assert first_cycle(opened, 10)[0] == day and sixth.day == 10
    six = opened
    for _ in range(6):
        six = first_cycle(six, 10)[0]
    want = [(PROOF18, r'\*\*(\d+) openings streams\*\*', (streams,)), (PROOF_SPECS, r'one of the (\d+) streams of `proof-design.md` §28.3', (streams,)),
            (PROOF_SPECS, r'other than (\d+) openings streams', (streams,)),
            (DESIGN, r'with 1 of them ([\d.]+) %.*with 24 of them ([\d.]+) %, with 72 of them ([\d.]+) %', tuple(share)),
            (DECISION, r'missing ([\d.]+) % lose a statement, with the next 24 missing ([\d.]+) %, and with the next 72 missing ([\d.]+) %', tuple(share)),
            (DESIGN, r'the sixth statement of an account opened on 9 January is cut for (\d+ \w+)', (say(six),)),
            (DESIGN, r'would have its first statement on (\d+ \w+) and not on (\d+ \w+) \(C16', (say(z), say(y))),
            (DESIGN, r'its first statement on (\d+ \w+) \(C17\)', (say(z),)),
            (DECISION, r'First statement for \| (\d+ \w+) \| (\d+ \w+) \|', (say(y), say(z))),
            (DECISION, r'\$25, due on (\d+ \w+) \| \$25, due on (\d+ \w+) \|', (say(v), say(w)))]
    return [(pattern[:40], m and m.groups(), right) for text, pattern, right in want for m in [re.search(pattern, text)] if not m or m.groups() != right]


def names(*texts):
    have = {s.split(':')[0] for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\b([FCRPX]\d{1,2})\b', t) if n not in have]


def noticed(text, judge, spots):
    out = []
    for a, b in spots:
        if not judge(text[:a] + f'{num(text[a:b]) + 1:,}' + text[b:]):
            out.append((text[max(0, a - 30):b + 10], text[a:b]))
    return out


def main():
    secs = ['## ' + s for s in ex.sections()]
    found = {'equations': [e for t in (EXAMPLES, DESIGN, DECISION, PROOF18) for e in equations(t)],
             'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)], 'day numbers': day_numbers(EXAMPLES + DESIGN),
             'ten pairs': ten(S53), 'all pairs': counts(S53), 'wrong programs': wrong_programs(S11), 'planted images': images(PROOF18),
             'default openings': default_world(W161), 'requirement lines': lines(), 'survivors of R5-aimed': survivors(PROOF18), 'stated facts': stated(), 'names': names(DESIGN, SPECS, EXAMPLES, DECISION, PROOF18)}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []

    def tried(text, judge, spots):
        nonlocal n
        n += len(spots)
        silent.extend(noticed(text, judge, spots))
    for text in [EXAMPLES[:EXAMPLES.index('## F1:')], DESIGN, *secs]:
        tried(text, equations, [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                                if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))])
    for sec in secs:
        talk, _ = spoken(sec)
        rest = '\n'.join(l for l in sec.split('\n')[1:] if l not in talk.split('\n'))
        inside = [k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)]
        tried(talk, lambda t: loose('x\n' + t + '\n' + rest), [m.span() for m in re.finditer(NUM, talk)
                                                               if ',' in m.group() and not any(a <= m.start() < b for a, b in inside)])
    tried(DESIGN + EXAMPLES, day_numbers, [m.span(1) for m in re.finditer(r'(\d\d,\d{3}) \(\d+ [A-Z][a-z]{2}(?: \d{4})?\)', DESIGN + EXAMPLES)])
    tried(S53, ten, [(m.start() + k.start(), m.start() + k.end()) for m in re.finditer(r'^\| \d+ \w{3}(?: \d{4})? \| \d.*$', S53, re.M)
                     for k in re.finditer(r'\b\d+\b', m.group()) if len(k.group()) < 4])
    a, b = S53.index('**Length.**'), S53.index('- **An account opened on its own')
    c, e = S53.index('With a TICK at every midnight it is'), S53.index('- **The first statement**')
    tried(S53, counts, [k.span() for k in re.finditer(NUM, S53) if (a <= k.start() < b or c <= k.start() < e) and k.group() not in ('2028',)
                        and S53[k.start() - 12:k.start()] != 'length from '])
    tried(S11, wrong_programs, [m.span(k) for m in re.finditer(r'^\| [^|]+ \| [FCRPX]\d+ \| `\w+` ([\d,]+) \| −?([\d,]+) \|$', S11, re.M) for k in (1, 2)])
    tried(PROOF18, images, [m.span(k) for m in re.finditer(r'^\| [FCRPX]\d+, epoch (\d+) \| [^|]+ \| slot (\d+), [^|]+ \| ([\d,]+) \| ([\d,]+) \|', PROOF18, re.M)
                            for k in (1, 2, 3, 4)])
    m = re.search(r'(\d+) accounts open late, (\d+), (\d+), (\d+) and (\d+) in', W161)
    tried(W161, default_world, [m.span(k) for k in range(1, 6)])
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
