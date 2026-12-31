"""My own random streams for versions 22 and 8. make(seed) -> (params as the author names them, records). kind(seed) says what the seed aims at.
Played on my own model while they are made, so that amounts can stand a cent beside what a test asks for."""
import random, struct
from cardrules import Model, Params
from cardrules.records import *
D8 = DAY_NS; H = 3600 * 10 ** 9
def fee_credit(p, a, j, t, reason, x=0, rd=0, ed=0, seq=0): return pack(seq, t, p.page(a, j), 22, 1, 0xA0, x, struct.pack('<IB3xII', 1 + a, reason, rd, ed))
def opening(p, a, t, limit, cyc, rate): return pack(0, t, p.auth(a), 1, 1, 0xA0, limit, bytes([cyc, 0]) + struct.pack('<H', rate))
def make(seed, R=22, credits=True):
    g = random.Random(f'inspector 22b {seed}'); A = g.choice((1, 1, 2, 3)); days = g.choice((64, 100, 160, 230, 300)); N = g.choice((3, 8))
    f1, f2 = g.choice(((3000, 4100), (3000, 4100), (3000, 4100), (0, 4100), (500, 500), (4100, 3000), (65535, 65535), (3000, 0)))
    d = dict(R=R, A=A, START_DAY=g.choice((21184, 21200, 21580, 21184 + g.randrange(700))), DAYS=days, N=N, I=g.choice((1, 2)), RUN_TAG=seed + 1, LATE_FEE_FIRST=f1, LATE_FEE_REPEAT=f2, HOLD_DAYS=g.choice((1, 7, 30)), LATE_FEE_FIRST_MAX=65535, LATE_FEE_REPEAT_MAX=65535)
    if R < 22: del d['LATE_FEE_FIRST_MAX'], d['LATE_FEE_REPEAT_MAX']
    p = Params(A, d['START_DAY'], days, N, d['I'], seed + 1, f1, f2, d['HOLD_DAYS'], 65535, 65535); m = Model(R, p); m22 = p; out = []
    def put(r): out.append(r); return m.apply(r)
    t0 = p.START_DAY * D8; hostile = g.random() < .35; gaps = g.random() < .4; seq = 0; epoch = 0
    acc = []
    for a in range(A):
        acc.append(dict(rate=g.choice((0, 1, 999, 2400, 2999, 3650, 10000)), size=g.choice((3000, 70_000, 900_000, 9_000_000)), mood=g.choice(('full', 'min', 'late', 'mix', 'none')), n=0, k=0, seen=0, plan=[], out=[], paid=[]))
        put(opening(p, a, t0 - H, g.choice((99_999_999, 99_999_999, 400_000)), g.choice((1, 1, 2, 9, 27, 28)), acc[a]['rate']))
    day = 0
    while day <= days:
        T = t0 + day * D8
        put(tick(T)); 
        if g.random() < .5: epoch += 1; put(checkpoint(T, epoch))
        if day == days: break
        step = 1
        if gaps and g.random() < .06: step = min(days - day, g.choice((2, 3, 8, 30, 61)))
        for dd in range(step):                                      # records of the days without a TICK follow all the same
            T = t0 + (day + dd) * D8; todo = []
            for a, s in enumerate(acc):
                l = m.ledger(a); cc = l.cycles_closed
                if s['n'] < N and g.random() < (.3 if s['n'] == 0 else .05): todo.append((T + g.randrange(D8), 'buy', a, g.randrange(1, s['size'])))
                if cc and cc != s['seen']:
                    s['seen'] = cc; j = cc - 1; z = m.statement(a, j); mood = g.choice(('full', 'min', 'late', 'none', 'late')) if s['mood'] == 'mix' else s['mood']
                    due = z.due_day * D8
                    if R == 22: _, bal, need, _ = m.judge(a)[j]
                    else: bal, need = z.new_balance, z.minimum_due
                    x = {'full': bal, 'min': need, 'late': g.choice((need, need, bal, need)), 'none': 0}[mood] + g.choice((0, 0, 0, 1, -1))
                    if mood == 'none' and g.random() < .5: x = g.choice((1, need // 2, need - 1))
                    if mood == 'late': when = due + g.choice((D8, D8, D8 + 1, 2 * D8, 5 * D8, 9 * D8, 25 * D8))
                    else: when = due + g.choice((D8 - 1, 0, -D8, -10 * D8, -3 * D8))
                    if 0 < x <= 99_999_999:
                        if g.random() < .2 and x > 2: s['plan'] += [(when, 'pay', x // 2), (when + g.choice((0, D8, 3 * D8)), 'pay', x - x // 2)]
                        else: s['plan'].append((when, 'pay', x))
                    if credits and g.random() < (.65 if mood in ('late', 'none') else .06):
                        for reason in g.choice(((2,), (2,), (1,), (1, 2), (2, 1), (2, 2))):
                            s['plan'].append((due + g.choice((-5 * D8, 0, D8 - 1, D8, D8 + 5, 3 * D8, 8 * D8, 20 * D8, 32 * D8, 50 * D8, 80 * D8, 140 * D8)) + (reason == 1) * g.choice((0, 0, D8, 30 * D8)), 'credit', (j, reason)))
                todo += [(max(T, w), k, a, x) for w, k, x in s['plan'] if w < T + D8]; s['plan'] = [e for e in s['plan'] if e[0] >= T + D8]
            for t, k, a, x in sorted(todo, key=lambda e: e[0]):
                s = acc[a]; seq += 1; cc = m.ledger(a).cycles_closed
                if k == 'buy':
                    n = s['n']; s['n'] += 1; put(auth_decide(p, a, n, t, x, issuer=1, merchant=7, mcc=5411, seq=seq)); put(auth_record(p, a, n, t, x, issuer=1, merchant=7, mcc=5411, seq=seq)); y = g.choice((x, x, x, x // 2 + 1))
                    if g.random() < .9: put(part(p, a, n, t, y, 0, 0, issuer=1, merchant=7, mcc=5411, seq=seq))
                    if g.random() < .06: s['out'].append((n, y))
                    if g.random() < .04: put(reversal(p, a, n, t, g.choice((1, x)), issuer=1, merchant=7, mcc=5411, seq=seq))
                elif k == 'pay':
                    no = s['k']; s['k'] += 1; r = payment(p, a, no, t, x, seq=seq); s['paid'].append((x, t // D8))
                    if g.random() < .05: s['k'] += 1; put(payment(p, a, no + 1, t, 1 + x // 3, seq=seq))                # out of turn
                    put(r)
                    if g.random() < .05: put(r)
                else:
                    j, reason = x; x = rd = ed = 0
                    if reason == 2:
                        due = m.statement(a, j).due_day; lo = p.START_DAY; hi = p.START_DAY + days
                        pays = [q for q in s['paid'] if q[1] > due] or s['paid']
                        if pays and g.random() < .85: x, ed = g.choice(pays); rd = g.choice((due, due, due, due - 3, due + 1, ed - 1, ed - 20))
                        else: x = g.choice((1, 2500, 4000, 99_999_999, 70_000)); ed = due + g.choice((1, 2, 9, 40, 90)); rd = g.choice((due, due - 5, due - 40, ed - 1))
                        if g.random() < .1: x = g.choice((x + 1, max(1, x - 1), x * 2)); x = min(x, 99_999_999)
                        if g.random() < .1: ed += g.choice((1, 5, 40))
                        ed = min(max(ed, lo + 1), hi - 1); rd = min(max(rd, lo), ed - 1)
                    r = fee_credit(m22, a, j, t, reason, x, rd, ed, seq); put(r)
                    if g.random() < .15: put(r)
                    if g.random() < .1: put(fee_credit(m22, a, j, t, 2, 13, p.START_DAY, p.START_DAY + 2, seq))
            if hostile and g.random() < .05:
                r = bytearray(fee_credit(m22, g.randrange(A), g.randrange(p.C), T + g.randrange(D8), 1) if g.random() < .5 else fee_credit(m22, g.randrange(A), g.randrange(p.C), T, 2, 500, p.START_DAY + 3, p.START_DAY + 9))
                k = g.randrange(11)
                if k == 0: r[68] = g.choice((0, 3, 7))
                if k == 1: r[24:32] = struct.pack('<q', g.choice((-5, 100_000_000, 2 ** 40)))
                if k == 2: r[16:20] = struct.pack('<I', g.choice((0, 1, 1 + A, p.slot_count - 1, p.slot_count, p.slots(22) - 1, p.slots(22), 2 ** 32 - 1)))
                if k == 3: r[64:68] = struct.pack('<I', g.choice((0, 1, A + 1, 2 ** 32 - 1)))
                if k == 4: r[g.choice((69, 70, 71, 80, 99, 127))] = 9
                if k == 9: r[72:76] = struct.pack('<I', g.choice((0, p.START_DAY - 1, p.START_DAY, p.START_DAY + 9, 70000)))
                if k == 10: r[76:80] = struct.pack('<I', g.choice((0, p.START_DAY + 3, p.START_DAY + days - 1, p.START_DAY + days, 70000)))
                if k == 5: r[32] = 1
                if k == 6: r[8:16] = struct.pack('<Q', g.choice((0, t0 - D8 - 1, t0 - D8, t0 + days * D8, t0 + days * D8 - 1)))
                if credits or k == 2 and False:
                    if k != 7: r[40:44] = b'\0' * 4; seal(r)
                    put(bytes(r))
        day += step
        if gaps and g.random() < .1 and day < days: put(tick(t0 + day * D8 - g.randrange(1, D8)))
    epoch += 1; put(checkpoint(t0 + days * D8, epoch)); put(eos()); return d, out
