"""Reads second-rate-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The records follow from the line "Run:", the expectations from the two tables of statements and from the lines "After the TICK at",
and, for the examples that are not one run, from their own tables.

The models of this folder have versions 1 to 8 and 16, without the slots of the versions between, and the page counts the slots of all of
them: `here` gives the slot of this folder for one of the page."""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import interest_examples as eight
import rate_a as A
import rate_b as B
import rate_invariants as inv
from rate_a import DAY_NS, NS, RV, crc, interest, seal, u

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/second-rate-examples.md')
BASE = dict(R=RV, OFFERS=1, A=2, START_DAY=21_184, DAYS=60, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0, HOLD_DAYS=7)
AT, NUM, num = eight.AT, eight.NUM, eight.num
table = eight.seven.table
STANDARD = 'purchases', 'payments', 'late_fee', 'interest_sum', 'interest', 'new_balance', 'minimum_due', 'flags'
OFFERED = 'offer_balance', 'offer_purchases', 'offer_paid', 'offer_interest_sum', 'interest', 'accrued_sum', 'accrued', 'flags'
TERMS = r'(promotional at ([\d,]*\d)|deferred)'
WITHOUT = lambda g: g.A * (2 * g.C + 76)                   # the PAYMENT and the HISTORY slots of a run with the least PLACES, 2 * C + 51
RUNS = {}                                                   # played runs, for raised()


def here(g, h):
    """The slot that these models have for slot `h` of the page: 0 for a PAYMENT or a HISTORY slot, which they do not have."""
    return h if h < g.P0 + g.A * g.N else max(0, h - WITHOUT(g)) if h >= g.P0 + g.A * g.N + WITHOUT(g) else 0


def day_of(s, par=None):
    """The day of `1 Jan`: the first one that is not before the day on which the accounts are opened."""
    d, mo = s.split()[:2]
    first, there = A.date((par or BASE)['START_DAY'] - 1), (1 + eight.MONTHS.index(mo), int(d))
    return (A.datetime.date(first.year + (there < (first.month, first.day)), *there) - eight.EPOCH).days


def when(s, par=None):
    h, mi, sec = (s.split()[2] + ':00').split(':')[:3]
    return day_of(s, par) * DAY_NS + (int(h) * 3_600 + int(mi) * 60 + int(sec)) * NS


def sections():
    return re.split(r'^## ', open(EXAMPLES, encoding='utf-8').read(), flags=re.M)[1:]


def named(k):
    return next(s for s in sections() if s.startswith(f'T{k}:'))


def is_run(sec):
    return '\nRun: ' in sec


