#!/usr/bin/env python3
"""Small cases of the inspector: the forks worked under each option, the survivors of E54-aimed (proof-design 18.6), the planted images of 18.4 that need no
author code, a repeated opening with another rate, and what truncation gives away in a year."""
import sys, random
from fractions import Fraction
sys.dont_write_bytecode = True
from cardrules import *; from cardrules.records import *; from cardrules.model import interest, iso
import stated_v8 as t8
def go(run):
    c = t8.parse(run); ev = t8.events(c); return c, t8.play(c, ev), ev
def st(m, a=0): return [(iso(s.closing_day), s.purchases, s.payments, s.late_fee, s.interest_sum, interest(s.interest_sum, m.auth(a).rate), s.new_balance, s.minimum_due, s.flags) for s in (m.statement(a, k) for k in range(m.ledger(a).cycles_closed))]
def show(name, run):
    c, m, ev = go(run); print(name)
    for r in st(m): print('  ', r)
    return c, m, ev
base = '`DAYS = 121` (`C = 4`), late fees 3,000 and 4,100'
# fork 2: when the old balance is paid decides how much trailing interest there is
for d in ('3 Feb 12:00', '12 Feb 12:00', '24 Feb 12:00'):
    c, m, ev = show('fork 2: 100,000 at 20%, only the minimum on S0, S1 paid in full on ' + d, f'Run: rate 2,000, {base}. Purchases: 100,000 cleared 1 Jan 15:15; 40,000 cleared 25 Feb 10:00. Payments: 2,500 at 20 Jan 12:00; {st(go(f"Run: rate 2,000, {base}. Purchases: 100,000 cleared 1 Jan 15:15; 40,000 cleared 25 Feb 10:00. Payments: 2,500 at 20 Jan 12:00.")[1])[1][6]:,} at {d}.')
# fork 3: everything but the interest is paid
for x, what in ((None, 'the whole balance'), (1, 'all but the interest')):
    r = f'Run: rate 2,000, {base}. Purchases: 100,000 cleared 1 Jan 15:15; 40,000 cleared 5 Mar 10:00. Payments: 2,500 at 20 Jan 12:00'
    s = st(go(r + '.')[1])[1]; pay = s[6] - (s[5] if x else 0)
    r += f'; {pay:,} at 20 Feb 12:00'; owed = st(go(r + '.')[1])[2][6]
    show(f'fork 3: S1 of {s[6]} (interest {s[5]}), {what} paid; S2 of {owed} paid in full', r + f'; {owed:,} at 20 Mar 12:00.')
# E54: survivors
text = open(t8.FILE).read(); import re
run = {n: re.search(r'^Run: (.*)$', b, re.M)[1] for n, b in re.findall(r'^## (E\d+): .*?\n(.*?)(?=^## |\Z)', text, re.M | re.S) if re.search(r'^Run: ', b, re.M)}
c, m, ev = go(run['E54']); print('E54', st(m))
for k in (24, 25, 28, 32, 33):
    t = c.p.START_DAY * DAY_NS + (k - 1) * DAY_NS; v = t8.view(m, t).ledger(0); print('  epoch', k, iso(t // DAY_NS), 'interest_sum', v.interest_sum, 'grace', v.grace)
# mutation 71 over my own streams
import random_v8 as rv
same = 0
for seed in range(40):
    p, recs, _ = rv.make(seed); i = next(i for i, r in enumerate(recs) if r[22] == 1 and r[20] == 1 and (int.from_bytes(r[66:68], 'little') <= 10000))
    j = next((j for j in range(i + 1, len(recs)) if recs[j][22] == TICK), None)
    b = bytearray(recs[i]); q = int.from_bytes(b[66:68], 'little'); b[66:68] = ((q + 1) % 10001).to_bytes(2, 'little'); seal(b)
    x = rv.play(8, p, recs)[1]; y = rv.play(8, p, recs[:j + 1] + [bytes(b)] + recs[j + 1:])[1]; same += x == y
print('opening repeated with another rate: tables equal at every barrier in', same, 'of 40 streams')
# truncation: many years of an account that never pays, any rate
worst = Fraction(0); z = random.Random(5)
for _ in range(200000):
    b = z.randint(1, 10 ** 6); rate = z.randint(1, 10000); lost = Fraction(0)
    for d in (31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)[:z.randint(1, 12)]:
        n = b * d * rate; i = n // 3_650_000; lost += Fraction(n % 3_650_000, 3_650_000); b += i
    worst = max(worst, lost)
print('given away by truncation in a year of 12 charged statements: most in 200,000 accounts', float(worst), 'cents; bound 12 × 3,649,999/3,650,000')
# an account that pays every minimum on 20th of the month
pay = []
for k, d in enumerate(('20 Jan', '20 Feb', '20 Mar')):
    r = f'Run: rate 2,400, {base}. Purchases: 200,000 cleared 1 Jan 15:15.' + (' Payments: ' + ('; '.join(pay) or 'none') + '.')
    pay.append(f'{st(go(r)[1])[k][7]:,} at {d} 12:00')
show('every minimum paid, 200,000 at 24%', f'Run: rate 2,400, {base}. Purchases: 200,000 cleared 1 Jan 15:15. Payments: ' + '; '.join(pay) + '.')
# a statement paid but for its late fee: no example has it (misreading P17)
r = 'Run: rate 3,650, `DAYS = 121` (`C = 4`), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Jan 15:15. Payments: '
for p in ('33,450 at 20 Feb 12:00', '30,950 at 20 Feb 12:00'): show('E24 with the payment ' + p, r + p + '.')
