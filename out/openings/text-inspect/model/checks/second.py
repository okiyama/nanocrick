"""Second look. second.py mine N SEED | author N: OPEN-015 as written (26567cd3) against runs at 7 and 18, and what the choice of the opening day costs, on my streams or on the author's."""
import sys, collections; sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model'); sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0]); sys.dont_write_bytecode = True
from multiprocessing import Pool
from forks import *; import random_v18 as rv
from cardrules.records import *
def premise(p, end, f):
    """word for word: no account has a cycle day that is the day of the month of a closed day of the step that finds it, or of its opening day where a step of the run closes that day"""
    ran = range(p.START_DAY, p.START_DAY + end.world.days_closed)
    for a, w in f.items():
        c = end.auth(a).cycle_day; D = p.START_DAY + end.ledger(a).opening_day - 2
        if c in {dom(d) for d in w['closed']} or (D in ran and dom(D) == c): return False
    return True
def one(job):
    name, p, recs = job; c = collections.Counter(); msg = []
    m = Taken(18, p); say = Message(18, p); held = Clipped(18, p); old = Taken(7, p); wait = {}; f = {}; same = True
    for r in recs:
        was = [m.auth(a).status for a in range(p.A)]; d0 = m.world.days_closed; t0 = m.world.last_settle_ns
        [x.apply(r) for x in (m, say, held, old)]
        for a in range(p.A):
            if m.auth(a).status and not was[a]: wait[a] = dict(M=struct.unpack_from('<Q', r, 8)[0] // DAY_NS, after=t0 or p.START_DAY * DAY_NS)
        if r[22] == TICK and m.world.last_settle_ns != t0:
            for a in list(wait): f[a] = {**wait.pop(a), 'closed': range(p.START_DAY + d0, p.START_DAY + m.world.days_closed), 'S': m.world.last_settle_ns}
        if r[22] == CHECKPOINT: same &= rv.blank(p, bytes(m.table)) == bytes(old.table)
    same &= rv.blank(p, bytes(m.table)) == bytes(old.table) and m.egress == old.egress and m.dead == old.dead
    h = premise(p, m, f); c[f'OPEN-015 holds {h}, 7 and 18 equal {same}'] += 1
    if h != same: msg.append((name, 'OPEN-015', h, same))
    if m.dead != say.dead: msg.append((name, 'dead letters differ by reading'))
    nxt = lambda d, cd: next(x for x in range(d + 1, d + 32) if dom(x) == cd); far = 0
    for a, w in f.items():
        cd = m.auth(a).cycle_day; F = lambda x: p.START_DAY + x.ledger(a).opening_day - 2; D, M, C = F(m), w['M'], F(held); lo = w['after'] // DAY_NS
        assert F(say) == M and C == min(D, max(M, lo)); kind = 'ahead' if M > D else 'back or late' if M < lo else 'in its window'
        c['accounts'] += 1; c['stamped: ' + kind] += 1; t, s, k = nxt(D, cd), nxt(M, cd), nxt(C, cd)
        if t > s:
            c['stored day later than message day, stamped ' + kind] += 1; far = max(far, t - M); c['   no midnight between the steps'] += (w['S'] - 1) // DAY_NS == lo
            z = say.statement(a, 0); cut = say.ledger(a).cycles_closed > 0 and z.closing_day == s
            c['   its statement is cut inside the run'] += cut
            if cut and abs(z.new_balance) > 100: c['   ... and more than $1 stands on it'] += 1; c['   ... of which the message was in its window'] += kind == 'in its window'; c['   ... and which the held reading cuts as well'] += k == s
        c['message day later than stored day, stamped ' + kind] += s > t; c['held day later than message day, stamped ' + kind] += k > s; c['held day later than stored day'] += k > t
        c['message day: a statement for a day over when the message was read'] += (s + 1) * DAY_NS <= w['after']
        if say.ledger(a).cycles_closed and s < lo and say.statement(a, 0).late_fee == 0: c['   such a statement cut in the run'] += 1
        fee = lambda x: sum(x.statement(a, i).late_fee for i in range(min(p.C, x.ledger(a).cycles_closed))) + x.ledger(a).cycle_late_fee
        if kind != 'ahead': c['late fees, stored day against message day: ' + ('more' if fee(m) > fee(say) else 'less' if fee(m) < fee(say) else 'equal')] += 1
        if kind != 'ahead' and fee(m) > fee(say): msg.append((name, a, 'more fees by the stored day', fee(m), fee(say)))
    c['latest first closing day after the message'] = far
    return c, msg
def jobs():
    n = int(sys.argv[2])
    if sys.argv[1] == 'mine':
        for s in range(int(sys.argv[3]), int(sys.argv[3]) + n): p, recs, _ = rv.make(s); yield s, p, recs
    else:
        sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/auth4/gym/card-year/third-model/openings'); import openings_check as oc
        for name, d, recs in oc.pool(n, 0):
            if d['R'] == 18: yield str(name), Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS']), [bytes(r) for r in recs]
if __name__ == '__main__':
    T = collections.Counter(); far = 0; bad = []
    with Pool(1) as pool:
        for c, m in pool.imap(one, jobs(), 4): far = max(far, c.pop('latest first closing day after the message')); T += c; bad += m
    for k, v in sorted(T.items()): print(f'{v:6} {k}')
    print('latest first closing day', far, 'days after the day of the message;', len(bad), 'messages'); [print('  ', b) for b in bad[:12]]
