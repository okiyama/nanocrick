import sys; sys.dont_write_bytecode = True
import io, contextlib
with contextlib.redirect_stdout(io.StringIO()): from call3 import *
from cardrules.inv22 import *
T = open(FILE).read(); ex = {n: b for n, _, b in examples(T)}
print([re.search(r'^Run: (.*)$', ex[n], re.M)[1] for n in ('J11', 'J12', 'J13', 'J25')])
def go(run, cls):
    p, ev, st = build(run); m = cls(22, p); J = Journal(); ck = Checker22(); bad = {}
    for t, k, _, r in ev:
        o = m.apply(r); J.note(r, o, m)
        if o == 'checkpoint':
            for v in ck.check(m, None): bad.setdefault(str(v), (t // DAY_NS - 21184))
    return m, bad
base = re.search(r'^Run: (.*)$', ex['J12'], re.M)[1]
for extra in ('', '; 5 on 28 Mar'):
    run = re.sub(r'(Payments: [^.]*)\.', lambda k: k[1].replace('3,990', '3,956') + extra + '.', base, count=1)
    for cls in (Model, Whole):
        m, bad = go(run, cls); print(cls.__name__, run[-150:] if cls is Model else '', 'balance', m.ledger(0).posted_balance, 'fees back', [m.page(0, j).fees_back for j in range(m.ledger(0).cycles_closed)], 'holds', [x[3] for x in m.judge(0)], 'charged', [m.charged(0, j) for j in range(m.ledger(0).cycles_closed)], 'violated', bad)
