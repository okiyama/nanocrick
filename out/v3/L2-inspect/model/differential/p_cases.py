#!/usr/bin/env python3
"""The values that proof-design 9.3 states for P0 to P21 (rules version 2), asked of the Python model on the streams of gen.py; T12 is P11 at version 3."""
from gen import *
from cardrules import Model
def at_barriers(R, p, recs):
    m = Model(R, p); out = {}; dead = 0
    for r in recs:
        x = m.apply(r); dead += isinstance(x, tuple)
        if x == 'checkpoint': out.setdefault(int.from_bytes(r[8:16], 'little') // DAY_NS - 21183, m.account(0) | {'slot4': m.ledger(1).fields(), 'n': len(m.egress)})
    return out, dead, len(m.egress)
J = lambda d: d; F = lambda d: 31 + d
L = lambda **k: ('ledger', k); S = lambda c, **k: (('statements', c), k); A = lambda **k: ('auth', k); L1 = lambda **k: ('slot4', k)
W_ = {'P0': [(25, L(past_due=1)), (F(2), S(1, flags=1, minimum_due=2500)), (F(2), L(past_due=0))], 'P1': [(25, L(past_due=0, cycle_payments=2500)), (F(2), S(1, flags=0))],
 'P2': [(25, L(past_due=1, payments_window=2500, payment_next=1, cycle_payments=0)), (26, L(past_due=1, cycle_payments=2500)), (F(2), S(1, payments=2500, new_balance=27500, flags=1))], 'P3': [(25, L(past_due=1))], 'P4': [(25, L(past_due=0))],
 'P5': [(25, L(past_due=0, cycle_payments=2500)), (F(2), S(1, flags=0))], 'P6': [(F(2), S(1, payments=2500, new_balance=27500, flags=1)), (F(2), L(cycle_payments=0))], 'P7': [(F(2), S(1, payments=0, new_balance=30000, flags=1)), (F(3), L(cycle_payments=2500))],
 'P8': [(26, L(past_due=0))], 'P8 twin': [(25, L(past_due=0)), (26, L(past_due=1))], 'P9': [(11, L(posted_balance=-10000)), (11, A(open_to_buy=60000)), (F(2), S(1, new_balance=-10000, minimum_due=0)), (F(25), L(past_due=0))],
 'P10': [(12, L(cycle_payments=2500, payment_next=1))], 'P11': [(11, L(cycle_payments=2500, payment_next=6))], 'P12': [(11, L(cycle_payments=2500, payment_next=65535))], 'P13': [(11, L1(posted_balance=-1000, cycle_payments=1000))],
 'P14': [(11, L(cycle_payments=4299999957, posted_balance=-4299969957, payment_next=43))], 'P15': [(2, S(0, new_balance=250100, minimum_due=2501)), (25, L(past_due=0))], 'P16': [(25, L(past_due=1))], 'P17': [(2, S(0, new_balance=1000, minimum_due=1000)), (25, L(past_due=0))], 'P18': [(25, L(past_due=1))],
 'P19': [(12, A(open_to_buy=5000))], 'P20': [(11, L(cycle_payments=2, payment_next=2))], 'P21': [(12, L(payments_window=2500, payment_next=1, cycle_payments=0)), (13, L(cycle_payments=2500))]}
if __name__ == '__main__':
    good = n = 0; p1 = None
    for name, days, p, recs in payment_cases():
        if days == 31: continue
        b, dead, eg = at_barriers(2, p, recs)
        if name == 'P1': p1 = b
        if name.startswith('P1 with'): n += 2; good += (dead == 1) + (b == p1); continue
        for d, (where, k) in W_[name]:
            o = b[d][where] if isinstance(where, str) else b[d]['statements'][where[1]]
            for f, v in k.items(): n += 1; good += o[f] == v; o[f] == v or print(name, d, f, o[f], 'text', v)
        n += 2; good += (dead == 0) + (eg == 1 + (name == 'P19')); (dead, eg) == (0, 1 + (name == 'P19')) or print(name, 'dead', dead, 'egress', eg)
        if name == 'P11': print('P11 at version 3, barrier of 11 January:', {k: at_barriers(3, p, recs)[0][11]['ledger'][k] for k in ('cycle_payments', 'payments_owed', 'payment_next')})
    print(good, 'of', n, 'stated values of P0 to P21 and the rejected cases agree at version 2')
