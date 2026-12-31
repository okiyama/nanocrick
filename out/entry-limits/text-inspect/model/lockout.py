#!/usr/bin/env python3
"""lockout.py: what two strangers without a key do to the chip.  One request with the last number of the run; and sixteen in one window."""
from figures import *
def play(sent, what, then, x=1, entry='on file'):
    p = P(60); m = Model(20, p); T0 = p.START_DAY * DAY_NS
    m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(tick(T0)); got = []
    for n in sent: m.apply(v12.leg(p, auth_decide, 0, n, T0 + 1000, x, entry))
    def chip(n, t, words='chip'):
        e = len(m.egress); m.apply(v12.leg(p, auth_decide, 0, n, t, 5000, words)); a = m.auth(0); i = n - a.window_base
        return 'approved' if len(m.egress) > e else 'no answer' if i < 0 or i > 15 else 'code %d' % (a.decision_log >> 4 * i & 15)
    k = then
    got.append(('same hour', chip(k, T0 + 2000), chip(k + 1, T0 + 2001, 'on file'))); m.apply(tick(T0 + H))
    got.append(('next hour', chip(k + 2, T0 + H + 1), chip(k + 3, T0 + H + 2, 'on file')))
    for d in range(1, 31): m.apply(tick(T0 + d * DAY_NS))
    got.append(('30 days later', chip(k + 4, T0 + 30 * DAY_NS + 1), chip(k + 5, T0 + 30 * DAY_NS + 2, 'on file')))
    print(what); [print('    %s: chip %s; on file %s' % g) for g in got]
play([399], 'one request of one cent with the last number of the run (399); the cardholder goes on with his own', 0)
play([399], 'the same, 1,000.01 dollars on file: above its ceiling, code 11', 0, x=100_001)
play(range(16), 'sixteen requests of one cent, numbers 0 to 15; the cardholder goes on from 16', 16)
play(range(100), 'a hundred, 0 to 99; the cardholder goes on from 100', 100)
