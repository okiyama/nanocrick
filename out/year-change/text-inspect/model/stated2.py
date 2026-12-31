"""J01 to J26 and J31 to J33 at the head of the fix round, value by value.  stated2.py FILE"""
import sys, re
import stated_v6 as S, stated_year as Y
from cardrules.records import auth_decide, auth_record
old = S.recs
def recs(p, t, w):
    q = w.replace('`', '')
    if q.startswith('damaged: '):
        rs = [Y.tick(t)] if q == 'damaged: TICK' else old(p, t, w.replace('damaged: ', ''))
        return [r[:30] + bytes([r[30] ^ 1]) + r[31:] for r in rs]
    if q.startswith('sixteen requests: account 0, requests 0 to 15'): return [f(p, 0, n, t, 100, answer=0, merchant=77, mcc=5411) for n in range(16) for f in (auth_decide, auth_record)]
    return old(p, t, w)
S.recs = recs
text = open(sys.argv[1]).read()
src = open(Y.__file__).read(); ns = Y.__dict__; i = src.index('def load('); j = src.index('def work('); exec(src[i:j].replace("if name > 'J26': continue", "if 'J26' < name < 'J31': continue"), ns)
total = 0
for ex in Y.load(text=text):
    n, bad = Y.work(ex); total += n
    if ex[0] > 'J30' or bad: print(ex[0], n, bad or 'as stated')
n, bad = Y.j27(text); print('J27', n, bad or 'as stated'); print(total + n, 'comparisons')
