"""Plays the worked examples of every version on a joined model: played(make) -> {page: [(example, values, mismatches)]}.

The readers are those of the versions' own folders.  Some were written for models that had only a part of the versions before theirs
and pass over what those could not play.  They are loaded here once more with the places of their text below read for these models;
each place has to stand there once.
  approval-life       a restart hands over `epoch`
  approval-parts      P24 and B19, in which a part and a reversal meet an approval by the network, and the rows of version 6
  refunds             the runs of version 8 and the rows of versions 6 and 8; of the flags of a statement the page states bit 0 alone
  refunds-interest    was played by a layer over one account; here it is a run with a rate
  stand-in-complete   bit 3 of `legs`; its requests read the chip, as its page says, and the examples of version 6 take what the
                      page's paragraphs on versions 10, 7 and 8 say of version 17
  approval-kinds      each request reads the chip (../approval-kinds/kinds_joined.py)
  disputes            E61 has version 10 itself beside version 11
  disputes-refunds    its runs are those of ../disputes/disputes_refunds.py, and the joined model takes the place of the one there
  entry-limits        `standin_count` is five bits of its byte
  second-rate         the lane's models have no slot of versions 9 to 15; the page's slots are theirs through joined_rate.Lane
The parameters that a page does not name are those that it says of itself: no place for a refund or a dispute from version 10 on, no limit by entry
method at version 21."""
import os
import re
import sys
import types
HERE = os.path.dirname(os.path.abspath(__file__))
UP = os.path.join(HERE, '..')
sys.path[:0] = [HERE] + [os.path.join(UP, d) for d in ('approval-life', 'mid-year-rule', 'stand-in', 'year-change', 'approval-parts', 'interest',
                                                       'refunds', 'disputes', 'approval-kinds', 'front-of-path', 'tokens', 'stand-in-complete', 'entry-limits', 'card-numbers',
                                                       'credit-balance', 'payments', 'second-rate', 'openings')]
import limit_examples as limit
import standin_examples as standin
import change_examples as year
import joined_a
import kinds_examples as kinds
import kinds_joined
import parts_a
import standin_a
import interest_examples as interest
import front_a
import front_examples as front
import tokens_examples as tokens
import entry_examples as entry
import numbers_examples as numbers
import openings_examples as openings
import disputes_refunds as beside
import pay_examples as payments
import rate_examples as rate


class Refused(Exception):
    """What each reader hears when a model refuses its run parameters."""


RATE = 3_650                                                # of every run of refunds-interest-examples.md


def read_again(name, folder, places):
    """The module `name` of a folder with (old, new) read in its text."""
    path = os.path.join(UP, folder, name + '.py')
    text = open(path, encoding='utf-8').read()
    for old, new in places:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    mod = type(sys)(name + '_joined')
    mod.__file__ = path
    exec(compile(text, path, 'exec'), mod.__dict__)
    return mod


life = read_again('check', 'approval-life', [('fresh.t[:], fresh.ckpt = t, m.ckpt', 'fresh.t[:], fresh.epoch = t, m.epoch')])
life.model_a.Refused = Refused
PARTS_READ = [
    ("answers[u(r, 68, 4)] = 1 if out.startswith('approved') else",
     "answers[u(r, 68, 4)] = 6 if out == 'approved by the network, emitted' else 1 if out.startswith('approved') else"),
    ("            if num(r) == 6:\n                continue                                    # these models have no version 6\n", '')]
PARTS_RAISED = [                                            # for raised(): an outcome by the network, and the slot of a line below a table
    ('cells >= 3 and', 'cells >= 2 and'),
    ('(dead-lettered, reason|declined, code) $', '(dead-lettered, reason|declined, code|declined by the network, code) $')]