def records(sec):
    """The line "Run:" -> (parameters, records, days of the CHECKPOINTs after which the process ends)."""
    line = re.search(r'^Run: (.*)$', sec, re.M)[1]
    head, rest = line.split(' Purchases: ')
    buys, rest = rest.split(' Payments: ')
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(DAYS|N|START_DAY) = ([\d,]+)`', head)}}
    fees = re.search(r'late fees ([\d,]+) and ([\d,]*\d)', head)
    if fees:
        par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'] = map(num, fees.groups())
    g = A.Model(**par)
    ticks = list(range(g.START_NS, g.END_NS + 1, DAY_NS))
    gap = re.search(f'No TICK after {AT} and before {AT}(, and one then)?', rest)
    if gap:
        lo, hi = when(gap[1], par), when(gap[2], par)
        ticks = sorted([t for t in ticks if not lo < t < hi] + [hi] * bool(gap[3]))
    ev, n, opened = [], -1, g.START_NS - 3_600 * NS
    put = lambda t, *made: ev.extend((t, 2, r) for r in made)
    put(opened, A.OPENRATE(1, 1_000_000, 1, 3_650, opened))
    offer = re.search(f'Offer: {TERMS}, least {NUM}, window (\\d+), further (\\d+), at {AT}', head)
    assert offer or 'No offer.' in head, line
    if offer:
        t = when(offer[6], par)
        put(t, A.OFFER(1, g.O0, num(offer[3]), 1 if offer[2] else 2, num(offer[2] or '0'), int(offer[4]), int(offer[5]), t))
    for text in buys.strip().rstrip('.').split('; '):
        n += 1
        h, bare = g.P0 + n, 'without an approval' in text
        x, t = num(re.match(NUM, text)[1]), None if bare else when(re.match(f'{NUM} at {AT}', text)[2], par)
        if not bare:
            put(t, A.DECIDE(1, h, x, t), A.RECORD(1, h, x, t))
            back = re.search(f'reversed {NUM} at {AT}', text)
            if back:
                put(when(back[2], par), A.REVERSE(1, h, num(back[1]), when(back[2], par)))
        said = re.search(r'cleared (.*)$', text)
        cuts = re.findall(f'(?:{NUM} at )?{AT}', said[1]) if said else [('', re.match(f'{NUM} at {AT}', text)[2])]
        for k, (y, s) in enumerate(cuts):
            s = when(s, par)
            put(s, A.PART(1, h, num(y) if y else x, s, k, int(k + 1 < len(cuts))))
    pays = re.findall(f'{NUM} at {AT}(?: as number (\\d+))?', rest.split('No TICK')[0].split('The process')[0])
    assert pays or rest.startswith('none'), line
    for i, (x, t, k) in enumerate(pays):
        put(when(t, par), A.PAY(1, g.A, int(k) if k else i, num(x), when(t, par)))
    for t in ticks:
        ev += [(t, 0, A.TICK(t)), (t, 1, A.CHECKPOINT(1 + t // DAY_NS - par['START_DAY'], t))] if t % DAY_NS == 0 else [(t, 0, A.TICK(t))]
    ev.sort(key=lambda e: e[:2])
    ends = re.search(f'process ends after the CHECKPOINTs of {AT} and {AT}', rest)
    return par, [e[2] for e in ev], [when(s, par) for s in ends.groups()] if ends else []


class Run:
    """A played stream: the table after every TICK named in `times`, the last table, the outputs, the statements as text."""
    def __init__(self, make, par, recs, ends, times=()):
        self.par, self.at, self.g, m = par, {}, A.Model(**par), make(par)
        for r in recs:
            m.push(r)
            t = u(r, 8, 8)
            if r[22] == 0xFC and t in times:
                self.at[t] = table(m)
            if r[22] == 0xFF and t in ends:                 # a new process, from the bytes of the table alone
                old, m = m, make(par)
                m.load(table(old), u(r, 0, 8))
                m.egress, m.dlq = old.egress, old.dlq
        self.end, self.dlq = table(m), m.dlq
        self.texts = [m.texts(a) if hasattr(m, 'texts') else [A.shown(m, a, c) for c in range(min(m.C, m.ledger(a).cycles_closed))]
                      for a in range(par['A'])]

    def get(self, h, f, t=None):
        o, n, s = A.F[self.g.kind(h)][f]
        return int.from_bytes((self.end if t is None else self.at[t])[64 * h + o:64 * h + o + n], 'little', signed=bool(s))


def run_of(sec, make):
    key = make, re.search(r'^Run: (.*)$', sec, re.M)[1], *re.findall(f'After the TICK at {AT}', sec)
    if key not in RUNS:
        par, recs, ends = records(sec)
        RUNS[key] = Run(make, par, recs, ends, {when(s, par) for s in key[2:]})
    return RUNS[key]


def slot(m, name):
    """`ledger`, `auth`, `offer`, `S2`, `O2` or `approval 3` of account 0."""
    if name[0] in 'SO':
        return (m.statement if name[0] == 'S' else m.offer_statement)(0, int(name[1:]))
    return m.approval(0, int(name[9:])) if name.startswith('approval') else getattr(m, name)(0)


def rows(sec, letter):
    return [(int(c), day, cut, [x.strip() for x in cells.split('|')]) for c, day, cut, cells in
            re.findall(rf'^\| {letter}(\d) \((\d+ \w+)(?:, cut (\d+ \w+))?\) \|(.*)\|$', sec, re.M)]


def cells(sec):
    """The rows of the only table of a section, without its head."""
    return [[c.strip() for c in l.strip('|').split(' | ')] for l in sec.split('\n') if l.startswith('| ')][1:]


def example(sec, make):
    err, count, k = [], 0, int(re.match(r'T(\d+)', sec)[1])

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    if is_run(sec):
        r = run_of(sec, make)
        par, g = r.par, r.g
        cmp('C', g.C, int(re.search(r'`C = (\d+)`', sec)[1]))
        cmp('dead letters', len(r.dlq), 0)
        std, own = rows(sec, 'S'), rows(sec, 'O')
        S0, O0 = (r.end[64 * (b + g.C * 0):][:64] for b in (g.S0, g.Z0))
        cmp('S0', any(S0[:24]) or any(S0[41:]), False)
        cmp('O0', O0, bytes(40) + bytes([r.get(g.O0, 'received')]) + bytes(23))
        cmp('statements', len(r.texts[0]), len(std) + 1)
        cmp('offer statements', sum(r.get(g.Z0 + c, 'status') for c in range(g.C)), len(own) + bool(own))
        before = 0
        for i, (c, closes, cut, vals) in enumerate(std, 1):
            h, close = g.S0 + i, day_of(closes, par)
            cmp('row', c, i)
            if i >= len(r.texts[0]):
                break
            for f, w in zip(STANDARD, vals):
                cmp((f'S{i}', f), interest(r.get(h, 'interest_sum'), 3_650) if f == 'interest' else r.get(h, f), num(w))
            cut = day_of(cut, par) if cut else close + 1
            cmp((i, 'days'), [r.get(h, f) for f in ('closing_day', 'cut_day', 'due_day', 'status', 'cycle_index')], [close, cut, A.closing(cut + 21, 24), 1, i])
            cmp((i, 'previous'), r.get(h, 'previous_balance'), before)
            before = num(vals[STANDARD.index('new_balance')])
        for i, (c, closes, _, vals) in enumerate(own, 1):
            h, text = g.Z0 + i, r.texts[0][i]
            cmp('row', (c, day_of(closes, par)), (i, r.get(g.S0 + i, 'closing_day')))
            if len(text) < 7:                               # no offer on it, as a wrong program may have it
                cmp((f'O{i}', 'status'), 0, 1)
                continue
            deferred = text[6] == 'deferred'
            for f, w in zip(OFFERED, vals):
                got = r.get(h, f) if f in A.F['OFFER_STATEMENT'] else text[12] if (f == 'accrued') == deferred else 0
                cmp((f'O{i}', f), got, num(w))
        for t, what, text in re.findall(f'^After the TICK at {AT}, (OFFER|LEDGER|approval \\d+): (.*)$', sec, re.M):
            h = {'OFFER': g.O0, 'LEDGER': 1 + g.A}.get(what) or g.P0 + int(what[9:])
            for f, w in re.findall(f'`(\\w+)` {NUM}', text):
                cmp((t, what, f), r.get(h, f, when(t, par)), num(w))
        if 'No offer.' in sec:
            old = make({**{a: b for a, b in par.items() if a != 'OFFERS'}, 'R': 8})
            for x in records(sec)[1]:
                old.push(x)
            cmp('version 8', r.end, table(old).ljust(len(r.end), b'\0'))
        return count, err
    if k == 30:
        for which, *vals in cells(sec):
            P, S, O, m, to_s, to_o = map(num, vals)
            cmp((which, P, S, O, m), A.split(P, S, O, m, which == 'last two'), (to_o, to_s))
            cmp((which, P, S, O, m, 'VA1'), [q for q in range(max(0, to_o - 3), to_o + 4) if inv.ordered(q, P, S, O, m, which == 'last two')], [to_o])
        cmp('rows', len(cells(sec)), 14)
    elif k == 31:
        for opened, day, offers, *want in cells(sec):
            m = make(BASE)
            t = when(opened, BASE)
            ev = [(t, A.OPENRATE(1, 1_000_000, int(day), 3_650, t))]
            for what, rate, at in re.findall(f'{TERMS}, {AT}', offers):
                t = when(at, BASE)
                ev.append((t, A.OFFER(1, A.Model(**BASE).O0, 10_000, 1 if rate else 2, num(rate or '0'), 1, 6, t)))
            ev += [(t, A.TICK(t)) for t in range(m_start(), m_start() + 61 * DAY_NS, DAY_NS)]
            for t, r in sorted(ev, key=lambda e: (e[0], e[1][22] != 0xFC)):
                m.push(r)
            b = table(m)[64 * A.Model(**BASE).O0:][:64]
            long = {**BASE, 'DAYS': 300}
            cmp((opened, day, offers), [b[10], b[1]] + [int.from_bytes(b[i:i + 2], 'little') for i in (12, 14, 16)],
                [num(want[0]), num(want[1])] + [day_of(w, long) if w != '0' else 0 for w in want[2:]])
        cmp('rows', len(cells(sec)), 12)
    elif k == 32:
        place = dict(primary_value=(24, 8), secondary_value=(32, 8), account_slot=(64, 4), offer_kind=(68, 1), window_cycles=(69, 1), rate=(70, 2),
                     further_cycles=(72, 1), domain_id=(16, 4))
        for change, result in cells(sec):
            d, rec = {**BASE, 'DAYS': 32}, bytearray(A.OFFER(1, 17, 10_000, 1, 730, 1, 6, m_start()))
            g = A.Model(**d)
            for f, w in re.findall(r'`(\w+)` ([\d,]*\d)', change):
                at, n = place.get(f) or (num(w), 1)
                rec[at:at + n] = (1 if f == 'byte' else here(g, num(w)) if f == 'domain_id' else num(w)).to_bytes(n, 'little')
            for f, w in (('START_NS', g.START_NS), ('END_NS', g.END_NS)):
                if f in change:
                    rec[8:16] = w.to_bytes(8, 'little')
            rec = bytearray(seal(rec))
            if 'no CRC' in change:
                rec[44] &= ~1
            if 'OFFERS = 0' in change:
                d['OFFERS'] = 0
            if 'R = 8' in change:
                d['R'] = 8
                del d['OFFERS']
            m = make(d)
            m.push(rec)
            got = [(x[46] + 256 * x[47], x[45]) for x in m.dlq] or 'accepted'
            want = re.fullmatch(r'`dlq_reason` (\d+), `dlq_op_index` (\d+)', result)
            cmp(change, got, [tuple(map(int, want.groups()))] if want else result)
            cmp((change, 'slot'), any(table(m)), result == 'accepted')
        cmp('rows', len(cells(sec)), 33)
        cmp('ids', re.search(r'OFFER slots are (\d+) and (\d+), OFFER_STATEMENT slots (\d+) to (\d+) and `slot_count` (\d+)', sec).groups(),
            tuple(str(h + WITHOUT(g)) for h in (g.O0, g.O0 + 1, g.Z0, g.Z0 + 3, g.Z0 + 4)))
    elif k == 33:
        for name, *want in cells(sec):
            c, e = map(int, re.match(r'S(\d) of T(\d+)', name).groups())
            got = list(run_of(named(e), make).texts[0][c])
            got += ['—'] * (15 - len(got)) if len(got) == 5 else []
            got = [got[0], *got[1:4], *('—' if x is None else x for x in got[4:])]
            got[13] = {True: 'yes', False: 'no'}.get(got[13], got[13]) if isinstance(got[13], bool) else got[13]
            cmp(name, [str(x) for x in got], [w.replace(',', '') for w in want])
        cmp('rows', len(cells(sec)), 11)
    else:
        assert k == 34, sec[:40]
        t = num(re.search(r'UTC \(`([\d,]+)`\)', sec)[1])
        g = A.Model(**{**BASE, 'DAYS': 32})
        rec = A.OFFER(1, g.O0 + WITHOUT(g), 10_000, 1, 730, 1, 6, t, seq=1)
        hexes = re.findall(r'^([0-9a-f]{32})', sec, re.M)
        cmp('bytes', rec.hex(), ''.join(hexes[:5] + hexes[5:] * 3))
        cmp('stamp', t, m_start() + 9 * 3_600 * NS)
        cmp('crc', crc(rec), int(re.search(r'record_crc32 = (0x\w+)', sec)[1], 16))
        m = make({**BASE, 'DAYS': 32})
        m.push(A.OFFER(1, g.O0, 10_000, 1, 730, 1, 6, t, seq=1))
        b = table(m)[64 * g.O0:][:64]
        cmp('slot', (len(m.dlq), b[:4], b[4:8], b[8:10], any(b[10:])), (0, bytes([1]) + rec[68:69] + rec[70:72], rec[24:28], rec[69:70] + rec[72:73], False))
    return count, err


def m_start():
    return BASE['START_DAY'] * DAY_NS


def raised(make):
    """Raises each number in the results of the examples by one, one at a time, and takes out each row: the example must disagree."""
    n, silent = 0, []

    def ask(sec, what):
        nonlocal n
        n += 1
        try:
            told = example(sec, make)[1]
        except (ValueError, KeyError, OverflowError, IndexError, StopIteration, TypeError, AttributeError):
            told = True                                     # no such day, or no field holds it
        if not told:
            silent.append(what)
    for sec in sections():
        k = int(re.match(r'T(\d+)', sec)[1])
        for m in re.finditer(r'^\| (?!Statement|Cycle|Opened|Change).*\n', sec, re.M):
            ask(sec[:m.start()] + sec[m.end():], (f'T{k}', 'row taken out', m[0][:60]))
        for m in re.finditer(r'(?<![\w:.,\-x])(\d+(?:,\d{3})*)(?![\w:%\-]|,\d|\.\d)', sec):
            i, j = m.span()
            row = sec.rfind('\n', 0, i) + 1
            line, at = sec[row:sec.find('\n', i)], i - row
            head = line[:at]
            bar = head.count('|')
            if line.startswith('| '):
                yes = {30: bar > 5, 31: bar > 3, 32: bar > 1, 33: bar > 1}.get(k, True)
            else:
                yes = line.startswith('After the TICK at') and ': ' in head
            if yes:
                ask(sec[:i] + f'{num(m[1]) + 1:,}' + sec[j:], (f'T{k}', line[:80], m[1]))
    return n, silent
