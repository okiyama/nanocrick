"""lock3.py: a stranger who does not know the account's number, and one whose requests are refused and cost no point."""
from lock2 import *
from cardrules.records import seal
def go(N, start, style):
    p = P(60, N=N); m = Model(20, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(tick(T0)); own = 0
    def chip(t): 
        nonlocal own
        e = len(m.egress); m.apply(v12.leg(p, auth_decide, 0, own, t, 100, 'chip')); own += 1; return len(m.egress) > e
    ok = [chip(T0 + 1000 + k) for k in range(start)]; m.apply(tick(T0 + H)); h = 1
    ends = [*range(15, N, 16)]; ends += [N - 1] if ends[-1] != N - 1 else []
    for n in ends:
        b = bytearray(v12.leg(p, auth_decide, 0, n, T0 + h * H + 1, 1 if style != 'above the ceiling' else 99_999_999, 'chip' if style == 'chip without a value' else 'on file', **({'iss': 99} if style == 'wrong issuer' else {})))
        if style == 'chip without a value': b[85] = 0; b[88:96] = bytes(8); seal(b)
        m.apply(bytes(b))
    s = m.auth(0); pts = s.entry_points; m.apply(tick(T0 + (h + 1) * H)); h += 1; got = 0
    for k in range(20): got += own < N and chip(T0 + h * H + 1000 + k)
    print(f'N {N}, cardholder has used {start}, {style}: {len(ends)} requests, points used {pts}, network_next {m.auth(0).network_next}, dropped {getattr(m, "dropped", 0)}; chip purchases answered after it {got} of 20')
for st in ('one cent', 'above the ceiling', 'chip without a value', 'wrong issuer'):
    for N, s in ((256, 0), (256, 10), (2048, 14)): go(N, s, st)
