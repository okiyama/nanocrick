#!/usr/bin/env python3
"""The eight rules that the text states otherwise than its source: each case under the rule of the source (a copy of the model with that rule put back)
and under the text, then attacks of my own on the rule of the text. Prints held / posted / free after every step at which one of them changes."""
import sys, re
sys.dont_write_bytecode = True
import cardrules.model as M
from cardrules import *
from cardrules.records import *
from cardrules.invariants import Checker
SRC = open(M.__file__).read()
def variant(*pairs):
    s = SRC
    for a, b in pairs:
        assert s.count(a) == 1, (s.count(a), a); s = s.replace(a, b)
    mod = type(sys)('cardrules.model_x'); mod.__package__ = 'cardrules'; mod.__file__ = M.__file__; sys.modules['cardrules.model_x'] = mod; exec(compile(s, 'x', 'exec'), mod.__dict__); return mod
JOINS = "if q.state != 1 or q.request_amount == 0: continue"
ENDS = "                if closes and (now >= m.life_end(q) if q.legs & 64 else now - q.settled_s >= m.p.HOLD_DAYS * DAY): continue\n"
LATE = "elif not any(ap[k].state == 1 for k in g[of[n]]): q.flags |= 4"
DRAFT = {
    1: variant(("x.request_amount + ap[b].request_amount <= MAX_AMOUNT", "x.request_amount + ap[b].request_amount - ap[b].reversed_amount <= MAX_AMOUNT")),
    2: variant((JOINS, JOINS.replace("== 0", "== 0 or n != r"))),
    3: variant((ENDS, "")),
    4: variant(("if fresh and any(ap[n].state == 4 for n in ns)", "if 0 and any(ap[n].state == 4 for n in ns)")),
    5: variant((LATE, "elif sum(m.left(ap[k]) for k in g[of[n]] if ap[k].state == 1) < min(d, m.excess(q)): q.flags |= 4")),
    8: variant(("def life_end(m, q): return (", "def life_end(m, q): return 1 << 60 if not q.first_day else (")),
}
DAY = 86400; H = 3600; S = 10 ** 9; START = 21184
def at(day, hh=0, mm=0): return ((START + day - 1) * DAY + hh * H + mm * 60) * S          # day 1 = 1 Jan 2028
def run(events, limit=50_000, days=80, hold=7, est=30, life=90, mod=M, step=6, show=True, name=''):
    p = M.Params(1, START, days, 8, 1, 1, 0, 0, hold, est, life); m = mod.Model(13, p); ck = Checker(); log = []; bad = set()
    recs = [(at(1, 0, 0) + 1, 0, account_open(p, 0, at(1) + 1, limit, 28))]
    for i, e in enumerate(events):
        t = e[1]
        if e[0] == 'est': rs = request(p, 0, e[2], t, e[3], 1)
        elif e[0] == 'fin': rs = request(p, 0, e[2], t, e[3], 0)
        elif e[0] == 'ext': rs = request(p, 0, e[2], t, e[3], 2, e[4])
        elif e[0] == 'dec': rs = [leg(DECIDE, p, 0, e[2], t, e[3], *e[4:])]
        elif e[0] == 'rec': rs = [leg(RECORD, p, 0, e[2], t, e[3], *e[4:])]
        elif e[0] == 'claim': rs = [part(p, 0, e[2], t, e[3], e[4], e[5])]
        elif e[0] == 'rev': rs = [reversal(p, 0, e[2], t, e[3])]
        recs += [(t, i + 1, r) for r in rs]
    for d in range(days + 1):
        for h in range(0, 24, step):
            if d == days and h: break
            t = at(d + 1, h); recs.append((t, -2, tick(t, 1)))
            if h == 0: recs.append((t, -1, checkpoint(t, d + 1)))
    last = None
    for t, _, r in sorted(recs, key=lambda x: x[:2]):
        o = m.apply(r)
        if r[22] == TICK:
            l = m.ledger(0); s = m.auth(0)
            now = (l.confirmed_holds, l.posted_balance, s.open_to_buy, tuple((n, q.state, q.flags, q.request_amount, q.hold, q.posted) for n in range(p.N) for q in [m.approval(0, n)] if q.legs or q.response))
            if now != last and (last or now[3]):
                x = (t // S) - START * DAY; log.append((x // DAY + 1, x % DAY // H, *now))
            last = now
        if o == 'checkpoint' and mod is M: bad |= {v[0] for v in ck.check(m)}
    if show:
        print(f'  {name}' + (f'   INVARIANTS {sorted(bad)}' if bad else ''))
        for d, h, held, posted, free, aps in log: print(f'     day {d:3} {h:02}:00  {held}/{posted}/{free}   ' + '  '.join(f'#{n} {"PEND OPEN CLEARED DECLINED EXPIRED REVERSED SERVED".split()[s]}{"+" + "|".join(w for b, w in ((1, "NO_APPROVAL"), (2, "OVER"), (4, "AFTER_END"), (8, "UNMATCHED")) if f & b) if f else ""} {r}h{hh}p{pp}' for n, s, f, r, hh, pp in aps))
    return m, log, bad, len(m.dead)
def both(k, title, ev, **kw):
    print(f'RULE {k}: {title}'); run(ev, mod=DRAFT[k], name='source', **kw); run(ev, name='text', **kw)
if __name__ == '__main__':
    X = 99_999_999; T = 99_999_999
    print('=== failing cases of the source')
    both(1, 'much reversed, then raised', [('est', at(1, 9), 0, X), ('rev', at(2, 9), 0, 60_000_000), ('ext', at(3, 9), 1, 50_000_000, 0), ('rev', at(4, 9), 0, X)], limit=T, days=40)
    both(2, 'asked anew, then extended', [('est', at(1, 9), 0, 30000), ('ext', at(33, 9), 1, 40000, 0), ('ext', at(60, 9), 2, 0, 0), ('claim', at(70, 9), 0, 38000, 0, 0)])
    both(3, 'added at the end of the life', [('est', at(1, 9), 0, 30000), ('ext', at(4, 23), 1, 5000, 0)], est=9, life=3, days=12)
    both(4, 'full amount after a part', [('est', at(1, 9), 0, 30000), ('claim', at(4, 9), 0, 10000, 0, 1), ('ext', at(33, 9), 1, 40000, 0), ('claim', at(35, 9), 0, 30000, 1, 1)])
    both(5, 'claim larger than what the open one has', [('est', at(1, 9), 0, 30000), ('ext', at(33, 9), 1, 10000, 0), ('claim', at(34, 9), 0, 38000, 0, 0)])
    both(8, 'longest life below the term', [('est', at(1, 9), 0, 30000), ('est', at(1, 9), 1, 10000), ('ext', at(2, 9), 2, 0, 1)], est=9, life=3, days=12)
