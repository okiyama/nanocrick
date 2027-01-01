"""Checks the facts that the sentences of version 13 state, beside the tables that kinds_check.py checks. Standard library only.

python3 kinds_prose.py     1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it;
                           3 every `which is <date>` behind an equation is the date of its result;
                           4 the table of wrong programs in approval-kinds-design.md section 11 has the values that the models give;
                           5 the table of planted images in proof-design.md section 23.4 is the one kinds_check.py tries;
                           6 every example that a document of version 13 names exists;
                           7 the table of version 7's cases in approval-kinds-design.md section 9 has the values of the models;
                           8 in approval-kinds-specs.md every value and bit has the name that the models give it, every field its
                             place and size, every number of four digits or more is one of KNOWN, and the defaults and CRCs are right;
                           then raises every number of 1 to 5, 7 and 8 by one, one at a time: each has to be noticed.
"""
import os
import re
import sys
import kinds_check as check
import kinds_examples as ex

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN = read('rules', 'approval-kinds-examples.md'), read('rules', 'approval-kinds-design.md')
PROOF, SPECS = read('proof', 'proof-design.md'), read('rules', 'approval-kinds-specs.md')
PROOF13 = PROOF[PROOF.index('## 23. Rules Version 13'):PROOF.index('## 27. ')]
NAME = r'(?:[EWRDNQ]\d{1,2}|X\d)'


def ticked(text):
    return [t for l in text.split('\n') for t in l.split('`')[1::2]]


def equations(text):
    """Texts of equations with numbers alone that do not hold."""
    bad = []
    for eq in ticked(text):
        plain = eq.replace(',', '').replace('−', '-').replace('×', '*').replace('^', '**')
        if '=' in plain and re.fullmatch(r'[-\d+*=() ]+', plain):
            sides = [eval(re.sub(r'\b0+(?=\d)', '', s).strip(), {'__builtins__': {}}) for s in plain.split('=')]  # digits and signs only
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
    for result, day, month, hour in re.findall(r'= ([\d,]+)`, which is (\d+) (Jan|Feb|Mar|Apr) (\d\d):00', text):
        if num(result) != (int(day) + {'Jan': 0, 'Feb': 31, 'Mar': 60, 'Apr': 91}[month]) * 86_400 + int(hour) * 3_600:
            bad.append((result, day, hour))
    return bad


def wrong_programs(text):
    """Rows of section 11 of the design whose wrong value is not among what the planted model shows, or whose right value is not
    what the example states. A row's first cell is the text of the planted error in kinds_check.py."""
    bad, rows = [], re.findall(rf'^\| ([^|]+) \| ({NAME}) \| ([^|]+) \| ([\d,]+) \|$', text[text.index('## 11. '):text.index('## 12. ')], re.M)
    for what, name, right, wrong in rows:
        if (what, name) not in SHOWN:
            mod = check.plant(next(w[1:] for w in check.W if w[0] == what))
            sec = next(s for s in ex.sections() if s.split(':')[0] == name)
            SHOWN[what, name] = ex.example(sec, lambda d: check.new_b(d, mod))[1]
        field, pair = re.search(r'`(\w+)`', right).group(1), (num(wrong), num(re.findall(NUM, right)[-1]))
        if not any(e[0][-1] == field and (e[2], e[4]) == pair for e in SHOWN[what, name]):
            bad.append((what, name, field, *pair))
    return bad or ([] if rows else ['no rows'])


SHOWN = {}
AT = {'legs': 0, 'request_amount': 4, 'reversed_amount': 28, 'first_day': 46, 'state': 48, 'flags': 50, 'settled_s': 60}


def images(text):
    rows = re.findall(rf'^\| ({NAME}), epoch (\d+) \| ([^|]+) \| (\d+) \| ([^|]+) \| ([\d,]+) \| ([\d,]+) \| (\w+) \|', text, re.M)
    bad = []
    for (name, epoch, beside, slot, field, right, wrong, inv), want in zip(rows, check.PLANTED):
        off = AT[field.strip('`')] if '`' in field else int(field.split()[-1])
        early = re.fullmatch(r'epoch (\d+)', beside)
        (h, o, size), v = next(iter(want[4].items()))
        if want[:2] not in TABLES:
            TABLES[want[:2]] = check.upto(*want[:2])[0]
        was = int.from_bytes(TABLES[want[:2]].slot(h).b[o:o + size], 'little')
        if (name, int(epoch), int(early.group(1)) if early else None, 'ingress' in beside, int(slot), off, num(wrong), num(right),
                inv.replace('V13', 'INV-013')) != (*want[:4], h, o, v, was, want[5]):
            bad.append((name, epoch, field))
    return bad if len(rows) == len(check.PLANTED) else bad + [len(rows)]


