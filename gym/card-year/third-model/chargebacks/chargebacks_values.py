"""Reads the values that the requirement lines of version 23 state, and holds them against model A. Standard library only.

python3 -B chargebacks_values.py    A line is read by a pattern. The numbers and the words that decide (less, at most, the lesser of, before, or,
                              never) are taken out of the sentence and used as they stand there: as a constant, an offset, a bit or a code
                              of the model, or as an operator on every case of that rule in the examples. Then every number and every word
                              that was read is changed, one at a time, and the change has to be noticed. Last, the numbers that no pattern
                              reads are listed with their lines, and the lines and the words that none reads are counted. The design's values
                              and rule numbers are read in the same way."""
import collections
import itertools
import os
import re
import sys
sys.dont_write_bytecode = True
import chargebacks_a as A
import chargebacks_check as check
import chargebacks_examples as ex
import chargebacks_prose as prose
import disputes_prose as eleven

SPECS = {'CHARGEBACK': ('rules', 'chargebacks-specs.md'), 'ENGINE-TICK': ('engine', 'engine-specs.md'),
         'WORLD': ('world', 'world-specs.md'), 'PROOF': ('proof', 'proof-specs.md')}
LINES = {}
for area, where in SPECS.items():
    for name, text in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-(?:RULES-)?(%s-\d+)\*\* — (.*)$' % area, eleven.read(*where), re.M):
        n = int(name.split('-')[-1])
        if n >= dict(CHARGEBACK=1, WORLD=629, PROOF=1461).get(area, 59):
            LINES[name] = re.split(r' \[(?=[^\]]*\]$)', text)[0]
SOURCE = {name: text.rsplit(' [', 1)[1][:-1] for name, text in
          re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-(CHARGEBACK-\d+)\*\* — (.*\])$', eleven.read(*SPECS['CHARGEBACK']), re.M)}

# -- the words that decide, and what each becomes when it is changed --------------------------------------------------------------
OTHER = {'less': 'plus', 'the lesser of': 'the greater of', 'the greater of': 'the lesser of', 'at most': 'at least', 'at least': 'at most',
         'above': 'below', 'below': 'above', 'not above': 'above', 'not below': 'below', 'before': 'after', 'or': 'and', 'and': 'or',
         'never clear it': 'clear it at a cut', 'no': 'a', 'or more': 'or less', 'clear': 'set', 'set': 'clear', 'subtract': 'add', 'add': 'subtract',
         'open': 'ended', 'ended': 'open', 'the least': 'the greatest', 'plus': 'less', 'exactly when': 'only when', 'after': 'before',
         'whatever': 'depending on', 'leave out': 'write', 'was not': 'was', 'unchanged': 'changed', 'first': 'last', 'last': 'first',
         'ascending': 'descending', 'v': 'v − 1', 'count': 'do not count', 'do not count': 'count', 'added': 'taken off', '>=': '>', '<=': '<', '<': '<=', '>': '>='}
OPS = {'less': lambda x, y: x - y, 'plus': lambda x, y: x + y, 'the lesser of': min, 'the greater of': max, 'above': lambda x, y: x > y,
       'below': lambda x, y: x < y, 'not above': lambda x, y: x <= y, 'at most': lambda x, y: x <= y, 'at least': lambda x, y: x >= y,
       'or': lambda x, y: bool(x or y), 'and': lambda x, y: bool(x and y), 'or more': lambda x, y: x >= y, 'or less': lambda x, y: x <= y,
       'before': lambda x, y: x < y, 'after': lambda x, y: x > y, '>=': lambda x, y: x >= y, '>': lambda x, y: x > y, '<': lambda x, y: x < y,
       '<=': lambda x, y: x <= y}
W = lambda *ws: '(' + '|'.join(sorted(map(re.escape, ws), key=len, reverse=True)) + ')'
CYCLE = 'v(?: − 1)?'
BOTH, PICK, CMP = W('less', 'plus'), W('the lesser of', 'the greater of'), W('above', 'below')
N = r'([\d,]+)'
num = lambda s: int(s.replace(',', ''))

# -- the cases: every posting, order, end, claim and verdict of the examples, as the model met it ------------------------------------
STREAMS = 6                                                 # seeds of each kind
CASES = collections.defaultdict(list)


def pay(p):
    s = p.s
    return dict(posted=s.posted, standing=p.standing, disputed=p.in_dispute, given=p.given_up, held=p.held, left=p.left, new=p.left_new,
                old=p.left_old, room=s.posted - sum(y.amount for y in p.xs), asked=s.request_amount, reversed=s.reversed_amount,
                not_covered=s.not_covered, legs=s.legs, response=s.response, cycle=s.last_cycle, last_posted=s.last_cycle_posted,
                ds=[(d.shown_on, d.credited) for d in p.ds], xs=[(x.ended_cycle, x.new_part) for x in p.xs if x.credited])


