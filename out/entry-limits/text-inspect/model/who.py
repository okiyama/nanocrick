"""who.py: the five rows of design section 3.1 under both answers to the question whose numbers these are.
own: the cardholder goes on with numbers of his own; shared: his next number is the one after the highest the network has seen.  He has used 1 number before."""
from lock2 import *
def play(att, shared, N=2048):
    p = P(60, N=N); m = Model(20, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(tick(T0)); own = 0
    def chip(h):
        nonlocal own
        n = max(own, m.auth(0).network_next) if shared else own; own = n + 1
        if n >= N: return 'no number left'
        e = len(m.egress); m.apply(v12.leg(p, auth_decide, 0, n, T0 + h * H + 9000, 100, 'chip')); return 'yes' if len(m.egress) > e else 'no'
    out = [chip(0)]; m.apply(tick(T0 + H))
    for n in att(m.auth(0).network_next, N, 1): m.apply(v12.leg(p, auth_decide, 0, n, T0 + H + 1000, 1, 'on file'))
    for h in range(1, 140):
        if h > 1:
            for n in att(m.auth(0).network_next, N, h): m.apply(v12.leg(p, auth_decide, 0, n, T0 + h * H + 1000, 1, 'on file'))
        out.append(chip(h)); m.apply(tick(T0 + (h + 1) * H))
    return out[1], out[2], sum(x != 'yes' for x in out[2:]), out[-1]
rows = {'one, the last number': lambda s, N, h: (N - 1,) if h == 1 else (), 'one for every sixteen left': lambda s, N, h: range(s + 15, N + 15, 16) and [min(x, N - 1) for x in range(s + 15, N + 15, 16)] if h == 1 else (),
        'one, sixteen ahead, once': lambda s, N, h: (s + 15,) if h == 1 else (), 'one an hour, sixteen ahead': lambda s, N, h: (s + 15,) if s + 15 < N else (), 'sixteen, the next numbers, once': lambda s, N, h: range(s, s + 16) if h == 1 else (), 'a hundred, the next numbers, once': lambda s, N, h: range(s, s + 100) if h == 1 else ()}
for k, f in rows.items():
    for sh in (False, True): r = play(f, sh); print(f'{k:36} {"shared" if sh else "own":7} same hour {r[0]:4} next hour {r[1]:4} unanswered of the 138 chip purchases after that hour {r[2]:4} last {r[3]}')
