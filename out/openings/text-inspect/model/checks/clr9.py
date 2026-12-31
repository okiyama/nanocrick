"""After the third look: the kept, owed statements, judged by the accepted CLEARING records themselves. Every part of its own; a part is booked once per number (from version 7)."""
import sys, collections; from third import *
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little'); T = collections.Counter(); show = []
for name, p, recs in jobs():
    if str(name).startswith('dated'): continue
    h, l = Held(18, p), Last(18, p); parts = {}; pays = collections.defaultdict(list); cut = {}
    for r in recs:
        c0 = [h.ledger(a).cycles_closed for a in range(p.A)]; o = h.apply(r); l.apply(r); ts = U(r, 8, 8)
        if o == 'accepted' and U(r, 20, 2) == 4:
            a, n = divmod(U(r, 68, 4) - p.approval(0, 0), p.N); parts.setdefault((a, n, r[80]), (ts, None, r))
        if o == 'accepted' and U(r, 20, 2) == 5: pays[U(r, 16, 4) - 1 - p.A].append((ts, r))
        for a in range(p.A):
            if h.ledger(a).cycles_closed and not c0[a]: cut[a] = (h.world.last_settle_ns, {k: v for k, v in parts.items() if k[0] == a}, [h.approval(a, n).posted for n in range(p.N)], [h.approval(a, n).clearing_s for n in range(p.N)], [h.approval(a, n).legs for n in range(p.N)])
    for a, (S, pt, posted, last_s, legs) in cut.items():
        x = h.statement(a, 0); D = lambda m: p.START_DAY + m.ledger(a).opening_day - 2; cd = h.auth(a).cycle_day
        if not nxt(D(h), cd) < nxt(D(l), cd) or abs(x.new_balance) <= 100: continue
        T['kept and owed'] += 1; d = x.closing_day
        amt = lambda r: U(r, 24, 8)
        by = sum(amt(r) for (_, n, k), (ts, _, r) in pt.items() if ts // DAY_NS <= d); allp = sum(amt(r) for _, (ts, _, r) in pt.items())
        latest = sum(q for q, s, g in zip(posted, last_s, legs) if g & 2 and p.START_DAY - 1 + s // 86400 <= d)
        pay = sum(amt(r) for ts, r in dict((U(r, 68, 4) & 0xFFFF, (ts, r)) for ts, r in reversed(pays[a])).values() if ts // DAY_NS <= d)
        T['by the latest part: nothing'] += latest == 0; T['by the records: nothing cleared'] += by == 0; T['by the records: $1 or less cleared'] += by <= 100; T['by the records: $1 or less after payments, either way'] += abs(by - pay) <= 100
        T['parts of the records add up to the purchases'] += allp == x.purchases
        old = not any(q.clearing_amount for q in (h.approval(a, n) for n in range(p.N)) if q.legs & 2 and p.START_DAY - 1 + q.clearing_s // 86400 <= d); T['the rule of cost3.py (latest part, end of the run)'] += old; low = abs(by - pay) <= 100
        if old or low: show.append(('nine' if old else '', 'by the balance' if low else '', name, a, 'closing', d - p.START_DAY, 'purchases', x.purchases, 'new', x.new_balance, 'cleared by then', by, 'of', allp, 'payments by then', pay, [(n, k, round(ts / DAY_NS - p.START_DAY, 2), amt(r)) for (_, n, k), (ts, _, r) in sorted(pt.items())]))
print(dict(T)); [print(' ', s) for s in show]
