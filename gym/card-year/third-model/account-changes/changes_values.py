"""Holds the values that the requirement lines and the designs of version 24 state against model A, its generator and the examples.
Standard library only.

python3 -B changes_values.py [FOLDER]   checks the documents under FOLDER (by default those of this repository):
    layout      every field with its type and byte, slot or record, in the lines and the tables; the free bytes; every byte range;
    lines       bounds, formulas, gap, day, reason codes, known CRCs and state codes of the CHANGE lines, tried on the model;
    engine      the constants and offsets of engine-design.md section 12.4;
    world       the values of the set `changes` and the defaults, in world-design.md 16.1 and 16.3;
    leaves      lines of the engine, world, proof and mid-year leaves that state a number of the rules: state codes, bits, byte ranges,
                the set `changes`, the count of examples, the slots of N7, the line that CHANGE-043 stands for;
    design      the house rules, the greatest amount in dollars, the place of the changes in a step;
    payout      the figures of section 12.1 and of element 5 of the decision;
    examples    sentences of an example that say which places are empty, or which change waits for which;
    mutants     every row of the table in proof-design.md 18.7: the example named breaks the program named;
    sources     the figures of section 13.1 against those read in the regulation, and every clause cited elsewhere against 13.1;
    references  sections of the same document, ids of lines, markers against the @spec comments in the code.
python3 -B changes_values.py raise      then raises every number of the CHANGE lines by one, one at a time, and lists those nobody notices."""
import inspect
import os
import re
import sys
sys.dont_write_bytecode = True
import changes_a as A
import changes_check as check
import changes_examples as ex
import changes_world as world
from changes_a import CHANGE, DAY_NS, F, NO_LIMIT, u

ROOT = os.path.normpath(os.path.join(check.HERE, '..', '..', '..', '..'))
DOCS = {k: v for k, v in dict(
    specs='rules/account-changes-specs.md', design='rules/account-changes-design.md', examples='rules/account-changes-examples.md',
    decision='decisions/account-changes.md', engine='engine/engine-design.md', world='world/world-design.md', proof='proof/proof-design.md',
    engine_specs='engine/engine-specs.md', world_specs='world/world-specs.md', proof_specs='proof/proof-specs.md',
    mid='rules/mid-year-rule-specs.md').items()}
RECORD = {'sequence_id': 0, 'timestamp_ns': 8, 'domain_id': 16, 'category_code': 20, 'status_flag': 22, 'record_flags': 44, 'primary_value': 24,
          'secondary_value': 32, 'record_crc32': 40, 'account_slot': 64, 'kind': 68}
STATE = dict(WAITING=A.WAITING, APPLIED=A.APPLIED, OVERTAKEN=A.OVERTAKEN, REFUSED=A.REFUSED)
WORDS = {'no': 0, 'one': 1, 'two': 2, 'three': 3, 'four': 4, 'eight': 8}
FORM = AttributeError, KeyError, TypeError, ValueError, IndexError, StopIteration, NameError, SyntaxError, ZeroDivisionError, A.Refused
num = lambda s: int(s.replace(',', '').replace('_', '').replace('−', '-'))


def load(folder):
    return {k: open(os.path.join(folder, v), encoding='utf-8').read() for k, v in DOCS.items()}


def part(text, a, b):
    i = text.index(a)
    return text[i:text.index(b, i + 1)] if b in text[i + 1:] else text[i:]


