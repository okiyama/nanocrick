"""The estimates of 1026.7(b)(12) for 100 accounts from the regulation and Appendix M1 alone, in exact fractions, against the text's rule (cardrules/v22.notice).
Three readings that M1 allows: E no rounding of a cent, months of a twelfth; C interest and payment rounded half up as in M2; D a daily rate, 365 days, months of 30.41667 days."""
import sys, random; sys.dont_write_bytecode = True
from fractions import Fraction as F
from collections import Counter
from cardrules.v22 import notice, payment_36
def cent(x): return F((2 * x.numerator + x.denominator) // (2 * x.denominator))
def estimate(b, r, how):
    rate = F(r, 120_000) if how != 'D' else F(r, 3_650_000) * F(3041667, 100000); s = F(b); n = 0; cost = F(0)
    while s > 0 and n <= 1300:
        i = s * rate; i = cent(i) if how == 'C' else i; w = s + i; pay = max(F(2500), (F(w.numerator // w.denominator // 100) if how == 'C' else w / 100) + i); pay = min(pay, w)
        if n == 0 and pay <= i: return None
        if how != 'C' and pay < w: pay = F(round(pay * 10 ** 9), 10 ** 9)                    # keeps the fractions short: a thousand-millionth of a cent
        s = w - pay; n += 1; cost += pay
    q = (1 + rate) ** 36; p = F(b) * rate * q / (q - 1) if rate else F(b, 36)
    return n, cost, p
g = random.Random('m1'); c = Counter(); worst = Counter(); odd = []
cases = [(b, r) for b in (2501, 5000, 20000, 65000, 100000, 102501, 250000, 500000, 1000000, 2500000) for r in (0, 999, 2400, 2999)]
while len(cases) < 100: cases.append((int(10 ** g.uniform(3.4, 7.2)), g.choice((0, 499, 1200, 1899, 2400, 2999, 3600, 10000))))
years = lambda n: ('%d months' % n) if n < 24 else '%d years' % ((n + 6) // 12)
for b, r in cases:
    q = min(b, max(2500, b // 100 + b * r // 120000)); k, n, cost, p36 = notice(b, q, r); c['accounts'] += 1; c['notice %d' % k] += 1
    p36 = payment_36(b, r)
    if k == 0: continue
    for how in 'ECD':
        e = estimate(b, r, how)
        if e is None: c[how + ' never'] += 1; continue
        m, t, p = e; c[how + ' same months'] += m == n; c[how + ' within 2 months or the same years'] += abs(m - n) <= 2 or years(m) == years(n); worst[how + ' months'] = max(worst[how + ' months'], abs(m - n)); worst[how + ' cost, cents'] = max(worst[how + ' cost, cents'], int(abs(t - cost))); worst[how + ' 36, cents'] = max(worst[how + ' 36, cents'], float(abs(p - p36))); c[how + ' 36 within 10%'] += abs(p - p36) * 10 <= p
        c[how + ' cost to the cent'] += int(cent(t)) == cost
        full = m >= 42 and -(-p.numerator // p.denominator) >= q; c[how + ' same notice'] += full == (k == 1)
        if full != (k == 1): odd.append((b, r, how, m, n, float(p), p36, q))
print(dict(c)); print(dict(worst)); print(odd[:8])
# the other rounding of the 36 payments: M2 rounds the payment to the nearest cent; the text takes the least cent that repays
up = sum(payment_36(b, r) == int(cent(estimate(b, r, 'E')[2])) for b, r in cases if b > 2500); print('36-month payment equals the exact annuity to the nearest cent in', up, 'of', len(cases))
