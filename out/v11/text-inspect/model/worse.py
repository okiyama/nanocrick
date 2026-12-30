"""A credit that leaves the account worse off than the year without the purchase: LATE_FEE_REPEAT below LATE_FEE_FIRST."""
from story import *
import sys
rows = [('1 Jan', 'purchase 0 of 60,000'), ('1 Jan', 'purchase 1 of 1,500'), ('5 Feb', 'claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0'), ('10 Feb', 'payment of 1,500'),
        ('26 Feb', 'verdict 0: upheld 60,000'), ('10 Mar', 'payment of 2,000'), ('5 Jul', 'purchase 2 of 600,000')]
fees = (4100, 500)
a = run(0, 240, rows, fees=fees); b = run(0, 240, rows, fees=fees, R=8, drop=('purchase 0 of 60,000',)); show(a, 'v11'); show(b, 'without the purchase')
print('owes more by', a.ledger(0).posted_balance - b.ledger(0).posted_balance)
if '--author' in sys.argv:
    import cmp_author as ca