TABLES = {}
STATES = {2: 'CLEARED', 4: 'EXPIRED', 5: 'REVERSED'}
FLAGS = {2: 'OVER_CLEARED', 4: 'AFTER_END'}


def sevens(text):
    """Rows of the table of section 9 that differ from version 7's examples run with final requests and with estimates."""
    if not SEVEN:
        SEVEN.update({r[0]: r for r in check.as_estimates() if r[1] == 7})
    part, bad = text[text.index('## 9. '):text.index('## 10. ')], []
    rows = re.findall(r'^\| ([PB][^|:]*): ([^|]+) \| ([^|]+) \| ([^|]+) \| ([^|]+) \|$', part, re.M)
    for who, _, final, estimate, free in rows:
        for name in who.split(', '):
            r = SEVEN[name]
            for (state, flags, _, end), says in ((r[2], final), (r[3], estimate)):
                words = {STATES[state]} | {w for b, w in FLAGS.items() if flags & b}
                when = re.search(r'(\d+) (Jan|Feb)', says)
                if set(re.findall(r'`(\w+)`', says)) != words or when and int(when[1]) + 31 * (when[2] == 'Feb') != end // 86_400:
                    bad.append((name, says))
            if free != 'no step' and [num(n) for n in re.findall(NUM, free)] != [r[4], r[5]]:
                bad.append((name, free, r[4], r[5]))
    return bad if len(rows) == 8 else bad + [len(rows)]


SEVEN = {}


def names(*texts):
    have = {s.split(':')[0] for s in ex.sections()}
    return [n for t in texts for n in re.findall(rf'\b(?<![-.§]){NAME}\b(?![.-])', t) if n not in have and n != 'R13']          # R13 is a gap of the proof design


STATE = 'PENDING OPEN CLEARED DECLINED EXPIRED REVERSED SERVED'.split()
BIT = {'NO_APPROVAL': 0, 'OVER_CLEARED': 1, 'AFTER_END': 2, 'UNMATCHED': 3, 'CRC_PRESENT': 0}
KNOWN = {99_999_999, 86_400, 3_660, 2_047, 3_299_999_967, 30_000, 1_000_000_000}
FIELD = {'kind': (97, 1), 'first': (98, 2), 'category_code': (20, 2), 'primary_value': (24, 8), 'account_slot': (64, 4), 'approval_slot': (68, 4),
         'merchant': (72, 4), 'mcc': (76, 2), 'issuer': (78, 2), 'answer_ms': (80, 4), 'entry_mode': (84, 1), 'evidence': (85, 1)}


