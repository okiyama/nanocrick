"""Third look. third.py mine N SEED | author N: OPEN-015 as written at a2570ddc, and four readings of the opening day beside each other: held (OPEN-005), last (the last day of the window),
raw (the stated day), low (held, but the first window begins on START_DAY)."""
import sys, collections, struct; H = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, H + '/model5'); sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *; from cardrules.records import *; import random_v18 as rv
class Held(Model): pass
class Other(Model):
    def _find(m, S, before):
        for a in range(m.p.A):
            if m.auth(a).status == 1 and m.ledger(a).opening_day == 0:
                M = m.p.START_DAY + m.auth(a).stated_day - 2; m.ledger(a).opening_day = m.day(M, (S - 1) // DAY_NS, before) - m.p.START_DAY + 2
class Last(Other):
    def day(m, M, last, before): return last
class Raw(Other):
    def day(m, M, last, before): return M
class Low(Other):
    def day(m, M, last, before): return min(last, max(M, before // DAY_NS, m.p.START_DAY))
nxt = lambda d, cd: next(x for x in range(d + 1, d + 32) if dom(x) == cd)
def blank(p, t):
    t = bytearray(t); t[0:8] = bytes(8)
    for a in range(p.A): i = 64 * p.ledger(a) + 30; t[i:i + 2] = bytes(2); i = 64 * p.auth(a) + 46; t[i:i + 2] = bytes(2)
    return bytes(t)
def one(job):
    name, p, recs = job; g = str(name).split()[0] if ' ' in str(name) else 'mine'; c = collections.Counter(); msg = []
    ms = dict(held=Held(18, p), last=Last(18, p), raw=Raw(18, p), low=Low(18, p)); m = ms['held']; old = Model(7, p); wait = {}; f = {}; same = True; ck = Checker()
    for r in recs:
        was = [m.auth(a).status for a in range(p.A)]; d0 = m.world.days_closed; t0 = m.world.last_settle_ns; cyc = [m.ledger(a).cycles_closed for a in range(p.A)]
        for x in ms.values(): o = x.apply(r) if x is not m else m.apply(r)
        old.apply(r)
        for a in range(p.A):
            if m.auth(a).status and not was[a]: wait[a] = t0
        if r[22] == TICK and m.world.last_settle_ns != t0:
            for a in list(wait): f[a] = dict(before=wait.pop(a), p0=(t0 or p.START_DAY * DAY_NS) // DAY_NS, S=m.world.last_settle_ns, closed=m.ledger(a).cycles_closed); assert f[a]['before'] == t0
        if r[22] == CHECKPOINT:
            same &= blank(p, m.table) == blank(p, old.table); v = ck.check(m)
            if v: msg.append((name, 'invariants', sorted({x[0] for x in v})))
    same &= blank(p, m.table) == blank(p, old.table) and m.egress == old.egress and m.dead == old.dead
    end = p.START_DAY + m.world.days_closed; F = lambda x, a: p.START_DAY + x.ledger(a).opening_day - 2
    holds = not any(dom(d) == m.auth(a).cycle_day for a, w in f.items() for d in range(w['p0'], min(F(m, a) + 1, end)))
    c[f'streams: OPEN-015 holds {holds}, 7 and 18 equal {same}'] += 1
    if holds != same: msg.append((name, 'OPEN-015', holds, same))
    far = collections.Counter()
    fee = lambda x, a: sum(x.statement(a, i).late_fee for i in range(min(p.C, x.ledger(a).cycles_closed))) + x.ledger(a).cycle_late_fee
    for a, w in f.items():
        cd = m.auth(a).cycle_day; M = F(ms['raw'], a); n = {k: nxt(F(x, a), cd) for k, x in ms.items()}; c['accounts'] += 1; last = F(ms['last'], a); lo = w['before'] // DAY_NS
        z = ms['raw'].statement(a, 0); owed = ms['raw'].ledger(a).cycles_closed > 0 and z.closing_day == n['raw'] and abs(z.new_balance) > 100
        for k in ('held', 'last', 'low'):
            c[f'{k}: later than the stated day gives'] += n[k] > n['raw']; c[f'{k}: ... and owed'] += n[k] > n['raw'] and owed
            c[f'{k}: earlier than the stated day gives'] += n[k] < n['raw']; far[k] = max(far[k], n[k] - M)
        c['lost by last and owed'] += (l := n['last'] > n['raw'] and owed)
        for k in ('held', 'low'): c[f'{k}: keeps, of these'] += l and n[k] == n['raw']
        c['held and low differ in the day'] += F(ms['low'], a) != F(m, a); c['held: finding step closes ' + str(w['closed'])] += 1
        add = n['held'] < n['last']; c['held adds a statement against last'] += add
        c['   the message is stamped before its window'] += add and M < lo; c['   in it'] += add and lo <= M <= last
        c['held: later than last'] += n['held'] > n['last']
        x, y = fee(m, a), fee(ms['last'], a); c['late fees, held against last: ' + ('more' if x > y else 'fewer' if x < y else 'equal')] += 1
        ap = lambda x: [x.approval(a, i).response for i in range(p.N)]; A, B = ap(m), ap(ms['last'])
        c['held declines what last approves'] += any(i > 1 and j == 1 for i, j in zip(A, B)); c['held approves what last declines'] += any(i == 1 and j > 1 for i, j in zip(A, B))
        if A != B: msg.append((name, a, 'decisions', A, B))
    return g, c, far, msg
def jobs():
    n = int(sys.argv[2])
    if sys.argv[1] == 'mine':
        for s in range(int(sys.argv[3]), int(sys.argv[3]) + n): p, recs, _ = rv.make(s); yield s, p, recs
    else:
        sys.path.insert(0, H + '/auth5/gym/card-year/third-model/openings'); import openings_check as oc
        for name, d, recs in oc.pool(n, 0):
            if d['R'] == 18: yield str(name), Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS']), [bytes(r) for r in recs]
if __name__ == '__main__':
    T = collections.defaultdict(collections.Counter); far = collections.defaultdict(collections.Counter); bad = []
    with Pool(1) as pool:
        for g, c, fa, m in pool.imap(one, jobs(), 4):
            g = 'dated' if g == 'dated' else 'mine' if g == 'mine' else 'mixed and regular'; T[g] += c; bad += m
            for k in fa: far[g][k] = max(far[g][k], fa[k])
    for g in T: print('==', g); [print(f'{v:6} {k}') for k, v in sorted(T[g].items())]; print('latest first closing day after the stated day', dict(far[g]))
    print(len(bad), 'messages'); [print('  ', b) for b in bad[:25]]
