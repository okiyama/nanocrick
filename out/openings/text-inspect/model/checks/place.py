"""Third look: for each first statement that the held day adds against the last day, its closing day beside the day on which the opening stands in the stream.
The place is the greatest timestamp of an accepted TICK before the opening, and the median timestamp of the eight data records next to it, the openings left out."""
import sys, collections; from third import *
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
C = collections.Counter(); show = []; lead = collections.Counter()
for name, p, recs in jobs():
    if str(name).startswith('dated'): continue
    h, l = Held(18, p), Last(18, p); at = {}
    for i, r in enumerate(recs):
        h.apply(r); l.apply(r)
        for a in range(p.A):
            if h.auth(a).status and a not in at: at[a] = i
    for a, i in at.items():
        if not h.ledger(a).cycles_closed or not h.ledger(a).opening_day: continue
        cd = h.auth(a).cycle_day; D = lambda m: p.START_DAY + m.ledger(a).opening_day - 2; k = nxt(D(h), cd)
        if not k < nxt(D(l), cd): continue
        data = lambda q: q[22] == 1 and U(q, 20, 2) != 1
        near = [U(q, 8, 8) for q in reversed(recs[:i]) if data(q)][:4], [U(q, 8, 8) for q in recs[i + 1:] if data(q)][:4]
        m = sorted(near[0] + near[1]); mid = m[len(m) // 2] if m else 0; own = U(recs[i], 8, 8); C['added'] += 1
        place = mid // DAY_NS; C['for a day before that of the place'] += k < place; C['for the very day of the place'] += k == place; C['after it'] += k > place
        if k <= place:
            late = (mid - own) / 3.6e12; lead['stamped up to 1 h before the median' if late <= 1 else 'up to 3 h' if late <= 3 else 'up to 26 h' if late <= 26 else 'more'] += 1
            show.append((name, a, 'closing', k - p.START_DAY, 'stamped', round(own / DAY_NS - p.START_DAY, 2), 'before', [round(x / DAY_NS - p.START_DAY, 2) for x in near[0]], 'after', [round(x / DAY_NS - p.START_DAY, 2) for x in near[1]]))
print(dict(C), dict(lead)); [print(' ', s) for s in show[:45]]
