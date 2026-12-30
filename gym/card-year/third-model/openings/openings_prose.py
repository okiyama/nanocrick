"""Checks the facts that the sentences and tables of version 18 state, beside those that openings_check.py checks. Standard
library only.

python3 openings_prose.py  1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it, and every day number is that of the date behind it;
                           3 the ten pairs of account-openings-design.md section 5.3 and its counts over all pairs, by the calendar;
                           4 the table of wrong programs in section 11 has the values that the models give;
                           5 the table of planted images in proof-design.md section 18.4 is the one openings_check.py tries;
                           6 the openings of the default settings in world-design.md section 16.1 are those of openings_world.py;
                           7 every example that a document of version 18 names exists;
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
part = lambda text, a, b=None: text[text.index(a):text.index(b, text.index(a)) if b else None]
PROOF18 = part(PROOF, '## 18. ', '\n## References')
S53, S11, W161 = part(DESIGN, '### 5.3 ', '### 5.4 '), part(DESIGN, '## 11. ', '## 12. '), part(WORLD, '### 16.1 ', '### 16.2 ')
EPOCH = datetime.date(1970, 1, 1)
MON = {m: i + 1 for i, m in enumerate('Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split())}
WRONG = {'sets the credit limit anew': 'a repeated opening sets the limit', 'instead of adding': 'the opening sets the open-to-buy to the limit',
         'decided again': 'a request declined before the opening is decided again', 'until a step has found': 'no purchase before the account is found'}                                                  # words of a row of section 11: the misreading of openings_check.py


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
        off = 30 if '`opening_day`' in field else int(re.search(r'\d+', field).group())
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
             'default openings': default_world(W161), 'names': names(DESIGN, SPECS, EXAMPLES, DECISION, PROOF18)}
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
