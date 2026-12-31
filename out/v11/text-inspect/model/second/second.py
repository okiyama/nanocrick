"""Second look: (a) DISP-148 against a stream; (b) DISP-144 against a payment that was not credited."""
from story import *
import cardrules.v11 as v
def go(day):
    rows = [('1 Jan', 'purchase 0 of 100,000'), (day, 'claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0'), ('5 Mar 12:00', 'verdict 0: upheld 100,000')]
    p = Params(A=2, START_DAY=sv.S0, DAYS=70, N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8); pay = [0]
    ev = [(sv.S0 * DAY_NS, 0, account_open(p, 0, sv.S0 * DAY_NS, 100000, 1, rate=0))] + [(t, k, b) for i in range(1, 71) for t in [(sv.S0 + i) * DAY_NS] for k, b in ((1, tick(t)), (1, checkpoint(t, i)))]
    for t, w in rows:
        t = sv.when(t if ':' in t else t + ' 12:00'); ev += [(t, 2, b) for b in sv.build(p, w, t, pay)]
    t = sv.when('8 Mar 12:00'); ev.append((t, 3, auth_decide(p, 0, 5, t, 40000))); ev.sort(key=lambda e: e[:2]); m = Model(11, p)
    for e in ev: m.apply(e[2])
    return m
for d in ('2 Mar 12:00', '3 Mar 12:00'):
    m = go(d); print('(a) claim on', d, 'state', m.dispute(0, 0).state, 'egress response bytes', [bytes(x)[48:80].hex() for x in m.egress][-1])
print('egress equal but for the timestamp of the claim:', [bytes(x) for x in go('2 Mar 12:00').egress] == [bytes(x) for x in go('3 Mar 12:00').egress])
m = run(7300, 40, [('1 Jan', 'purchase 0 of 50,000'), ('26 Jan', 'claim 0: payment of 50,000 not credited, sent 20 Jan, statement 1'), ('3 Feb', 'verdict 0: upheld 50,000')]); show(m, '(b) the payment for S0 was missing; the claim names S1')
