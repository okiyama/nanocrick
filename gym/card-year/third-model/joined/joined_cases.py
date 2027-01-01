"""Cases in which rules of several versions meet, worked by hand from the requirement lines: played(make) -> [(case, values, mismatches)].

  interest_*   version 8: interest on a purchase that the network approved, whole and in two parts, the first before the advice
  refund_*     version 9: a refund before and after the close that charges interest, and one late step that does all of it
  refused      version 10: a refused request, then a reversal, a refund and a clearing that name it
  mark         version 17: which requests in time mark a block of the network's approvals
  late_yes     version 20: the issuer's late yes beside points, ceilings and reach
  silence_*    version 21: sixteen dead letters in a row, and fifteen
  claims_*     versions 12 to 21: what a claim tells a sender without the key

A row of a case is (time, record or records, what comes of each) or (time, state).  The TICKs stand at every full hour, but for a gap that
a case names, and a CHECKPOINT after each one at 00:00.  Amounts are cents; accounts, requests and refunds count from 0."""
import datetime
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, '..', 'front-of-path')]
import evidence_a
from joined_a import CARD, F, Model as Geometry, number, seal

HOUR, NEVER, MOST = 3_600 * 10**9, 2**32 - 1, 99_999_999
RUN = dict(A=2, START_DAY=21_184, N=4, I=4, F=0, D=0, LATE_FEE_FIRST=0, LATE_FEE_REPEAT=0)
CHIP, CONTACTLESS, KEYED, ONLINE = (1, 1), (2, 1), (4, 0), (6, 0)                          # entry_mode, evidence
DROPPED, EMITTED, DEAD = 'dropped', 'emitted', 'dead letter 11'
ENTRY_OFF = dict(ENTRY_MAX_SWIPED=0, ENTRY_MAX_KEYED=0, ENTRY_MAX_ON_FILE=0, ENTRY_MAX_ONLINE=0, ENTRY_POINTS=0)


def ns(text):
    """'1 Jan 09:30' of 2028, or '31 Dec 23:00' of the day before the range."""
    t = datetime.datetime.strptime(('2027 ' if 'Dec' in text else '2028 ') + text, '%Y %d %b %H:%M:%S' if text.count(':') == 2 else '%Y %d %b %H:%M')
    return int(t.replace(tzinfo=datetime.timezone.utc).timestamp()) * 10**9


