"""Checks the facts that the sentences of version 7 state, beside the tables that parts_check.py checks. Standard library only.

python3 parts_prose.py     1 every equation between backticks holds;
                           2 every number of four digits or more in the sentences of an example stands in its tables, in the
                             stated values or in an equation of it;
                           3 every `which is <date>` behind an equation is the date of its result;
                           4 the table of wrong programs in approval-parts-design.md section 9 has the values that the models give;
                           5 the table of planted images in proof-design.md section 17.4 is the one parts_check.py tries;
                           6 every example that a document of version 7 names exists;
                           7 every number beside the name of a state or a flag is the number of that name, in the examples, the
                             design and the requirement lines of version 7 in every leaf;
                           8 the legend of `legs` in the examples is the one of LIFE-055, and both have the bits of the model;
                           9 every "`SLOT.field` (`u32` at byte 16)" and every row of the design's tables of bytes has the offset
                             and the width of the model;
                          10 the index in section 14 of the design names every requirement line once;
                          11 the records that LIFE-052 and LIFE-053 write out have the checksums and the contents stated there;
                           then raises every number of 1 to 5, 7, 8 and 9 by one, one at a time: each has to be noticed.

What a requirement line or a sentence says beyond these numbers and names is held by no script."""
import os
import re
import sys
import parts_check as check
import parts_a as A
import parts_examples as ex
sys.path.insert(0, os.path.join(check.HERE, '..', 'stand-in'))
import standin_a

