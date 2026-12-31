#!/usr/bin/env python3
"""Every pairing of the network's answer and the issuer's late answer, for a purchase of 20,000 with 50,000 left, a midnight later, with and without the
report (true) and with the marks.  Columns: log entry and reserved at once | after the 10:00 step: state response flags hold, recon_breaks, left | after the
report at 10:30 and the 11:00 step: state legs hold left | with an answer in time at 12:00 and no report: flags and breaks at midnight."""
from cardrules import *; from cardrules.records import *
H = 3600 * 10 ** 9; S = 'PENDING OPEN CLEARED DECLINED EXPIRED'.split()
def run(net, late, end):
    p = Params(A=2, START_DAY=21184, DAYS=9, N=40, I=4, RUN_TAG=7, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5, STANDIN_DAY2_SUM=75000, STANDIN_DAY3_SUM=75000, STANDIN_DAY4_SUM=75000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
    m = Model(17, p); T = m.START_NS; a = m.apply; a(account_open(p, 0, T - H, 50000, 1)); a(tick(T)); t = T + 9 * H; x = 20000; n = 0; kw = dict(answer=9000)
    if net == 'refused, over one approval': x = 20001
    if net == 'refused, over the sum':
        p.STANDIN_DAY_SUM = 19999; m = Model(17, p); a = m.apply; a(account_open(p, 0, T - H, 50000, 1)); a(tick(T))
    if net == 'beyond the log':
        for k in range(16): a(auth_decide(p, 0, k, t, 1, issuer=9)); a(auth_record(p, 0, k, t, 1, issuer=9))
        n = 16
    if net == 'in time': kw = dict(answer=0)
    if late == 'before the request': a(late_answer(p, 0, n, t, x, **kw))
    if net != 'nothing asked': a(auth_decide(p, 0, n, t, x, **kw)); a(auth_record(p, 0, n, t, x, **kw))
    if net == 'refused, failed check (8)': m.auth(0).decision_log = 8; m.auth(0).standin_sum = 0; m.auth(0).standin_count = 0; m.auth(0).standin_block = 0
    L = lambda y, **k: a(late_answer(p, 0, n, t + 9 * 10 ** 9, y, **dict(kw, **k)))
    {'yes': lambda: L(x), 'yes, 15,000': lambda: L(15000), 'no': lambda: L(50001), 'yes twice': lambda: (L(x), L(x)), 'no then yes': lambda: (L(50001), L(x)), 'forged, other issuer': lambda: L(x, issuer=2)}.get(late, lambda: None)()
    s = m.auth(0); i = n; log = s.decision_log >> 4 * i & 15 if i < 16 else '-'; one = f'{log}; {s.holds_window}'
    a(tick(T + 10 * H)); q = m.approval(0, n); left = lambda: m.auth(0).open_to_buy
    two = f'{S[q.state]} {q.response} f{q.flags} hold {q.hold} rb {m.world.recon_breaks} left {left()}'
    if end: 
        a(advice(p, 0, n, T + 10 * H + 1, x)); a(tick(T + 11 * H)); return one, two, f'{S[q.state]} legs {q.legs} f{q.flags} hold {q.hold} left {left()}'
    k = n + 1; a(auth_decide(p, 0, k, T + 12 * H, 1)); a(auth_record(p, 0, k, T + 12 * H, 1)); a(tick(T + 24 * H)); return f'f{q.flags} breaks {m.world.standin_breaks}'
if __name__ == '__main__':
    for net in ('approved', 'refused, over one approval', 'refused, over the sum', 'refused, failed check (8)', 'beyond the log', 'in time', 'nothing asked'):
        print('\nnetwork:', net)
        for late in ('yes', 'no', 'yes, 15,000', 'never', 'yes twice', 'no then yes', 'forged, other issuer', 'before the request'):
            print(f'  {late:22}', ' | '.join(run(net, late, True)), '|', run(net, late, False))
