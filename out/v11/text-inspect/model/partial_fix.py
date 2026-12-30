import cardrules.v11 as v
old = {k: v.Book.__dict__[k] for k in ('held', 'T', 'n')}
import fix; new = {k: v.Book.__dict__[k] for k in old}
from story import *
import seventh_rows as sr
for name, use in (('held alone', dict(held=new['held'], T=new['T'], n=old['n'])), ('days alone', dict(held=old['held'], T=old['T'], n=new['n'])), ('both', new)):
    for k, x in use.items(): setattr(v.Book, k, x)
    m = run(7300, 46, sr.rows); l, d = m.ledger(0), m.dispute(0, 1); print(name, 'posted', l.posted_balance, 'sum', l.interest_sum, 'grace', l.grace, 'fee back', d.fee_credited, 'interest back', d.interest_credited)
