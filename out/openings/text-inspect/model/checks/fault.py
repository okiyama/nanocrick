"""My own stream of the old fault: account 0 (cycle day 17) opens on 19 Mar 09:30 in a gap of the TICKs from 16 Mar 12:00 to 20 Mar 06:00; account 1 (cycle day 5) on 20 Apr in a gap from 1 Mar to 21 Apr; purchases never paid."""
import sys, os, struct
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model'); sys.dont_write_bytecode = True
from cardrules import *; from cardrules.records import *
from cardrules.model import iso, epoch_day, civil
H = 3600 * 10 ** 9; sd = epoch_day(2028, 3, 1)
def stream(second):
    p = Params(2, sd, 92, 4, 4, 1, 3000, 4100, 7); t0 = sd * DAY_NS; ev = []; k = 0
    at = lambda m, d, h=0, mi=0: epoch_day(2028, m, d) * DAY_NS + h * H + mi * H // 60
    gap = [(at(3, 16, 12), at(3, 20, 6))] if not second else [(at(3, 1), at(4, 21))]
    for i in range(92 * 4 + 1):
        t = t0 + i * 6 * H; k += 1
        if any(a < t < b for a, b in gap): continue
        ev.append((t, 0, tick(t, k)))
        if t % DAY_NS == 0: ev.append((t, 1, checkpoint(t, (t - t0) // DAY_NS + 1)))
    if not second: a, t, cd, x = 0, at(3, 19, 9, 30), 17, 20_000
    else: a, t, cd, x = 1, at(4, 20, 15), 5, 60_000
    ev.append((t, 2, account_open(p, a, t, 90_000, cd, 1))); u = t + H
    for q, f in enumerate((auth_decide, auth_record)): ev.append((u, 3 + q, f(p, a, 0, u, x, seq=2)))
    ev.append((u, 5, clearing(p, a, 0, u, x, seq=3)))
    ev.sort(key=lambda e: e[:2]); return p, [e[2] for e in ev] + [eos(p.START_DAY * DAY_NS + 92 * DAY_NS)]
def show(m, a):
    l = m.ledger(a); s = []
    for c in range(l.cycles_closed):
        z = m.statement(a, c); s.append(f'{iso(z.closing_day)} purchases {getattr(z, "purchases", "")} balance {z.new_balance} minimum {z.minimum_due if m.R > 1 else "-"} due {iso(z.due_day) if m.R > 1 else "-"} late fee {z.late_fee if m.R > 2 else "-"}')
    return s
if __name__ == '__main__':
    for sec in (0, 1):
        p, recs = stream(sec); a = sec; print('stream', sec + 1, len(recs), 'records; account opened', '2028-03-19' if not sec else '2028-04-20')
        for R in (1, 2, 3, 4, 5, 7, 18):
            m = Model(R, p); [m.apply(r) for r in recs]; print(' R', R, 'opening_day', m.ledger(a).opening_day if R >= 18 else '-', 'balance', m.ledger(a).posted_balance); [print('     ', x) for x in show(m, a)]
            if R in (3, 4): d = f'fault/s{sec+1}r{R}'; os.makedirs(d, exist_ok=True); open(d + '/ingress.bin', 'wb').write(b''.join(recs)); open(d + '/model.table', 'wb').write(bytes(m.table))
