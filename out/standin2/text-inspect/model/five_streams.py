#!/usr/bin/env python3
"""Five short streams that no worked example has, with the values of my model and of both author models, and which of my plants each catches."""
from cheap import *; import my_plants as mp
from cardrules import *; from cardrules.records import *; from small import KW
H = 3600 * 10 ** 9
def run(limit, evs, N=40):
    d = dict(R=17, A=1, START_DAY=21184, DAYS=31, N=N, I=1, RUN_TAG=1, **KW); p = Params(**{k: v for k, v in d.items() if k != 'R'}); m = Model(17, p); T = m.START_NS
    recs = [account_open(p, 0, T - H, limit, 15), tick(T)]
    for f, *a in evs: recs.append(f(p, T, *a))
    return d, p, recs
req = lambda p, T, n, h, x, late: auth_decide(p, 0, n, T + int(h * H), x, answer=9000 if late else 0)
rec = lambda p, T, n, h, x, late: auth_record(p, 0, n, T + int(h * H), x, answer=9000 if late else 0)
rep = lambda p, T, n, h, x: advice(p, 0, n, T + int(h * H), x)
ans = lambda p, T, n, h, x, ms=9000: late_answer(p, 0, n, T + int(h * H), x, answer=ms)
tk = lambda p, T, h: tick(T + int(h * H))
S = {
 'E1 a late yes on an account that is over its limit': (10000, [(req, 0, .1, 20000, 1), (rec, 0, .1, 20000, 1), (rep, 0, .2, 20000), (tk, 1), (req, 1, 1.1, 5000, 1), (ans, 1, 1.2, 5000)]),
 'E2 entry 15 and a request beyond the log': (100000, [(req, 0, .01, 100, 1)] + [(req, n, .01 * (n + 1), 100, 0) for n in range(1, 15)] + [(req, 15, .2, 100, 1), (req, 16, .3, 5000, 1), (ans, 16, .4, 5000), (ans, 15, .5, 100)]),
 'E3 a late answer that carries an answer time of 0': (50000, [(req, 0, .1, 20000, 1), (ans, 0, .2, 20000, 0)]),
 'E4 a late answer stamped before the last step, for a request behind it': (50000, [(tk, 1), (req, 0, 1.1, 20000, 1), (ans, 0, .9, 20000)]),
 'E5 a late yes above the request and above the greatest amount of the network': (50000, [(req, 0, .1, 5000, 1), (rec, 0, .1, 5000, 1), (ans, 0, .2, 25000)]),
}
for k, (limit, evs) in S.items():
    d, p, recs = run(limit, evs); m = Model(17, p)
    for r in recs: m.apply(r)
    y = c.state(c.played(c.new_a, d, recs)[0]); a, b = c.played(c.new_a, d, recs)[0], c.played(c.new_b, d, recs)[0]
    same = life.table(a) == bytes(m.table) and life.table(b) == bytes(m.table); q = m.auth(0); hit = []
    for what, *pairs in mp.P:
        mod = c.plant(pairs)
        try: s = c.state(c.played(lambda d: c.new_b(d, mod), d, recs)[0]) != y
        except c.STOPS: s = True
        if s: hit.append(what.split()[0])
    print(k, '| three models equal', same, '| log %016x' % q.decision_log, 'holds_window', q.holds_window, 'open_to_buy', q.open_to_buy, '| caught:', *hit, flush=True)
