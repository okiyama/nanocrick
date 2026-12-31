"""A credit that meets a new debit of each balance in one window; the ordinary order and the turned one."""
import sys
D = sys.argv[1]; sys.argv = ['movers.py', D, '0']
import movers as v, theirs, stated_rv as st
from random_rv import play, out
A = 'Run: rate 3,650, `DAYS = 92` (`C = 4`), `N = 5`. Offer: promotional at 730, least 10,000, window 3, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00; 5,000 at 10 Mar 11:00; 10,000 at 10 Mar 12:00. Payments: 75,000 at 20 Feb 12:00.'
B = 'Run: rate 3,650, `DAYS = 245` (`C = 9`), `N = 5`. Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 30,000 at 10 Jan 12:00; 12,000 at 12 Jan 12:00, cleared 14 Jul 12:00; 5,000 at 14 Jul 11:00. Payments: 36,000 at 20 Feb 12:00.'
for n, t in (('ordinary', A), ('turned', B)):
    p, recs = st.setup(t, ''); m, at, bad, _ = play(p, recs); print(n, [(m.statement(0, c).new_balance - m.offer_statement(0, c).offer_balance, m.offer_statement(0, c).offer_balance) for c in range(m.ledger(0).cycles_closed)], 'invariants', list(bad), [(x, a == at and o == out(m)) for x, a, o in theirs.theirs(p, recs, D)])
    if n == 'ordinary': print('mover:', v.judged(v.CreditToOffer, p, recs, at))
from cardrules import Model
class Std(Model):
    "in the last two cycles a credit goes to the standard debit first"
    def _two(m, a, l, o, t, S):
        ds, do = m.fresh; k = max(0, -(l.posted_balance - ds - do - o.offer_balance)); Model._two(m, a, l, o, t, S)
        if o.state == 1 and t and ds and do and k: o.offer_balance += min(k, do) - max(0, min(do, k - ds))
import forks
for t in (B.replace('36,000 at 20 Feb 12:00', '36,000 at 20 Feb 12:00, 6,000 at 29 Jul 12:00'),):
    for c in (Model, Std): tot, fee, o = forks.line(forks.run(c, t)); print(c.__name__, 'interest', tot, 'fees', fee, o[5:])
