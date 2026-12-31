#!/usr/bin/env python3
"""lock2.py: what a stranger without a key does to one account at the second head.  N numbers; the cardholder makes one chip purchase and one on file every
hour with numbers of his own, in order, whether they are answered or not.  Prints for each attack how many of the cardholder's purchases got no answer."""
from figures import *
def run(attack, N, hours, mutate=(), mine=(('chip', 0), ('on file', 0)), quiet=(), per=1):
    p = P(60, N=N); m = Model(20, p, mutate); T0 = p.START_DAY * DAY_NS
    m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(tick(T0)); own = 0; log = []; sent = 0
    for h in range(hours):
        s = m.auth(0)
        for n in attack(h, m.auth(0), N, own):
            if n < N: m.apply(v12.leg(p, auth_decide, 0, n, T0 + h * H + 1000, 1, 'on file')); sent += 1
        if h % per == 0:
            for words, _ in mine:
                if own >= N: break
                e = len(m.egress); t = T0 + h * H + 2000; m.apply(v12.leg(p, auth_decide, 0, own, t, 100, words)); s = m.auth(0); i = own - s.window_base
                a = 'yes' if len(m.egress) > e else 'none' if i < 0 or i > 15 or not s.decision_log >> 4 * i & 15 else 'code %d' % (s.decision_log >> 4 * i & 15)
                log.append((h, own, words, a)); own += 1
        m.apply(tick(T0 + (h + 1) * H))
    return sent, log
def show(what, r):
    sent, log = r; c = {}
    for h, n, w, a in log: c.setdefault(w, {}).setdefault(a, []).append(h)
    print('%-78s' % what, 'requests', sent, '|', '; '.join('%s: %s' % (w, ', '.join('%s %d (hours %d to %d)' % (a, len(v), v[0], v[-1]) for a, v in sorted(d.items()))) for w, d in c.items()))
walk = lambda h, s, N, own: range(s.network_next + 15, N + 15, 16) if h == 0 else ()
def last(h, s, N, own): return (N - 1,) if h == 0 else ()
def walked(h, s, N, own):
    if h: return ()
    out = list(range(15, N, 16)); return out + ([N - 1] if out[-1] != N - 1 else [])
def hourly(k): return lambda h, s, N, own: (s.network_next + 15,) if h < k else ()
def thrifty(h, s, N, own): return (s.network_next + 15,) if own >= s.window_base else ()
def fill(k): return lambda h, s, N, own: range(max(own, s.network_next), max(own, s.network_next) + 16) if h < k else ()
if __name__ == '__main__':
    for mut in ((), ('any number',), ('window only from the log',)):
        print('---', mut or 'the rule of the text')
        for N in (256, 2048) if not mut else (256,):
            show(f'N {N}: one request, the last number', run(last, N, 200, mut))
            show(f'N {N}: every sixteenth number, in the first hour', run(walked, N, 200, mut))
        show('N 256: one an hour, sixteen ahead, for 1 hour, then none', run(hourly(1), 256, 200, mut))
        show('N 256: the same for 5 hours', run(hourly(5), 256, 200, mut)); show('N 256: the same for 10 hours', run(hourly(10), 256, 200, mut))
        show('N 256: only when the cardholder has caught up', run(thrifty, 256, 128, mut))
        show('N 256: sixteen next numbers, in one hour', run(fill(1), 256, 100, mut))
