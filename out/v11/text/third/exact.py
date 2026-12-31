"""Exact reference: model A with the order of opening kept beside the slots, against (text) DISP-138 as it stands and (mark) one more bit with the last days."""
import sys, random; sys.dont_write_bytecode = True
D = '/home/julian/Projects/nanocrick-v11-text/gym/card-year/third-model/disputes'; sys.path.insert(0, D)
import disputes_a as A
from disputes_a import *
A.Place.__slots__
SEQ = {}                                                    # id -> (rank, frozenset of ids open at the opening)
MODE = ['text']
old_open, old_take, old_extent = A.Model.open, A.takes_over, A.extent
def opening(self, a, d):
    others = [e for e in self.disputes(a) if e is not d and 1 <= e.state <= 6 and True]
    old_open(self, a, d)
    if d.state == OPENED:
        same = [e for e in others if A.error_place(e) == A.error_place(d)]
        SEQ[id(d)] = len(same), {id(e) for e in same if e.state == OPENED}
        if MODE[0] == 'mark' and SEQ[id(d)][1]: d.marks |= 8
A.Model.open = opening
def rank(d): return SEQ[id(d)][0]
def exact(e, d): return e is not d and A.error_place(e) == A.error_place(d) and rank(d) < rank(e) and id(d) not in SEQ[id(e)][1] and bool(d.marks & 2 and e.marks & 4)
BOOK = {}
def marked(e, d):
    if e is d or not (e.marks & 4 and d.marks & 2) or A.error_place(e) != A.error_place(d): return False
    if not e.marks & 8: return True
    age = lambda x: (x.opened_on, x.claim_s, x.place)
    ds = [x for x in BOOK['ds'] if x is not e and A.error_place(x) == A.error_place(e) and age(x) < age(e)]
    f = max(ds, key=lambda x: (x.state == OPENED, 0 if x.state == OPENED else A.ended_on(x), x.verdict_s, x.place), default=None)
    return f is not d and (A.ended_on(d), d.verdict_s) <= (e.opened_on, e.claim_s)
def take(e, d): return {'text': old_take, 'exact': exact, 'mark': marked}[MODE[0]](e, d)
def extent(whole, credits):
    if MODE[0] != 'exact': return old_extent(whole, credits)
    some = list({id(d): d for d in (*whole, *credits)}.values()); rest = {id(d): d.disputed - d.credited for d in whole}
    return max((sum(d.credited + (0 if exact(e, d) else rest.get(id(d), 0)) for d in some if rank(d) <= rank(e)) for e in some), default=0)
A.takes_over, A.extent = take, extent
oldinit = A.Book.__init__
def binit(self, m, a): oldinit(self, m, a); BOOK['ds'] = self.ds
A.Book.__init__ = binit
def drawn(seed, calm):
    """calm: one TICK a day, stamps on the day and in order; otherwise two TICKs a day or gaps, and stamps moved."""
    r = random.Random(seed); par = dict(R=11, A=1, START_DAY=21184, DAYS=62, N=4, I=1, D=8, RUN_TAG=1, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7)
    m = A.Model(**par); s = m.START_DAY; P, Q = m.P0, m.Q0; x = 160000; ev = []
    n = r.choice((2, 3, 4, 5)); at = r.randrange(1, 12); live = {}; ks = list(range(n))
    if r.random() < .4: r.shuffle(ks)
    t = at; busy = {1: 0, 3: 0}
    for i in range(n):
        reason = r.choice((1, 3, 3)); t0 = max(t, busy[reason]); 
        if busy[reason] > 900: reason = 4 - reason; t0 = max(t, busy[reason])
        if t0 > 900: break
        e = t0 + r.choice((0, .5, 1, 3, 6, 14)); w = 3 if i < n - 1 and r.random() < .75 else r.choice((1, 2, 1))
        y = r.choice((60000, 80000, 100000, 160000)); ev += [(t0, 0, i, ('claim', ks[i], y, reason)), (e, 1, i, ('found', ks[i], w, y if r.random() < .7 else y // 2))]
        busy[reason] = 999 if w != 3 else e + .5 * r.randrange(3); t = r.choice((t0, t0, e, e + .5, e + 3))
    out = [OPENRATE(1, 99999999, 1, 7300, m.START_NS), PART(1, P, x, s * DAY_NS + 9, 0, 0), PART(1, P + 1, 50000, s * DAY_NS + 9, 0, 0)]
    for q in out: m.push(q)
    gap = set() if calm else {d for d in range(62) if r.random() < .15}
    for h in range(124):
        d = h / 2; now = s * DAY_NS + int(d * DAY_NS)
        for _, _, _, z in sorted(e for e in ev if e[0] == d):
            t = now + r.randrange(DAY_NS // 2) if not calm else now + 1000 * NS
            if not calm: t = min(max(s * DAY_NS, t + r.choice((0, 0, 0, -1, 1, 2, -2)) * DAY_NS // 2), (s + 62) * DAY_NS - 1)
            q = CLAIMED(1, Q + z[1], P, z[2], s, t, z[3], 0, 0) if z[0] == 'claim' else FOUND(1, Q + z[1], z[2], z[3], t); out.append(q)
        S = now + DAY_NS // 2
        if h % 2 and h // 2 not in gap or h == 123 or not calm and not h % 2 and r.random() < .5: out += [TICK(S), CHECKPOINT(len(out) + 1, S)]
    return par, out
def play(par, recs, mode):
    MODE[0] = mode; SEQ.clear(); m = A.Model(**par)
    for q in recs: m.push(q)
    l = m.ledger(0)
    return (l.posted_balance, l.interest_sum, [(d.fee_credited, d.interest_credited) for d in (m.dispute(0, k) for k in range(8))]), [(d.state, d.reason, d.opened_on, d.claim_s, d.verdict_s, d.marks, SEQ.get(id(d), (None,))[0]) for d in (m.dispute(0, k) for k in range(8)) if d.state]
if __name__ == '__main__':
    N = int(sys.argv[1])
    for calm in (True, False):
        bad = {'text': [], 'mark': []}
        for seed in range(N):
            par, recs = drawn(seed, calm); w = play(par, recs, 'exact')
            for k in bad:
                g = play(par, recs, k)
                if g[0] != w[0]: bad[k].append((len(w[1]), seed, g[0][:2], w[0][:2], w[1]))
        print('calm' if calm else 'wild', N, {k: len(v) for k, v in bad.items()})
        for k, v in bad.items():
            for b in sorted(v)[:3]: print('  ', k, *b)
