#!/usr/bin/env python3
"""Own streams for version 14, written while my model runs, so that amounts sit on the edges.  live14.py STREAMS SEED [--author DIR] [--procs N]
Per stream: my invariants (V, VL, VP, VR, VC) at every barrier, the books, a restart at every barrier, and with DIR the author's two models."""
import sys, random, collections, argparse, struct
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from stated_v14 import books
S = 10 ** 9; HR = 3600 * S
def make(seed, hostile=None):
    z = random.Random(f'v14 mine {seed}'); tags = collections.Counter()
    hostile = z.random() < .25 if hostile is None else hostile
    C5 = z.choice((0, 2, 2, 2, 3)); days = z.choice((14, 40, 70, 100, 130)) if C5 else 40
    p = Params(z.choice((1, 2)), z.choice((21184, 21190, 21228, 21210)), days, z.choice((8, 16, 30)), 4, 77, 3000, 4100, z.choice((1, 2, 5, 7, 7, 20)), z.choice((3, 6, 10)), z.choice((0, 1, 3, 5, 5, 6)), C5)
    m = Model(14, p); recs = []; t0 = p.START_DAY * DAY_NS; end = t0 + p.DAYS * DAY_NS; later = collections.defaultdict(list); epoch = 0
    def put(b):
        recs.append(b); m.apply(b)
    ticks = []
    t = t0
    miss = [(z.randrange(p.DAYS), z.randint(1, 5)) for _ in range(z.choice((0, 0, 1, 2, 4)))]
    for d in range(p.DAYS + 1):
        day = t0 + d * DAY_NS
        if d in (0, p.DAYS) or not any(a <= d < a + n for a, n in miss): ticks.append(day)
        else: tags['midnight TICK missing'] += 1
        if d < p.DAYS and z.random() < .6: ticks += [day + h * HR for h in sorted(z.sample(range(1, 24), z.choice((1, 1, 2))))]
    ticks = sorted(set(ticks)); lim = [z.choice((50000, 100000, 500000)) for _ in range(p.A)]
    nxt = [0] * p.A; pn = [0] * p.A; kn = [0] * p.A
    acc = p.A - (p.A == 2 and z.random() < .25)                          # one account sometimes not open
    if acc < p.A: tags['account not open'] += 1
    for a in range(acc): put(account_open(p, a, t0 - 5 * HR, lim[a], z.randint(1, 28)))
    put(ask(p, 0, t0 - 2 * HR)) if z.random() < .3 else None
    prev = t0 - HR; clos = {}
    rate = z.choice((.5, 1, 2))
    for T in ticks:
        def stamp(): return min(max(m.OPEN_NS, z.randrange(prev, T)), end - 1) if z.random() < .9 else z.randrange(m.OPEN_NS, end)
        todo = []
        for due in [x for x in later if x <= T]: todo += later.pop(due)
        for a in range(p.A):
            l, s = m.ledger(a), m.auth(a); room = m.room(a); credit = max(0, -l.posted_balance)
            for _ in range(sum(z.random() < rate * .12 for _ in range(4))):
                k = z.randrange(10); lm = lim[a]
                if k <= 2 and nxt[a] < p.N:
                    n = nxt[a]; nxt[a] += 1
                    x = z.choice((room, room, room + 1, room - 1, lm, lm + 1, credit, credit + 1, credit // 2, z.randint(1, 60000), z.randint(1, 60000), 100)); x = min(max(1, x), 99999999); tags['purchase'] += 1
                    def P(x=x, n=n, a=a): t = stamp(); return [auth_decide(p, a, n, t, x), auth_record(p, a, n, t, x)]
                    todo.append(P); w = z.randrange(8); H = p.HOLD_DAYS
                    c = lambda x_, k_, mo, a=a, n=n: (lambda: [part(p, a, n, stamp(), min(99999999, max(1, x_)), k_, mo)])
                    at = lambda dd: T + int(dd * DAY_NS)
                    if w <= 2: todo.append(c(x, 0, 0))
                    elif w == 3: later[at(z.uniform(.1, H + 4))].append(c(x, 0, 0)); tags['clearing later'] += 1
                    elif w == 4: later[at(H + 1.2 + z.random() * 5)].append(c(x + z.choice((0, 0, 1, 5000)), 0, 0)); tags['clearing after the hold'] += 1
                    elif w == 5: later[at(z.uniform(0, 2))].append(c(x // 2, 0, 1)); later[at(z.uniform(1, 9))].append(c(x - x // 2, 1, 0)); tags['two parts'] += 1
                    elif w == 6:
                        later[at(z.uniform(0, 2))].append(lambda a=a, n=n, x=x: [reversal(p, a, n, stamp(), z.choice((x, x, x // 2 + 1)))]); tags['reversal'] += 1
                        if z.random() < .6: later[at(z.uniform(2, 8))].append(c(x, 0, 0)); tags['charge after the reversal'] += 1
                elif k <= 4:
                    v = l.cycles_closed; rq = m.required(a, v - 1) - l.cycle_payments if 1 <= v <= m.C else 0
                    x = z.choice((rq, rq - 1, rq + 1, l.posted_balance, l.posted_balance + 1, l.posted_balance + z.randint(1, 80000), lm, 10 * lm, z.randint(1, 90000), 1)); x = min(max(1, x), 99999999); num = pn[a]; pn[a] += 1
                    todo.append(lambda a=a, num=num, x=x: [payment(p, a, num, stamp(), x)]); tags['payment'] += 1
                elif k <= 6 and kn[a] < p.F:
                    own = [n for n in range(p.N) if m.approval(a, n).posted]; kk = kn[a]; kn[a] += 1
                    n = z.choice(own) if own and z.random() < .8 else None; q = m.approval(a, n).posted if n is not None else z.choice((lm, 10 * lm, 30000, 1))
                    x = min(99999999, max(1, z.choice((q, q, q // 2, q + 1, q + 5000, max(0, l.posted_balance), z.randint(1, 60000)))))
                    todo.append(lambda a=a, kk=kk, n=n, x=x: [refund(p, a, kk, stamp(), x, p.approval(a, n) if n is not None else 0)]); tags['refund'] += 1
                    if z.random() < .75:
                        tb = lambda a=a, kk=kk, x=x: [take(p, a, kk, stamp(), z.choice((x,) * 12 + (x + 1, max(1, x - 1), 1)), z.choice((1, 2, 3) * 5 + (0, 4)))]
                        w = z.randrange(7); tags['take-back sent'] += 1
                        mid = (T - 1) // DAY_NS * DAY_NS
                        if w == 0: todo.append(tb)
                        elif w <= 2: later[T + z.randrange(1, 12) * HR].append(tb)
                        elif w <= 4: later[mid + z.randrange(24, 48) * HR + 1].append(tb)
                        elif w == 5: later[mid + 48 * HR].append(tb); later[mid + 48 * HR + 1].append(tb)
                        else: later[T + z.randrange(1, 5) * DAY_NS].append(tb)
                        if z.random() < .25: later[T + z.randrange(1, 40) * HR].append(tb); tags['second take-back'] += 1
                elif k >= 7:
                    todo.append(lambda a=a: [ask(p, a, stamp())]); tags['request'] += 1
            if C5 and z.random() < .02 and nxt[a] < p.N:                 # holds round the limit just before a close
                pass
        z.random() < .5 and z.shuffle(todo)
        for f in todo:
            for b in f():
                put(b)
                if hostile and z.random() < .1:
                    c = bytearray(b); o = z.choice((64, 68, 69, 100, 127, 16, 20, 24, 27, 32)); c[o] ^= z.choice((1, 2, 4, 128)); seal(c); put(bytes(c)); tags['damaged'] += 1
                if hostile and z.random() < .1: put(b); tags['repeated'] += 1
        if z.random() < .05: epoch += 1; put(checkpoint(prev, epoch)); tags['unaligned CHECKPOINT'] += 1
        put(tick(T))
        if T % DAY_NS == 0: epoch += 1; put(checkpoint(T, epoch))
        prev = T
    put(eos(end))
    return p, recs, tags
def play(p, recs, R=14, check=False, every=False, mutate=()):
    m = Model(R, p, mutate); ctl = []; bad = {}; ck = Checker(); n = 0
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1
            if check:
                for x in ck.check(m): bad.setdefault(x[0], (n, x))
                for x in books(m, None) if m.clean else (): bad.setdefault('books', (n, x))
            if every: m = resume(m)
    return m, ctl, bad, n
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter(tags); msg = []
    m, ctl, bad, n = play(p, recs, check=True); c.update(streams=1, records=len(recs), barriers=n, dead=len(m.dead))
    if bad: msg.append((seed, 'invariants', bad))
    x = play(p, recs, every=True)
    if x[1] != ctl or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    for w in m.noted:
        if w[0] == 'pay': c['held back' if w[4] else 'paid in full'] += 1
        elif w[0] == 'take': c['take-back ' + (w[4] or 'accepted')] += 1
        elif w[0] == 'none': c['request ended, ' + ('nothing in credit' if not w[3] else 'credit but no room or not open')] += 1
        else: c['aged, put off'] += 1
    for a in range(p.A):
        c['aged payouts'] += sum(m.pay(a, y).state for y in range(1 + p.Ya, p.Y)); c['late fees'] += sum(m.statement(a, j).late_fee > 0 for j in range(m.C)); c['flagged charge'] += any(m.approval(a, i).flags for i in range(p.N))
    c['recon breaks'] += m.world.recon_breaks > 0
    if d:
        for name, ctl2, o in theirs(p, recs, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from credit_{name}', i))
    return c, msg
def theirs(p, recs, d):
    import adapter14; yield from adapter14.run(p, recs)
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); q.add_argument('--procs', type=int, default=2); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(a.procs) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 2): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:42} {v}')
    print(len(bad), 'faults'); [print('  ', str(b)[:400]) for b in bad[:20]]
