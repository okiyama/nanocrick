"""Call 45: one run, look by look: the copies named, the account without the payments, and the account that PAY-219 compares with.
python3 looks45.py DRAW SEED R FEE FROM TO COPY...   (days of the run; JOINED a tree at 5cd61a91; through light.sh)"""
import sys
import m45
from d45 import spec

draw, seed, R, fee, lo, hi = sys.argv[1], *map(int, sys.argv[2:7])
par, recs, told = m45.DRAWS[draw](seed, R, fee)
m45.tell(par, told)
ms = {n: m45.make_a(*spec(n))(**par) for n in sys.argv[7:]}
for x in recs:
    for m in ms.values():
        m.push(x)
a = next(iter(ms.values()))
gone = {a.M0 + k: y for k, y in a.places(0) if y.state == 2}
span = [(y.credited_cycle, y.returned_cycle, y.returned_day) for y in gone.values()]
print('  payments that came back (credited day, returned day, fee_charged, marks):', [(y.credited_day - par['START_DAY'] + 1, y.returned_day - par['START_DAY'] + 1, y.fee_charged, y.marks) for y in gone.values()])
print('  disputes (opened_on, credited_on, state, disputed, credited):', [(d.opened_on + 1, d.credited_on + 1, d.state, d.disputed, d.credited) for d in a.disputes(0) if d.state])
ms = {n: m45.make_a(*spec(n))(**par) for n in sys.argv[7:]}
lb, lc, mb = [], [], []
w, c = m45.joined_a.Model(**par), m45.ByDayFloor(**par)
c.span = span
marks = lambda m: ''.join(str(d.marks) if d.state else '-' for d in m.disputes(0))[:6]
i, was = 0, None
for x in recs:
    for m in ms.values():
        m.push(x)
    if not (x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone):
        w.push(x)
        c.push(x)
    if m45.is_tick(x):
        t = int.from_bytes(x[8:16], 'little') - par['START_DAY'] * m45.DAY_NS
        lb.append(m45.look(w) + (marks(w),)); lc.append(m45.look(c))
        now = [m45.look(m) + (marks(m),) for m in ms.values()] + [lb[i], lc[i]]
        if lo <= t // m45.DAY_NS + 1 <= hi and now != was:
            print('day %3d %02d:00 | %s | without %s | PAY-219 %s' % (t // m45.DAY_NS + 1, t % m45.DAY_NS // m45.HOUR, ' | '.join('%s %s' % (n, m45.look(m) + (marks(m),)) for n, m in ms.items()), lb[i], lc[i]))
        was, i = now, i + 1