parts = read_again('parts_examples', 'approval-parts', PARTS_READ)
refunds = read_again('refunds_examples', 'refunds', [
    ("    if par['R'] == 8:                                       # these models have no version 8; RX3 states nothing in which 7 differs\n"
     "        par['R'] = 7\n    g = A.Model(**par)", "    g = A.Model(**{**par, 'R': 7 if par['R'] == 8 else par['R']})"),
    ("    g = A.Model(**par)\n\n    def field", "    g = A.Model(**{**par, 'R': 7 if par['R'] == 8 else par['R']})\n\n    def field"),
    ("            if num(r) in (6, 8):\n                continue                                    # these models have neither version\n", ''),
    ("            except (A.Refused, REFUSED):\n                got = 'refused'\n            cmp((r, n, f, a), got, out)\n",
     "            except (A.Refused, REFUSED):\n                got = 'refused'\n"
     "            except MemoryError:                             # the parameters have passed, and their table has 256 GiB\n"
     "                got = 'accepted'\n            cmp((r, n, f, a), got, out)\n"),
    ("int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(c))",
     "int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)) & (1 if f == 'flags' else -1), num(c))")])
refunds.REFUSED = Refused
credit = read_again('credit_examples', 'credit-balance', [  # of `flags` the page shows PAST_DUE
    ("signed=bool(s))\n    for i, out, code in told:", "signed=bool(s)) & (1 if f == 'flags' and g.kind(h) == 'STATEMENT' else -1)\n    for i, out, code in told:")])
credit.REFUSED = Refused,
complete = read_again('complete_examples', 'stand-in-complete', [
    ("                if f == 'legs':\n"
     "                    v &= 7                                  # bit 3 is of version 7, whose rules these models do not have\n",
     "                if f == 'legs' and base is not None and v & 2 and not v & 8:\n"
     "                    v += 8                                  # an example of version 6 at version 17\n"
     "                    ADDED.add((name, h, v))\n")])
complete.ADDED = set()
openings.REFUSED, openings.GRACE = Refused, True


def of_seventeen():
    """The table "What version 7 adds": {(example, slot, legs)}, and S42 with the three records that are accepted there."""
    rows = [[c.strip() for c in l.strip('|').split('|')] for l in complete.text().split('**What version 7 adds.**')[1].split('**What version 8')[0].split('\n') if l.startswith('| S')]
    adds = {(s, int(h), int(v)) for names, _, cell in rows for h, v in re.findall(r'^APPROVAL (\d+): `legs` (\d+)$', cell) for s in names.split(', ')}
    assert 'The one of S42, 1 Jan 09:30, is dropped' in complete.text().split('**What version 13 adds.**')[1]
    assert [row[2].split(':')[0] for row in rows if row[0] == 'S42'] == ['dropped', 'dropped', 'APPROVAL 7']

    def sections():
        for sec in plain_sections():
            if sec.startswith('S42.'):
                for old, new in (('| amount 0 | dead letter, reason 11 |', '| amount 0 | dropped |'),      # "What version 13 adds"
                                 ('| `category_code` 8 | dead letter, reason 11 |', '| `category_code` 8 | dropped |'),
                                 ('with record byte 80 = 1 | dead letter, reason 11 |', 'with record byte 80 = 1 | dropped |'),
                                 ('APPROVAL 7: `legs` 4;', 'APPROVAL 7: `legs` 46;')):
                    assert sec.count(old) == 1, old
                    sec = sec.replace(old, new)
            yield sec
    plain_sections = complete.six.sections
    return adds, sections


def table():
    """What the examples of version 6 say at version 17, that of version 8 with it."""
    out = plain_table()
    for name, at, cell, *_ in complete.rows(complete.text().split('**What version 8 adds.**')[1].split('**What version 15')[0]):
        for _, h, f, v in complete.six.slots(cell)[0]:
            out.setdefault(name, {})[at, h, f] = v
    for sec in complete.six.sections():                     # "What version 15 adds": the window of numbers is no more
        for at, cell in re.findall(r'^\| \*\*(.*?)\*\* \| \*\*state\*\* \| (.*) \|$', sec, re.M) if sec[:3] in PLACES_AT_15 else ():
            for _, h, f, v in complete.six.slots(cell)[0]:
                if f.startswith('payment'):
                    out.setdefault(sec[:3], {})[at, h, f] = 0
    return out