class Watched(A.Model):
    """Model A, which notes what stood before each rule and what the rule made of it."""
    def post_parts(self, s, led, now):
        was = bytes(s.b)
        more, a = s.clearing_amount - s.posted, self.who
        z = self.statement(a, led.cycles_closed - 1) if led.cycles_closed else None
        c = dict(more=more, marks=z and (z.due_day, self.from_day, led.past_due, z.flags), state=s.state, ago=self.sec(self.p) - s.settled_s, final=bool(s.flags & 64), good=not self.missed(a), hold=self.HOLD,
                 free=self.auth(a).open_to_buy, nc=s.not_covered, sum=s.last_cycle_posted if s.last_cycle == led.cycles_closed else 0)
        super().post_parts(s, led, now)
        if more:
            CASES['post'].append({**c, 'nc2': s.not_covered, 'sum2': u32(s.b, 32), 'cycle2': s.b[51], 'v': led.cycles_closed, 'final2': bool(s.flags & 64),
                                  'legs': s.legs, 'parts': s.parts, 'was': was, 'now': bytes(s.b)})

    def judge(self, a, x, d, first):
        p, state = A.Purchase(self, a, x.approval_slot), super().judge(a, x, d, first)
        c = pay(p)
        s, c['most'] = p.s, self.contestable(p.s)
        c.update(settled=s.settled_s, opens=self.OPEN_NS // A.NS, amount=x.amount, reason=x.reason, state=state, first=first, send=self.SEND_DAYS, tip=self.TIP_PERCENT,
                 mine=sum(y.amount for y in p.xs if y.reason == x.reason and (x.reason == 2 or y.dispute_slot == x.dispute_slot)))
        if d:
            c.update(same=d.approval_slot == x.approval_slot, credited=d.credited, since=self.START_DAY + d.credited_on)
        else:
            c.update(since=(self.OPEN_NS // A.NS + s.settled_s - 1) // 86_400)
        CASES['judge'].append(c)
        return state

    def finish(self, a, x, state, day, first):
        led = self.ledger(a)
        ledger, v = bytes(led.b), led.cycles_closed
        due = self.statement(a, v - 1).due_day if v else None
        dispute = bytes(self.slot(x.dispute_slot).b) if x.reason == 1 else b''
        super().finish(a, x, state, day, first)
        CASES['parts'].append({**pay(A.Purchase(self, a, x.approval_slot)), 'v': v})
        credited, x.credited = x.credited, 0
        c = pay(A.Purchase(self, a, x.approval_slot))
        x.credited = credited
        CASES['end'].append({**c, 'credited': credited, 'new_part': x.new_part, 'after': bool(x.marks & 8), 'due': due, 'first': first, 'state': state,
                             'amount': x.amount, 'answer': x.answer_amount, 'above': bool(x.marks & 2), 'ended_cycle': x.ended_cycle, 'v': v,
                             'ledger': [i for i in range(64) if ledger[i] != led.b[i]],
                             'dispute': x.reason == 1 and dispute != bytes(self.slot(x.dispute_slot).b)})

    def open(self, a, d):
        about = lambda e: (e.approval_slot, e.part) if e.reason != A.NOT_CREDITED else (0, e.posted_on, e.claim_amount)
        others = [(A.withdrawn(e), e.credited, e.reason == d.reason, about(e) == about(d))
                  for e in self.disputes(a) if e is not d and A.OPENED <= e.state <= A.WITHDRAWN]
        super().open(a, d)
        if d.state not in (A.NOT_OPEN, A.NO_SUCH_POSTING):
            CASES['again'].append(dict(others=others, duplicate=d.state == A.DUPLICATE))
        if d.state == A.OPENED and d.reason != A.NOT_CREDITED or d.state == A.NOTHING_LEFT:
            kept = d.state, d.disputed
            d.state, d.disputed = 0, 0
            c = pay(A.Purchase(self, a, d.approval_slot))
            d.state, d.disputed = kept
            CASES['claim'].append({**c, 'claim': d.claim_amount, 'opened': d.disputed, 'nothing': d.state == A.NOTHING_LEFT})

    def end(self, a, d, state, x, day, summed):
        c = pay(A.Purchase(self, a, d.approval_slot)) if d.reason != A.NOT_CREDITED else None
        disputed = d.disputed
        super().end(a, d, state, x, day, summed)
        if c and state != A.LAPSED:
            CASES['verdict'].append({**c, 'gives': x, 'disputed': disputed, 'credited': d.credited, 'state': d.state})
        if c:
            CASES['dispute'].append({**c, 'credited': d.credited})

    def kept_aside(self, a, d, e):
        got = super().kept_aside(a, d, e)
        if A.withdrawn(e):
            was, as_ = e.state, {}
            for state in range(1, 8):                       # what version 11 says for the same dispute in each state
                e.state = state
                as_[state] = A.eleven.Model.kept_aside(self, a, d, e)
            e.state = was
            CASES['aside'].append(dict(state=was, got=got, as_=as_))
        return got

    def leave_out(self, a, i):
        book, before = A.Book(self, a), []
        for h in {x.approval_slot for x in self.exchanges(a) if A.OPEN_EXCHANGE <= x.state <= A.ANSWERED_PART}:
            p, counted = A.Purchase(self, a, h), [d for d in book.counts(i) if d.approval_slot == h and d.reason != A.NOT_CREDITED]
            before.append((h, dict(i=i, by=book.by_disputes(h, i, i), old=p.left_old,
                                   ds=[(d.shown_on, d.closed_cycle, d.credited, any(d is e for e in counted)) for d in p.ds],
                                   xs=[(x.ended_cycle, bool(x.marks & A.AFTER_TEST), x.credited, x.new_part) for x in p.xs if x.credited],
                                   open=[(x.amount, x.state == A.OPEN_EXCHANGE) for x in p.xs if x.reason == A.FOR_APPROVAL])))
        old = {(h, j): getattr(x, f'left_of_{j}') for h, x in enumerate(self.exchanges(a)) for j in range(3)}
        super().leave_out(a, i)
        for h, c in before:
            noted = [getattr(x, f'left_out_{j}') for x in self.exchanges(a) if x.approval_slot == h for j in range(3) if getattr(x, f'left_of_{j}') == i + 1]
            if any(o for _, o in c['open']) or any(e == i + 1 and not t for e, t, *_ in c['xs']):
                CASES['off'].append({**c, 'off': sum(noted)})
        for h, x in enumerate(self.exchanges(a)):
            for j in range(3):
                if getattr(x, f'left_of_{j}') and not old[h, j]:
                    CASES['left'].append(dict(of=getattr(x, f'left_of_{j}'), i=i, off=getattr(x, f'left_out_{j}'), open=x.state == 1, amount=x.amount,
                                              reason=x.reason))

    def apply(self, a, x, first, day):
        waited = x.state == 0
        super().apply(a, x, first, day)
        if waited and x.answer_by:
            CASES['apply'].append(dict(day=day - self.START_DAY, by=x.answer_by, term=self.ANSWER_DAYS))


u32 = lambda b, i: int.from_bytes(b[i:i + 4], 'little')


def gather():
    for s in ex.sections():
        if re.search(r'^Run: ', s, re.M):
            par, recs, lives = ex.records(s)
            if par['R'] == 23:
                m = Watched(**par)
                for r in recs:                              # a number is a purchase whose stand-in approval is reported
                    if isinstance(r, bytes):
                        m.push(r)
                    else:
                        m.slot(r).legs |= A.STAND_IN
    for _, par, recs in (c for c in check.pool(STREAMS) if c[1]['R'] == 23):    # and streams, for the cases that no example has
        m = Watched(**par)
        for r in recs:
            m.push(r)


def every(kind, rule, where=lambda c: True):
    cs = [c for c in CASES[kind] if where(c)]
    return bool(cs) and all(rule(c) for c in cs)


def refused(**kw):
    try:
        A.Model(A=2, START_DAY=21_184, DAYS=61, N=8, I=4, D=8, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7, **kw)
    except A.Refused:
        return True
    return False


# -- readers: (line, pattern, check of what the pattern took) ---------------------------------------------------------------------------
FIELDS, SIZE = A.F, {'u8': 1, 'u16': 2, 'u32': 4, 'i64': 8, 'u64': 8}
CODES = dict(OPEN=1, UNANSWERED=2, ANSWERED=3, ANSWERED_PART=4, REFUSED_NO_RIGHT=5, REFUSED_LATE=6, REFUSED_TOO_MUCH=7)
MODEL_CODES = dict(OPEN=A.OPEN_EXCHANGE, UNANSWERED=A.SILENT, ANSWERED=A.ANSWERED, ANSWERED_PART=A.ANSWERED_PART, REFUSED_NO_RIGHT=A.NO_RIGHT,
                   REFUSED_LATE=A.TOO_LATE, REFUSED_TOO_MUCH=A.TOO_MUCH, EXPIRED=A.EXPIRED, CLEARED=A.CLEARED, REVERSED=A.REVERSED, CREDITED=A.CREDITED,
                   CREDITED_PART=A.CREDITED_PART, FOR_DISPUTE=A.FOR_DISPUTE, WANT_OF_APPROVAL=A.FOR_APPROVAL)
BITS = dict(ANSWER_LATE=1, ANSWER_ABOVE=2, ANSWER_ELSEWHERE=4, AFTER_TEST=8, FINAL_COMPLETE=64)
assert all(getattr(A, k) == v for k, v in BITS.items())


def limits(name):                                           # the least and the greatest value that the model takes
    top = {'H': 65_535, 'SEND_DAYS': 366, 'ANSWER_DAYS': 50, 'TIP_PERCENT': 100}[name]
    ok = [x for x in (*range(0, 420), *range(65_500, 65_600)) if not refused(**{name: x})]
    assert ok[-1] == top or name == 'H'
    return ok[0], ok[-1]


def record_field(kind, off, size):
    """What stands at an offset of a record that the builder of the examples made: which field is it?"""
    r = A.ORDER(101, 102, 103, 104, 21_184 * A.DAY_NS, 1, 105) if kind == 18 else A.REPLY(101, 102, 103, 104, 21_184 * A.DAY_NS)
    return {101: 'account_slot', 102: 'domain_id', 103: 'approval_slot', 104: 'primary_value', 105: 'dispute_slot', 1: 'reason'}.get(
        int.from_bytes(r[off:off + size], 'little'))


def pick(w, *xs): return OPS[w](*xs)


# exit 64 for what the caller asks for, exit 65 for a manifest that is refused (proof-design.md section 2)
EXITS = {name: 65 if 'manifest reader' in t or 'whose manifest has a `' in t else 64 for name, t in LINES.items() if re.search(r'exit(?: code)? \d', t)}


V = {'v': 0, 'v − 1': -1}                                    # the cycle that a field is compared with, from the running one


def parted(x, shown, ended, y, z):
    """The new and the old of a purchase by the words of CHARGEBACK-041."""
    def right(c):
        recent = c['last_posted'] if c['cycle'] == c['v'] else 0
        gone = sum(k for g, k in c['ds'] if g == c['v'] + V[shown]) + sum(n for e, n in c['xs'] if e == c['v'] + V[ended])
        return c['new'] == max(0, pick(x, recent, gone)) and c['old'] == max(0, pick(y, c['posted'] - recent, c['standing'] - gone))
    return z == 'not below' and every('parts', right)


def good_standing(clear, w):
    """Good standing by the words of CHARGEBACK-043."""
    def right(c):
        due, first, past, flags = c['marks']
        return c['good'] == (bool(past if pick(w, due, first) else flags & A.PAST_DUE) == (clear == 'set'))
    return every('post', right, lambda c: c['marks']) and every('post', lambda c: c['good'], lambda c: not c['marks'])


def left_off(less, one, mark, still, most, less2, counts, lo, hi, counts2, again):
    """What a due test leaves out by the words of CHARGEBACK-078."""
    def right(c):
        i = c['i']
        got = sum(pick(less, k, n) for e, t, k, n in c['xs'] if e == i + int(one) and t == (mark == 'set'))
        x = sum(a for a, o in c['open'] if o == (still == 'open'))
        h = pick(most, 0, pick(less2, c['by'], sum(k for *_, k, y in c['ds'] if y == (counts == 'count'))))
        o = c['old'] + (1 if again == 'added' else -1) * sum(k for g, e, k, y in c['ds'] if OPS[lo](g, i) and OPS[hi](i, e) and y == (counts2 == 'count'))
        return c['off'] == max(0, got + min(max(h, x), o) - h)
    return every('off', right)


def twice(only, both, was, same, whatever):
    """A claim that was made before by the words of CHARGEBACK-128."""
    def bars(gone, credited, reason, money):
        like = pick(same, reason, money)
        return pick(both, gone == (was == 'was'), like) or whatever != 'whatever' and gone and credited > 0 and like
    return only == 'exactly when' and every('again', lambda c: c['duplicate'] == any(bars(*e) for e in c['others']))


late = lambda c, days=86_400: c['state'] == 4 or c['state'] in (2, 5) and c['ago'] >= c['hold'] * days
C = lambda k: f'CHARGEBACK-{k:03}'
READ = [(C(1), rf'`{n}`[^`]*? ?(?:is )?in `(\d+) \.\.= {N}`', lambda lo, hi, n=n: (num(lo), num(hi)) == limits(n)) for n in ('H', 'SEND_DAYS', 'ANSWER_DAYS', 'TIP_PERCENT')]
READ += [
    (C(5), r'`D \+ (\d+)` for `H`, (\d+) for `SEND_DAYS`, (\d+) for `ANSWER_DAYS` and (\d+) for `TIP_PERCENT`',
     lambda h, s, a, t: [int(h) + ex.BASE['D'], int(s), int(a), int(t)] == [ex.BASE[k] for k in ex.OWN]),
    (C(6), r'`dlq_reason = (\d+)` and `dlq_op_index = (\d+)` every data record with `category_code` (\d+) or (\d+)',
     lambda r, o, x, y: (int(x), int(y)) == (18, 19) and dead_code(11, 18) == dead_code(11, 19) == (int(r), int(o))),
    (C(22), r'other than (\d+) and (\d+) .*`dlq_reason = (\d+)` and `dlq_op_index = (\d+)`',
     lambda x, y, r, o: (int(x), int(y)) == (18, 19) and dead_code(23, 17) == (int(r), int(o))),
    (C(23), r'neither (\d+) nor (\d+) nor .*`dlq_reason = (\d+)` and `dlq_op_index = (\d+)`',
     lambda x, y, r, o: (int(x), int(y)) == (18, 19) and dead_code(23, 77) == (int(r), int(o))),
    (C(134), r'bytes (\d+) to (\d+) and bit (\d+) of `flags`', lambda x, y, b: span('not_covered') == (int(x), int(y)) and 1 << int(b) == A.FINAL_COMPLETE),
    (C(10), r'X0 \+ a × H \+ k`.*`(\d+) \+ A × \((\d+) \+ C \+ N \+ D\)`', lambda x, y: at_x0(int(x), int(y))),
    (C(12), r'`category_code = (\d+)`.*`primary_value` \(`i64` at record byte (\d+)\)', lambda k, o: int(k) == 18 and record_field(18, int(o), 8) == 'primary_value'),
    (C(14), r'`category_code = (\d+)`', lambda k: A.u(A.REPLY(1, 2, 3, 4, 0), 20, 2) == int(k)),
    (C(13), r'`account_slot` \(`(u\d+)` at record byte (\d+)\), `approval_slot` \(`(u\d+)` at record byte (\d+)\), `dispute_slot` \(`(u\d+)` at record byte (\d+)\), '
     r'`reason` \(`(u\d+)` at record byte (\d+); (\d) `FOR_DISPUTE`, (\d) `WANT_OF_APPROVAL`\) and (\d+) bytes .*record bytes (\d+) to (\d+)',
     lambda *g: [record_field(18, int(g[i + 1]), SIZE[g[i]]) for i in (0, 2, 4, 6)] == ['account_slot', 'approval_slot', 'dispute_slot', 'reason']
     and (int(g[8]), int(g[9])) == (A.FOR_DISPUTE, A.FOR_APPROVAL) and [int(g[10]), int(g[11]), int(g[12])] == zeros(18)),
    (C(15), r'`account_slot` \(`(u\d+)` at record byte (\d+)\), `approval_slot` \(`(u\d+)` at record byte (\d+)\), .* and (\d+) bytes .*record bytes (\d+) to (\d+)',
     lambda *g: [record_field(19, int(g[i + 1]), SIZE[g[i]]) for i in (0, 2)] == ['account_slot', 'approval_slot'] and [int(x) for x in g[4:]] == zeros(19)),
    (C(19), r'`reason` other than (\d) and (\d)', lambda x, y: takes(reason=int(x)) and takes(reason=int(y)) and x != y),
    (C(20), r'`reason` (\d) has a .* with `reason` (\d) a `dispute_slot` other than (\d)', lambda x, y, z: (int(x), int(y), int(z)) == (A.FOR_DISPUTE, A.FOR_APPROVAL, 0)),
    (C(24), r'`(\d) <= primary_value <= ([\d,]+)` and `secondary_value = (\d)`',
     lambda x, y, z: takes(x=int(x)) and not takes(x=int(x) - 1) and takes(x=num(y)) and not takes(x=num(y) + 1) and int(z) == 0),
    (C(28), r'bit (\d) of `CHARGEBACK\.legs` for "an order was received" and bit (\d) .* bits (\d) to (\d) zero',
     lambda x, y, lo, hi: (1 << int(x), 1 << int(y)) == (A.SENT, A.REPLIED) and (int(lo), int(hi)) == (2, 7)),
    (C(30), r'bit (\d) of `CHARGEBACK\.marks` for `ANSWER_LATE`, bit (\d) for `ANSWER_ABOVE`, bit (\d) for `ANSWER_ELSEWHERE` .* bit (\d) for `AFTER_TEST` .* bits (\d) to (\d) zero',
     lambda *g: [1 << int(x) for x in g[:4]] == [1, 2, 4, 8] == [BITS[k] for k in ('ANSWER_LATE', 'ANSWER_ABOVE', 'ANSWER_ELSEWHERE', 'AFTER_TEST')]
     and (int(g[4]), int(g[5])) == (4, 7)),
    (C(31), r'bytes (\d+) to (\d+) of an APPROVAL slot as `not_covered` \(`(u\d+)`\), bytes (\d+) to (\d+) and (\d+) .* every other byte of the slot but byte (\d+)',
     lambda *g: span('not_covered') == (int(g[0]), int(g[1])) and SIZE[g[2]] == 4 and span('last_cycle_posted') == (int(g[3]), int(g[4]))
     and span('last_cycle')[0] == int(g[5]) and span('flags')[0] == int(g[6])),
    (C(121), r'bits (\d) to (\d) of `APPROVAL\.flags` \(`u8` at byte (\d+)\) .* bit (\d) for `FINAL_COMPLETE`, and keep bits (\d) to (\d) and (\d) zero',
     lambda *g: int(g[2]) == span('flags')[0] and 1 << int(g[3]) == A.FINAL_COMPLETE and sorted([*range(int(g[0]), int(g[1]) + 1), int(g[3]), *range(int(g[4]), int(g[5]) + 1), int(g[6])]) == list(range(8))
     and int(g[1]) == 2),
    (C(32), r'bytes (\d+) to (\d+) \(`last_cycle_posted`, `(u\d+)`\) and byte (\d+) \(`last_cycle`, `(u\d+)`\)',
     lambda x, y, s, z, t: span('last_cycle_posted') == (int(x), int(y)) and SIZE[s] == 4 and span('last_cycle') == (int(z), int(z)) and SIZE[t] == 1),
    (C(32), r'the sum of what was posted to it in the running cycle', lambda: every('post', lambda c: c['sum2'] == c['sum'] + c['more'] and c['cycle2'] == c['v'])),
    (C(34), r'`legs` bit (\d) is clear', lambda b: 1 << int(b) == A.SENT), (C(35), r'`legs` bit (\d) is set', lambda b: 1 << int(b) == A.SENT),
    (C(36), r'`legs` bit (\d) is clear', lambda b: 1 << int(b) == A.REPLIED), (C(37), r'`legs` bit (\d) is set', lambda b: 1 << int(b) == A.REPLIED),
    (C(39), rf'`amount` {BOTH} what the answer took', lambda w: every('end', lambda c: c['state'] == 2 or pick(w, c['amount'], min(c['amount'], c['answer'])) <= c['given'] <= c['held'])),
    (C(40), rf'`APPROVAL\.posted` {BOTH} its standing credit', lambda w: every('end', lambda c: c['left'] == pick(w, c['posted'], c['standing']))),
    (C(41), rf'running cycle \(`CHARGEBACK-032`\) {BOTH} the `credited` .* before the running cycle {BOTH} the rest of its standing credit, each {W("not below", "below")} (\d)',
     lambda x, y, z, f: every('end', lambda c: z == 'not below' and f == '0' and x == y == 'less' and c['new'] + c['old'] == c['posted'] - c['standing'],
                              lambda c: c['standing'] == 0) and every('end', lambda c: pick(x, 5, 3) == pick(y, 5, 3) == 2)),
    (C(41), rf'running cycle \(`CHARGEBACK-032`\) {BOTH} the .*`shown_on = ({CYCLE})` and .*`ended_cycle = ({CYCLE})`, .* before the running cycle {BOTH} the rest of its standing credit, each {W("not below", "below")} 0',
     parted),
    (C(42), rf'state (\d) `EXPIRED`, or in state (\d) `CLEARED` or (\d) `REVERSED` with a `settled_s` that lies `HOLD_DAYS × {N}` seconds {W("or more", "or less")} before',
     lambda x, y, z, day, w: (int(x), int(y), int(z)) == (A.EXPIRED, A.CLEARED, A.REVERSED) and every('post', lambda c: (
         c['nc2'] > c['nc']) == bool((c['final'] or (c['state'] == int(x) or c['state'] in (int(y), int(z)) and OPS[w](c['ago'], c['hold'] * num(day)))
                                      and not c['good'] and c['more'] > c['free'])))),
    (C(43), rf'the step is {W("clear", "set")} or there was none.* is {W("before", "after")} the first day of the step, and otherwise bit \d of `z\.flags`', good_standing),
    (C(43), rf'is {W("before", "after")} the first day of the step, and otherwise bit (\d) of `z\.flags`', lambda w, b: w == 'before' and 1 << int(b) == A.PAST_DUE),
    (C(44), rf'in good standing for the step {W("or", "and")} the amount is {W("not above", "above")} `AUTH\.open_to_buy`',
     lambda j, w: every('post', lambda c: (c['nc2'] == c['nc']) == OPS[j](c['good'], pick(w, c['more'], c['free'])), lambda c: late(c) and not c['final'])),
    (C(45), rf'once if it is late {W("and", "or")} the account is not able to honour it, {W("or", "and")} if the step found `FINAL_COMPLETE` {W("set", "clear")}',
     lambda x, y, z: every('post', lambda c: (c['nc2'] - c['nc'] == c['more']) == OPS[y](OPS[x](late(c), not (c['good'] or c['more'] <= c['free'])), c['final'] == (z == 'set'))
                        and c['nc2'] - c['nc'] in (0, c['more']))),
    (C(46), rf'`legs` bit (\d) is set .* set `FINAL_COMPLETE`, {W("after", "before")} `CHARGEBACK-045`, and {W("never clear it", "clear it at a cut")}',
     lambda b, w, n: every('post', lambda c: c['final2'] == bool(c['final'] or c['legs'] >> int(b) & 1 and c['parts'] and c['parts'] & c['parts'] + 1 == 0))
     and w == 'after' and every('post', lambda c: c['nc2'] == c['nc'], lambda c: c['final2'] and not c['final'] and not late(c))
     and (n == 'never clear it') == every('post', lambda c: c['final2'], lambda c: c['final'])),
    (C(124), r'other than bit (\d) shall', lambda b: 1 << int(b) == A.FINAL_COMPLETE), (C(123), r'`state` (\d) `REVERSED` .* bit (\d) of its', lambda s, b: int(s) == A.REVERSED and int(b) == 6),
    (C(139), r'`state` (\d) `OPEN` .* bit (\d) of `APPROVAL', lambda s, b: int(s) == A.OPEN and int(b) == 6),
    (C(47), rf'otherwise {PICK} `not_covered` and, .* {PICK} 0 and `request_amount − reversed_amount`, the excess is {PICK} 0 and `posted − s`, or 0 while bit (\d) of `legs` '
     rf'{W("is clear", "is set")}.* exactly when `excess × (\d+) (>) s × TIP_PERCENT`',
     lambda p, q, r, b, w, pc, o: every('judge', lambda c: c['most'] == contest(c, p, q, r, int(b), w, int(pc), o), lambda c: c['reason'] == 2)),
    (C(48), rf'when bit (\d) of its `legs` is clear {W("and", "or")} its `response` is not (\d) {W("or", "and")} its `legs` bit (\d) is clear',
     lambda s, j, r, k, b: every('judge', lambda c: OPS[j](not c['legs'] >> int(s) & 1, OPS[k](c['response'] != int(r), not c['legs'] >> int(b) & 1)) == without(c))),
    (C(52), r'bytes (\d+) to (\d+) and (\d+) and bit (\d) of `flags` of APPROVAL slots, and bytes (\d+) to (\d+) of CHARGEBACK slots',
     lambda *g: g[3] == '6' and {*range(int(g[0]), int(g[1]) + 1), int(g[2])} == {i for f in ('last_cycle_posted', 'not_covered', 'last_cycle') for i in range(span(f)[0], span(f)[1] + 1)}
     and (int(g[4]), int(g[5])) == (min(o for o, *_ in FIELDS['CHARGEBACK'].values() if o > 28), 63)),
    (C(125), r'bytes (\d+) to (\d+) and (\d+) to (\d+) of every', lambda *g: every('post', lambda c: all(c['was'][i] == c['now'][i] for r in ((g[0], g[1]), (g[2], g[3])) for i in range(int(r[0]), int(r[1]) + 1)))
     and [int(x) for x in g] == [0, 31, 40, 47]),
    (C(54), r'and to (\d) `OPEN` when none does: (\d) by .*?; (\d) by .*?; (\d) by', lambda *g: [int(x) for x in g] == [A.OPEN_EXCHANGE, A.NO_RIGHT, A.TOO_LATE, A.TOO_MUCH]),
    (C(55), rf'has another `approval_slot` {W("or", "and")} a `credited` of (\d)',
     lambda w, z: every('judge', lambda c: (c['state'] == 5) == OPS[w](not c['same'], c['credited'] == int(z)), lambda c: c['reason'] == 1)),
    (C(56), r'`reason` (\d) .* its purchase is (\d),', lambda r, z: every('judge', lambda c: (c['state'] == 5) == (c['most'] == int(z)), lambda c: c['reason'] == int(r)) and r == '2'),
    (C(57), rf'the day of its cause {BOTH} `SEND_DAYS` is {W("before", "after")} the first day',
     lambda p, w: every('judge', lambda c: (c['state'] == 6) == pick(w, pick(p, c['since'], c['send']), c['first']), lambda c: c['state'] != 5)),
    (C(57), rf'the epoch day of the second {W("before", "after")} `APPROVAL\.settled_s`',
     lambda w: every('judge', lambda c: c['since'] == (c['opens'] + c['settled'] + (-1 if w == 'before' else 1)) // 86_400, lambda c: c['reason'] == 2)),
    (C(58), rf'its `amount` is {CMP} {W("the least", "the greatest")} of these: the `credited` of its dispute {BOTH} .*?; the standing credit of the purchase {BOTH} .*?; and its `posted` {BOTH} ',
     lambda w, l, x, y, z: every('judge', lambda c: (c['state'] == 7) == pick(w, c['amount'], (min if l == 'the least' else max)(
         pick(x, c['credited'], c['mine']), pick(y, c['standing'], c['held']), pick(z, c['posted'], c['posted'] - c['room']))), lambda c: c['reason'] == 1 and c['state'] in (1, 7))),
    (C(59), rf'its `amount` is {CMP} {PICK} the contestable amount of the purchase {BOTH} .*, and its `posted` {BOTH} ',
     lambda w, l, x, y: every('judge', lambda c: (c['state'] == 7) == pick(w, c['amount'], pick(l, pick(x, c['most'], c['mine']), pick(y, c['posted'], c['posted'] - c['room']))),
                              lambda c: c['reason'] == 2 and c['state'] in (1, 7))),
    (C(60), rf'the day on which it is applied {BOTH} `ANSWER_DAYS`', lambda w: every('apply', lambda c: c['by'] == pick(w, c['day'], c['term']))),
    (C(62), r'`state` (\d) `ANSWERED` when `answer_amount (>=) amount`, and (\d) `ANSWERED_PART` otherwise',
     lambda x, w, y: every('end', lambda c: c['state'] == (int(x) if OPS[w](c['answer'], c['amount']) else int(y)), lambda c: c['state'] != 2)),
    (C(63), rf'`answer_amount` is {CMP} its `amount`', lambda w: every('end', lambda c: c['above'] == pick(w, c['answer'], c['amount']), lambda c: c['state'] != 2)),
    (C(67), r'`state` (\d) `UNANSWERED`', lambda s: int(s) == A.SILENT),
    (C(69), rf'to {PICK} what is given up for the purchase {BOTH} its standing credit, and what is left of the purchase {BOTH} what is in dispute, or to (\d) when that is {CMP} (\d), .* {W("subtract", "add")} it from',
     lambda p, x, y, z, w, f, s: s == 'subtract' and f == z and every('end', lambda c: c['credited'] == (lambda g: int(z) if pick(w, g, int(f)) else g)(
         pick(p, pick(x, c['given'], c['standing']), pick(y, c['left'], c['disputed']))))),
    (C(70), rf'what `credited` is {CMP} the old of the purchase before the credit, or to (\d)',
     lambda w, z: w == 'above' and every('end', lambda c: c['new_part'] == max(int(z), c['credited'] - c['old']), lambda c: c['credited'])),
    (C(71), rf'last statement is {W("before", "after")} the first day that is not closed yet',
     lambda w: every('end', lambda c: c['after'] == (c['due'] is not None and pick(w, c['due'], c['first'])), lambda c: c['credited'])),
    (C(72), rf'the card year shall change {W("no", "a")} byte of the LEDGER slot but `(\w+)`',
     lambda w, f: every('end', lambda c: (w == 'no') == all(o <= i < o + n for i in c['ledger'] for o, n, *_ in [FIELDS['LEDGER'][f]]))),
    (C(76), rf'leave every byte of the DISPUTE slot {W("unchanged", "changed")}', lambda w: every('end', lambda c: (w == 'unchanged') == (not c['dispute']))),
    (C(74), rf'what is left of the purchase by `CHARGEBACK-040` {BOTH} what is in dispute',
     lambda w: every('claim', lambda c: c['nothing'] == (pick(w, c['left'], c['disputed']) <= 0) and (c['nothing'] or c['opened'] == min(c['claim'], pick(w, c['left'], c['disputed']))))),
    (C(75), rf'shall credit {PICK} what `DISP-061` and `DISP-062` give and {PICK} its `disputed` and what is given up for the purchase {BOTH} its standing credit, and set `state` to (\d) .*, to (\d) `CREDITED_PART`',
     lambda p, q, w, x, y: every('verdict', lambda c: c['credited'] == max(0, pick(p, c['gives'], pick(q, c['disputed'], pick(w, c['given'], c['standing']))))
                                 and (not c['credited'] or c['state'] == (int(x) if c['credited'] == c['disputed'] else int(y))))),
    (C(77), r'an `ended_cycle` of `i \+ (\d)` .* beside it to `i \+ (\d)`', lambda x, y: every('left', lambda c: c['of'] == c['i'] + int(y)) and x == y),
    (C(78), rf'purchase `c (\+) (min)\((max)\(h, x\), o\) (−) h`', lambda *g: list(g) == ['+', 'min', 'max', '−'] and every('left', lambda c: c['off'] <= c['amount'], lambda c: c['open'] and c['reason'] == 2)),
    (C(78), rf'the sum of `credited (−|\+) new_part` over its exchanges with `ended_cycle = i \+ (\d)` and `AFTER_TEST` {W("clear", "set")}, .* over its {W("open", "ended")} exchanges for want of approval, '
     rf'`h` {PICK} 0 and `D\(p, i, i\)` {BOTH} the `credited` of its disputes that {W("count", "do not count")} for the statement, .*`shown_on (<=|<) i (<=|<) closed_cycle` that {W("count", "do not count")} for the statement is {W("added", "taken off")} again',
     lambda *g: left_off('less' if g[0] == '−' else 'plus', *g[1:])),
    (C(79), rf'of {PICK} `e − \(D\(p, i, t\) − D\(p, i, i\)\)` and {PICK} `e` and `c`', lambda x, y: (x, y) == ('the greater of', 'the lesser of')),
    (C(85), rf'as {W("at most", "at least")}, in this order, what is left of the purchase, the new of it, and the old of it', lambda w: w == 'at most'),
    (C(93), r'bits (\d) to (\d) and (\d) of `APPROVAL\.flags`', lambda *g: [int(x) for x in g] == [3, 5, 7]),
    (C(99), rf'shall be {W("at most", "at least")} its `posted`, .* for it {W("at most", "at least")} its `credited`', lambda x, y: every('judge', lambda c: pick(x, c['posted'] - c['room'], c['posted']) and (c['reason'] == 2 or pick(y, c['mine'], c['credited'])))),
    (C(100), rf'shall together be {W("at most", "at least")} its `posted`, what is given up for it {W("at most", "at least")} these two together',
     lambda x, y: every('end', lambda c: pick(x, c['standing'] + c['credited'] + c['disputed'], c['posted']) and pick(y, c['given'], c['standing'] + c['credited'] + c['disputed']))),
    (C(113), rf'shall credit {W("at most", "at least")} what is left', lambda w: every('dispute', lambda c: pick(w, c['credited'], c['left']))),
    (C(110), rf'\(`u32` at byte (\d+) of its slot\) to {PICK} the standing credit of the purchase and what its refunds, .* are together {CMP} its `posted`, or to (\d), and {W("add", "subtract")} it to',
     lambda b, p, w, z, a: b == '28' and a == 'add' and z == '0' and all(debit == max(0, pick(p, standing, refunds + standing - posted if w == 'above' else posted - refunds - standing))
                                                                          for posted, standing, refunds, debit in refunds_of())),
    (C(112), rf'by `refund_amount (−) debit`', lambda w: w == '−'),
    (C(114), rf'its `posted`, {BOTH} its refunds, {BOTH} the `amount` of its open exchanges, {BOTH} `(min)\(g, s (\+) (min)\(o, l\)\)`',
     lambda x, y, z, p, q, r: p == r == 'min' and q == '+' and owes(x, y, z, 'the lesser of')),
    (C(25), r'for the (\d+)-byte `CHARGEBACK` whose first (\d+) bytes', lambda x, y: whole(25, int(x), int(y))),
    (C(26), r'for the (\d+)-byte `SECOND_PRESENTMENT` whose first (\d+) bytes', lambda x, y: whole(26, int(x), int(y))),
    (C(27), r'reserved bytes (\d+) and (\d+), .* reserved byte (\d+), .* reserved byte (\d+)', lambda *g: sorted(int(x) for x in g) == [
        i for i in range(64) if not any(o <= i < o + n for o, n, *_ in FIELDS['CHARGEBACK'].values())]),
    (C(57), r'where `reason` is (\d), and the last .* where it is (\d)', lambda x, y: (int(x), int(y)) == (A.FOR_DISPUTE, A.FOR_APPROVAL)),
    (C(58), r'with `reason` (\d)', lambda x: int(x) == A.FOR_DISPUTE), (C(59), r'with `reason` (\d)', lambda x: int(x) == A.FOR_APPROVAL),
    (C(61), r'from byte (\d+) on at (\d)', lambda x, y: int(x) == FIELDS['CHARGEBACK']['left_out_0'][0] and y == '0'),
    (C(64), r'in state (\d) or (\d) whose `legs` bit (\d)', lambda x, y, b: (int(x), int(y), 1 << int(b)) == (A.OPEN_EXCHANGE, A.SILENT, A.REPLIED)),
    (C(65), r'in state (\d) whose `legs` bit (\d)', lambda x, b: (int(x), 1 << int(b)) == (A.SILENT, A.REPLIED)),
    (C(73), r'bytes from (\d+) on', lambda x: int(x) == FIELDS['CHARGEBACK']['left_out_0'][0]),
    (C(74), r'`reason` (\d) or (\d)', lambda x, y: {int(x), int(y)} == {1, 2, 3, 4} - {2, A.NOT_CREDITED}),
    (C(75), r'`reason` (\d) or (\d)', lambda x, y: {int(x), int(y)} == {1, 2, 3, 4} - {2, A.NOT_CREDITED}),
    (C(113), r'`reason` (\d) or (\d)', lambda x, y: {int(x), int(y)} == {1, 2, 3, 4} - {2, A.NOT_CREDITED}),
    (C(89), r'state (\d) or (\d),', lambda x, y: (int(x), int(y)) == (A.NO_RIGHT, A.TOO_MUCH)),
    (C(96), r'`verdict` other than (\d), .* `state` is (\d) exactly', lambda x, y: (int(x), int(y)) == (A.UPHELD, A.CREDITED)),
    (C(128), rf'find it a duplicate {W("exactly when", "only when")} another dispute of the account that was opened, .*?, {W("and", "or")} {W("was not", "was")} withdrawn has the same `reason` {W("and", "or")} is about the same money, {W("whatever", "depending on")} was credited',
     twice),
    (C(129), r'withdrawn and is in state (\d) or (\d) what `DISP-096` gives for one in state (\d)', lambda x, y, z: {int(x), int(y), A.WITHDRAWN} == {k for k in range(12) if A.withdrawn(type('Claim', (), dict(state=k, verdict=A.WITHDRAW)))}
     and int(z) == A.WITHDRAWN and every('aside', lambda c: c['got'] == c['as_'][int(z)])),
    (C(146), r'has a `state` other than (\d) now and had (\d) then .* any of (\d) to (\d) standing for (\d)',
     lambda *g: [int(x) for x in g] == [A.NOTHING, A.NOTHING, A.OPENED, A.WITHDRAWN, A.OPENED]),
    (C(130), r'"is in state (\d)"', lambda x: int(x) == A.WITHDRAWN),
    (C(97), r'every byte from (\d+) on but `state` 0 in state 0 and in states (\d) to (\d);.*?0 in state (\d);.*?states (\d) and (\d) only .*?, (\d) exactly .*?in state (\d) with an answer above '
     r'`amount`; `ANSWER_LATE` only in state (\d) and `ANSWER_ELSEWHERE` only in states (\d) and (\d)', lambda *g: [int(x) for x in g] == [32, 5, 7, 1, 3, 4, 3, 3, 2, 1, 2]),
    (C(98), r'one in state (\d) an .*; one in state (\d) or (\d) an', lambda *g: [int(x) for x in g] == [A.SILENT, A.ANSWERED, A.ANSWERED_PART]),
    (C(102), r'only with bit (\d) of `legs`, bit (\d) of `parts` .* always with bit (\d) of `legs`', lambda *g: (1 << int(g[0]), g[1], 1 << int(g[2])) == (A.FINAL, '0', A.FINAL)),
    (C(104), r'bytes from (\d+) on except in bits (\d) and (\d) of `marks` .* from byte (\d+) on',
     lambda *g: (int(g[0]), int(g[3])) == (32, 32) and (1 << int(g[1]), 1 << int(g[2])) == (A.ANSWER_LATE, A.ANSWER_ELSEWHERE)),
    (C(7), r'`category_code` (\d+) or (\d+)', lambda x, y: (int(x), int(y)) == (18, 19)),
    (C(7), r'(?s)bit (\d) of', lambda b: 1 << int(b) == A.FINAL_COMPLETE),
    ('ENGINE-TICK-060', r'bytes `(\d+)\.\.(\d+)` and (\d+) and bit (\d) of byte (\d+) .* bytes `(\d+)\.\.(\d+)` of CHARGEBACK',
     lambda *g: [int(x) for x in g] == [span('last_cycle_posted')[0], span('not_covered')[1] + 1, span('last_cycle')[0], 6, span('flags')[0], 32, 64]),
    ('WORLD-634', r'number (\d+)', lambda x: draws('p[\'ground\']', x)), ('WORLD-635', r'number (\d+)', lambda x: draws('p[\'charge\']', x)),
    ('WORLD-636', r'number (\d+)', lambda x: draws('', x) and int(x) not in (22, 23)),
    ('WORLD-646', r'kinds (\d+) and (\d+)', lambda x, y: (int(x), int(y)) == (18, 19)),
    ('WORLD-650', r'kinds (\d+) to (\d+) that .* kinds (\d+) to (\d+) of', lambda *g: int(g[0]) == 1 and int(g[1]) + 1 == int(g[2]) and (int(g[2]), int(g[3])) == attacks()),
    *((k, r'kinds (\d+) to (\d+)\b', lambda x, y: (int(x), int(y)) == attacks()) for k in ('WORLD-651', 'WORLD-652', 'PROOF-1470')),
    ('WORLD-653', r'kinds (\d+), (\d+) and (\d+) with', lambda *g: [int(x) for x in g] == [k for k, name in attack_table() if 'repeated' in name]),
    ('WORLD-654', r'bit (\d) \(`FINAL_COMPLETE`\)', lambda b: 1 << int(b) == A.FINAL_COMPLETE),
    ('PROOF-1463', r'`state` from (\d) to (\d)', lambda x, y: (int(x), int(y)) == (A.NO_RIGHT, A.TOO_MUCH)),
    ('PROOF-1475', r'in RB22 bit (\d) of .* other than (\d+) chargeback streams', lambda b, n: 1 << int(b) == A.STAND_IN and int(n) == streams_of_examples()),
    ('PROOF-1489', r'slot (\d+) holds there `posted_balance` (\d+) and slot (\d+) `state` (\d), `credited` ([\d,]+), `ended_day` (\d+) and the first two `left_out` ([\d,]+) each', lambda *g: ends_as(*map(num, g))),
    *((k, r'(?:exit code|exit) (\d+)', lambda x, w=w: int(x) == w) for k, w in EXITS.items()),
    ('ENGINE-TICK-064', r'bytes `(\d+)\.\.(\d+)` and (\d+) and bit (\d) of byte (\d+)', lambda *g: [int(x) for x in g] == [32, 40, 51, 6, span('flags')[0]]),
    ('ENGINE-TICK-065', r'`(\d+)\.\.(\d+)` and none in `(\d+)\.\.(\d+)`', lambda *g: every('post', lambda c: all(c['was'][i] == c['now'][i] for k in (0, 2) for i in range(int(g[k]), int(g[k + 1])))) and [int(x) for x in g] == [0, 32, 40, 48]),
]


def draws(what, number):
    """The Python generator takes what it asks for from the draws of this concern."""
    src = open(check.__file__.replace('_check', '_world'), encoding='utf-8').read()
    return bool(re.search(r'D\(s, %s, [^\n]*\n?[^\n]*\n?[^\n]*%s' % (number, re.escape(what)), src))


def attack_table():
    return [(int(k), name) for k, name in re.findall(r'^\| (\d+) \| `(\w+)` ', prose.DOCS['world'], re.M)]


def attacks():
    ks = [k for k, _ in attack_table()]
    return min(ks), max(ks)


def streams_of_examples():
    return len([s for s in ex.sections() if re.search(r'^Run: ', s, re.M) and re.search(r'^\| Time \| Record', s, re.M)])


def ends_as(ledger, posted, slot, state, credited, ended, left):
    par, recs, _ = ex.records(ex.named(4))                  # the example that PROOF-1488 kills
    m = A.Model(**par)
    for r in recs:
        m.push(r)
    x = m.slots[slot]
    return ledger == 1 + m.A and m.kind(ledger) == 'LEDGER' and m.slots[ledger].posted_balance == posted and [x.state, x.credited, x.ended_day, x.left_out_0, x.left_out_1] == [
        state, credited, ended, left, left]


def whole(k, size, first):
    text = LINES[C(k)]
    r = bytes.fromhex(re.search(r'`([0-9a-f]{100,})`', text)[1])
    return len(r) == first and size == len(A.ORDER(1, 2, 3, 4, 0)) and A.crc(r.ljust(size, bytes(1))) == int(re.search(r'0x(\w+)', text)[1], 16)


def span(f):
    o, n, *_ = FIELDS['APPROVAL'][f]
    return o, o + n - 1


def contest(c, p, q, r, b, w, pc, o):
    if without(c):
        return c['posted']
    s = pick(q, 0, c['asked'] - c['reversed'])
    e = 0 if (c['legs'] >> b & 1) == (w == 'is set') else pick(r, 0, c['posted'] - s)
    return pick(p, c['not_covered'], e if OPS[o](e * pc, s * c['tip']) else 0)


without = lambda c: not (c['response'] == 1 and c['legs'] & 1 or c['legs'] & A.STAND_IN)


def card(R):
    return A.Model(**{**{k: v for k, v in ex.BASE.items() if R >= 23 or k not in ex.OWN}, 'R': R})


def dead_code(R, kind):
    """(reason, operator) of the dead letter that a record of a kind gets."""
    m = card(R)
    r = bytearray(A.ORDER(1, card(23).X0 if R >= 23 else 1, m.P0, 5, m.START_NS))
    r[20:22] = kind.to_bytes(2, 'little')
    m.push(resealed(r))
    return (int.from_bytes(m.dlq[-1][46:48], 'little'), m.dlq[-1][45]) if m.dlq else None


def resealed(r):
    r = bytearray(r)
    r[40:44] = bytes(4)
    r[40:44] = A.crc(bytes(r)).to_bytes(4, 'little')
    return bytes(r)


def takes(reason=2, x=5):
    m = card(23)
    return m.push(A.ORDER(1, m.X0, m.P0, x, m.START_NS, reason, m.Q0 if reason == 1 else 0)) == 'applied'


def zeros(kind):
    """How many bytes at the end of the record have to be zero, the first and the last of them."""
    m, last = card(23), None
    for i in range(127, 63, -1):
        r = bytearray(A.ORDER(1, m.X0, m.P0, 5, m.START_NS) if kind == 18 else A.REPLY(1, m.X0, m.P0, 5, m.START_NS))
        if r[i]:
            break
        r[i] = 1
        if card(23).push(resealed(r)) == 'applied' or i < {18: 77, 19: 72}[kind]:
            break
        last = i
    return [128 - last, last, 127]


def at_x0(one, each):
    m = card(23)
    return m.X0 == one + m.A * (each + m.C + m.N + m.D)


def refunds_of():
    out = []
    for standing in (0, 20_000, 60_000):                    # Moves: the second description of refunds, in chargebacks_money.py
        for refund in (0, 30_000, 45_000, 60_000):
            m = prose.Moves(60_000)
            m.credit(standing)
            before = m.debits
            m.refund(refund)
            m.settle()
            out.append((60_000, standing, refund, m.debits - before))
    return out


def owes(x, y, z, p):
    """What the issuer owes the merchant's bank for a purchase, against Moves, over refunds, chargebacks and answers of several sizes."""
    ok = True
    for refund, credit, asked, answer in itertools.product((0, 10_000), (0, 20_000), (0, 20_000), (None, 0, 5_000)):
        m = prose.Moves(60_000)
        m.credit(credit)
        m.refund(refund)
        m.charge_back(0, 30_000)
        if answer is not None:
            m.end(0, answer)
        m.charge_back(1, asked)
        out = sum(c[0] for c in m.cbs.values())
        ok &= m.bank == pick(z, pick(y, pick(x, m.posted, m.refunds), out), pick(p, m.given_up, m.standing))
    return ok


# -- tables of fields and codes, wherever a line has them ------------------------------------------------------------------------------
def by_name():
    """Readers that follow from the text: `field` (`u32` at byte 4), and N `NAME`."""
    out = []
    for m in re.finditer(r'(?<!record )`(\w+)(\[0\.\.3\])?` \((?:3 × )?`(u\d+)` at bytes? ([\d, and]+)\)', LINES[C(27)]):
        offs = re.findall(r'\d+', m[4])
        names = [m[1]] if not m[2] else [f'{m[1]}_{i}' for i in range(3)]
        for k, name in enumerate(names):
            pat = re.escape(m[0][:m[0].index(' at byte')]) + r' at bytes? ' + r'(?:\d+(?:, | and )){%d}' % k + r'(\d+)'
            out.append((C(27), pat, lambda o, name=name, t=m[3]: FIELDS['CHARGEBACK'][name][:2] == (int(o), SIZE[t])))
    for line, names in ((C(29), CODES),):
        out += [(line, rf'(\d) `{k}`', lambda x, k=k: int(x) == MODEL_CODES[k]) for k in names]
    return out


def notices(name, pattern, check, text):
    m = re.search(pattern, text)
    if not m:
        return True
    try:
        return not check(*m.groups())
    except (KeyError, ValueError, TypeError, AssertionError, IndexError, A.Refused):
        return True


FORMS = [(r'(?:`R`|version)(?: of the manifest)? is (\d+) or higher', 23), (r'(?:`R`|version)(?: of the manifest)? is (\d+) or lower', 22), (r'versions? below (\d+)', 23), (r'version above (\d+)', 23),
         (r'(?:`R`|version)(?: of the manifest)? is (?:not )?(\d+)(?=[,:]| and|$)', 23), (r'(?:for|has|of) (?:rules )?version (\d+)', (11, 22, 23)), (r'`R = (\d+)`', 23)]


def versions():
    """The versions that the conditions name, and the end at 22 of every line that another file gives up here."""
    ok, tried, missed, head = True, 0, [], 0
    for name, text in LINES.items():
        head += bool(re.match(r'(?:Where|If|When|While)[^,]*\b2[23]\b', text))
        for pattern, want in FORMS:
            for m in re.finditer(pattern, text):
                tried += 1
                want_ = want if isinstance(want, tuple) else (want,)
                if int(m[1]) not in want_:
                    ok = False
                    print('WRONG version', name, m[0])
                if int(m[1]) + 1 in want_ and int(m[1]) != 22:
                    missed.append((name, m[0]))
    design = prose.DOCS['design']
    ended = re.search(r'\n[^\n]*`LIFE-008`, `LIFE-054`[^\n]*', design)[0]
    names, open_ = re.findall(r'`((?:LIFE|SETTLE|DISP|INTEREST)-\d+)`', ended), []
    for area, f in (('rules', x) for x in sorted(os.listdir(os.path.join(eleven.LEAF, 'rules'))) if x.endswith('-specs.md')):
        for n, t in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-RULES-(\S+?)\*\* — (.*)$', eleven.read(area, f), re.M):
            if n in names:
                names.remove(n)
                open_ += [n] if not re.match(r'[^,]*(?:to 22|22 or lower)\b', t) else []
    print(f'versions in conditions: {tried}, changed one at a time, not noticed: {len(missed)}', *missed[:5])
    print('lines that the design says end at version 22: without that end', open_ or 'none', '; not found', names or 'none')
    return ok and not open_ and not names


# What a line of another file that is cited here speaks of: a wrong number lands on a line that does not, or on none.
CITED = {
    'DISP-047': 'the code of the first of these findings', 'DISP-036': 'lay out the AUTH, LEDGER, STATEMENT and APPROVAL slots', 'DISP-042': 'results from this order', 'DISP-052': 'take as *left*',
    'DISP-053': 'set `disputed` to the lesser', 'DISP-061': '`verdict` of 1', 'DISP-062': '`verdict` of 2 or 3', 'DISP-079': 'take `E(j, t)`', 'DISP-084': 'take `T(i, t)`',
    'DISP-096': 'take as *set aside*', 'DISP-097': 'running cycle is charged', 'DISP-098': 'running cycle is free', 'DISP-102': 'full-balance test',
    'DISP-108': 'shows a cut statement as text', 'DISP-113': '`LEDGER.posted_balance` shall equal', 'DISP-114': '`STATEMENT.new_balance` of', 'DISP-115': '`LEDGER.posted_balance` shall equal',
    'DISP-116': 'bytes 32 to 39 of every DISPUTE slot', 'DISP-118': 'the past-due mark', 'DISP-121': 'past-due mark of a cycle', 'DISP-122': '`interest_sum` of every cut statement',
    'DISP-124': 'each DISPUTE slot shall be one', 'DISP-126': 'the sum of `disputed` over the open', 'DISP-133': 'the bytes of one table', 'DISP-134': 'the ingress before',
    'ENGINE-TICK-053': 'leave the slot table', 'ENGINE-TICK-054': 'change no byte outside those', 'LIFE-008': 'bit 0 of `APPROVAL.flags`', 'LIFE-054': '`APPROVAL.parts`',
    'LIFE-079': 'posts an amount to an approval', 'LIFE-105': '`APPROVAL.state` (`u8` at byte 48) 5', 'LIFE-112': 'every accepted `CLEARING` record', 'SWITCH-037': 'a version other than its run parameter',
    'PROOF-1478': 'runs a chargeback stream', 'PROOF-1482': 'the records of `disputes`', 'PROOF-1488': 'one kill run', 'PROOF-1489': 'the kill run of'}

CUE = {'DISP-097': '`DISP-098`', 'DISP-114': 'new_balance', 'DISP-115': 'posted_balance', 'DISP-116': 'the bytes that', 'DISP-122': 'sums of interest', 'DISP-134': 'the ingress before',
       'ENGINE-TICK-054': 'leaves open', 'PROOF-1489': 'six values'}    # and what the line that cites it speaks of, where two neighbours are alike


def cites():
    ok, tried, missed, texts = True, 0, [], {}
    for at, d, fs in os.walk(eleven.LEAF):
        for f in fs:
            if f.endswith('-specs.md'):
                texts.update(re.findall(r'^- \[.\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+)\*\* — (.*)$', open(os.path.join(at, f), encoding='utf-8').read(), re.M))
    fits = lambda n, others, by: n in CITED and CUE.get(n, '') in by and CITED[n] in texts.get(n, '') and n not in others
    for name, text in LINES.items():
        named = [n for n in re.findall(r'`([A-Z][A-Z-]*-\d+)`', text) if not n.startswith('CHARGEBACK')]
        for k, n in enumerate(named):
            tried += 1
            others = named[:k] + named[k + 1:]
            stem, i = n.rsplit('-', 1)
            if not fits(n, [], text):
                ok = False
                print('WRONG', name, 'cites', n)
            other = f'{stem}-{int(i) + 1:0{len(i)}}'
            if fits(other, others, text):
                missed.append((name, n, other))
    print(f'lines of other files that are cited: {tried}, changed one at a time, not noticed: {len(missed)}', *missed)
    return ok


def lines():
    ok, tried, missed, read = True, 0, [], collections.defaultdict(set)
    for name, pattern, check in READ:
        text = LINES[name]
        m = re.search(pattern, text)
        if not m or notices(name, pattern, check, text):
            print('WRONG', name, m.groups() if m else 'not read by its pattern: ' + pattern[:80])
            ok = False
            continue
        for i in range(1, len(m.groups()) + 1):
            was, (lo, hi) = m[i], m.span(i)
            read[name].add((lo, hi))
            other = f'{num(was) + 1:,}' if re.fullmatch(r'[\d,]+', was) else OTHER.get(was, 'something else')
            tried += 1
            if not notices(name, pattern, check, text[:lo] + other + text[hi:]):
                missed.append((name, i, was, other))
    print(f'lines read: {len(read)}; values and words read: {tried}; changed one at a time, not noticed: {len(missed)}', *missed[:20])
    left = {}
    for name, text in LINES.items():
        hidden = re.sub(r'`[A-Z][A-Z-]*-\d+`|`R` is \d+|version \d+|\bVB?I?\d+|DV\d+|`R = \d+`|`0x\w+`|`\d{20,}\w*`|versions? below \d+|§\d+(?:\.\d+)?|(?:`R`|version|`rules_version`)(?: of the manifest)?(?: is| =) ?\d+|`rules_version = \d+`|version (?:above|below) \d+|section \d+(?:\.\d+)?', lambda m: ' ' * len(m[0]), text)
        rest = [m[0] for m in re.finditer(r'(?<![\w^])\d[\d,]*(?!\w)', hidden) if not any(lo <= m.start() < hi for lo, hi in read[name])]
        if [x for x in rest if x not in ('0', '1')]:
            left[name] = rest
    print(f'lines with a number above 1 that no pattern reads: {len(left)} of {len(LINES)}:', *(f"{k.replace('CHARGEBACK', 'CB')} ({' '.join(v)})" for k, v in left.items()))
    words, open_ = r'\b(?:before|after|less|plus|at most|at least|above|below|clear|set|open|ended|first|last|lesser|greater|exactly when|not|no|and|or)\b|(?<= )[<>]=?(?= )', collections.Counter()
    some = [name for name in read if read[name]]
    for name in some:                                       # a line that is read is not read whole: how much of it stays unread
        text = re.sub(r'^Where[^,]*,|\(`(?:CHARGEBACK|DISP)-\d+`\)', lambda m: ' ' * len(m[0]), LINES[name])
        open_[name] = len([m for m in re.finditer(words, text) if not any(lo <= m.start() < hi for lo, hi in read[name])])
    print(f'lines that no pattern reads at all: {len(LINES) - len(some)}; words that decide in the lines read, taken by no pattern: {sum(open_.values())} in {sum(map(bool, open_.values()))} lines')
    return ok and not missed


# -- the design, the decision and the titles of the examples ---------------------------------------------------------------------------
def known_names():
    """Every field, bit, setting and code that a document of version 23 may write between backticks: all that some requirement line has."""
    text = ' '.join(eleven.read(*w) for w in (('rules', f) for f in (
        'chargebacks-specs.md', 'disputes-specs.md', 'interest-specs.md', 'approval-parts-specs.md', 'approval-life-specs.md', 'rules-specs.md', 'limit-specs.md')
        if os.path.exists(os.path.join(eleven.LEAF, 'rules', f)))) + eleven.read('world', 'world-specs.md') + prose.DOCS['world']
    return set(re.findall(r'\w+', text))


is_ = lambda *want: lambda *got: tuple(int(x) for x in got) == want
SEND, ANSWER, TIP, HOLD = (ex.BASE[k] for k in ('SEND_DAYS', 'ANSWER_DAYS', 'TIP_PERCENT', 'HOLD_DAYS'))
MOST = limits('ANSWER_DAYS')[1]
SAID = [                                                    # (pattern in the design or the decision, what it has to say)
    (r'`SEND_DAYS`, days to send an order .*\| (\d+) \|', is_(SEND)), (r'`ANSWER_DAYS`, days to answer it .*\| (\d+) \|', is_(ANSWER)),
    (r'`TIP_PERCENT`, .*\| (\d+) \|', is_(TIP)), (r'\| (\d+) and (\d+) days \(HR-B2, HR-B3\)', is_(SEND, ANSWER)),
    (r'Days to send an order \| (\d+) ', is_(SEND)), (r'Days to answer it \| (\d+) ', is_(ANSWER)),
    (r'How long has the issuer\? \| (\d+) days', is_(SEND)), (r"merchant's bank\? \| (\d+) days, at most (\d+)\.", is_(ANSWER, MOST)),
    (r'Why at most (\d+) days', is_(MOST)), (r'open for (\d+) days or fewer', is_(MOST)), (r'with at most (\d+) days to answer', is_(MOST)),
    (r'at least (\d+) days apart', is_(28)), (r'closer than (\d+) days', is_(28)), (r'due days (\d+) days apart', is_(28)),
    (r'approval for (\d+) days, or (\d+) for an estimate', is_(HOLD, 30)), (r'Manual 2\.8: (\d+) days of protection for an estimate', is_(30)),
    (r'General rules 6\.2\.3: .*? within (\d+) days of .*? more than (\d+) days', is_(60, 60)), (r'at most (\d+) days an issuer may not', is_(90)),    # 1026.13(c)(2)
    (r'tip of up to (\d+)%', is_(TIP)), (r'excess up to (\d+)%', is_(TIP)), (r'\| up to (\d+)%', is_(TIP)), (r'for the (\d+)%, and', is_(TIP)), (r'\| (\d+)% above \|', is_(TIP)),
    (r'\d,000 at ([\d]+)\.(\d+)%', is_(24, 99)), (r'`legs`: bit (\d) order, bit (\d) answer', lambda x, y: (1 << int(x), 1 << int(y)) == (A.SENT, A.REPLIED)),
    (r'bit (\d) `ANSWER_LATE`, bit (\d) `ANSWER_ABOVE`, bit (\d) `ANSWER_ELSEWHERE`, bit (\d) `AFTER_TEST`', is_(0, 1, 2, 3)),
    (r'with bit (\d) of `legs` the order waits', is_(0)), (r', bit (\d) \| `FINAL_COMPLETE`', is_(6)), (r'Bits (\d) to (\d) and (\d) stay zero', is_(3, 5, 7)),
    (r'[Bb]it (\d) of `legs` for a reported', is_(2)), (r'sets bit (\d) of `legs`', is_(2)), (r'a `flags` of (\d+) is the rule', is_(A.FINAL_COMPLETE)),
    (r'the (issuer|cardholder|merchant) bears', lambda who: who == 'issuer'),    # the loss of an order that is late, and of an answer (HR-B8)
]
ALL = r'\b\d[\d,.]*(?=%| days\b| and \d+ days\b)|(?<=\b[Bb]it )\d|(?<=\b[Bb]its )\d'    # what the patterns above have to cover


def rule_numbers(text):
    """Rule numbers beside a requirement line in one sentence have to stand in the source of one of the lines that the paragraph names."""
    bad, n = [], 0
    for par in re.split(r'\n\s*\n|\n(?=[-|\d])', text):
        have = ' '.join(SOURCE.get(k, '') for k in re.findall(r'CHARGEBACK-\d+', par))
        for said in re.findall(r'(?:Manual|Overview|omment|1026\.)[^|]*?(?=[a-z]{4}|\||$|\. )', par) if have else ():
            for x in re.findall(r'13\([a-z]\)(?:\(\d\))?(?:-\d)?|(?<![\d.])\d\.\d+(?:\.\d+)*', said):
                n += 1
                if not re.search(r'(?<![\d.])' + re.escape(x) + r'(?![\d(.-]*\d)', have):
                    bad.append((x, par.strip()[:60]))
    return n, bad


def design():
    ok, tried, missed = True, 0, []
    names = known_names()
    for doc in ('design', 'decision', 'examples', 'engine', 'proof'):
        unknown = sorted({w for w in re.findall(r'`([a-z][a-z0-9]*(?:_[a-z0-9]+)+)`', prose.DOCS[doc]) if w not in names})
        unknown = [w for w in unknown if not re.fullmatch('left_(of|out)_\\d', w) and w not in ('apply_version', 'byte_name', 'unchecked_change', 'approval_flags')]
        ok &= not unknown
        print(f'{doc}: fields and settings between backticks that no requirement line has:', *(unknown or ['none']))
    for doc in ('design', 'decision'):
        text = prose.DOCS[doc]
        covered = set()
        for pattern, right in SAID:
            for m in re.finditer(pattern, text):
                covered.update(x for k in range(1, len(m.groups()) + 1) for x in range(*m.span(k)))
                if not right(*m.groups()):
                    ok = False
                    print('WRONG', doc, m[0])
                for k, x in enumerate(m.groups()):
                    tried += 1
                    other = [*m.groups()[:k], str(int(x) + 1) if x.isdigit() else 'cardholder', *m.groups()[k + 1:]]
                    missed += [(m[0], x)] if right(*other) else []
        unread = [text[max(0, m.start() - 40):m.end() + 10] for m in re.finditer(ALL, text) if m.start() not in covered]
        ok &= not unread
        print(f'{doc}: days, percents and bits that no pattern reads:', *(unread or ['none']))
        n, bad = rule_numbers(text)
        print(f'{doc}: rule numbers beside a requirement line: {n}, not in the source of any line of the paragraph: {len(bad)}', *bad)
        ok &= not bad
    # a title promises something about the events of its example
    promises = {r'\banswer': r'\| answer\b', r'silence': r'\| chargeback', r'\bdeni': r'denied', r'withdrawn': r'withdrawn', r'refus': r'chargeback',
                r'disput|\bclaim (?:that was|for)': r'claim \d|dispute \d', r'stand-in': r'stand-in', r'restart': r'restart|process ends', r'reversed|taken back': r'reversal',
                r'missing TICK': r'No TICK', r'payment|\bpaid\b': r'payment|not_covered|paid'}
    for s in ex.sections():
        title, body = s.split('\n', 1)
        rows = '\n'.join(l for l in body.split('\n') if l.startswith(('|', 'Run:')))
        for word, need in promises.items():
            if re.search(word, title, re.I):
                tried += 1
                there = re.search(need, rows, re.I)
                if not there or word == 'silence' and not re.search(r'^\| \d+ \| 2 ', body, re.M):
                    ok = False
                    print('WRONG title', title, 'has nothing for', word)
    print(f'values in the sentences and words in titles: {tried}, changed one at a time, not noticed: {len(missed)}', *missed)
    return ok


if __name__ == '__main__':
    gather()
    print({k: len(v) for k, v in CASES.items()})
    READ += by_name()
    good = lines() and cites() and versions()
    sys.exit(not (design() and good))
