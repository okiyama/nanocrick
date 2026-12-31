"""Wrong readings of the interest added at a return (and a few of the rest), each planted by a change of text in cardrules/pay.py, asked of: the examples, the vectors, my invariants and the ghost on STREAMS own streams.
plants_v15.py [STREAMS] [--only TEXT]"""
import sys, types, collections, re
sys.dont_write_bytecode = True
import cardrules, cardrules.pay as pay, cardrules.model
import stated_v15 as st, vectors_v15 as vec, random_v15 as rnd
SRC = open(pay.__file__).read()
P = [  # name, old, new
 ('1 days lifted from the day after the credit', 'if d >= q.credited_day and', 'if d > q.credited_day and'),
 ('2 days lifted from the day of the time stamp', 'if d >= q.credited_day and', "if d >= min(q.credited_day, max(q.paid_ns // DAY_NS, START)) and"),
 ('3 a day in credit is lifted from 0, not from below 0', 'D[d][0] != CLOSED: D[d][0] += q.amount', 'D[d][0] != CLOSED: D[d][0] = max(0, D[d][0]) + q.amount'),
 ('4 the difference of the sums is divided, not the sums apart', 'i = q * s.rate // 3_650_000; add = i - E[k][1]', "sq = m.statement(a, k).interest_sum + m.mem.get((a, k), 0); add = (q - sq) * s.rate // 3_650_000; m.mem[(a, k)] = q - m.statement(a, k).interest_sum; i = E[k][1] + add"),
 ('5 all closed cycles in one division', 'i = q * s.rate // 3_650_000; add = i - E[k][1]', "m.mem[k] = q - m.mem.get((a, 'q', k), m.statement(a, k).interest_sum); m.mem[(a, 'q', k)] = q; i = q * s.rate // 3_650_000; add = (sum(m.mem.get(j, 0) for j in range(k0, v)) * s.rate // 3_650_000 if k == v - 1 else 0); m.mem.update({j: 0 for j in range(k0, v)}) if k == v - 1 else None"),
 ('6 no interest on added interest', "if d > lastday(k) and D[d][0] != CLOSED: D[d][0] += add", "pass"),
 ('7 added interest lifts its own cycle from the first day', "if d > lastday(k) and D[d][0] != CLOSED: D[d][0] += add", "if d >= first(k) and D[d][0] != CLOSED: D[d][0] += add"),
 ('8 added interest not missing on the statements cut since', "for c in range(k, v): E[c][0] += add", "pass"),
 ('9 added interest missing on later statements but not on its own', "for c in range(k, v): E[c][0] += add", "for c in range(k + 1, v): E[c][0] += add"),
 ('10 what is charged is not written back (a second return charges it again)', "E[k][1] = i; E[k][2] = nx", "E[k][2] = nx"),
 ('11 the mark of the next cycle is not written back', "E[k][1] = i; E[k][2] = nx", "E[k][1] = i"),
 ('12 whether a cycle is charged is taken from its own statement', "if k and E[k - 1][2]: q = pos(days)", "if k and (E[k - 1][2] or k < v and m.statement(a, k).flags & 2): q = pos(days)"),
 ('13 only the cycle of the credit is formed again', "for k in range(k0, v + 1):", "for k in sorted({k0, v}):"),
 ('14 the running cycle is charged at once too', "l.interest_sum = q; l.grace", "l.interest_sum = 0; total += q * s.rate // 3_650_000; l.grace"),
 ('15 the running cycle is not formed again', "l.interest_sum = q; l.grace", "l.grace"),
 ('16 the due day itself counted as charged purchase AND balance', "pos(d for d in days if d > z.due_day)", "pos(d for d in days if d >= z.due_day)"),
 ('17 grace lost without the days before the due day', "q = E[k - 1][0] * (z.due_day + 1 - z.cut_day) + sum(D[d][1] for d in days if d <= z.due_day)", "q = sum(D[d][1] for d in days if d <= z.due_day)"),
 ('18 only the returned amount is missing, not all that is missing', "q = E[k - 1][0] * (z.due_day + 1 - z.cut_day)", "q = min(E[k - 1][0], sum(x.amount for x in Q.values())) * (z.due_day + 1 - z.cut_day)"),
 ('19 a payment after the due day counts as missing', "in_time = q.credited_cycle == c + 1 and q.credited_day <= m.statement(a, c).due_day", "in_time = q.credited_cycle == c + 1"),
 ('20 added interest on the slot of the highest number', "Q[min(cand)].interest_added = total", "Q[max(cand)].interest_added = total"),
 ('21 added interest on the lowest number, whenever credited', "if cand: Q[min(cand)]", "if cand: Q[min(group)]"),
 ('22 added interest on the payment credited first', "Q[min(cand)].interest_added", "Q[min(cand, key=lambda n: (Q[n].credited_day, n))].interest_added"),
 ('23 added interest not in the minimum', "minimum_due(t.new_balance, t.late_fee, i + ri)", "minimum_due(t.new_balance, t.late_fee, i)"),
 ('24 the statements cut before are taken as formed with the payment gone (interest_sum lowered)', "l.returned_interest = l.returned_interest + total", "l.returned_interest = total"),
 ('25 the opening is not guarded: days before 60 only', "lo = max(first(k0), f - 92)", "lo = max(first(k0), f - 60)"),
 ('26 purchases of a cycle without grace counted in the balance only', "else: q = 0 if k < v else sum(D[d][1] for d in days); nx = 0", "else: q = 0; nx = 0"),
 ('27 the rate of the return day compounding: later returns first', "for c in range(k, v): E[c][0] += add", "E[k][0] += add"),
 ('28 naive sum over the cycle, no guard for overwritten days', "lo = max(first(k0), f - 92)", "lo = first(k0)"),
 ('29 days before the opening read as 0 and lifted', "if d >= q.credited_day and D[d][0] != CLOSED: D[d][0] += q.amount", "if d >= q.credited_day: D[d][0] = max(D[d][0], 0) + q.amount if D[d][0] == CLOSED else D[d][0] + q.amount"),
]
def mutant(old, new):
    assert SRC.count(old) == 1, (SRC.count(old), old); t = types.ModuleType('cardrules.paywrong'); t.__package__ = 'cardrules'; t.__file__ = pay.__file__; exec(compile(SRC.replace(old, new), 'wrong', 'exec'), t.__dict__); return t
