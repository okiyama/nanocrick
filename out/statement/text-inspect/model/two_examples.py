"""Two edges without an example: a waiver applied on the next due day itself, and the bound of interest over three places."""
import sys; sys.dont_write_bytecode = True
import io, contextlib, types, re, itertools
from stated_v22 import *
from cardrules import v22
SRC = open(v22.__file__).read()
def wrong(a, b):
    assert SRC.count(a) == 1, a; m = types.ModuleType('cardrules.v22y'); m.__package__ = 'cardrules'; exec(compile(SRC.replace(a, b), 'v22y', 'exec'), m.__dict__); return m.Model22
def go(run, cls=Model):
    p, ev, st = build(run); m = cls(22, p)
    for t, k, _, r in ev: m.apply(r)
    cc = m.ledger(0).cycles_closed
    return [(m.statement(0, c).late_fee, m.statement(0, c).minimum_due) for c in range(cc)], [(g.waived, g.waived_day, g.fees_back, g.interest_back) for g in (m.page(0, c) for c in range(cc))], m.ledger(0).posted_balance
W = wrong('by(pg[k - 1].waived_day, due)', 'by(pg[k - 1].waived_day, due - 1)')
for day in ('22 Mar', '23 Mar', '24 Mar'):
    run = "Run: rate 0, `DAYS = 100`. Purchases: 400,000 on 20 Jan. Payments: 4,000 on 20 Mar. Credits: waiver for S1 on %s." % day
    print(day, 'right', go(run), '| waiver on the due day does not count', go(run, W))
print()
import cardrules
C = wrong('(g.fees_back if by(g.corrected_day, close) else 0)', '(g.fees_back if by(g.corrected_day, close - 1) else 0)')
for rec in ('29 Feb', '1 Mar'):
    for pay in (3960, 3950):
        run = "Run: rate 0, `DAYS = 100`. Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; %s on 20 Mar. Credits: correction for S1 on %s." % (format(pay, ','), rec)
        try: print(rec, pay, 'right', go(run), '| a credit on the closing day is not in the balance', go(run, C))
        except Exception as e: print(rec, pay, repr(e))
