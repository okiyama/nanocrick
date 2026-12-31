"""The five cases of hand_expected.txt on model5."""
import sys; sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model5'); sys.dont_write_bytecode = True
from cardrules import *; from cardrules.records import *; from cardrules.model import resume
H = 3600 * 10 ** 9; sd = 21184; at = lambda d, h=0, mi=0: (sd + d - 1) * DAY_NS + h * H + mi * H // 60     # d = day of January, 0 = 31 Dec
def run(name, cd, read, stamp, gap, buy, stop=60, ck=None):
    p = Params(1, sd, 60, 4, 4, 1, 3000, 4100, 7); e = [(at(1) + i * H, 0, tick(at(1) + i * H, i + 1)) for i in range(24 * 60 + 1) if not gap[0] < at(1) + i * H < gap[1]]
    e.append((read, 1, account_open(p, 0, stamp, 50000, cd))); t, x = buy; e += [(t, 2 + i, r) for i, r in enumerate((auth_decide(p, 0, 0, t, x), auth_record(p, 0, 0, t, x), clearing(p, 0, 0, t, x)))]
    if ck: e.append((ck, 9, checkpoint(ck, 1)))
    m = Model(18, p); out = []; seen = 0
    for t, k, r in sorted(e, key=lambda y: y[:2]):
        if t > at(stop): break
        o = m.apply(r); assert o in ('accepted', 'tick', 'checkpoint', None) or k == 0, o
        if k == 9: m = resume(m)
        l = m.ledger(0)
        if l.opening_day and not seen: seen = 1; print(name, 'found by the step', iso(t // DAY_NS), (t % DAY_NS) // H, 'h: stated', m.auth(0).stated_day, 'field', l.opening_day, 'cycles', l.cycles_closed)
    for c in range(l.cycles_closed): z = m.statement(0, c); print('   closing', z.closing_day, 'cut', z.cut_day, 'due', z.due_day, 'purchases', z.purchases, 'new', z.new_balance, 'minimum', z.minimum_due, 'fee', z.late_fee, 'flags', z.flags)
    print('   posted', l.posted_balance, 'past_due', l.past_due, 'fee', l.cycle_late_fee)
from cardrules.model import iso
run('C14', 3, at(0, 23), at(0, 23), (at(0, 23), at(5)), (at(2, 10), 10000), 27)
run('C16', 10, at(9, 23, 20), at(9, 23, 20), (at(9, 23), at(10, 1)), (at(9, 23, 30), 10000), 37)
run('H1 ', 17, at(18, 9), at(16, 8), (at(14, 18), at(19, 7)), (at(18, 10), 20000), 30)
run('H2 ', 1, at(3, 10), at(0, 12), (0, at(6, 12)), (at(3, 11), 8000), 30)
run('H3 ', 21, at(20, 22, 30), at(20, 22, 30), (at(20, 22), at(22, 3)), (at(21, 9), 5000), 30, at(20, 22, 40))
run('H3b', 21, at(20, 22, 30), at(19, 9), (at(20, 22), at(22, 3)), (at(21, 9), 5000), 30, at(20, 22, 40))