MAKE = rnd.make
def use(t):
    for m in (st, vec, rnd):
        for k in ('Model15', 'resume15', 'Params15', 'payment', 'giveback'): setattr(m, k, getattr(t, k))
if __name__ == '__main__':
    n = int(sys.argv[1]) if len(sys.argv) > 1 and sys.argv[1].isdigit() else 30; only = sys.argv[sys.argv.index('--only') + 1] if '--only' in sys.argv else ''
    S = {k: b for k, b in st.sections().items() if k not in ('P44', 'P45')}; jobs = []
    for name, old, new in P:
        if only not in name: continue
        t = mutant(old, new); use(t); hit = []; crash = 0
        for k, body in S.items():
            try:
                p, m, sn = st.work(body); _, bad = st.compare(body, p, m, sn)
                if bad: hit.append(k)
            except Exception as e: hit.append(k + '!')
        V = '../tree/gym/card-year/third-model/payments/vectors.json'
        try: vb = {x[0] for x in vec.run(V, t.Model15)[2]}; vn = len(vb)
        except Exception as e: vn = 'stops: ' + type(e).__name__
        c = collections.Counter(); shows = 0
        for s in range(9000, 9000 + n):
            use(pay); mk = rnd.make(s); use(t); rnd.make = (lambda x: (lambda _: x))(mk)
            try: bad = rnd.one((s, None, ()))[1]
            except Exception as e: bad = ['stops']
            rnd.make = MAKE; shows += bool(bad); c.update(bad)
        use(pay); print(f'{name}: examples {len(hit)} {hit[:9]}; vectors {vn}; streams {shows}/{n} {dict(c.most_common())}', flush=True)