def places_at_15():
    """{example: [(slot, field, value)]} of the table "What version 15 adds"."""
    rows = re.findall(r'^\| (S\d+) \| (.*) \|$', complete.text().split('**What version 15 adds.**')[1], re.M)
    return {name: [(int(h), f, int(v.replace(',', ''))) for h, fields in re.findall(r'PAYMENT (\d+): ([^;]*)', cell) for f, v in re.findall(r'`(\w+)` ([\d,]*\d)', fields)]
            for name, cell in rows}


ADDS, SECTIONS_AT_17, PLACES_AT_15 = *of_seventeen(), places_at_15()
plain_table, complete.table = complete.table, table


def with_standin(mod):
    """Gives the reader of approval-parts-examples.md the slots of the joined models and the rows that stand-in brings."""
    plain = mod.record
    mod.A = types.SimpleNamespace(**{**vars(parts_a), 'Model': joined_a.Model,
                                     'F': {**joined_a.F, 'AUTH': {**joined_a.F['AUTH'], 'standin_count': (38, 1, 0)}}})
    mod.REFUSED = Refused

    def record(cell, t):
        if cell.startswith('`ADVICE`'):
            slot, x = re.fullmatch(r'`ADVICE`: slot (\d+), ([\d,]+)', cell).groups()
            return [standin_a.ADVICE(1, int(slot), mod.num(x), t)]
        late = re.fullmatch(r'`AUTH_DECIDE`, then `AUTH_RECORD`, `answer_ms` (never|[\d,]+): slot (\d+), ([\d,]+)', cell)
        if late:
            ms, slot, x = late.groups()
            ms = standin_a.NEVER if ms == 'never' else mod.num(ms)
            return [leg(1, int(slot), mod.num(x), t, answer_ms=ms) for leg in (standin_a.DECIDE, standin_a.RECORD)]
        assert 'answer_ms' not in cell, cell
        return plain(cell, t)
    mod.record = record


with_standin(parts)


def chip(rec):
    """A request without a presentation reads the chip."""
    if rec[22] == 1 and rec[20:22] in (b'\2\0', b'\3\0') and rec[44] == 1 and rec[23] == 0xA0 and not any(rec[84:]):
        return front_a.shown(rec)
    return rec


def chipped(make):
    def made(par):
        m = make(par)
        if par['R'] >= 10:
            push = m.push
            m.push = lambda rec: push(chip(bytes(rec)))
        return m
    return made


def with_interest(sec, make):
    """An example of refunds-interest-examples.md: the table of its statements."""
    sec = sec.replace('with interest', '')
    par, evs, _ = refunds.records(sec)
    m, err, count = make({**par, 'LATE_FEE_FIRST': 0, 'LATE_FEE_REPEAT': 0}), [], 0
    for r, *_ in evs:
        if r[22] == 1 and r[20] == 1:
            r = refunds.seal(r[:66] + RATE.to_bytes(2, 'little') + r[68:])
        m.push(r)
    g = refunds.A.Model(**par)
    get = lambda h, kind, f: int.from_bytes(m.slot(h)[refunds.A.F[kind][f][0]:][:refunds.A.F[kind][f][1]], 'little', signed=bool(refunds.A.F[kind][f][2]))
    rows = next(t for t in refunds.tables(sec) if t[0][0] == 'Statement')[1:]
    assert len(rows) == g.C
    for c, row in enumerate(rows):
        h = g.S0 + c
        back = sum(get(z, 'REFUND', 'refund_amount') for z in range(g.Q0, g.Q0 + g.F) if get(z, 'REFUND', 'state') and get(z, 'REFUND', 'credited_cycle') == c)
        got = (get(h, 'STATEMENT', 'purchases'), get(h, 'STATEMENT', 'payments'), back, int.from_bytes(m.slot(h)[56:64], 'little'),
               m.texts(0)[c][2], get(h, 'STATEMENT', 'new_balance'), get(h, 'STATEMENT', 'minimum_due'), get(h, 'STATEMENT', 'flags') >> 1)
        want = tuple(refunds.num(x) for x in row[1:])
        count += 8
        if row[0] != 'S%d' % c or got != want:
            err.append((c, 'model', got, 'example', want))
    return count, err


