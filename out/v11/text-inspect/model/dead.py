"""Each side of each day of the 60 days and of the last day, for every cycle day, with and without a missing TICK across it; my model against
my reading of 1026.13(b)(1) and (c)(2), written here with calendar dates and no function of the model."""
import sys; sys.dont_write_bytecode = True
import datetime
from cardrules import *
from cardrules.records import *
D0 = datetime.date(1970, 1, 1); S0 = 21184; dt = lambda e: D0 + datetime.timedelta(e); ep = lambda d: (d - D0).days
def run(cyc, start, claim_day, vday=None, gap=(), days=230, posted=0, reason=3, shown=None, v=2):
    p = Params(A=1, START_DAY=start, DAYS=days, N=2, I=1, RUN_TAG=5, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=2); m = Model(11, p); T = lambda d, s: (d * 86400 + s) * 10**9
    ev = [(T(start, 0), account_open(p, 0, T(start, 0), 99999999, cyc, rate=2499)), (T(start + posted, 100), part(p, 0, 0, T(start + posted, 100), 50000, 0, 0))]
    q = start + posted; g = 0; c = start
    while True:                                                # the statement that shows the posting: its closing day is the first cycle day on or after it
        if dt(c).day == cyc and c >= q: break
        g += dt(c).day == cyc; c += 1
    ev += [(T(claim_day, 43200), claim(p, 0, 0, T(claim_day, 43200), 50000, reason, 0, 0, g, q))]
    if vday: ev.append((T(vday, 43200), verdict(p, 0, 0, T(vday, 43200), 50000, v)))
    ev.sort(key=lambda e: e[0]); i = 0; hist = {}
    for d in range(start + 1, start + days + 1):
        if any(a <= d < b for a, b in gap): continue
        while i < len(ev) and ev[i][0] < T(d, 0): m.apply(ev[i][1]); i += 1
        m.apply(tick(T(d, 0))); hist[d] = m.dispute(0, 0).state
    return m, hist, c + 1                                     # c + 1: the day of the cut, on which the statement is sent
def last_day(r, cyc):
    """Two complete billing cycles after receipt, no later than 90 days: the cycle of the receipt is not complete."""
    d = dt(r); n = 0; e = r
    if d.day == cyc: n = 1                                    # received on a closing day: that cycle ends the same day; the next two are complete
    while True:
        if dt(e).day == cyc and e > r: n += 1
        if e > r and dt(e).day == cyc and n == 3: return min(e, r + 90)
        e += 1
bad = []; N = 0
for cyc in range(1, 29):
    for start in (S0, S0 + 40, S0 + 59, S0 + 200, S0 + 305):
        _, _, sent = run(cyc, start, start + 1)
        for off, want in ((59, 1), (60, 1), (61, 10)):
            for gap in ((), ((sent + 50, sent + 60),), ((sent + 60, sent + 62),)):
                m, h, _ = run(cyc, start, sent + off, gap=gap); st = m.dispute(0, 0).state; N += 1
                if (st == 10) != (want == 10): bad.append(('60', cyc, start - S0, off, gap, st))
        r = start + 3 + (cyc * 7) % 25; L = last_day(r, cyc)
        for off in (-1, 0, 1):
            for gap in ((), ((L - 1, L + 1),), ((L, L + 3),), ((L + 1, L + 2),)):
                m, h, _ = run(cyc, start, r, vday=L + off, gap=gap); N += 1; x = m.dispute(0, 0)
                step = min(d for d in h if d > L + off)       # the step that takes the verdict in; its first day may be after L + off only if the record came late
                if x.resolve_on + start != L: bad.append(('L', cyc, start - S0, r - start, x.resolve_on + start - L))
                want = 4 if off <= 0 else 5
                if x.state != want: bad.append(('v', cyc, start - S0, off, gap, x.state))
                if want == 5 and x.credited_on + start != L: bad.append(('day', cyc, off, gap))
print(N, 'runs; not as the calendar says:', len(bad), bad[:12])
