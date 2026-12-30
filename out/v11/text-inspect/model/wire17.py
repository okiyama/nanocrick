"""WIRE-017 at R = 11: two streams that differ in the timestamp of one accepted claim, one second later."""
from story import *
import story
from cardrules.records import *
def tab(sec):
    p = Params(A=1, START_DAY=21184, DAYS=30, N=2, I=1, RUN_TAG=5, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=2); m = Model(11, p); T = lambda d, s: ((21184 + d) * 86400 + s) * 10**9
    for b in (account_open(p, 0, T(0, 0), 99999999, 1, rate=2499), part(p, 0, 0, T(0, 100), 50000, 0, 0), tick(T(1, 0)), claim(p, 0, 0, T(4, sec), 50000, 3, 0, 0, 0, 21184), tick(T(5, 0)), checkpoint(T(5, 0), 1)): m.apply(b)
    return bytes(m.table), p
(a, p), (b, _) = tab(43200), tab(43201)
print('slots that differ', {i // 64 for i in range(len(a)) if a[i] != b[i]}, 'bytes', [i % 64 for i in range(len(a)) if a[i] != b[i]], 'DISPUTE slot', p.dispute(0, 0))