disputes = read_again('disputes_examples', 'disputes', [
    ("        old, new = play(make, par, recs, lives), play(make, {**par, 'R': 11, 'D': 8}, recs, [(11, None)])",
     "        old, new = play(make, {**par, 'R': 10}, recs, [(10, None)]), play(make, {**par, 'R': 11, 'D': 8}, recs, [(11, None)])")])


class Beside:
    """A joined model by the names that ../disputes/disputes_refunds.py has for its own."""

    def __init__(self, make, par):
        self.m = m = make(par)
        g = joined_a.Model(**par)
        self.A, self.P0, self.P1, self.Q0, self.L0, self.START_DAY, self.START_NS, self.dlq = g.A, g.P0, g.Q0, g.D0, g.L0, g.START_DAY, g.START_NS, m.dlq

    def push(self, r):
        self.m.push(at_its_place(self.m, chip(r)) if self.m.R >= 15 else chip(r))
        return 'tick' if r[22] == 0xFC else 'applied'

    def slot(self, h): return joined_a.Slot(self.m.t, h, 'REFUND')
    def ledger(self, a): return joined_a.Slot(self.m.t, self.L0 + a, 'LEDGER')
    def dispute(self, a, k): return joined_a.Slot(self.m.t, self.Q0 + k, 'DISPUTE')


class Asked:
    """What a statement asks for, by the model's own book."""

    def __init__(self, m, a):
        book = m.m.book(a)
        self.B, self.Q = (book.B, book.Q) if hasattr(book, 'B') else (lambda i, t: book.asks[t][i][0], lambda i, t: book.asks[t][i][1])


def beside_a_refund(sec, make):
    plain = beside.CASES, beside.Model, beside.Book
    beside.CASES = [c for c in plain[0] if c[0] == name(sec)]
    beside.Model, beside.Book = lambda **par: Beside(make, par), Asked
    try:
        return beside.cases()
    finally:
        beside.CASES, beside.Model, beside.Book = plain


def refund_pages():
    path = os.path.join(UP, '../../../docs/intent/gym/card-year/rules/disputes-refunds-examples.md')
    return [s for s in open(path, encoding='utf-8').read().split('\n## ')[1:] if s.startswith('RD')]


def refunds_with_interest():
    path = os.path.join(UP, '../../../docs/intent/gym/card-year/rules/refunds-interest-examples.md')
    return open(path, encoding='utf-8').read().split('\n## ')[1:]


def name(sec):
    return re.match(r'\w+', sec)[0]


front.old.field = front.plain_field                          # which adds bit 3 of `legs` for models without version 7
plain_field = entry.old.field
kinds.REFUSED.append(Refused)
entry.old.field = lambda m, g, h, name: plain_field(m, g, h, name) & (31 if name == 'standin_count' else -1)  # STANDIN-113


# page: (version, sections, play)
def with_an_offer(sec, make):
    import joined_rate                                      # it reads this file
    return rate.example(sec, lambda par: joined_rate.Lane(make, par))


PAGES = {
    'approval-life-examples.md': (4, life.sections, life.example),
    'mid-year-rule-examples.md': (5, limit.sections, limit.example),
    'stand-in-examples.md': (6, standin.sections, standin.example),
    'year-change-examples.md': ('4 to 5, 5 to 6', year.sections, year.example),
    'approval-parts-examples.md': (7, parts.sections, parts.example),
    'interest-examples.md': (8, interest.sections, interest.example),
    'refunds-examples.md': (9, refunds.sections, refunds.example),
    'refunds-interest-examples.md': (9, refunds_with_interest, with_interest),
    'front-of-path-examples.md': (10, front.sections, front.example),
    'disputes-examples.md': (11, disputes.sections, lambda s, make: disputes.example(s, chipped(make))),
    'disputes-refunds-examples.md': (11, refund_pages, beside_a_refund),
    'approval-kinds-examples.md': (13, kinds.sections, lambda s, make: kinds.example(s, kinds_joined.with_chip(make))),
    'tokens-examples.md': (12, tokens.sections, tokens.example),
    'credit-balance-examples.md': (14, credit.sections, lambda s, make: credit.example(s, chipped(make))),
    'payments-examples.md': (15, payments.sections, lambda s, make: payments.example(s, chipped(make))),
    'second-rate-examples.md': (16, rate.sections, with_an_offer),
    'account-openings-examples.md': (18, openings.sections, lambda s, make: openings.example(s, chipped(make))),
    'stand-in-complete-examples.md': (17, complete.sections, lambda s, make: complete.example(s, chipped(make))),
    'entry-limits-examples.md': (20, entry.sections, entry.example),
    'card-numbers-examples.md': (21, numbers.sections, numbers.example)}


