import sys; sys.argv = ['x', '0']; sys.dont_write_bytecode = True
from silent import *
B = dict(ex)
def right(n): v22b.MUT.clear(); return T.check(n, B[n])[2]
def wrong(n, body): v22b.MUT.clear(); v22b.MUT.add('late sum beside'); r = T.check(n, body); v22b.MUT.clear(); return r
for n in ('J10', 'J18'): print(n, 'last tables equal:', right(n).table == wrong(n, B[n])[2].table)
M = 'Jan Feb Mar Apr'.split()
for n in ('J5', 'J57', 'J70', 'J76'):
    good = []
    for d in range(25, 100):
        y, mo, dd = T.civil(21184 + d); w = f'{dd} {M[mo-1]}'; run = T.re.search('^Run: (.*)$', B[n], T.re.M)[1]; body = B[n].replace(run, run + f' The process ends after the CHECKPOINTs of {w} 00:00.')
        bad = wrong(n, body)[1]
        if bad: good.append((w, bad[0][1], bad[0][3], bad[0][5]))
    print(n, [g[0] for g in good], good[len(good) // 2] if good else '')