def lines(d):
    return dict(re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-CHANGE-(\d+)\*\* — (.*)$', d['specs'], re.M))


def calc(s, **v):
    s = s.replace('×', '*').replace('−', '-').replace('mod', '%').replace('^', '**').replace(' / ', ' // ')
    s = re.sub(r'(\d)([A-Z])', r'\1*\2', re.sub(r'change\(0, 0\)', 'G', s))
    return eval(s, {'__builtins__': {}}, v)


# -- layout ----------------------------------------------------------------------------------------------------------
def span(size, signed):
    return ('i' if signed else 'u') + str(8 * size)


def fields(text):
    bad = []
    for k, f, ty, at in re.findall(r'\b(AUTH|LEDGER|APPROVAL|WORLD|CHANGE)\.(\w+)` \(`(\w+)` at byte (\d+)\)', text):
        o, n, s = F[k].get(f, (None, 0, 0))
        if (o, span(n, s or f == 'held_before')) != (int(at), ty):
            bad.append((k, f, ty, at))
    return bad + [(f, ty, at) for f, ty, at in re.findall(r'`(\w+)` \(`(\w+)` at record byte (\d+)\)', text)
                  if RECORD.get(f, at) != int(at) or f == 'primary_value' and ty != 'i64' or f == 'kind' and ty != 'u8']


def taken(*names):
    return {b for f in names or F['CHANGE'] for o, n, _ in [F['CHANGE'][f]] for b in range(o, o + n)}


def ranges(text):
    out = set()
    for a, b in re.findall(r'\b(\d+)(?: to (\d+))?\b', text):
        out |= set(range(int(a), int(b or a) + 1))
    return out


def layout(d):
    bad = fields(d['specs'])
    for n in ('engine_specs', 'world_specs', 'proof_specs'):
        bad += [x for l in d[n].split('\n') if 'CHANGE.' in l for x in fields(l)]
    free = set(range(64)) - taken()
    s5 = part(d['design'], '## 5. The CHANGE Slot', '## 6. ')
    seen = set()
    for off, ty, f in re.findall(r'^\| (\d+) \| ([^|]+) \| ([^|]+) \|', s5, re.M):
        f = f.strip('` ')
        if f in F['CHANGE']:
            o, n, s = F['CHANGE'][f]
            seen |= set(range(o, o + n))
            if (o, span(n, s or f == 'held_before')) != (int(off), ty.strip()):
                bad.append(('slot table', f, off, ty))
        else:
            here = set(range(int(off), int(off) + int(re.match(r'(\d+) × u8', ty)[1])))
            seen |= here
            if not here <= free:
                bad.append(('slot table, reserved', off, ty))
    if seen != set(range(64)):
        bad.append(('slot table', 'bytes left out', sorted(set(range(64)) - seen)))
    s4 = part(d['design'], '## 4. The Record', '## 5. ')
    pay = re.findall(r'^\| (\d+) \| (?:(\d+) × )?u(\d+) \| `?([\w—]+)`? \|', s4, re.M)
    if [(int(o), int(k or 1) * int(b) // 8, f) for o, k, b, f in pay] != [(0, 4, 'account_slot'), (4, 1, 'kind'), (5, 59, '—')]:
        bad.append(('payload table', pay))
    L = lines(d)
    if ranges(' '.join(re.findall(r'reserved bytes ([\d to]+)', L['020']))) != free:
        bad.append(('020', 'reserved bytes'))
    for i, a, b, want in [('027', 'other than bytes', 'of the', taken('legs', 'kind', 'value', 'change_s')), ('040', 'its bytes', 'unchanged', set(range(40, 64))),
                          ('042', 'the bytes', 'of the', set(range(40, 48))), ('052', 'bytes', 'shall', set(range(64)) - taken('held_before'))]:
        got = ranges(L[i].split(a)[1].split(b)[0])
        if got != want:
            bad.append((i, sorted(got ^ want)))
    a, c = L['038'].split('no bytes other than')[1].split('of the AUTH slot and')
    if (ranges(a.replace('`CHANGE-041`', '')) != {8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 40, 41}
            or ranges(c.split('of the CHANGE')[0]) != taken('held_before', 'state', 'day', 'old_value', 'next_request')):
        bad.append(('038', 'bytes'))
    if re.findall(r'bytes (\d+) to (\d+)', L['050']) != [('1', '15'), ('40', '63')]:
        bad.append(('050', 'bytes'))
    return bad


# -- the lines, tried on the model -----------------------------------------------------------------------------------
BASE = {**ex.BASE, 'A': 2}


def fate(kind, value, slot=0, acc=1, edit=None):
    """-> (what became of a change, its dead letter's reason and operator)"""
    m = A.Model(**BASE)
    r = bytearray(CHANGE(acc, m.G0 + slot, kind, 1, m.OPEN_NS + 5))
    r[24:32] = value.to_bytes(8, 'little', signed=True)
    if edit:
        r[edit[0]] = edit[1]
    m.push(A.seal(r))
    return (u(m.dlq[-1], 46, 2), m.dlq[-1][45]) if m.dlq else 'accepted'


def refused(**k):
    try:
        A.Model(**{**BASE, 'A': 1, **k})
        return False
    except A.Refused:
        return True


def windows(numbers):
    """States of changes that arrive in this order, each in a window of its own."""
    m = A.Model(**{**BASE, 'A': 1})
    m.push(A.OPENACC(1, 100_000, 28, m.OPEN_NS))
    for i, j in enumerate(numbers):
        t = m.OPEN_NS + (i + 1) * DAY_NS
        m.push(CHANGE(1, m.G0 + j, 1, 50_000 + j, t - 10))
        m.push(A.TICK(t))
    return m


def bounds(i, text, bad):
    kind = int(re.search(r'record byte 68\) is (\d)', text)[1])
    lo, hi = map(num, re.search(r'less than ([\d,]+) or greater than ([\d,]+),', text).groups())
    if [fate(kind, v) == 'accepted' for v in (lo - 1, lo, hi, hi + 1)] != [False, True, True, False]:
        bad.append((i, 'bounds', kind, lo, hi))


def stated(d):
    L, bad = lines(d), []
    want = lambda i, ok, what: None if ok else bad.append((i, what))
    for i, t in L.items():                                  # the opening: from 24 on, or below it
        r = re.search(r'`R` is (\d+)( or higher| or lower)?', t)
        want(i, r is None and i in ('018', '019', '044') or r and (r[1], r[2]) in {('24', ' or higher'), ('23', ' or lower'), ('24', None)} or i == '044', 'opening')
        for c, name in re.findall(r'(\d) \(?`(\w+)`', t):
            want(i, name not in STATE or STATE[name] == int(c), (c, name))
        for c in re.findall(r'`?category_code`?(?: \(`u16` at record byte 20\))? (?:= )?(\d+)', t):
            want(i, int(c) in (21, 2), ('category_code', c))
    ranged = lambda i: [tuple(map(num, x)) for x in re.findall(r'`([\d,]+) \.\.= ([\d,]+)`', L[i])]
    for i, at in (('001', 0), ('003', 1)):
        lo, hi = ranged(i)[at]
        want(i, [refused(Q=q) for q in (lo - 1, lo, hi, hi + 1)] == [True, False, False, True], ('Q', lo, hi))
    lo, hi = ranged('003')[0]
    want('003', [refused(N=n) for n in (lo - 1, lo, hi, hi + 1)] == [True, False, False, True], ('N', lo, hi))
    want('003', '`R = 4`' in L['003'], 'R = 4')
    want('005', 'above %d.' % A_MAX in L['005'], 'the greatest Q')
    want('004', num(re.search(r'state (\d+) in', L['004'])[1]) == DEFAULT_Q, 'default')
    trials = [dict(A=a, C=12 * (days > 31) or 1, N=n, Q=q) for a, days, n, q in ((1, 31, 1, 0), (2, 31, 4, 8), (3, 31, 7, 255), (5, 31, 2, 1))]
    for v in trials:
        m = A.Model(**{**BASE, 'A': v['A'], 'N': v['N'], 'Q': v['Q']})
        v['C'] = ((m.G0 - 1) // m.A) - 2 - m.N
        size = dict(v, slot_count=m.slot_count, G=m.G0)
        for i in ('002', '003', '006', '044'):
            found = re.findall(r'\d+ \+ A × \([^)]*\)', L[i])
            want(i, found, 'formula')
            for f in found:
                want(i, calc(f, **size) == (m.G0 if 'Q' not in f else m.slot_count), f)
        f = re.search(r'`change\(a, j\) = ([^`]+)`', L['007'])[1]
        want('007', all(calc(f, a=a, j=j, **v) == m.G0 + a * m.Q + j for a in range(m.A) for j in range(m.Q)), f)
        a, n, z = re.search(r'as `([^`]+)` and its number as `([^`]+)`, with `change\(0, 0\) = ([^`]+)`', L['008']).groups()
        want('008', calc(z, **v) == m.G0 and all((calc(a, h=h, **size), calc(n, h=h, **size)) == divmod(h - m.G0, m.Q)
                                                 for h in range(m.G0, m.slot_count)), 'account and number')
        a, b = re.search(r'not a CHANGE slot \(`(.+?) \.\.= (.+?)`\)', L['011']).groups()
        want('011', (calc(a, **size), calc(b, **size)) == (m.G0, m.slot_count - 1), 'range')
        a, b = re.search(r'lies in `(.+?) \.\.= (.+?)`', L['044']).groups()
        want('044', (calc(a, **size), calc(b, **size)) == (m.G0, m.slot_count - 1), 'range')
    for i in ('002', '003'):
        want(i, calc(re.search(r'2\^32 − \d+', L[i])[0]) == A.M32, '2^32 - 1')
    bounds('014', L['014'], bad)
    bounds('015', L['015'], bad)
    k = re.findall(r'`kind` (\d) with `(\d+) <= primary_value <= ([\d,]+)`', L['017'])
    want('017', len(k) == 2, 'two kinds')
    want('017', 'has bit 0 (`CRC_PRESENT`)' in L['017'] and '`account_slot = 1 + a`' in L['017'] and '`secondary_value = 0`' in L['017'], 'the other tests')
    want('007', '(`0 <= j < Q`)' in L['007'], 'number')
    want('041', 'below 0 where' in L['041'], 'below 0')
    for i, v in (('053', 'VL2'), ('054', 'VL4'), ('055', 'VL5')):
        want(i, L[i].endswith(f'({v} in version 24).'), 'name')
    for c, lo, hi in k:
        lo, hi = num(lo), num(hi)
        want('017', [fate(int(c), v) == 'accepted' for v in (lo - 1, lo, hi, hi + 1)] == [False, True, True, False], (c, lo, hi))
    dead = {'011': fate(1, 5, slot=-1), '012': fate(1, 5, acc=2), '013': fate(3, 5), '014': fate(1, -1), '015': fate(2, 0), '016': fate(1, 5, edit=(127, 1))}
    for i, got in dead.items():
        r = re.search(r'`dlq_reason = (\d+)` and `dlq_op_index = (\d+)`', L[i])
        want(i, got == (num(r[1]), num(r[2])), ('reason', r.groups(), got))
    want('012', '`1 + a`' in L['012'], 'account')
    want('013', re.search(r'neither (\d) nor (\d)', L['013']).groups() == (str(A.CREDIT), str(A.REQUESTS)), 'kinds')
    for i, p in (('010', r'record bytes (\d+) to (\d+)'), ('016', r'record bytes (\d+) to (\d+)'), ('017', r'record bytes (\d+) to (\d+)')):
        a, b = map(int, re.search(p, L[i]).groups())
        want(i, (a, b) == (69, 127) and all(fate(1, 5, edit=(x, 1)) != 'accepted' for x in (a, b)), (a, b))
    want('010', re.search(r'(\d) for the credit limit in cents and (\d) for the request limit in requests, and (\d+) bytes', L['010']).groups()
         == (str(A.CREDIT), str(A.REQUESTS), '59'), 'kinds and rest')
    for i, value, kind in (('018', None, A.CREDIT), ('019', NO_LIMIT, A.REQUESTS)):
        crc, hexa, zero = re.search(r'= 0x(\w+)` for the 128-byte record `([0-9a-f ]+)` followed by (\d+) zero bytes', L[i]).groups()
        r = bytes.fromhex(hexa) + bytes(int(zero))
        slot = num(re.search(r'CHANGE slot (\d+)', L[i])[1])
        v = value or num(re.search(r'credit limit to ([\d,]+)', L[i])[1])
        want(i, len(r) == 128 and u(A.seal(r), 40, 4) == int(crc, 16), 'CRC')
        want(i, (u(r, 16, 4), u(r, 24, 8), r[68], u(r, 20, 2)) == (slot, v, kind, 21), 'what the record is')
    b = [num(x) for x in re.findall(r'bits? (\d)', L['021'])] + [num(x) for x in re.findall(r'bits \d to (\d)', L['021'])]
    want('021', b == [0, 1, 2, 7], 'bits')
    want('022', dict((n, int(c)) for c, n in re.findall(r'(\d) `(\w+)`', L['022'])) == STATE, 'states')
    want('023', 'all 64 bytes' in L['023'], 'size')
    for i in ('024', '025', '026'):
        got = re.findall(r'bit (\d) of `CHANGE.legs` \(`u8` at byte 0\) is (\d)', L[i])
        want(i, got == [('0', '0' if i == '024' else '1')], 'bit 0')
    want('026', 'shall set bit 1 of' in L['026'], 'bit 1')
    for i, w in (('029', '1'), ('030', '0')):
        want(i, re.search(r'`AUTH.status` \(`u8` at byte 0\)(?: of an account)? is (\d)', L[i])[1] == w, 'status')
    gap = num(re.search(r'when more than (\d+) of the places', L['031'])[1])
    for before in ([], [0]):                                # the bound, with nothing taken and after a taken change
        top = before[-1] if before else -1
        for far, state in ((gap + 1, A.APPLIED), (gap + 2, A.REFUSED)):
            want('031', windows(before + [top + far]).change(0, top + far).state == state, ('gap', gap))
    want('049', num(re.search(r'at most (\d+) of the places', L['049'])[1]) == A.GAP and L['049'].count('1 or 2') == 2, 'gap, states')
    want('033', re.search(r'was (\d) before the step', L['033'])[1] == '1', 'applied before')
    f = re.search(r'to the epoch day `([^`]+)`', L['035'])[1]
    for after in (0, 1, 2):                                 # a step at midnight, and one and two nanoseconds later
        m = A.Model(**{**BASE, 'A': 1})
        S = m.OPEN_NS + DAY_NS + after
        for x in (A.OPENACC(1, 100_000, 28, m.OPEN_NS), CHANGE(1, m.G0, 1, 5, m.OPEN_NS), A.TICK(S)):
            m.push(x)
        want('035', calc(f, S=S, DAY_NS=DAY_NS) == m.change(0, 0).day, f)
    for i, k in (('036', 1), ('037', 2), ('041', 1), ('062', 1), ('063', 2), ('068', 1), ('069', 2)):
        want(i, re.search(r'change of kind (\d)', L[i])[1] == str(k), 'kind')
    want('037', 'request_limit' in L['037'] and 'credit_limit' in L['036'], 'terms')
    for i in ('063', '069'):
        want(i, L[i].endswith(' 0.'), 'what is left')
    want('068', 'to `AUTH.window_next` (`u16` at byte 4) of the account' in L['068'], 'the next request')
    want('070', re.findall(r'byte (?:1|48)\) (\d)', L['070']) == ['1', '1'] and 'is below its `CHANGE.next_request`' in L['070'], 'payout limit')
    want('071', re.findall(r'\) is (\d)', L['071']) == ['1', '1'] and ', and 0 in every other slot (VG1).' in L['071'], 'next request')
    want('072', re.findall(r'byte (?:1|48)\) (\d)', L['072']) == ['1', '1'] and 'with a lower number (VG3).' in L['072'], 'next request')
    want('040', 'other than 0,' in L['040'], 'state')
    for i, p, w in (('042', r'equal to ([\d,]+),', [NO_LIMIT]), ('043', r'neither (\d+) nor ([\d,]+),', [0, NO_LIMIT]), ('044', r'\) of ([\d,]+), the card', [NO_LIMIT]),
                    ('055', r'finds a limit of (\d+) or ([\d,]+) counts', [0, NO_LIMIT])):
        want(i, [num(x) for x in re.search(p, L[i]).groups()] == w, 'no limit')
    want('043', '`n + 1`' in L['043'] and '(`category_code = 2`)' in L['043'] and '(`category_code = 2`)' in L['042'], 'request')
    want('044', '`R` is 7 in one and 24 in the other' in L['044'] and 'run with `R = 24`' in L['044'] and 'run with `R = 7`' in L['044'], 'versions')
    t = L['046']
    want('046', 'bits 2 to 7' in t and 'shall be 0, and all 64 bytes 0 when bit 0 is 0' in t, 'empty place')
    t = re.search(r'shall be (\d) with .*? at most ([\d,]+) or (\d) with `value` in `([\d,]+) \.\.= ([\d,]+)` and `old_value` at most ([\d,]+)', L['064'])
    want('064', [num(x) for x in t.groups()] == [1, world.MAX, 2, 1, NO_LIMIT, NO_LIMIT], 'values')
    t = re.search(r'shall be at most (\d) and be (\d) when .*? is (\d), and .*? (\d) in state (\d) and in every other state in `START_DAY − (\d) \.\.= START_DAY \+ `?W?', L['065'])
    want('065', t and [num(x) for x in t.groups()] == [max(STATE.values()), 0, 0, 0, 0, 1], 'state and day')
    t = re.search(r'shall be (\d) where .*? is not (\d), and `held_before` be in `(\d) \.\.= N × ([\d,]+)` and (\d) where .*? is (\d) \(', L['066'])
    want('066', t and [num(x) for x in t.groups()] == [0, 1, 0, world.MAX, 0, 2], 'holds')
    for i in ('064', '065', '066'):
        want(i, 'with bit 0 of' in L[i], 'received')
    want('047', re.search(r'byte 0\) (\d), no', L['047'])[1] == '1' and re.search(r'byte 48\) of (\d) ', L['047'])[1] == '0' and 'bit 0' in L['047'], 'VG2')
    want('048', re.findall(r'(\d) in ascending|for kind (\d)|`state` (\d) have', L['048']) == [('1', '', ''), ('', '1', ''), ('', '2', ''), ('', '', '2')], 'VG3')
    want('050', re.search(r'that was (\d) shall be (\d),.*if bit (\d) of `legs` was (\d),.*was not (\d)', L['050']).groups() == ('1', '1', '0', '1', '0'), 'VG5')
    want('051', 'byte 0) being 1 for the credit limit and `v` not 0 for' in L['051'] and re.search(r'byte 48\) (\d) now', L['051'])[1] == '1', 'VG6')
    want('053', re.search(r'byte 1\) (\d) and .*?byte 48\) (\d), and', L['053']).groups() == ('2', '1'), 'VL2')
    want('054', 'shall not be 0 if' in L['054'], 'VL4')
    want('055', 'changes of kind 2 at' in L['055'], 'VL5')
    first = [l for l in L['024'].split('shall set that bit')]
    want('024', len(first) == 2, 'form')
    return bad


# -- engine, world, design, examples ---------------------------------------------------------------------------------
DEFAULT_Q = inspect.signature(A.Model.__init__).parameters['Q'].default
A_MAX = max(q for q in range(250, 260) if not refused(Q=q))


def engine(d):
    t, bad = part(d['engine'], '### 12.4 Interface', '### 12.5'), []
    want = {'CHANGE_GAP': A.GAP, 'NO_REQUEST_LIMIT': NO_LIMIT, 'CREDIT_LIMIT': A.CREDIT, 'REQUEST_LIMIT': A.REQUESTS, **STATE}
    got = {n: num(v) for n, v in re.findall(r'pub const (\w+): u\d+ = ([\d_]+);', t)}
    bad += [(n, got.get(n)) for n in want if got.get(n) != want[n]]
    if [num(x) for x in re.search(r'= (\d+)\.\.=(\d+);', t).groups()] != [0, A_MAX]:
        bad.append('CHANGES_PER_ACCOUNT')
    if re.findall(r'(\w+): u8 = 1 << (\d)', t) != [('RECEIVED', '0'), ('CONTRADICTED', '1')]:
        bad.append('change_legs')
    if 'AccountChange = 21' not in t or 'account_slot() 0, kind() 4' not in t:
        bad.append('record')
    for f, ty, at in re.findall(r'pub fn (\w+)\(&self\) -> (\w+); +// (\d+)', t):
        o, n, s = F['CHANGE'][f]
        if (o, span(n, s or f == 'held_before')) != (int(at), ty):
            bad.append((f, ty, at))
    return bad


def the_set(d):
    t = part(d['world'], '### 16.1 Parameters', '### 16.2')
    row, bad, p = re.search(r'\*\*The set `changes`\*\*.*', t)[0], [], world.changes
    want = dict(rules_version=p['R'], accounts=p['accounts'], settlement_period_s=p['P'], request_limit_min=p['limit_range'][0],
                request_limit_max=p['limit_range'][1], payment_over_max=p['over_max'], changes_per_account=p['places'],
                credit_change_permille=p['credit'], request_change_permille=p['requests'], changes_max=p['changes_max'], cut_permille=p['cut'])
    got = {n: num(v) for n, v in re.findall(r'`(\w+) = (\d+)`', row)}
    bad += [(n, got.get(n), v) for n, v in want.items() if got.get(n) != v]
    if tuple((n, int(v)) for n, v in re.findall(r'\(`(\w+)`, (\d+)\)', row)) != p['payers']:
        bad.append('payer_classes')
    table = {n: num(v) for n, v in re.findall(r'^\| `(\w+)` \| (\d+) \|', t, re.M)}
    lines_ = {n: num(v) for n, v in re.findall(r'^(\w+) = (\d+)$', part(d['world'], '### 16.3 Manifest', '### 16.4'), re.M)}
    if table != lines_ or table['changes_per_account'] != DEFAULT_Q:
        bad.append(('defaults', table, lines_))
    return bad


def played(name, until=None):
    """The section of an example, and model A after its records, or after the TICK of a time."""
    sec = next(s for s in ex.sections() if s.split(':')[0] == name)
    par, evs, _ = ex.records(sec)
    m = A.Model(**par)
    for r, *_ in evs:
        m.push(r)
        if until and r[22] == 0xFC and u(r, 8, 8) == ex.when(until):
            break
    return sec, m


def leaves(d):
    bad, line = [], lambda doc, i: re.search(r'\*\*NC-GYM-CARD-%s\*\* — (.*)$' % i, d[doc], re.M)[1]
    want = lambda i, ok, what: None if ok else bad.append((i, what))
    states = lambda t: [int(x) for x in re.findall(r'`state` (\d)', t)]
    span_ = lambda t: set().union(*(range(int(a), int(b)) for a, b in re.findall(r'`(\d+)\.\.(\d+)`', t)))
    # what the fixture `hostile-changes` has to show, and what the generated set has to show
    want('PROOF-1384', states(line('proof_specs', 'PROOF-1384')) == [A.OVERTAKEN], 'state')
    want('PROOF-1421', states(line('proof_specs', 'PROOF-1421')) == [A.REFUSED], 'state')
    want('PROOF-1422', 'with bit 1 of `legs` set' in line('proof_specs', 'PROOF-1422'), 'bit')
    want('WORLD-586', states(line('world_specs', 'WORLD-586')) == [A.OVERTAKEN], 'state')
    want('WORLD-582', '`kind` %d, a' % A.CREDIT in line('world_specs', 'WORLD-582'), 'kind')
    want('WORLD-585', '`request_limit` of 65,535' in line('world_specs', 'WORLD-585'), 'no limit')
    # bytes that the operators leave to the settlement; the reserved ones
    late = set(range(max(taken('legs', 'kind', 'value', 'change_s')) + 1, 64))
    for i in ('OPS-092', 'OPS-095'):
        want(i, span_(line('engine_specs', 'ENGINE-' + i)) == late, 'bytes')
    want('RUN-240', span_(line('engine_specs', 'ENGINE-RUN-240')) == set(range(64)) - taken(), 'reserved bytes')
    want('RUN-236', num(re.search(r'above (\d+)', line('engine_specs', 'ENGINE-RUN-236'))[1]) == A_MAX, 'the greatest Q')
    want('RUN-239', 'for code 21 at rules version 24' in line('engine_specs', 'ENGINE-RUN-239'), 'code')
    want('PROOF-1420', num(re.search(r'above (\d+)', line('proof_specs', 'PROOF-1420'))[1]) == A_MAX, 'the greatest Q')
    # the generator
    recs, par, _ = world.generate(world.changes)
    m, at = A.Model(**par), {}
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 21:
            at.setdefault((u(r, 16, 4) - m.G0) // m.Q, []).append((u(r, 16, 4) - m.G0) % m.Q)
    low = num(re.search(r'from (\d+) in the order', line('world_specs', 'WORLD-616'))[1])
    want('WORLD-616', all(v == list(range(low, low + len(v))) for v in at.values()), ('numbered from', low))
    p, t = world.changes, line('world_specs', 'WORLD-549')
    want('WORLD-549', {n: num(v) for n, v in re.findall(r'`(\w+) = (\d+)`', t)} == dict(
        accounts=p['accounts'], settlement_period_s=p['P'], request_limit_min=p['limit_range'][0], request_limit_max=p['limit_range'][1],
        payment_over_max=p['over_max'], changes_per_account=p['places'], credit_change_permille=p['credit'], request_change_permille=p['requests'],
        changes_max=p['changes_max'], cut_permille=p['cut'])
        and tuple((n, int(v)) for n, v in re.findall(r'\(`(\w+)`, (\d+)\)', t)) == p['payers'], 'the set')
    # the examples as cases of the proof
    n = sum(not s.startswith('X1') for s in ex.sections())
    want('PROOF-1391', num(re.search(r'other than (\d+) changes', line('proof_specs', 'PROOF-1391'))[1]) == n, ('streams', n))
    want('proof design', num(re.search(r'\*\*(\d+) changes streams\*\*', d['proof'])[1]) == n, ('streams', n))
    m = played('N7')[1]
    slots = {h: {f: num(v) for f, v in re.findall(r'`(\w+)` ([\d,]+\d|\d)', part_)} for h, part_ in
             ((int(h), x) for h, x in re.findall(r'slot (\d+) (.*?)(?=, slot|, and slot|\.$)', line('proof_specs', 'PROOF-1414').replace('holds there ', '')))}
    want('PROOF-1414', set(slots) == {1, 15, 16} and all(getattr(m.auth(0) if h == 1 else m.change(0, h - 15), f) == v for h, x in slots.items() for f, v in x.items()),
         ('slots of N7', slots))
    # the line that CHANGE-043 stands for: the one of the older version that refuses a counted request in the same words
    ends = lambda t: t.split('the card year shall ')[-1]
    same = [i for i, t in re.findall(r'\*\*NC-GYM-CARD-RULES-(LIMIT-\d+)\*\* — (.*)$', d['mid'], re.M)
            if 'shall' in t and 'AUTH_DECIDE' in t and ends(t) == ends(lines(d)['043'])]
    want('mid-year', re.findall(r'with `CHANGE-043` in the place of `(LIMIT-\d+)`', d['mid']) == same, ('in the place of', same))
    return bad


def payout(d):
    """The table of section 12.1 on model A, the extension worked there, and the cases of L24 and L27 that the texts repeat."""
    t, bad = part(d['design'], '### 12.1 ', '## 13. '), []
    N = r'([\d,]*\d)'

    def asked(name, *fit):
        """(limit, credit, paid) of the last line `Asked after` of an example that has this limit and payout, and the model at that time."""
        sec = played(name)[0]
        for at, *x in reversed(re.findall(r'^Asked after the TICK of (.*?): `payout_limit` %s, `credit` %s, `room` −?%s, `paid` %s\.$' % (N, N, N, N), sec, re.M)):
            limit, credit, _, pays = map(num, x)
            if not fit or (limit, pays) == fit:
                return limit, credit, pays, played(name, at)[1]
        raise ValueError(f'{name}: no payout like {fit}')
    old = num(re.search(r'\| Limit %s, then cut' % N, t)[1])
    rows = re.findall(r'^\| to %s \| (.*?) \| (.*?) \| %s \| %s \| (L\d+) \|$' % (N, N, N), t, re.M)
    if len(rows) != 4: bad.append(('rows', len(rows)))
    for new, then, now, top, paid, name in rows:
        limit, credit, pays, m = asked(name, num(top), num(paid))
        c = m.change(0, 0)
        said = dict((k, num(v)) for k, v in re.findall(r'(held|credit) %s' % N, then))
        if (c.old_value, c.value, limit, pays, said['held']) != (old, num(new), num(top), num(paid), c.held_before): bad.append((name, limit, pays, c.held_before))
        holds = {m.approval(0, n).hold for n in range(m.N)}
        if 'credit' in said and now == 'the same' and said['credit'] != credit: bad.append((name, 'credit', credit))
        for k, v in re.findall(r'(credit|a new hold of) %s' % N, now):
            if num(v) not in ({credit} if k == 'credit' else holds): bad.append((name, k, v))
    # the extension: its hold stands in the slot of request 0
    x = re.search(r'Limit %s; requests 0 and 1 hold %s and %s; cut to %s; request 1 is reversed, %s are paid in, and request 0 is extended by %s\. '
                  r'The payout limit is `%s \+ %s = %s` and the credit of %s is paid in full\. With the extension taken as new it would be '
                  r'`%s \+ %s = %s`, and %s would be paid' % ((N,) * 14), t)
    limit, a, b, cut, credit, more, *told = map(num, x.groups())
    m = A.Model(**{**BASE, 'A': 1})
    m.push(A.OPENACC(1, limit, 28, m.OPEN_NS))
    c, got = m.change(0, 0), []
    m.auth(0).credit_limit, c.kind, c.state, c.old_value, c.held_before, c.next_request = cut, A.CREDIT, A.APPLIED, limit, a + b, 2
    m.ledger(0).posted_balance, m.ledger(0).confirmed_holds = -credit, a + more
    for holds in ((a + more, 0, 0), (a, 0, more)):
        for n, h in enumerate(holds):
            m.approval(0, n).hold = h
        top, _, _, pays = m.asked(0)
        got += [cut, top - cut, top, pays]
    if got != told: bad.append(('extension', told, got))
    # L24 by the two sums, and L27 with each change by itself
    m = asked('L24')[3]
    c, debt, held = m.change(0, 0), m.ledger(0).posted_balance, m.ledger(0).confirmed_holds
    sums = min(held, c.held_before, c.old_value - c.value)
    pays = max(0, min(-debt, c.value + sums - debt - held))
    if [num(v) for v in re.search(r'In L24 the sums allow %s again, and %s would be owed under a limit of %s\.' % (N, N, N), t).groups()] != [sums, debt + pays + held, c.value]:
        bad.append(('L24', sums, debt + pays + held))
    e = part(d['decision'], '### 5. ', '### 6. ')
    if [num(v) for v in re.search(r'the fourth case pays %s, and %s are owed under a limit of %s,' % (N, N, N), e).groups()] != [pays, debt + pays + held, c.value]:
        bad.append(('decision, L24', pays))
    x = [num(v) for v in re.search(r'\| Limit %s, held %s, cut to %s; credit %s, a purchase of %s; cut to %s; the cardholder asks \| left −%s: pays 0 \| pays %s, as' % ((N,) * 8), e).groups()]
    *_, best, m = asked('L27', 100_000, 50_000)
    one, two, led = m.change(0, 0), m.change(0, 1), m.ledger(0)
    now, credit = m.auth(0).credit_limit, -led.posted_balance
    if x != [one.old_value, one.held_before, one.value, credit, two.held_before - one.held_before, two.value, led.confirmed_holds - now - credit, best]:
        bad.append(('decision, L27', x))
    alone = max(min(c.old_value, now + min(c.held_before, sum(m.approval(0, n).hold for n in range(c.next_request)))) for c in (one, two))
    y = [num(v) for v in re.search(r'pays %s in L27, where %s were free' % (N, N), d['design']).groups()]
    if y != [min(credit, alone + credit - led.confirmed_holds), best]: bad.append(('L27', y))
    return bad


def design(d):
    t, bad = d['design'], []
    rule = lambda n: re.search(r'^\| HR-G%d \| [^|]+ \| (.*) \|$' % n, t, re.M)[1]
    if num(re.match(r'(\d+)\.', rule(3))[1]) != A.GAP: bad.append('HR-G3')
    if rule(7) != '0 to `MAX_AMOUNT`': bad.append('HR-G7')
    if num(re.search(r'value ([\d,]+),', rule(8))[1]) != NO_LIMIT: bad.append('HR-G8')
    if [num(x) for x in re.search(r'(\d+) to (\d+), by default (\d+)', rule(10)).groups()] != [0, A_MAX, DEFAULT_Q]: bad.append('HR-G10')
    top = num(re.search(r'highest credit limit is ([\d,]+) cents', t)[1])
    if fate(1, top) != 'accepted' or fate(1, top + 1) == 'accepted': bad.append('highest credit limit')
    if re.search(r'borrow ([\d,.]+) dollars', t)[1] != f'{top // 100:,}.{top % 100:02}': bad.append('dollars')
    order = re.search(r'The changes come (\w+) everything it does for its closed days and (\w+) it writes `open_to_buy`', t)
    if not order or order.groups() != ORDER: bad.append('place of the changes in a step')
    lo, hi, n = re.search(r'`(\d+) \.\.= (\d+)`, by default (\d+)', part(t, '## 3. ', '## 4. ')).groups()
    if [num(lo), num(hi), num(n)] != [0, A_MAX, DEFAULT_Q]: bad.append('section 3, Q')
    if num(re.search(r'when more than (\d+) places between', t)[1]) != A.GAP: bad.append('section 6, gap')
    if WORDS[re.search(r'while more than (\w+) places before it were empty', t)[1]] != A.GAP: bad.append('section 2, refused')
    if WORDS[re.search(r'at most (\w+) places are empty, counted', t)[1]] != A.GAP: bad.append('section 9, VG4')
    return bad


def order_of_a_step():
    """Where model A does the changes of a step, seen from outside: a cycle that closes in the step of a change (example R13)."""
    par, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == 'R13'))
    m, seen = A.Model(**par), []
    close, changes, count = m.cycle_close, m.changes, lambda a: m.ledger(a).cycles_closed
    m.changes = lambda a, day: seen.append((count(a), m.auth(a).open_to_buy)) or changes(a, day)
    out = set()
    for r, *_ in evs:
        was, seen[:] = [count(a) for a in range(m.A)], []
        if m.push(r) == 'tick' and seen and count(0) > was[0]:
            out.add('after' if seen[0][0] > was[0] else 'before')
    return out


ORDER = (order_of_a_step().pop(), 'before')                 # open_to_buy is written last: changes() ends with it


def sentences(d):
    """Sentences of an example about empty places and waiting, on the records of the example."""
    bad = []
    for sec in re.findall(r'^## (.*?)(?=^## |\Z)', d['examples'], re.M | re.S):
        name = sec.split(':')[0]
        if not re.match(r'[NOLR]\d+$', name) or not (says := re.findall(
                r'(?:\w+ places? before change \d+ (?:is|are) empty, and \w+ may be'
                r'|Change \d+ has the places [\d, and]+ empty before it|Change \d+ does not wait for change \d+)', sec)):
            continue
        par, evs, _ = ex.records('\n'.join([sec.split('\n')[0]] + sec.split('\n')[1:]))
        m, at, day = A.Model(**par), {}, {}
        for r, *_ in evs:
            empty = {j for j in range(m.Q) if not m.change(0, j).legs}
            did = m.push(r)
            for j in range(m.Q):
                c = m.change(0, j)
                if c.state and j not in at:
                    top = max([k for k in at if k < j and m.change(0, k).state in (1, 2)] or [-1])
                    at[j] = {k for k in empty if top < k < j}
                    day[j] = c.state
                    day[j, 'before'] = {k for k in range(j) if not m.change(0, k).legs}
        for s in says:
            n = [int(x) for x in re.findall(r'\d+', s)]
            if 'does not wait' in s:
                ok = day.get(n[0]) in (1, 2) and n[1] in day[n[0], 'before']
            elif 'has the places' in s:
                ok = n[0] in at and set(n[1:]) == at[n[0]]
            else:
                a, b = re.match(r'(\w+) place.*and (\w+) may be', s).groups()
                ok = n[0] in at and WORDS[a.lower()] == len(at[n[0]]) and WORDS[b] == A.GAP
            if not ok:
                bad.append((name, s, at))
    return bad


# -- the table of mutants --------------------------------------------------------------------------------------------
SAME = {'A repeat renews `change_s`': 'a repeat renews the stored second',
        'The new limit is in `open_to_buy` one step later': 'the new limit is in the open-to-buy one step later',
        'A `kind` of 3 is a request limit': 'a kind that does not exist is a request limit',
        '`card.limit` declines only when the count equals the limit': 'a limit is used up when the count is equal to it',
        'A `LIMIT_SET` replaces a numbered limit': 'a LIMIT_SET replaces a numbered limit',
        '`day` is that of the TICK': 'the stored day is that of the TICK', '`day` is that of the message': 'the stored day is that of the message',
        '`held_before` is what was held before the step': 'the holds stored are those before the step',
        '`held_before` is stored for a cut only': 'the holds are stored for a cut only',
        '`next_request` is stored for a cut only': 'the next request is stored for a cut only',
        '`next_request` is stored for a request limit too': 'the next request is stored for a request limit too'}
BROKEN = {}


def breaks(what, name):
    if (what, name) not in BROKEN:
        mod = check.plant(next(w[1:] for w in check.W if w[0] == what))
        sec = next((s for s in ex.sections() if s.split(':')[0] == name), None)
        BROKEN[what, name] = bool(sec and ex.example(sec, lambda p: check.new_b(p, mod))[1])
    return BROKEN[what, name]


def mutants(d):
    bad, played = [], 0
    for rule, name in re.findall(r'^\| (.+?) \| ([NOLR]\d+)\b[^|]*\|$', part(d['proof'], '### 18.7 Mutants', '### 18.8'), re.M):
        what = SAME.get(rule) or next((w[0] for w in check.W if w[0].lower() == rule.lower()), None)
        played += what is not None
        if what is None or not breaks(what, name):
            bad.append((rule, name, 'no such program' if what is None else 'the example does not break it'))
    return bad if played else ['no row was read']


# -- sources and references ------------------------------------------------------------------------------------------
READ = {'1026.9(c)(2)(v)': {'45'}, '1026.9(c)(2)(vi)': {'45'}, '1026.52(a)(1)': {'25%'}, '1026.55(b)(2)': {'60'}, '1002.2(c)': {'30'},
        '1026.11(a)(2)': {'seven'}}                         # figures of the clauses as the eCFR issue of 2026-12-22 has them


def clauses(text):
    """Clauses of the two regulations in a text, each paragraph written out: 1026.9(c)(2)(v) and (vi)."""
    out = set()
    for m in re.finditer(r'\b(10(?:26|02)\.\d+)((?:\(\w+\))+)((?:(?:, | and )(?:\(\w+\))+)*)', text):
        out.add(m[1] + m[2])
        deep = re.findall(r'\(\w+\)', m[2])
        for more in re.findall(r'(?:\(\w+\))+', m[3]):
            k = re.findall(r'\(\w+\)', more)
            keep = deep[:-len(k)] if len(k) < len(deep) else []
            if k[0] in ('(g)', '(f)') and len(k) > 1:
                keep = []
            out.add(m[1] + ''.join(keep + k))
    return out


def sources(d):
    table, bad = part(d['design'], '### 13.1 What the sources say', '### 13.2'), []
    rows = re.findall(r'^\| (.+?) \| (.+) \|$', table, re.M)[1:]
    known = set().union(*(clauses(re.sub(r'(^|; )([^;]*comment)', r'\1', a)) for a, _ in rows))
    for clause, figures in READ.items():
        row = [b for a, b in rows if clause in clauses(a)]
        said = set(re.findall(r'\d+%|\b\d\d\b(?= days)|\bseven\b', ' '.join(row)))
        if not row or said != figures:
            bad.append((clause, sorted(said), 'read in the source:', sorted(figures)))
    for n in ('design', 'decision'):
        text = d[n].replace(table, '').split('\n## Appendix')[0]      # the appendix, of a rule that is not added, has clauses of its own
        for c in clauses(text):
            if not any(k == c or k.startswith(c + '(') or c.startswith(k + '(') for k in known):
                bad.append((n, c, 'is not in section 13.1'))
    return bad


def references(d, folder):
    bad = []
    for n, a in (('design', '## 1. '), ('decision', '# '), ('engine', '## 12. '), ('world', '## 16. '), ('proof', '## 18. ')):
        heads = set(re.findall(r'^#+ (\d+(?:\.\d+)*)\.? ', d[n], re.M))
        own = d[n] if n in ('design', 'decision') else part(d[n], '\n' + a, '\n## R' if n == 'proof' else '\n## 9999')
        for m in re.finditer(r'§(\d+(?:\.\d+)*)', own):
            line = own[own.rfind('\n', 0, m.start()) + 1:m.start()]
            other = re.search(r'(`[^`§]*\.md`|there|leaf|version \d+)[^.;|()]*$', line)
            if not other and m[1] not in heads and n != 'decision':
                bad.append((n, '§' + m[1]))
    ids = set()
    for at, _, names in os.walk(folder):
        for f in names:
            if f.endswith('-specs.md'):
                ids |= set(re.findall(r'\*\*(NC-GYM-CARD-[\w-]+-\d+)\*\*', open(os.path.join(at, f), encoding='utf-8').read()))
    for n in ('design', 'examples', 'decision', 'specs'):
        for i in set(re.findall(r'NC-GYM-CARD-[A-Z-]+-\d+', d[n])):
            if i not in ids: bad.append((n, i))
        for i in set(re.findall(r'`((?:WIRE|AUTH|SETTLE|STMT|INV|LIFE|LIMIT|SWITCH|CHANGE)-\d+)`', d[n])):
            if 'NC-GYM-CARD-RULES-' + i not in ids: bad.append((n, i))
    code = ''
    for at, _, names in os.walk(os.path.join(ROOT, 'gym', 'card-year')):
        if 'target' not in at.split(os.sep):
            code += ''.join(open(os.path.join(at, f), encoding='utf-8').read() for f in names if f.endswith('.rs'))
    for mark, i in re.findall(r'^- \[(.)\] \*\*(NC-GYM-CARD-RULES-CHANGE-\d+)\*\*', d['specs'], re.M):
        if (mark == 'x') != (i in code):
            bad.append((i, 'is marked', mark, 'and the code cites it' if i in code else 'and no code cites it'))
    return bad


GROUPS = dict(layout=layout, lines=stated, engine=engine, world=the_set, leaves=leaves, design=design, payout=payout, examples=sentences, mutants=mutants, sources=sources)


def all_groups(d, folder):
    out = {}
    for name, f in {**GROUPS, 'references': lambda d: references(d, folder)}.items():
        try:
            out[name] = f(d)
        except FORM as e:
            out[name] = [f'a sentence that was to be read has another form: {type(e).__name__} {e}']
    return out


def raised(d):
    """Every number of the CHANGE lines, one at a time, one higher."""
    n, missed = 0, []
    for m in re.finditer(r'^(- \[.\] \*\*NC-GYM-CARD-RULES-CHANGE-(\d+)\*\* — )(.*)$', d['specs'], re.M):
        for k in re.finditer(r'(?<![\w.-])(?<!`[A-Z]-)\d[\d,]*(?![\w])', m[3]):
            raw = k[0].rstrip(',')
            new = f'{num(raw) + 1:,}' if ',' in raw else str(num(raw) + 1)
            i = m.start(3) + k.start()
            text = {**d, 'specs': d['specs'][:i] + new + d['specs'][i + len(raw):]}
            n += 1
            found = False
            for f in (layout, stated):
                try:
                    found |= bool(f(text))
                except FORM:
                    found = True
            if not found:
                missed.append((m[2], m[3][max(0, k.start() - 40):k.end() + 25]))
    print(n, 'numbers of the CHANGE lines raised by one;', len(missed), 'not noticed')
    print(*missed, sep='\n')
    return True


if __name__ == '__main__':
    folder = next((a for a in sys.argv[1:] if a != 'raise'), os.path.join(ROOT, 'docs', 'intent', 'gym', 'card-year'))
    docs = load(folder)
    found = all_groups(docs, folder)
    for name, bad in found.items():
        print(f'{name}: {bad[:8] if bad else "right"}')
    if 'raise' in sys.argv:
        raised(docs)
    sys.exit(any(found.values()))
