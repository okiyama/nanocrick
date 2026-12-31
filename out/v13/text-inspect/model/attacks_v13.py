#!/usr/bin/env python3
"""Attacks of my own on the eight changed rules (three each) and on hard places 3 and 4, on my model; invariants judged at every midnight."""
import sys
sys.dont_write_bytecode = True
from eight_v13 import *
X = 99_999_999
C = [
 ('1a raise to exactly the greatest amount after a reversal', [('est', at(1, 9), 0, 60_000_000), ('rev', at(2, 9), 0, 50_000_000), ('ext', at(3, 9), 1, 39_999_999, 0), ('ext', at(3, 15), 2, 1, 0), ('rev', at(5, 9), 0, X)], dict(limit=X, days=36)),
 ('1b lowest is full, a second extension stands; a third fits the second but not the first', [('est', at(1, 9), 0, 99_999_990), ('rev', at(1, 15), 0, 99_999_000), ('ext', at(2, 9), 1, 100, 0), ('ext', at(3, 9), 2, 50, 0), ('claim', at(4, 9), 0, 1140, 0, 0)], dict(limit=X, days=36)),
 ('1c a 0 joins a full first one: renews it alone', [('est', at(1, 9), 0, X - 5), ('rev', at(1, 15), 0, X - 500), ('ext', at(2, 9), 1, 100, 0), ('ext', at(20, 9), 2, 0, 0)], dict(limit=X, days=60)),
 ('2a two stays at one hotel, two numbers; each extended', [('est', at(1, 9), 0, 10000), ('est', at(2, 9), 1, 12000), ('ext', at(5, 9), 2, 1000, 1), ('ext', at(6, 9), 3, 2000, 0), ('claim', at(7, 9), 1, 13000, 0, 0), ('claim', at(8, 9), 0, 12000, 0, 0)], dict(days=36)),
 ('2b second stay asked under the first number of the first stay (merchant mistake)', [('est', at(1, 9), 0, 10000), ('ext', at(33, 9), 1, 10000, 0), ('ext', at(34, 9), 2, 12000, 0), ('claim', at(36, 9), 0, 10000, 0, 0), ('claim', at(38, 9), 2, 12000, 0, 0)], dict(days=70)),
 ('2c extension stands, then the record of the first one arrives', [('dec', at(1, 9), 0, 10000, 1), ('ext', at(2, 9), 1, 3000, 0), ('ext', at(3, 9), 2, 500, 0), ('rec', at(4, 9), 0, 10000, 1), ('claim', at(5, 9), 2, 13500, 0, 1)], dict(days=36)),
 ('3a 0 at the last step of the life', [('est', at(1, 9), 0, 30000), ('ext', at(4, 23), 1, 0, 0), ('claim', at(5, 9), 0, 30000, 0, 0)], dict(est=9, life=3, days=12)),
 ('3b 0 in the last window of the term, not of the life: renews', [('est', at(1, 9), 0, 30000), ('ext', at(4, 23), 1, 0, 0), ('claim', at(6, 9), 0, 30000, 0, 0)], dict(est=3, life=9, days=12)),
 ('3c final first one that ends in this step, raised in its last window', [('fin', at(1, 9), 0, 30000), ('ext', at(8, 23), 1, 5000, 0), ('claim', at(9, 9), 0, 35000, 0, 0)], dict(days=40)),
 ('4a two parts before the end, full amount asked anew is less than what is posted', [('est', at(1, 9), 0, 30000), ('claim', at(4, 9), 0, 20000, 0, 1), ('ext', at(33, 9), 1, 15000, 0), ('claim', at(34, 9), 0, 5000, 1, 1)], dict(days=70)),
 ('4b part late after the end, then the full amount', [('est', at(1, 9), 0, 30000), ('claim', at(32, 9), 0, 10000, 0, 1), ('ext', at(33, 9), 1, 40000, 0), ('claim', at(34, 9), 0, 30000, 1, 1)], dict(days=70)),
 ('4c an additional amount wrongly sent after the end: 5,000 with 10,000 claimed', [('est', at(1, 9), 0, 30000), ('claim', at(4, 9), 0, 10000, 0, 1), ('ext', at(33, 9), 1, 5000, 0), ('claim', at(34, 9), 0, 5000, 1, 1)], dict(days=70)),
 ('5a one cent sent after the end; the whole claim is not late', [('est', at(1, 9), 0, 30000), ('ext', at(39, 9), 1, 1, 0), ('claim', at(40, 9), 0, 30000, 0, 0)], dict(days=70)),
 ('5b the claim and the extension in one window', [('est', at(1, 9), 0, 30000), ('claim', at(39, 8), 0, 30000, 0, 0), ('ext', at(39, 9), 1, 30000, 0)], dict(days=70)),
 ('5c the last window of the standing one: in time; one window later: late', [('est', at(1, 9), 0, 30000), ('ext', at(33, 9), 1, 30000, 0), ('claim', at(63, 23), 0, 10000, 0, 1), ('claim', at(64, 1), 0, 10000, 1, 1)], dict(days=70)),
 ('8a longest life equal to the term', [('est', at(1, 9), 0, 30000), ('ext', at(4, 9), 1, 0, 0)], dict(est=5, life=5, days=12)),
 ('8b longest life of one day, short term of a final one longer', [('fin', at(1, 9), 0, 10000), ('est', at(1, 9), 1, 30000), ('ext', at(1, 15), 2, 0, 1)], dict(est=30, life=1, days=12)),
 ('8c the standing extension has a life of its own', [('est', at(1, 9), 0, 30000), ('ext', at(5, 9), 1, 30000, 0), ('ext', at(7, 9), 2, 0, 0), ('ext', at(8, 23), 3, 0, 0)], dict(est=5, life=3, days=20)),
 ('H1 all 30,000 reversed after the end, then the full amount anew', [('est', at(1, 9), 0, 30000), ('rev', at(32, 9), 0, 30000), ('ext', at(33, 9), 1, 30000, 0), ('claim', at(34, 9), 0, 30000, 0, 0)], dict(days=40)),
 ('H1f the same with a final first request', [('fin', at(1, 9), 0, 30000), ('rev', at(10, 9), 0, 30000), ('ext', at(11, 9), 1, 30000, 0), ('claim', at(12, 9), 0, 30000, 0, 0)], dict(days=40)),
 ('H1b the same, reversal of 30,000 before the end (REVERSED), then anew', [('est', at(1, 9), 0, 30000), ('rev', at(20, 9), 0, 30000), ('ext', at(33, 9), 1, 30000, 0), ('claim', at(34, 9), 0, 30000, 0, 0)], dict(days=40)),
 ('H2 a non-final part whose first record is missing, extension open', [('dec', at(1, 9), 0, 30000, 1), ('ext', at(2, 9), 1, 40000, 0), ('claim', at(3, 9), 0, 10000, 0, 1), ('claim', at(4, 9), 0, 10000, 1, 1)], dict(days=36)),
 ('H3 the first record arrives after that part', [('dec', at(1, 9), 0, 30000, 1), ('ext', at(2, 9), 1, 40000, 0), ('claim', at(3, 9), 0, 10000, 0, 1), ('rec', at(4, 9), 0, 30000, 1)], dict(days=36)),
 ('H4 extension declined for credit, then claim of the wanted total', [('est', at(1, 9), 0, 30000), ('ext', at(5, 9), 1, 25000, 0), ('claim', at(6, 9), 0, 50000, 0, 0)], dict(days=36)),
 ('H5 claim under the extension own number before its record; final', [('est', at(1, 9), 0, 30000), ('dec', at(5, 9), 1, 5000, 2, 0), ('claim', at(5, 11), 1, 35000, 0, 0), ('rec', at(6, 9), 1, 5000, 2, 0)], dict(days=36)),
 ('H6 the same, its record never comes', [('est', at(1, 9), 0, 30000), ('dec', at(5, 9), 1, 5000, 2, 0), ('claim', at(5, 11), 1, 35000, 0, 0)], dict(days=36)),
 ('H7 extension after a final part, 5,000', [('est', at(1, 9), 0, 30000), ('claim', at(2, 9), 0, 20000, 0, 0), ('ext', at(3, 9), 1, 5000, 0), ('claim', at(4, 9), 1, 5000, 0, 1)], dict(days=36)),
 ('H8 two extensions for 0, account over its limit', [('est', at(1, 9), 0, 30000), ('fin', at(1, 9), 1, 20000), ('claim', at(2, 9), 1, 25000, 0, 0), ('ext', at(25, 9), 2, 0, 0), ('fin', at(26, 9), 3, 1)], dict(days=60)),
 ('H9 same extension repeated days later', [('est', at(1, 9), 0, 10000), ('ext', at(5, 9), 1, 5000, 0), ('ext', at(20, 9), 1, 5000, 0)], dict(days=40)),
 ('H10 an extension after its first purchase was reversed to zero, still open account', [('est', at(1, 9), 0, 10000), ('rev', at(2, 9), 0, 10000), ('ext', at(3, 9), 1, 5000, 0), ('claim', at(4, 9), 0, 5000, 0, 0)], dict(days=40)),
 ('H11 rest reversed in full under the first number after joining, claim under the extension', [('est', at(1, 9), 0, 10000), ('ext', at(3, 9), 1, 5000, 0), ('rev', at(4, 9), 0, 10000), ('rev', at(5, 9), 1, 5000), ('claim', at(6, 9), 0, 1, 0, 0)], dict(days=40)),
 ('L1 90 days: extended on each 29th day, last window of the life', [('est', at(1, 9), 0, 30000)] + [('ext', at(d, 9), k + 1, 0, 0) for k, d in enumerate((30, 58, 86))] + [('claim', at(91, 23), 0, 15000, 0, 1), ('claim', at(92, 1), 0, 15000, 1, 1)], dict(days=95)),
 ('L2 first confirmed at 00:00 exactly', [('est', at(1, 23), 0, 30000), ('ext', at(10, 9), 1, 0, 0)], dict(days=60, est=30, life=40)),
]
if __name__ == '__main__':
    want = sys.argv[1:]
    for name, ev, kw in C:
        if not want or name.split()[0] in want: *_, bad, dead = run(ev, name=name, **kw); sys.stdout.flush()