def play(page, make):
    _, sections, example = PAGES[page]
    out, make = [], named_by_the_page(page, placed(make) if not page.startswith(('payments', 'second-rate')) else make)
    for sec in sections():
        try:
            out.append((name(sec), *example(sec, make)))
        except Exception as e:                              # a model that stops is a model that differs
            out.append((name(sec), 0, [('stopped', type(e).__name__, *e.args)]))
    if page.startswith('mid-year'):
        out += [('the runs with another program', *limit.year(make)), ('sentences', *limit.prose(make))]
    if page.startswith('stand-in-complete'):
        complete.ADDED.clear()
        six, complete.six.sections = complete.six.sections, SECTIONS_AT_17
        try:
            n, values, err = complete.older(chipped(make))
        finally:
            complete.six.sections = six
        if complete.ADDED != ADDS:
            err = err + [('legs', complete.ADDED ^ ADDS)]
        for (sec, want), m in zip(PLACES_AT_15.items(), at_the_end(make)):
            for h, f, v in want:
                got = getattr(joined_a.Slot(m.t, h, 'PAYMENT'), f)
                values, err = values + 1, err + [(sec, h, f, got, v)] * (got != v)
        out.append(('%d examples of version 6 at version 17' % n, values, err))
    return out


def at_the_end(make):
    """The model at the end of each example of version 6 that has payments, played at version 17."""
    for name in PLACES_AT_15:
        seen = []
        complete.example(next(s for s in complete.six.sections() if s.startswith(name + '.')), lambda par: (seen.append(chipped(make)(par)), seen[-1])[1], complete.BASE)
        yield seen[-1]


def placed(make):
    """A model that takes the payments of readers and streams written before version 15: from that version on each goes to its place."""
    def made(par):
        m = make(par)
        if m.R >= 15:
            push = m.push
            m.push = lambda rec: push(at_its_place(m, bytes(rec)))
        return m
    return made


def at_its_place(m, rec):
    account, number = int.from_bytes(rec[64:68], 'little'), int.from_bytes(rec[68:70], 'little')
    if rec[22] == 1 and rec[20:22] == b'\5\0' and rec[44] == 1 and 1 <= account <= m.A and rec[16:20] == (account + m.A).to_bytes(4, 'little') \
            and joined_a.crc(rec) == int.from_bytes(rec[40:44], 'little'):
        places = (m.PLACES if hasattr(m, 'PLACES') else m.M - 1)
        rec = joined_a.seal(rec[:16] + (m.M0 + (account - 1) * (places + 1) + min(number, places)).to_bytes(4, 'little') + rec[20:])
    return rec


def named_by_the_page(page, make):
    """The model with what the page says of itself beside its list of parameters, and with one kind of refusal."""
    more = {'F': 0, 'D': 0} if page.startswith(('front', 'tokens', 'stand-in-complete', 'entry', 'card', 'approval-kinds', 'credit')) else {'F': 0} if page == 'disputes-examples.md' else {}
    if page.startswith(('payments', 'second-rate')):
        more = {'F': 0, 'D': 0, 'PAYOUT_DAYS': 5, 'PAYOUT_CYCLES': 0}
    if page.startswith('card'):
        more.update({n: 0 for n, *_ in joined_a.PARAMETERS if n.startswith('ENTRY_')})

    def made(par):
        try:
            return make({**more, **par})
        except Exception as e:
            raise Refused(*e.args) if type(e).__name__ == 'Refused' else e
    return made


def played(make, pages=PAGES):
    return {page: play(page, make) for page in pages}
