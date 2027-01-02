"""Cases of the reader of step 19, worked by hand from acquirers-specs.md before a model ran.   JOINED=<folder joined> python3 hand19.py
PARTY n: 0 to 3 the issuers 1 to 4, 4 to 6 the acquirers 1 to 3, 7 the unassigned bank.  Merchant 77 has bank 3, 78 bank 1, 79 bank 2, 0 bank 1."""
import os, sys
sys.path.insert(0, os.environ.get('JOINED', '.'))
import joined_a, joined_b, joined_cases as jc
from joined_cases import KEYED, NEVER, DROPPED, EMITTED, DEAD
OPEN = '31 Dec 23:00', lambda k: k.open(0, 100_000, 15), DROPPED
B = lambda n, f='position': ('PARTY', 0, f, n)
P = lambda f, n=0: ('APPROVAL', 0, f, n)
R = lambda f, n=0: ('REFUND', 0, f, n)
L = ('LEDGER', 0, 'posted_balance')


def of(k, m, r):
    """the record names merchant m and comes through its bank"""
    return [of(k, m, x) for x in r] if isinstance(r, list) else k.via(1 + m % k.g.Q, r[:72] + m.to_bytes(4, 'little') + r[76:])


CASES = {
 'H1 refused charge, sent again by the right bank next day': (dict(R=19), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.ask(0, 0, 40_000), EMITTED),
    ('1 Jan 10:20', lambda k: k.via(1, k.clear(0, 0, 40_000)), DEAD),
    ('1 Jan 11:30', {P('hold'): 40_000, P('posted'): 0, P('acquirer'): 0, ('AUTH', 0, 'open_to_buy'): 60_000, B(0): 0, B(6): 0}),
    ('2 Jan 10:20', lambda k: k.clear(0, 0, 40_000), DROPPED),
    ('2 Jan 11:30', {P('hold'): 0, P('posted'): 40_000, P('acquirer'): 3, L: 40_000, B(0): -40_000, B(6): 40_000, B(6, 'day_net'): 40_000, B(6, 'last_net'): 0, B(6, 'last_day'): 21_184, B(4): 0})]),
 'H2 two parts of two other merchants, then the true charge as a repeat': (dict(R=19), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.ask(0, 0, 30_000), EMITTED),
    ('1 Jan 10:20', lambda k: of(k, 78, k.clear(0, 0, 12_000, 0, 1)), DROPPED),
    ('2 Jan 10:20', lambda k: of(k, 79, k.clear(0, 0, 18_000, 1, 0)), DROPPED),
    ('2 Jan 10:30', lambda k: k.clear(0, 0, 30_000), DROPPED),
    ('3 Jan 00:30', {P('posted'): 30_000, P('acquirer'): 3, L: 30_000, B(6): 30_000, B(6, 'last_net'): 18_000, B(4): 0, B(5): 0, B(0): -30_000, B(0, 'last_net'): -18_000})]),
 'H3 what a closed day leaves open, with and without the TICK of midnight': (dict(R=19), ('2 Jan 23:00', '3 Jan 05:00'), [OPEN,
    ('1 Jan 23:20', lambda k: k.buy(0, 0, 5_000), EMITTED),
    ('2 Jan 00:10', {B(6): 5_000, B(6, 'day_net'): 0, B(6, 'last_net'): 5_000, B(6, 'last_day'): 21_184, B(0, 'day_net'): 0}),
    ('3 Jan 00:20', lambda k: k.buy(0, 1, 7_000), EMITTED),
    ('3 Jan 05:10', {B(6): 12_000, B(6, 'day_net'): 0, B(6, 'last_net'): 7_000, B(6, 'last_day'): 21_185}),
    ('3 Jan 06:10', lambda k: k.buy(0, 2, 1_000), EMITTED),
    ('3 Jan 07:10', {B(6): 13_000, B(6, 'day_net'): 1_000, B(6, 'last_net'): 7_000, B(0, 'day_net'): -1_000})]),
 'H4 late answers to a request from the right bank and to one from the wrong': (dict(R=19), None, [OPEN,
    ('1 Jan 10:05', lambda k: k.ask(0, 0, 20_000, ms=9_000), EMITTED),
    ('1 Jan 10:10', lambda k: k.via(1, k.ask(0, 1, 15_000, ms=9_000)), DROPPED),
    ('1 Jan 10:15', lambda k: [k.late(0, 0, 20_000), k.late(0, 1, 15_000)], DROPPED),
    ('1 Jan 10:20', {('AUTH', 0, 'decision_log'): 0x4C, ('AUTH', 0, 'holds_window'): 20_000, ('AUTH', 0, 'standin_sum'): 20_000, ('AUTH', 0, 'standin_count'): 1}),
    ('1 Jan 10:30', lambda k: k.clear(0, 1, 15_000), DROPPED),
    ('1 Jan 11:10', {P('response'): 12, P('response', 1): 4, P('posted', 1): 15_000, P('acquirer', 1): 3, P('acquirer'): 0, P('hold'): 20_000, B(6): 15_000, B(7): 0, B(0): -15_000})]),
 'H5 three banks: bought through 3, given back by 1, sent by 2, and taken back': (dict(R=19, F=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.buy(0, 0, 30_000), EMITTED),
    ('5 Jan 10:10', lambda k: k.via(2, of(k, 78, k.refund(0, 0, 0, 30_000))), DROPPED),
    ('5 Jan 11:10', {R('wrong_bank'): 1, L: 0, B(0): 0, B(6): 30_000, B(4): -30_000, B(4, 'day_net'): -30_000, B(5): 0}),
    ('6 Jan 10:10', lambda k: k.take_back(0, 0, 30_000, 2), DROPPED),
    ('6 Jan 11:10', {R('state'): 2, R('wrong_bank'): 1, L: 30_000, B(0): -30_000, B(6): 30_000, B(4): 0, B(4, 'day_net'): 30_000, B(4, 'last_net'): -30_000, B(5): 0})]),
 'H5b the same taken back a day later: refused, no bank moves (ACQUIRER-063)': (dict(R=19, F=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.buy(0, 0, 30_000), EMITTED),
    ('5 Jan 10:10', lambda k: k.via(2, of(k, 78, k.refund(0, 0, 0, 30_000))), DROPPED),
    ('7 Jan 10:10', lambda k: k.take_back(0, 0, 30_000, 2), DROPPED),
    ('7 Jan 11:10', {R('state'): 1, L: 0, B(0): 0, B(6): 30_000, B(4): -30_000, B(4, 'day_net'): 0})]),
 'H6 wrong bank, a dispute won for a part, and a take-back: 45,000 stay': (dict(R=19, F=1, D=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.buy(0, 0, 60_000), EMITTED),
    ('3 Jan 13:10', lambda k: k.claim(0, 0, 0, 45_000, 1, 0), DROPPED),
    ('5 Jan 10:10', lambda k: k.via(1, k.refund(0, 0, 0, 60_000)), DROPPED),
    ('6 Jan 10:10', lambda k: k.verdict(0, 0, 45_000), DROPPED),
    ('6 Jan 11:10', lambda k: k.take_back(0, 0, 60_000, 2), DROPPED),
    ('6 Jan 12:10', {R('state'): 2, R('wrong_bank'): 1, R('stays'): 45_000, L: 15_000, B(6): 60_000, B(0): -60_000, B(4): 0, B(6, 'day_net'): 60_000, B(6, 'last_net'): -60_000})]),
 'H6b the dispute was won first, so the refund had a debit': (dict(R=19, F=1, D=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.buy(0, 0, 60_000), EMITTED),
    ('3 Jan 13:10', lambda k: k.claim(0, 0, 0, 50_000, 1, 0), DROPPED),
    ('4 Jan 10:10', lambda k: k.verdict(0, 0, 50_000), DROPPED),
    ('5 Jan 10:10', lambda k: k.via(1, k.refund(0, 0, 0, 60_000)), DROPPED),
    ('5 Jan 11:10', {R('debit'): 50_000, L: 0, B(0): 0, B(6): 0, B(4): 0}),
    ('6 Jan 11:10', lambda k: k.take_back(0, 0, 60_000, 2), DROPPED),
    ('6 Jan 12:10', {L: 10_000, R('wrong_bank'): 1, B(6): 60_000, B(0): -60_000, B(4): 0})]),
 'H7 approved by the network, advised, the record comes after the charge': (dict(R=19, F=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.ask(0, 0, 20_000, ms=NEVER)[:1], EMITTED),
    ('1 Jan 10:30', lambda k: k.advice(0, 0, 20_000), DROPPED),
    ('1 Jan 11:10', lambda k: k.clear(0, 0, 20_000), DROPPED),
    ('1 Jan 12:10', {P('acquirer'): 4, P('posted'): 20_000, B(7): 20_000, B(6): 0, B(0): -20_000, L: 20_000}),
    ('1 Jan 12:20', lambda k: k.ask(0, 0, 20_000, ms=NEVER)[1:], DROPPED),
    ('3 Jan 10:10', lambda k: k.refund(0, 0, 0, 20_000), DROPPED),
    ('3 Jan 11:10', {P('acquirer'): 4, P('merchant'): 77, B(7): 20_000, B(6): -20_000, B(0): 0, L: 0})]),
 'H8 a refund of merchant 0 before anything was bought, then the purchase': (dict(R=19, F=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: of(k, 0, k.refund(0, 0, 0, 10_000)), DROPPED),
    ('1 Jan 11:10', {R('marks'): 2, R('wrong_bank'): 0, B(4): -10_000, B(0): 10_000, L: -10_000}),
    ('1 Jan 11:20', lambda k: [*of(k, 0, k.ask(0, 0, 10_000, KEYED)), of(k, 0, k.clear(0, 0, 10_000))], EMITTED),
    ('1 Jan 12:10', {P('acquirer'): 1, B(4): 0, B(0): 0, B(7): 0, L: 0})]),
 'H9 entry limits: above the ceiling from the wrong bank and from the right': (dict(R=20), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.via(2, k.ask(0, 0, 25_000, KEYED)), DROPPED),
    ('1 Jan 10:15', lambda k: k.ask(0, 1, 25_000, KEYED), DROPPED),
    ('1 Jan 10:20', {('AUTH', 0, 'decision_log'): 0xB4, ('AUTH', 0, 'entry_points'): 0})]),
 'H14 three points: the wrong bank uses none, so the same keyed purchase from the right one is approved': (dict(R=20, ENTRY_POINTS=3), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.via(2, k.ask(0, 0, 10_000, KEYED)), DROPPED),
    ('1 Jan 10:15', lambda k: k.ask(0, 1, 10_000, KEYED), EMITTED),
    ('1 Jan 10:20', {('AUTH', 0, 'decision_log'): 0x14, ('AUTH', 0, 'entry_points'): 2, ('AUTH', 0, 'holds_window'): 10_000})]),
 'H10 numbers: unknown, wrong bank, and a record for a bank': (dict(R=21), None, [OPEN,
    ('1 Jan 10:05', lambda k: k.via(2, k.ask(0, 0, 10_000, unknown=True)), DEAD),
    ('1 Jan 10:10', lambda k: k.via(2, k.ask(0, 0, 10_000)), DROPPED),
    ('1 Jan 10:15', lambda k: k.via(2, k.clear(0, 0, 10_000)), DEAD),
    ('1 Jan 10:20', lambda k: [r[:16] + (k.g.PARTIES + 7).to_bytes(4, 'little') + r[20:] for r in (k.pay(0, 0, 100), k.clear(0, 0, 10_000))], DEAD),
    ('1 Jan 10:25', {('AUTH', 0, 'decision_log'): 0x4}),
    ('1 Jan 11:10', {P('response'): 4, P('posted'): 0, P('state'): 3, B(6): 0})]),
 'H11 below version 19 the two bytes have to be zero': (dict(R=18, F=1), None, [OPEN,
    ('1 Jan 10:10', lambda k: k.via(3, k.ask(0, 0, 10_000)), DEAD),
    ('1 Jan 10:15', lambda k: k.ask(0, 0, 10_000), EMITTED),
    ('1 Jan 10:20', lambda k: k.via(3, k.clear(0, 0, 10_000)), DEAD),
    ('1 Jan 10:25', lambda k: k.via(3, k.refund(0, 0, 0, 10_000)), DEAD)]),
 'H12 the limit of requests: a wrong bank uses a place': (dict(R=19), None, [OPEN,
    ('1 Jan 09:10', lambda k: k.rec(6, 1, 1), DROPPED),
    ('1 Jan 10:10', lambda k: k.via(1, k.ask(0, 0, 10_000)), DROPPED),
    ('1 Jan 10:15', lambda k: k.ask(0, 1, 10_000), DROPPED),
    ('1 Jan 10:20', lambda k: k.via(65_535, k.ask(0, 2, 10_000)), DROPPED),
    ('1 Jan 10:25', {('AUTH', 0, 'decision_log'): 0x454})]),
 'H13 three accounts of two issuers, one step, Q = 1': (dict(R=19, A=3, I=2, Q=1), None, [
    ('31 Dec 23:00', lambda k: [k.open(a, 100_000, 15) for a in range(3)], DROPPED),
    ('1 Jan 10:10', lambda k: k.buy(0, 0, 1_000), EMITTED), ('1 Jan 10:11', lambda k: k.buy(1, 0, 2_000), EMITTED), ('1 Jan 10:12', lambda k: k.buy(2, 0, 4_000), EMITTED),
    ('1 Jan 11:10', {B(0): -5_000, B(1): -2_000, B(2): 7_000, B(3): 0})]),
}
if __name__ == '__main__':
    for name, case in CASES.items():
        for m in joined_a, joined_b:
            try: n, err = jc.play(lambda p: m.Model(**p), case)
            except Exception as e: n, err = 0, [repr(e)]
            print(m.__name__[-1].upper(), 'right' if not err else 'DIFFERS', n, name, *err, sep=' | ')