class Records:
    """The records of a run by the names that the cases use."""

    def __init__(self, par):
        self.g = Geometry(**{k: v for k, v in par.items() if k not in ('PRIOR_R', 'PRIOR_TAG', 'CHANGE_EPOCH')})
        self.R, self.I = self.g.R, self.g.I

    def rec(self, kind, slot, x, body=b'', second=0):
        r = slot.to_bytes(4, 'little') + kind.to_bytes(2, 'little') + b'\1\xA0' + x.to_bytes(8, 'little') + second.to_bytes(8, 'little')
        return bytes(16) + r + bytes(4) + b'\1' + bytes(19) + body.ljust(64, b'\0')

    def owner(self, a, cls):
        """The number of a class of account a: that of version 12 by the account, that of version 21 as if 777 and the account were drawn."""
        return number(cls, 1 + a % self.I, 777 + a if self.R >= 21 else a // self.I) if cls or self.R >= 21 else 0

    def open(self, a, limit, day, rate=0):
        return self.rec(1, 1 + a, limit, bytes((day, 0)) + rate.to_bytes(2, 'little'), self.owner(a, 0) if self.R >= 21 else 0)

    def body(self, a, n):
        return (1 + a).to_bytes(4, 'little') + (self.g.P0 + a * self.g.N + n).to_bytes(4, 'little') + (77).to_bytes(4, 'little') \
            + (5_411).to_bytes(2, 'little') + (1 + a % self.I).to_bytes(2, 'little')

    def ask(self, a, n, x, shown=CHIP, ms=0, cls=0, wrong=False, unknown=False, mark=(0, 0)):
        """The two legs of a request; unknown: with a number that nobody has; mark: its kind and first of version 13."""
        out = []
        for kind in 2, 3:
            app = self.g.P0 + a * self.g.N + n
            r = bytearray(self.rec(kind, 1 + a if kind == 2 else app, x, self.body(a, n) + (ms.to_bytes(4, 'little') if self.R >= 6 else b''),
                                   self.owner(a, cls)))
            if self.R >= 10:
                r[84:86], r[97], r[98:100] = bytes(shown), mark[0], mark[1].to_bytes(2, 'little')
                if shown[1] & 1:
                    r[88:96] = evidence_a.value(bytes(r))   # made for the resolved record
                    r[95] ^= wrong
            if self.R >= 21:
                r[16:20], r[64:68], r[68:72] = bytes(4), bytes(4), n.to_bytes(4, 'little')
                if unknown:
                    r[32:40] = number(cls, 1 + a % self.I, 55_555_555).to_bytes(8, 'little')
            out.append(bytes(r))
        return out

    def on_approval(self, kind, a, n, x, tail=b''):
        return self.rec(kind, self.g.P0 + a * self.g.N + n, x, self.body(a, n) + tail)

    def clear(self, a, n, x, part=0, more=0): return self.on_approval(4, a, n, x, bytes((part, more)))
    def advice(self, a, n, x): return self.on_approval(7, a, n, x)
    def reversal(self, a, n, x): return self.on_approval(8, a, n, x)
    def late(self, a, n, x): return self.rec(17, 1 + a, x, self.body(a, n) + (9_000).to_bytes(4, 'little'))
    def refund(self, a, k, n, x):                           # n None: it names no purchase
        body = self.body(a, n or 0)
        return self.rec(11, self.g.Q0 + a * self.g.F + k, x, body if n is not None else body[:4] + bytes(4) + body[8:])

    def offer(self, a, kind, rate, least, window, further):
        return self.rec(16, self.g.O0 + a, least, (1 + a).to_bytes(4, 'little') + bytes((kind, window)) + rate.to_bytes(2, 'little') + bytes((further,)))

    def claim(self, a, k, n, x, day, shown, part=0, reason=3):                               # day 1 is the first day of the run
        return self.rec(9, self.g.D0 + a * self.g.D + k, x, self.body(a, n)[:8] + bytes((reason, part, shown, 0)) + (self.g.START_DAY + day - 1).to_bytes(4, 'little'))

    def verdict(self, a, k, x, which=1): return self.rec(10, self.g.D0 + a * self.g.D + k, x, (1 + a).to_bytes(4, 'little') + bytes(4) + bytes((which,)))
    def place(self, a, n): return self.g.M0 + a * (self.g.PLACES + 1) + min(n, self.g.PLACES) if self.R >= 15 else self.g.L0 + a
    def pay(self, a, n, x): return self.rec(5, self.place(a, n), x, (1 + a).to_bytes(4, 'little') + n.to_bytes(2, 'little'))
    def bounce(self, a, n, x, paid): return self.rec(20, self.place(a, n), x, (1 + a).to_bytes(4, 'little') + n.to_bytes(4, 'little') + (paid if isinstance(paid, int) else ns(paid)).to_bytes(8, 'little'))
    def ask_payout(self, a): return self.rec(14, self.g.Y0 + a * self.g.Y, 1, (1 + a).to_bytes(4, 'little'))
    def take_back(self, a, k, x, why): return self.rec(15, self.g.Q0 + a * self.g.F + k, x, (1 + a).to_bytes(4, 'little') + bytes((why,)))
    def buy(self, a, n, x): return [*self.ask(a, n, x), self.clear(a, n, x)]

    def issue(self, a, cls, kind, last, limit=MOST, merchant=0):
        return self.rec(12, 1 + a, limit, bytes((1, kind, last, 0)) + merchant.to_bytes(4, 'little'), self.owner(a, cls))

    def end(self, a, cls): return self.rec(12, 1 + a, MOST, b'\2', self.owner(a, cls))


def play(make, case):
    """-> (values compared, mismatches)"""
    par, quiet, rows = case
    par = {**RUN, **par}
    m, k, count, err = make(par), Records(par), 0, []
    g = k.g

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'text', want))

    def value(kind, a, name, n=0):
        h = {'WORLD': 0, 'AUTH': 1 + a, 'LEDGER': g.L0 + a, 'STATEMENT': g.S0 + a * g.C + n, 'APPROVAL': g.P0 + a * g.N + n, 'REFUND': g.Q0 + a * g.F + n,
         'OFFER': g.O0 + a, 'OFFER_STATEMENT': g.Z0 + a * g.C + n,
             'DISPUTE': g.D0 + a * g.D + n, 'PAYOUT': g.Y0 + a * g.Y + n,
             'PAYMENT': g.M0 + a * (g.PLACES + 1) + n}[kind]
        if name in ('standin_block', 'standin_count'):
            b = m.slot(h)[38]
            return b >> 5 if name == 'standin_block' else b & 31
        o, w, signed = F[kind][name]
        return int.from_bytes(m.slot(h)[o:o + w], 'little', signed=bool(signed))

    def statement(a, c):
        back = sum(value('REFUND', a, 'refund_amount', z) for z in range(g.F) if value('REFUND', a, 'state', z) and value('REFUND', a, 'credited_cycle', z) == c)
        q = value('STATEMENT', a, 'interest_sum', c)
        return tuple(value('STATEMENT', a, f, c) for f in ('purchases',)) + (back, q, m.texts(a)[c][2]) \
            + tuple(value('STATEMENT', a, f, c) for f in ('new_balance', 'minimum_due', 'flags'))
    at, epoch = g.START_NS, 0

    def steps(until):
        nonlocal at, epoch
        while at <= min(until, g.END_NS):
            if not (quiet and ns(quiet[0]) < at < ns(quiet[1])):
                m.push(seal(bytes(8) + at.to_bytes(8, 'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83)))
                if at % (24 * HOUR) == 0:
                    epoch += 1
                    m.push(seal(epoch.to_bytes(8, 'little') + at.to_bytes(8, 'little') + bytes(6) + b'\xFF' + bytes(21) + b'\1' + bytes(83)))
            at += HOUR
    for i, (when, what, *out) in enumerate(rows):
        t = ns(when)
        steps(t)
        if isinstance(what, dict):
            for key, want in what.items():
                cmp((i, when, *key), statement(*key[1:]) if key[0] == 'S' else (len(m.egress), len(m.dlq))[key[0] == 'dead letters'] if len(key) == 1
                    else value(*key), want)
            continue
        recs = what(k)
        recs = recs if isinstance(recs, list) else [recs]
        for j, r in enumerate(recs):
            before = len(m.egress), len(m.dlq), bytes(m.t[64:64 * (1 + g.A)])
            m.push(seal(r[:8] + t.to_bytes(8, 'little') + r[16:]))
            sent, dead = len(m.egress) - before[0], len(m.dlq) - before[1]
            got = 'dead letter %d' % int.from_bytes(m.dlq[-1][46:48], 'little') if dead else EMITTED if sent else DROPPED
            cmp((i, when, j), got, out[0] if out[0] != EMITTED or j == 0 else DROPPED)
            if out[1:] == ['no byte of AUTH']:
                cmp((i, when, j, 'AUTH'), bytes(m.t[64:64 * (1 + g.A)]) == before[2], True)
    steps(g.END_NS)
    return count, err


OPENED = '31 Dec 23:00', lambda k: k.open(0, 100_000, 1, 3_650), DROPPED
LATE_20 = lambda n, x: lambda k: k.ask(0, n, x, ms=NEVER)
S0, S1, S2 = ('S', 0, 0), ('S', 0, 1), ('S', 0, 2)          # purchases, refunds, sum, interest, new balance, minimum, flags
A0, P = ('AUTH', 0), lambda f, n=0: ('APPROVAL', 0, f, n)

CASES = {
    'interest_on_the_networks_approval': (dict(R=8, DAYS=60), None, [
        OPENED,
        ('1 Jan 09:30', LATE_20(0, 20_000), EMITTED),
        ('1 Jan 10:30', {P('response'): 6, P('state'): 0, P('hold'): 0}),
        ('1 Jan 12:20', lambda k: k.advice(0, 0, 20_000), DROPPED),
        ('1 Jan 13:30', {P('state'): 1, P('hold'): 20_000}),
        ('1 Jan 15:15', lambda k: k.clear(0, 0, 20_000), DROPPED),
        ('1 Jan 16:30', {P('state'): 2, P('hold'): 0, P('posted'): 20_000, P('flags'): 0}),
        ('25 Jan 00:30', {('LEDGER', 0, 'interest_sum'): 460_000}),
        ('2 Feb 00:30', {S0: (20_000, 0, 0, 0, 20_000, 2_500, 0), S1: (0, 0, 620_000, 620, 20_620, 2_500, 3)})]),
    'interest_on_a_part_before_the_advice': (dict(R=8, DAYS=60), None, [
        OPENED,
        ('1 Jan 12:00', LATE_20(0, 20_000), EMITTED),
        ('1 Jan 13:30', {P('response'): 6}),
        ('1 Jan 15:15', lambda k: k.clear(0, 0, 12_000, 0, 1), DROPPED),
        ('1 Jan 16:30', {P('state'): 2, P('flags'): 1, P('hold'): 0, P('posted'): 12_000}),
        ('3 Jan 12:00', lambda k: k.advice(0, 0, 20_000), DROPPED),
        ('3 Jan 13:30', {P('state'): 2, P('flags'): 1, P('hold'): 0, P('legs'): 1 + 2 + 4}),
        ('10 Jan 15:15', lambda k: k.clear(0, 0, 8_000, 1), DROPPED),
        ('10 Jan 16:30', {P('flags'): 5, P('posted'): 20_000}),
        ('25 Jan 00:30', {('LEDGER', 0, 'interest_sum'): 396_000}),
        ('2 Feb 00:30', {S0: (12_000, 0, 0, 0, 12_000, 2_500, 0), S1: (8_000, 0, 556_000, 556, 20_556, 2_500, 3)})]),
    'refund_before_the_close': (dict(R=9, DAYS=60, F=4), None, [
        OPENED,
        ('1 Jan 09:30', lambda k: k.buy(0, 0, 60_000), EMITTED),
        ('30 Jan 10:20', lambda k: k.refund(0, 0, 0, 20_000), DROPPED),
        ('30 Jan 11:30', {('REFUND', 0, 'new_part'): 0, ('REFUND', 0, 'marks'): 4}),
        ('2 Feb 00:30', {S0: (60_000, 0, 0, 0, 60_000, 2_500, 0), S1: (0, 20_000, 1_800_000, 1_800, 41_800, 2_500, 3)})]),
    'refund_after_the_close': (dict(R=9, DAYS=91, F=4), None, [
        OPENED,
        ('1 Jan 09:30', lambda k: k.buy(0, 0, 60_000), EMITTED),
        ('10 Feb 10:20', lambda k: k.refund(0, 0, 0, 20_000), DROPPED),
        ('2 Mar 00:30', {S0: (60_000, 0, 0, 0, 60_000, 2_500, 0), S1: (0, 0, 1_860_000, 1_860, 61_860, 2_500, 3),
                         S2: (0, 20_000, 1_373_940, 1_373, 43_233, 2_500, 3)})]),
    'refund_in_one_late_step_over_the_close': (dict(R=9, DAYS=91, F=4), ('30 Jan 12:00', '4 Feb 06:00'), [
        OPENED,
        ('1 Jan 09:30', lambda k: k.buy(0, 0, 60_000), EMITTED),
        ('31 Jan 12:20', lambda k: k.buy(0, 1, 20_000), EMITTED),
        ('3 Feb 15:20', lambda k: k.refund(0, 0, 1, 20_000), DROPPED),
        ('2 Mar 00:30', {S0: (60_000, 0, 0, 0, 60_000, 2_500, 0), S1: (20_000, 20_000, 1_860_000, 1_860, 61_860, 2_500, 3),
                         S2: (0, 0, 1_793_940, 1_793, 63_653, 2_500, 0)})]),
    'refused': (dict(R=10, DAYS=31, F=4), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 100_000, 15), DROPPED),
        ('1 Jan 09:30', lambda k: k.ask(0, 0, 5_000, wrong=True), DEAD, 'no byte of AUTH'),
        ('1 Jan 09:40', {P('legs'): 0, P('response'): 0}),
        ('1 Jan 09:45', lambda k: k.ask(0, 1, 100), EMITTED),
        ('1 Jan 10:30', {P('response'): 15, P('legs'): 0, P('state'): 0, ('LEDGER', 0, 'posted_balance'): 0}),
        ('1 Jan 11:20', lambda k: k.reversal(0, 0, 5_000), DROPPED),
        ('1 Jan 12:10', {P('legs'): 32, P('reversed_amount'): 5_000, P('state'): 0, P('hold'): 0, (*A0, 'open_to_buy'): 99_900}),
        ('1 Jan 12:20', lambda k: k.refund(0, 0, 0, 5_000), DROPPED),
        ('1 Jan 13:10', {('LEDGER', 0, 'posted_balance'): -5_000, ('REFUND', 0, 'state'): 1, ('REFUND', 0, 'marks'): 2, ('REFUND', 0, 'new_part'): 0}),
        ('1 Jan 13:20', lambda k: k.clear(0, 0, 5_000), DROPPED),
        ('1 Jan 14:10', {('LEDGER', 0, 'posted_balance'): 0, P('flags'): 1, P('posted'): 5_000, ('REFUND', 0, 'state'): 1, ('REFUND', 0, 'marks'): 2,
                         ('REFUND', 0, 'new_part'): 0})]),
    'mark': (dict(R=17, DAYS=31, N=20), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 100_000, 15), DROPPED),
        ('31 Dec 23:10', lambda k: [k.issue(0, 1, 1, 3), k.end(0, 1), k.issue(0, 3, 4, 3, 10_000)], DROPPED),
        ('1 Jan 09:30', lambda k: k.ask(0, 0, 100, ms=NEVER), EMITTED),
        ('1 Jan 09:31', {(*A0, 'standin_block'): 1, (*A0, 'decision_log'): 0x6}),
        ('1 Jan 09:32', lambda k: k.ask(0, 1, 100, CONTACTLESS, cls=1), DROPPED),
        ('1 Jan 09:33', {(*A0, 'standin_block'): 1, (*A0, 'decision_log'): 0x96}),
        ('1 Jan 09:34', lambda k: k.ask(0, 2, 5_000, ONLINE, ms=NEVER, cls=CARD), DROPPED),
        ('1 Jan 09:35', {(*A0, 'standin_block'): 1, (*A0, 'decision_log'): 0x796, (*A0, 'holds_window'): 0, (*A0, 'card_left'): 10_000}),
        ('1 Jan 09:36', lambda k: k.late(0, 2, 5_000), DROPPED, 'no byte of AUTH'),
        ('1 Jan 09:37', lambda k: k.ask(0, 3, 100), EMITTED),
        ('1 Jan 09:38', {(*A0, 'standin_block'): 5, (*A0, 'decision_log'): 0x1796})]),
    'late_yes': (dict(R=20, DAYS=31, N=40, ENTRY_MAX_KEYED=10_000, ENTRY_POINTS=1, STANDIN_MAX_AMOUNT=50_000), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED),
        ('1 Jan 09:30', lambda k: k.ask(0, 0, 100, KEYED), EMITTED),
        *(('1 Jan 09:3%d' % n, lambda k, n=n: k.ask(0, n, 100), EMITTED) for n in range(1, 5)),
        ('1 Jan 10:10', {(*A0, 'network_next'): 5, (*A0, 'window_base'): 5, (*A0, 'entry_points'): 1}),
        ('1 Jan 10:15', lambda k: k.ask(0, 5, 40_000, KEYED), DROPPED),
        ('1 Jan 10:16', {(*A0, 'decision_log'): 0xB, (*A0, 'entry_points'): 1}),
        ('1 Jan 10:20', lambda k: k.ask(0, 6, 40_000, KEYED, ms=NEVER), EMITTED),
        ('1 Jan 10:21', {(*A0, 'decision_log'): 0x6B, (*A0, 'entry_points'): 1, (*A0, 'standin_sum'): 40_000, (*A0, 'network_next'): 7,
                         (*A0, 'holds_window'): 0}),
        ('1 Jan 10:25', lambda k: k.late(0, 6, 40_000), DROPPED),
        ('1 Jan 10:26', {(*A0, 'decision_log'): 0xCB, (*A0, 'entry_points'): 1, (*A0, 'holds_window'): 40_000}),
        ('1 Jan 10:30', lambda k: k.ask(0, 23, 100, KEYED, ms=NEVER), DROPPED, 'no byte of AUTH'),
        ('1 Jan 10:31', {P('legs', 23): 1, ('dead letters',): 0}),
        ('1 Jan 10:35', lambda k: k.late(0, 23, 100), DROPPED, 'no byte of AUTH'),
        ('1 Jan 11:10', {P('state', 6): 1, P('response', 6): 12, P('hold', 6): 40_000, P('state', 23): 0, P('response', 23): 0}),
        ('1 Jan 11:15', lambda k: k.ask(0, 24, 100), DROPPED),          # proven: its place is beyond the log, and the window passes over 23
        ('1 Jan 12:10', {P('state', 23): 3, P('response', 23): 15})]),
    'silence_after_sixteen_dead_letters': (dict(R=21, DAYS=31, N=40, **ENTRY_OFF), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED),
        *(('1 Jan 09:3%d' % n, lambda k, n=n: k.ask(0, n, 100, KEYED), EMITTED) for n in range(5)),
        ('1 Jan 10:10', {(*A0, 'network_next'): 5, (*A0, 'window_base'): 5}),
        *(('1 Jan 10:%d' % (10 + n), lambda k, n=n: k.ask(0, n, 100, KEYED, unknown=True) if n % 2 else k.ask(0, n, 100, wrong=True), DEAD, 'no byte of AUTH')
          for n in range(5, 21)),
        ('1 Jan 10:35', {(*A0, 'network_next'): 5, ('dead letters',): 32}),
        ('1 Jan 10:40', lambda k: k.ask(0, 21, 100, KEYED), DROPPED, 'no byte of AUTH'),
        ('1 Jan 10:41', lambda k: k.ask(0, 22, 100, KEYED), DROPPED, 'no byte of AUTH'),
        ('1 Jan 10:42', {('dead letters',): 32}),
        ('1 Jan 10:45', lambda k: k.ask(0, 23, 100), DROPPED),
        ('1 Jan 10:46', {(*A0, 'network_next'): 24, (*A0, 'decision_log'): 0, (*A0, 'holds_window'): 0}),
        ('1 Jan 11:10', {(*A0, 'window_base'): 24, **{P(f, n): v for n in (21, 22, 23) for f, v in (('state', 3), ('response', 15), ('legs', 1))}}),
        ('1 Jan 11:15', lambda k: k.ask(0, 24, 100, KEYED), EMITTED)]),
    'silence_until_the_step': (dict(R=21, DAYS=31, N=40, **ENTRY_OFF), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED),
        ('1 Jan 09:30', lambda k: k.ask(0, 18, 100), DROPPED),          # proven, beyond the log
        ('1 Jan 09:31', lambda k: k.ask(0, 19, 100, KEYED), DROPPED),   # within reach now, and beyond the log as well
        ('1 Jan 09:32', {(*A0, 'network_next'): 20, (*A0, 'decision_log'): 0}),
        ('1 Jan 10:10', lambda k: k.ask(0, 20, 100, KEYED), EMITTED)]),
    'fifteen_dead_letters': (dict(R=21, DAYS=31, N=40, **ENTRY_OFF), None, [
        ('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED),
        *(('1 Jan 09:3%d' % n, lambda k, n=n: k.ask(0, n, 100, KEYED), EMITTED) for n in range(5)),
        *(('1 Jan 10:%d' % (10 + n), lambda k, n=n: k.ask(0, n, 100, KEYED, unknown=True), DEAD, 'no byte of AUTH') for n in range(5, 20)),
        ('1 Jan 10:40', lambda k: k.ask(0, 20, 100, KEYED), EMITTED)]),
}


