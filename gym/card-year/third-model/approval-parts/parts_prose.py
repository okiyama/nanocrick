"""Checks the facts that the sentences of version 7 state, beside the tables that parts_check.py checks. Standard library only.

python3 parts_prose.py     1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it;
                           3 every `which is <date>` behind an equation is the date of its result;
                           4 the table of wrong programs in approval-parts-design.md section 9 has the values that the models give;
                           5 the table of planted images in proof-design.md section 17.4 is the one parts_check.py tries;
                           6 every example that a document of version 7 names exists;
                           then raises every number of 1 to 5 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import parts_check as check
import parts_examples as ex

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN = read('rules', 'approval-parts-examples.md'), read('rules', 'approval-parts-design.md')
PROOF = read('proof', 'proof-design.md')
PROOF7 = PROOF[PROOF.index('## 17. Rules Version 7'):]
WRONG = {'closes no day': 'expiry at a step that closes no day', 'before the step posts': 'expiry before the posting',
         'after the final one': 'a part after the final one carries no AFTER_END', 'leaves `settled_s`': 'a part after the end leaves settled_s',
         'further part': 'a second part without an approval carries no AFTER_END', 'Each part': 'each part counts as a purchase',
         'counts once': 'an approval counts as one purchase, however often it is posted', 'at intake': 'a reversal returns the credit at intake'}


def ticked(text):
    return [t for l in text.split('\n') for t in l.split('`')[1::2]]


def equations(text):
    """Texts of equations with numbers alone that do not hold."""
    bad = []
    for eq in ticked(text):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**')
        if '=' in plain and re.fullmatch(r'[-\d+*= ]+', plain):
            sides = [eval(re.sub(r'\b0+(?=\d)', '', s), {'__builtins__': {}}) for s in plain.split('=')]  # digits and signs only
            if len(set(sides)) > 1:
                bad.append(eq)
    return bad


def prose(sec):
    """The sentences of an example and the numbers its tables, stated values and equations hold."""
    body = [l for l in sec.split('\n')[1:] if not l.startswith('Run:')]
    talk = '\n'.join(l for l in body if not l.startswith(('|', 'After the TICK of', '`statement(')))
    known = {num(n) for l in body if l not in talk.split('\n') for n in re.findall(NUM, l)}
    known |= {num(n) for eq in ticked(talk) if '=' in eq for n in re.findall(NUM, eq)}
    return talk, known | {3_000, 86_400}          # the first late fee, a day


def loose(sec):
    talk, known = prose(sec)
    free = re.sub(r'`[^`]*=[^`]*`', '', talk)
    return [n for n in re.findall(NUM, free) if ',' in n and num(n) not in known]


def dates(text):
    bad = []
    for result, day, hour in re.findall(r'= ([\d,]+)`, which is (\d+) Jan (\d\d):00', text):
        if num(result) != int(day) * 86_400 + int(hour) * 3_600:
            bad.append((result, day, hour))
    return bad


def wrong_programs(text):
    """Rows of section 9 of the design whose wrong value is not among what the planted model shows, or whose right value is not
    what the example states."""
    bad, rows = [], re.findall(r'^\| ([^|]+) \| ([PBX]\d+) \| ([^|]+) \| ([\d,]+) \|$', text[text.index('## 9. '):text.index('## 10. ')], re.M)
    for rule, name, right, wrong in rows:
        what = next(v for k, v in WRONG.items() if k in rule)
        if what not in SHOWN:
            mod = check.plant(next(w[1:] for w in check.W if w[0] == what))
            sec = next(s for s in ex.sections() if s.split(':')[0] == name)
            SHOWN[what] = name, ex.example(sec, lambda d: check.new_b(d, mod))[1]
        field = re.search(r'`(\w+)`', right)
        field = field.group(1) if field else 'settled_s'
        pair = num(wrong), num(re.findall(NUM, right)[-1])
        if SHOWN[what][0] != name or not any(e[0][-1] == field and (e[2], e[4]) == pair for e in SHOWN[what][1]):
            bad.append((rule, name, field, *pair))
    return bad if len(rows) == len(WRONG) else bad + [len(rows)]


SHOWN = {}


def images(text):
    rows = re.findall(r'^\| ([PBX]\d+), epoch (\d+) \| ([^|]+) \| ([^|]+) \| ([\d,]+) \| ([\d,]+) \| (\w+) \|', text, re.M)
    at = {'legs': 0, 'reversed_amount': 28, 'hold': 52, 'clearing_amount': 16, 'flags': 50}
    bad = []
    for (name, epoch, beside, field, right, wrong, inv), want in zip(rows, check.PLANTED):
        off = at.get(field.strip('`')) if '`' in field else int(field.split()[-1])
        early = re.fullmatch(r'epoch (\d+)', beside)
        (slot, o, size), v = next(iter(want[4].items()))
        d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
        if (name, int(epoch)) not in TABLES:
            m, n = check.new_a(d), 0
            for r, *_ in evs:
                m.push(r)
                n += r[22] == 0xFF
                if n == int(epoch):
                    break
            TABLES[name, int(epoch)] = check.table(m)
        t = TABLES[name, int(epoch)]
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, off, num(wrong), inv.replace('V13', 'INV-013')) \
                != (*want[:4], o, v, want[5]) or int.from_bytes(t[64 * slot + o:64 * slot + o + size], 'little') != num(right):
            bad.append((name, epoch, field))
    return bad if len(rows) == len(check.PLANTED) else bad + [len(rows)]


TABLES = {}


def names(*texts):
    have = {s.split(':')[0] for s in ex.sections()}
    return [n for t in texts for n in re.findall(r'\b([PB]\d{1,2}|X[1-6])\b', t) if n not in have]


def noticed(text, judge, spots):
    """Numbers at the spots that can be raised by one without the judge seeing it."""
    out = []
    for a, b in spots:
        new = f'{num(text[a:b]) + 1:,}'
        if not judge(text[:a] + new + text[b:]):
            out.append((text[max(0, a - 30):b + 10], new))
    return out


def main():
    secs = ['## ' + s for s in re.split(r'^## ', EXAMPLES, flags=re.M)[1:] if re.match(r'[PBX]\d', s)]
    design9 = DESIGN[DESIGN.index('## 9. '):DESIGN.index('## 10. ')]
    found = {'equations': equations(EXAMPLES) + equations(DESIGN), 'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)],
             'dates': dates(EXAMPLES), 'wrong programs': wrong_programs(DESIGN), 'planted images': images(PROOF7),
             'names': names(DESIGN, EXAMPLES, read('rules', 'approval-parts-specs.md'), PROOF7)}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []
    for text in [EXAMPLES[:EXAMPLES.index('## P1:')], DESIGN, *secs]:
        spots = [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                 if re.fullmatch(r'[-−\d,+×^= ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))]
        n += len(spots)
        silent += noticed(text, equations, spots)
    for sec in secs:
        talk, _ = prose(sec)
        spots = [m.span() for m in re.finditer(NUM, talk) if ',' in m.group() and not any(a <= m.start() < b for a, b in
                 (k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)))]
        rest = '\n'.join(l for l in sec.split('\n') if l.startswith(('|', 'After the TICK of', '`statement(')))
        n += len(spots)
        silent += noticed(talk, lambda t: loose('x\n' + t + '\n' + rest), spots)
    rows = [(m.start(1), m.end(1)) for m in re.finditer(r'^\| [^|]+ \| [PBX]\d+ \| [^|]+ \| ([\d,]+) \|$', design9, re.M)]
    rows += [(m.start(1), m.end(1)) for m in re.finditer(r'^\| [^|]+ \| [PBX]\d+ \| [^|]*?([\d,]+) \| [\d,]+ \|$', design9, re.M)]
    n += len(rows)
    silent += noticed(design9 + '## 10. ', wrong_programs, rows)
    rows = [m.span(k) for m in re.finditer(r'^\| [PBX]\d+, epoch (\d+) \| [^|]+ \| [^|]+ \| ([\d,]+) \| ([\d,]+) \|', PROOF7, re.M) for k in (1, 2, 3)]
    n += len(rows)
    silent += noticed(PROOF7, images, rows)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
