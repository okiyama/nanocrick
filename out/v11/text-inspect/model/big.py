"""The seventh reason at size: an undisputed 1,000,000 beside a disputed 1,000,000, nothing paid, 24.99%; two claims against one."""
from story import *
import seventh_rows as sr
B = [(t, w.replace('100,000', '1,000,000').replace('50,000', '900,000')) for t, w in sr.rows]
show(run(2499, 46, B), 'two claims'); show(run(2499, 46, B, R=8, drop=('purchase 0 of 1,000,000',)), 'without the purchase')