LEAF = os.path.join(check.HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year')
# the fields of a table of version 7: those of version 6 and, in APPROVAL, those of parts and reversals
FIELDS = {k: {**standin_a.F.get(k, {}), **v} for k, v in A.F.items()}
NUM = r'\d{1,3}(?:,\d{3})+|\d+'
read = lambda *p: open(os.path.join(LEAF, *p), encoding='utf-8').read()
num = lambda s: int(s.replace(',', ''))
EXAMPLES, DESIGN = read('rules', 'approval-parts-examples.md'), read('rules', 'approval-parts-design.md')
SPECS = read('rules', 'approval-parts-specs.md')
PROOF = read('proof', 'proof-design.md')
PROOF7 = PROOF[PROOF.index('## 17. Rules Version 7'):PROOF.index('## 25. Rules Version 15')]      # which has a P44 of its own
OTHERS = [t[t.index(a):t.index(b)] for t, a, b in ((read('engine', 'engine-specs.md'), '## Rules version 7', '## Rules version 8'), (read('proof', 'proof-specs.md'), '## 12. ', '## 13. '))]
OTHERS += ['\n'.join(l for l in read('world', 'world-specs.md').split('\n') if re.match(r'- \[.\] \*\*NC-GYM-CARD-WORLD-(59[1-9]|6[0-8]\d|690)\*\*', l))]
WRONG = {'to a `PENDING`': 'a posting to a pending approval leaves settled_s', 'to a `DECLINED`': 'a posting to a declined approval leaves settled_s',
         'that is declined': 'a declined request leaves settled_s', 'is no purchase': 'a posting to a declined approval is no purchase',
         'closes no day': 'expiry at a step that closes no day', 'before the step posts': 'expiry before the posting',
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


FLAGS = {'NO_APPROVAL': 1, 'OVER_CLEARED': 2, 'AFTER_END': 4}
NAMED = re.compile(r'(\bbit )?\b(\d+) \(?`(%s)`(?: and `(%s)`)?' % ('|'.join((*ex.STATES, *FLAGS)), '|'.join(FLAGS)))


def named(text):
    """Numbers that stand beside the name of another state or flag."""
    bad = []
    for bit, n, a, b in NAMED.findall(text):
        want = FLAGS.get(a, 0) + FLAGS.get(b, 0) if a in FLAGS else ex.STATES.index(a)
        if (1 << min(int(n), 9) if bit else int(n)) != want or bit and a not in FLAGS:
            bad.append((bit + n, a, b))
    return bad


LEGS = (1, '`AUTH_RECORD` received', 'an accepted `AUTH_RECORD` was received'), (A.TAKEN, 'a part taken', 'a part was taken'), \
    (standin_a.ADVISED, 'an `ADVICE` received', 'an accepted `ADVICE` was received'), \
    (A.FINAL, 'a final part taken', 'a final part was taken'), (A.SECOND_FINAL, 'a second final part taken', 'a second final part was taken'), \
    (A.BACK, 'a `REVERSAL` received', 'an accepted `REVERSAL` was received')


def legend(examples, specs):
    specs = specs.replace(' (where `R` is 17 or higher, one to which `STANDIN-135` applies)', '')     # what version 17 says of bit 2
    line = '`legs` is the sum of ' + ', '.join(f'{v} {t}' for v, t, _ in LEGS[:-1]) + f' and {LEGS[-1][0]} {LEGS[-1][1]}.'
    bits = [f'bit {v.bit_length() - 1} of `APPROVAL.legs` (`u8` at byte 0) for "{t}"' if v == 1 else f'bit {v.bit_length() - 1} for "{t}"' for v, _, t in LEGS]
    return [s for s, where in ((line, examples), (', '.join(bits[:-1]) + ' and ' + bits[-1], specs)) if s not in where]


FIELD = re.compile(r'`(WORLD|AUTH|LEDGER|STATEMENT|APPROVAL)\.(\w+)` \(`[ui](\d+)` at byte (\d+)\)')
ROW = re.compile(r'^\| (\d+) \| u(\d+) \| `(\w+)` \|', re.M)
PAYLOAD = {'account_slot': (0, 4), 'approval_slot': (4, 4), 'merchant': (8, 4), 'mcc': (12, 2), 'issuer': (14, 2), 'part': (16, 1), 'more': (17, 1)}


def offsets(text):
    """Offsets and widths of fields that are not those of the model."""
    bad = [(k, f, o, w) for k, f, w, o in FIELD.findall(text) if FIELDS[k][f][:2] != (int(o), int(w) // 8)]
    payload, slot = text.find('## 4. '), text.find('## 5. ')
    for m in ROW.finditer(text):
        at = PAYLOAD if payload < m.start() < slot else FIELDS['APPROVAL']
        if at[m.group(3)][:2] != (int(m.group(1)), int(m.group(2)) // 8):
            bad.append(m.groups())
    return bad


def index(design, specs):
    """Requirement lines that the index of the design does not name exactly once."""
    got = [n for _, cells in re.findall(r'^\| (§[^|]*) \| ([^|]*) \|$', design[design.index('## 14. '):design.index('## 15. ')], re.M)
           for a, b in re.findall(r'(\d{3})(?: to (\d{3}))?', cells) for n in range(int(a), int(b or a) + 1)]
    have = [int(n) for n in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-LIFE-(\d+)\*\*', specs, re.M)]
    return sorted(set(got) ^ set(have)) + [n for n in set(got) if got.count(n) > 1] + [n for n in set(have) if have.count(n) > 1]


def known_records(specs):
    bad, t = [], A.ts('2028-01-03T12:20:00')
    want = {8: lambda x: A.REVERSE(1, 7, 10_000, x), 4: lambda x: A.PART(1, 7, 12_000, x, 0, 1)}
    lines = re.findall(r'`record_crc32 = 0x([0-9A-F]{8})` for the 128-byte record `([0-9a-f ]+)` followed by (\d+) zero bytes', specs)
    for crc, text, rest in lines:
        r = bytes.fromhex(text) + bytes(int(rest))
        built = want[A.u(r, 20, 2)](A.u(r, 8, 8))
        same = all(built[a:b] == r[a:b] for a, b in ((8, 40), (44, 45), (64, 72), (80, 128)))
        if len(r) != 128 or A.u(A.seal(r), 40, 4) != int(crc, 16) or A.u(r, 40, 4) != int(crc, 16) or not same:
            bad.append(crc)
    return bad if len(lines) == 2 else bad + [len(lines)]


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
             'names of states and flags': [b for t in (EXAMPLES, DESIGN, SPECS, PROOF7, *OTHERS) for b in named(t)],
             'legend of legs': legend(EXAMPLES, SPECS), 'offsets': [b for t in (DESIGN, SPECS, *OTHERS) for b in offsets(t)],
             'index of the lines': index(DESIGN, SPECS), 'known records': known_records(SPECS),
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
    for text in (EXAMPLES, DESIGN, SPECS, PROOF7, *OTHERS):
        spots = [m.span(2) for m in NAMED.finditer(text)]
        n += len(spots)
        silent += noticed(text, named, spots)
        spots = [m.span(4) for m in FIELD.finditer(text)] + [m.span(1) for m in ROW.finditer(text)]
        n += len(spots)
        silent += noticed(text, offsets, spots)
    line = EXAMPLES.index('`legs` is the sum of')
    spots = [(line + m.start(), line + m.end()) for m in re.finditer(r'\b\d+\b(?= )', EXAMPLES[line:EXAMPLES.index('.', line)])]
    n += len(spots)
    silent += noticed(EXAMPLES, lambda t: legend(t, SPECS), spots)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', *silent[:20], sep='\n  ')
    return not silent and not any(found.values())


if __name__ == '__main__':
    sys.exit(not main())