def lines(specs):
    """What a requirement line of version 13 says against the constants of the models."""
    bad = []
    for ident, text in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-(LIFE-\d+)\*\* — (.*)$', specs, re.M):
        for bit, n, name, other in re.findall(r'(bits? )?(\d+) \(`([A-Z_]+)`(?: and `([A-Z_]+)`)?', text):
            right = STATE.index(name) if name in STATE else BIT.get(name) if bit else sum(1 << BIT[x] for x in (name, other) if x in BIT) or None
            if right is not None and int(n) != right:
                bad.append((ident, n, name))
        for table in check.kinds_a.F:
            for name, size, at in re.findall(rf'`{table}\.(\w+)` \(`[ui](\d+)` at byte (\d+)\)', text):
                if check.kinds_a.F[table].get(name, (int(at), int(size) // 8))[:2] != (int(at), int(size) // 8):
                    bad.append((ident, name, at))
        for name, size, at in re.findall(r'`(\w+)` \(`[ui](\d+)` at record byte (\d+)\)', text):
            if FIELD.get(name) != (int(at), int(size) // 8):
                bad.append((ident, name, at))
        bad += [(ident, n) for n in re.findall(r'(?<![\d,A-Fx])\d{1,3}(?:,\d{3})+(?!,?\d)', text) if num(n) not in KNOWN]
        for name, n in re.findall(r'`(ESTIMATE_\w+)`, the card year shall state the value (\d+)', text):
            if check.new_a(dict(R=13)).__dict__[{'ESTIMATE_DAYS': 'ESTIMATE', 'ESTIMATE_LIFE_DAYS': 'LIFE'}[name]] != int(n):
                bad.append((ident, name, n))
        for crc, body in re.findall(r'`record_crc32 = 0x([0-9A-F]{8})` for the 128-byte record `([0-9a-f ]+)`', text):
            if check.kinds_b.crc_of(bytes.fromhex(body) + bytes(16)) != int(crc, 16):
                bad.append((ident, 'CRC'))
    return bad


def noticed(text, judge, spots):
    """Numbers at the spots that can be raised by one without the judge seeing it."""
    out = []
    for a, b in spots:
        new = f'{num(text[a:b]) + 1:,}'
        if not judge(text[:a] + new + text[b:]):
            out.append((text[max(0, a - 30):b + 10], new))
    return out


def main():
    secs = ['## ' + s for s in re.split(r'^## ', EXAMPLES, flags=re.M)[1:] if re.match(NAME, s)]
    design11 = DESIGN[DESIGN.index('## 11. '):DESIGN.index('## 12. ')]
    found = {'equations': equations(EXAMPLES) + equations(DESIGN), 'numbers in sentences': [(s[3:8], loose(s)) for s in secs if loose(s)],
             'dates': dates(EXAMPLES), 'wrong programs': wrong_programs(DESIGN), 'planted images': images(PROOF13),
             'names': names(DESIGN[:DESIGN.index('## 9. ')], design11, EXAMPLES, read('rules', 'approval-kinds-specs.md'), PROOF13),
             'cases of version 7': sevens(DESIGN), 'requirement lines': lines(SPECS)}
    for k, v in found.items():
        print(f'{k}:', v or 'right')
    n, silent = 0, []
    for text in [EXAMPLES[:EXAMPLES.index('## E1:')], DESIGN, *secs]:
        spots = [(m.start(1) + k.start(), m.start(1) + k.end()) for m in re.finditer(r'`([^`\n]*=[^`\n]*)`', text)
                 if re.fullmatch(r'[-−\d,+×^=() ]+', m.group(1)) for k in re.finditer(NUM, m.group(1))]
        n += len(spots)
        silent += noticed(text, equations, spots)
    for sec in secs:
        talk, _ = prose(sec)
        spots = [m.span() for m in re.finditer(NUM, talk) if ',' in m.group() and not any(a <= m.start() < b for a, b in
                 (k.span() for k in re.finditer(r'`[^`]*=[^`]*`', talk)))]
        rest = '\n'.join(l for l in sec.split('\n') if l.startswith(('|', 'After the TICK of', '`statement(')))
        n += len(spots)
        silent += noticed(talk, lambda t: loose('x\n' + t + '\n' + rest), spots)
    rows = [(m.start(1), m.end(1)) for m in re.finditer(rf'^\| [^|]+ \| {NAME} \| [^|]+ \| ([\d,]+) \|$', design11, re.M)]
    rows += [(m.start(1), m.end(1)) for m in re.finditer(rf'^\| [^|]+ \| {NAME} \| [^|]*?([\d,]+) \| [\d,]+ \|$', design11, re.M)]
    n += len(rows)
    silent += noticed(design11 + '## 12. ', wrong_programs, rows)
    rows = [m.span(k) for m in re.finditer(rf'^\| {NAME}, epoch (\d+) \| [^|]+ \| (\d+) \| [^|]+ \| ([\d,]+) \| ([\d,]+) \|', PROOF13, re.M) for k in (1, 2, 3, 4)]
    n += len(rows)
    silent += noticed(PROOF13, images, rows)
    rows = [k.span() for m in re.finditer(r'^\| [PB][^|:]*: [^|]+ \|(.*)\|$', DESIGN, re.M) for k in re.finditer(NUM, DESIGN[:m.end()]) if k.start() >= m.start(1)]
    n += len(rows)
    silent += noticed(DESIGN, sevens, rows)
    for m in re.finditer(r'^- .*$', SPECS, re.M):
        spots = [k.span(1) for k in re.finditer(r'(\d+) \(`(?:%s)`' % '|'.join([*STATE, *BIT]), m.group())]
        spots += [k.span(1) for k in re.finditer(r'\(`[ui]\d+` at (?:record )?byte (\d+)\)', m.group())]
        spots += [k.span() for k in re.finditer(r'(?<![\d,A-Fx])\d{1,3}(?:,\d{3})+(?!,?\d)', m.group())] + [k.span(1) for k in re.finditer(r'state the value (\d+)', m.group())]
        n += len(spots)
        silent += noticed(m.group(), lines, spots)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