def claims(R):
    """One claim of each row of the table on an account of its own, or on its state of the numbers: the code, or no answer."""
    rows, n = [('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED)], [0]
    log = [0]
    never = None if R >= 21 else 9

    def claim(cls, x, ms, code):
        i, minute = n[0], 10 + n[0]
        shown = KEYED
        if code is None:
            rows.append(('1 Jan 09:%d' % minute, lambda k: k.ask(0, i, x, shown, ms, cls), DEAD, 'no byte of AUTH'))
        else:
            rows.append(('1 Jan 09:%d' % minute, lambda k: k.ask(0, i, x, shown, ms, cls), EMITTED if code == 1 else DROPPED))
            log[0] += code << 4 * i
            rows.append(('1 Jan 09:%d' % minute, {(*A0, 'decision_log'): log[0]}))
        n[0] += 1

    def credential(f):
        rows.append(('1 Jan 09:%d' % (9 + n[0]), f, DROPPED))
    claim(1, 100, 0, never)                                 # a wallet token never issued
    claim(3, 100, 0, never)                                 # a virtual card never issued, in time
    claim(3, 100, NEVER, None if R >= 21 else 7)            # and late
    credential(lambda k: [k.issue(0, 1, 1, 3), k.issue(0, 3, 4, 3, 10_000)])
    claim(1, 100, 0, 9)                                     # a wallet token that was issued
    claim(3, 100, 0, 1)                                     # a virtual card that is good
    claim(3, 10_000, 0, 10)
    claim(3, 100, NEVER, 7)
    credential(lambda k: k.end(0, 3))
    claim(3, 100, 0, 9)                                     # a virtual card ended, in time and late
    claim(3, 100, NEVER, 7)
    return dict(R=R, DAYS=31, N=20, **(ENTRY_OFF if R >= 20 else {})), None, rows


CASES.update({'claims_at_%d' % R: claims(R) for R in (12, 17, 18, 20, 21)})


def played(make):
    out = []
    for name, case in CASES.items():
        try:
            out.append((name, *play(make, case)))
        except Exception as e:                              # a model that stops is a model that differs
            out.append((name, 0, [('stopped', type(e).__name__, *e.args)]))
    return out
