"""Wrong programs of my own model against my own invariants, on my own streams, with the ingress. Which are silent; what a cheap check would add."""
import sys, types; sys.dont_write_bytecode = True
from collections import Counter
from gen import make
import cardrules; from cardrules import v22, Params
from cardrules.inv22 import *
SRC = open(v22.__file__).read()
M = [("right", []),
 ("the waiver goes before the correction", [("            if g.asked & 2 and z.due_day < t:", "            if g.asked & 1 and g.waived_day == 0 and m.charged(a, j) > 0:\n                x = m.judge(a)[j][3]; g.waived = x; g.waived_day = t; l.posted_balance -= x\n            if g.asked & 2 and z.due_day < t:")]),
 ("the places go from last to first", [("        for j in range(cc):\n            g = m.page(a, j); z", "        for j in reversed(range(cc)):\n            g = m.page(a, j); z")]),
 ("a correction gives grace back", [("g.fees_back += x; l.posted_balance -= x", "g.fees_back += x; l.posted_balance -= x; l.grace = 0")]),
 ("the late fee is capped by the printed minimum", [("f = min(amount, need) if new", "f = min(amount, z.minimum_due) if new")]),
 ("a waiver on the due day does not count at that test", [("by(pg[k - 1].waived_day, due)", "by(pg[k - 1].waived_day, due - 1)")]),
 ("the repeat looks at seven", [("J[max(0, v - 7):v - 1]", "J[max(0, v - 8):v - 1]")]),
 ("the bound looks one place back only", [("for k in range(j + 1))", "for k in range(max(0, j - 1), j + 1))")]),
 ("the bound is each place's own", [("for k in range(j + 1))", "for k in (j,))")]),
 ("interest without a bound", [("min(g.interest_asked, room)", "g.interest_asked")]),
]
def build(pairs):
    s = SRC
    for a, b in pairs: assert s.count(a) == 1, (a, s.count(a)); s = s.replace(a, b)
    mod = types.ModuleType('cardrules.v22x'); mod.__package__ = 'cardrules'; exec(compile(s, 'v22x', 'exec'), mod.__dict__); return mod.Model22
def cheap(m):
    """A waiver that comes at or after the correction of its own place finds nothing: the corrected statement has no fee that holds."""
    return [(a, j) for a in range(m.p.A) for j in range(m.C) if m.page(a, j).waived and 0 < m.page(a, j).corrected_day <= m.page(a, j).waived_day]
def order(m):
    """Replays fees_back and waived from the table: the credits in the order of day, place, correction before waiver."""
    out = []
    for a in range(m.p.A):
        cc = m.ledger(a).cycles_closed; pg = [m.page(a, j) for j in range(cc)]; keep = [(g.corrected_day, g.waived_day, g.interest_day, g.fees_back, g.waived) for g in pg]; steps = set()
        for j, k in enumerate(keep):
            if k[0]: steps.add((k[0], j, 0))
            if k[2]: steps.add((k[2], j, 0))
            if k[1]: steps.add((k[1], j, 1))
        for g in pg: g.corrected_day = g.waived_day = g.interest_day = 0
        given = [[0, 0] for _ in pg]
        for day, j, what in sorted(steps):
            g = pg[j]
            if what == 0:
                if keep[j][0] == day: g.corrected_day = day
                if keep[j][2] == day: g.interest_day = day
                J = Right.judge(m, a); given[j][0] += sum(m.charged(a, c) - (J[c][3] if pg[c].waived_day == 0 else 0) for c in range(cc)) - sum(map(sum, given))
            else: given[j][1] = Right.judge(m, a)[j][3]; g.waived_day = day
        for g, k in zip(pg, keep): g.corrected_day, g.waived_day, g.interest_day = k[0], k[1], k[2]
        out += [(a, j) for j, k in enumerate(keep) if (k[3], k[4]) != tuple(given[j])]
    return out
Right = build([])
S = []
for s in range(int(sys.argv[1]), int(sys.argv[2])):
    d, recs = make(s)
    if d['DAYS'] <= 230: S.append((d, recs))
print(len(S), 'streams')
for what, pairs in M:
    cls = build(pairs); hit = 0; inv = Counter(); c1 = c2 = 0
    for (d, recs) in S:
        p = Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS'], 65535, 65535); m, right = cls(22, p), Right(22, p); J = Journal(); ck = Checker22(); bad = set(); other = False
        for i, r in enumerate(recs):
            o = m.apply(r); right.apply(r); J.note(r, o, m)
            if o == 'checkpoint': other |= m.table != right.table; bad |= {str(v[0] if isinstance(v, tuple) else v) for v in ck.check(m, J if i > len(recs) - 4 else None)}
        hit += other; inv.update(bad); c1 += bool(cheap(m)); c2 += bool(order(m))
    print(what, '| shows on', hit, '| invariants', dict(inv), '| waived beside a correction', c1, '| replay of the credits', c2, flush=True)
