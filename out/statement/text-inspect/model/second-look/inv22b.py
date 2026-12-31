"""V2, V3, V19, V20, V24/25, VI2, VI3, VM1, VM2, VM3, VM4, VM5, VM6, VM8, VM9, VM10, VM11 in the words of PAGE-109 to 138, on my model's tables at every barrier. inv22b.py N FIRST"""
import sys; sys.dont_write_bytecode = True
from collections import Counter
import gen
from cardrules import Model, Params
from cardrules.model import minimum_due
from cardrules.v22 import notice
AMT = (1 << 31) - 1
def check(m, prev, bad):
    p = m.p; today = (m.world.last_settle_ns or m.START_NS) // gen.D8
    for a in range(p.A):
        l = m.ledger(a); n = min(l.cycles_closed, m.C); st = [m.statement(a, c) for c in range(n)]; pg = [m.page(a, c) for c in range(m.C)]; J = m.judgement(a); I = [m.interest(a, c) for c in range(n)]; F = [m.charged(a, c) for c in range(n)]; tested = [m.tested(a, c) for c in range(n)]
        def need(v, ok):
            if not ok: bad[v] += 1
        cr = [(g.waived_day, g.waived) for g in pg] + [(g.corrected_day, g.fees_back + g.interest_back) for g in pg]; day = lambda k: st[k].closing_day if k >= 0 else 0
        need('V4', l.posted_balance == (st[-1].new_balance if n else 0) + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee - sum(x for d, x in cr if d > day(n - 1)))
        need('VM1', sum(g.waived + g.fees_back for g in pg) == sum(F[c] - (0 if pg[c].waived_day else J[c].hold) for c in range(n)) and all((g.months >> 15) == (c < n and F[c] > 0 and J[c].hold == 0) if c < n and any(h.corrected_day for h in pg) else True for c, g in enumerate(pg)))
        need('VM1 mark', all((pg[c].months >> 15) == (F[c] > 0 and J[c].hold == 0) for c in range(n)))
        need('VM2', sum(g.interest_back for g in pg) == sum(I[c] - J[c].i for c in range(n)))
        for c in range(n):
            z, g, r = st[c], pg[c], J[c]; later = lambda d: any(h.corrected_day > d for h in pg); tag = st[c + 1].flags if c + 1 < n else l.past_due | l.grace & 2; quit_ = r.b0 < z.new_balance and r.q >= r.b
            need('V3', z.new_balance == (st[c - 1].new_balance if c else 0) + z.purchases - z.payments + z.late_fee + I[c] - sum(x for d, x in cr if day(c - 1) < d <= day(c)))
            fs = [0 if c == 0 or 0 < pg[c - 1].waived_day <= day(c) else x for x in ((J[c - 1].hold, F[c - 1]) if c else (0, 0))]; lo, hi = [minimum_due(z.new_balance, f, I[c]) for f in fs]
            need('V19', lo <= z.minimum_due <= hi and (later(day(c)) or z.minimum_due == lo))
            if tested[c] and not later(z.due_day):
                need('V20', (tag & 1) == (r.p < r.need)); need('VI2', c + 1 >= n or (tag >> 1 & 1) == (r.p < r.b and not quit_)); need('VI3', not tag & 1 or tag & 2 or quit_)
                need('V24', F[c] == (min(r.need, p.LATE_FEE_REPEAT if any(x.hold for x in J[max(0, c - 6):c]) else p.LATE_FEE_FIRST) if tag & 1 else 0))
            if not tested[c]: need('V20', not tag & 1)
            s = g.day_sum if c + 1 < n else l.interest_sum; before = J[c - 1].lost if c else False
            need('VM11', g.late_sum >= 0 and (c + 1 >= n or 0 <= g.day_sum <= st[c + 1].interest_sum and (later(day(c + 1)) or g.day_sum == st[c + 1].interest_sum)))
            if not r.lost and not before: need('VM11 free', s == (0 if c + 1 < n else g.day_sum))
            if r.lost and not before: q = g.late_sum + (r.b - r.p) * (z.due_day + 1 - z.cut_day); need('VM11 lost', s <= q and (any(h.corrected_day for h in pg) or s == q))
            hi = 0 if not tested[c] else st[c + 1].payments if c + 1 < n else l.cycle_payments; need('VM6', 0 <= g.counted <= hi)
            k = notice(z.new_balance, z.minimum_due, m.auth(a).rate); need('VM8', (g.months & 0x7FFF, g.months_cost, g.payment_36) == ((1201 if k[0] == 4 else k[1]), k[2], k[3])); need('VM5', not g.waived_day or F[c] > 0 and g.waived <= F[c])
            if m.clean and z.due_day < p.START_DAY + m.world.days_closed: need('VM4', not (g.asked & AMT and g.entered_day <= today and not g.corrected_day) and not (g.asked >> 31 and not g.waived_day and F[c] > 0))
        need('VI2', l.grace == (2 * J[-1].lost + (J[-2].lost if n > 1 else 0) if n else 0))
        for c, g in enumerate(pg):
            due = st[c].due_day if c < n else 1 << 30
            need('VM3', (bool(g.asked & AMT) == bool(g.entered_day)) and (not g.entered_day or g.right_day < g.entered_day) and (not g.waived_day or g.asked >> 31) and (g.waived_day or not g.waived) and (not g.corrected_day or g.asked & AMT and g.corrected_day >= g.entered_day) and (g.corrected_day or not g.fees_back + g.interest_back) and all(d == 0 or due < d <= today for d in (g.waived_day, g.corrected_day)))
            need('VM10', c < n or not any(g.raw()[8:]))
            if prev:
                o, on = prev[a]; b = o[c]; g2 = g.raw(); U = lambda t, x, y: int.from_bytes(t[x:x + y], 'little'); same = lambda x, y: b[x:x + y] == g2[x:x + y]; last = st[on - 1].closing_day if on else 0
                need('VM9', (U(b, 0, 4) & ~U(g2, 0, 4)) >> 31 == 0 and (not U(b, 0, 4) & AMT or (U(b, 0, 4) ^ U(g2, 0, 4)) & AMT == 0 and same(4, 4)) and (not U(b, 10, 2) or same(8, 4)) and (not U(b, 12, 2) or same(12, 2) and (same(16, 8) or U(b, 12, 2) > last and U(g2, 16, 4) >= U(b, 16, 4) and U(g2, 20, 4) >= U(b, 20, 4))) and (c >= on or (U(b, 14, 2) ^ U(g2, 14, 2)) & 0x7FFF == 0 and same(48, 16)) and U(b, 14, 2) >> 15 <= U(g2, 14, 2) >> 15 and (c + 1 >= on or U(g2, 32, 8) <= U(b, 32, 8) and U(g2, 40, 8) <= U(b, 40, 8)))
    return [([m.page(a, c).raw() for c in range(m.C)], min(m.ledger(a).cycles_closed, m.C)) for a in range(p.A)]
if __name__ == '__main__':
    bad = Counter(); n = 0; where = {}
    for s in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[1])):
        d, recs = gen.make(s); p = Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS'], 65535, 65535); m = Model(22, p); prev = None
        for i, r in enumerate(recs):
            if m.apply(r) == 'checkpoint':
                b0 = Counter(bad); prev = check(m, prev, bad); n += 1
                for v in bad - b0: where.setdefault(v, (s, i))
    print(n, 'barriers', dict(bad), where)
