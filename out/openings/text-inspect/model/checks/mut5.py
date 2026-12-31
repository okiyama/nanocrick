"""Third look: the wrong programs of proof 18.7 about the two days, each on the example its row names (must be noticed by a stated value), and which invariant notices it."""
import sys; H = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, H + '/model5'); sys.dont_write_bytecode = True
import stated_v18 as sv, cardrules.model as M
from cardrules.model import DAY_NS
B = M.Model; find0, open0, close0 = B._find, B._open, B._close; sd = lambda m: m.p.START_DAY
def day(f):
    def find(m, S, before):
        for a in range(m.p.A):
            if m.auth(a).status == 1 and m.ledger(a).opening_day == 0:
                m.ledger(a).opening_day = (f(sd(m) + m.auth(a).stated_day - 2, before // DAY_NS, (S - 1) // DAY_NS, S, before, sd(m)) - sd(m) + 2) & 0xFFFF
    return dict(_find=find)
def after_open(g):
    def op(m, a, limit, cyc, ts): was = m.auth(a).status; old = m.auth(a).stated_day; open0(m, a, limit, cyc, ts); g(m, a, ts // DAY_NS - sd(m) + 2, was, old)
    return dict(_open=op)
def after_find(g):
    def find(m, S, before):
        new = [a for a in range(m.p.A) if m.auth(a).status == 1 and m.ledger(a).opening_day == 0]; find0(m, S, before); [g(m, a) for a in new]
    return dict(_find=find)
def setf(slot, f, v): setattr(slot, f, v)
def in_step(kind):
    def find(m, S, before): m.new = {a: 0 for a in range(m.p.A) if m.auth(a).status == 1 and m.ledger(a).opening_day == 0}; m.low = before // DAY_NS; find0(m, S, before)
    def close(m, a, d, cut):
        n = getattr(m, 'new', {}); c = m.ledger(a).cycles_closed
        if a in n:
            if kind == 'none' or kind == 'one' and n[a]: return
            if kind == 'from first' and d >= m.low and m.auth(a).cycle_day == M.dom(d):
                o = m.ledger(a).opening_day; m.ledger(a).opening_day = 1; close0(m, a, d, cut); m.ledger(a).opening_day = o; return
            q = m.auth(a).cycle_requests; close0(m, a, d, cut)
            if m.ledger(a).cycles_closed > c:
                n[a] += 1
                if kind == 'count': m.auth(a).cycle_requests = q
            return
        close0(m, a, d, cut)
    return dict(_find=find, _close=close)
rows = [
 ('the day of the message wherever the window lies', 'C8', day(lambda s, f, l, S, b, z: s)), ('the last day of the window', 'C16', day(lambda s, f, l, S, b, z: l)), ('the first day of the window', 'F2', day(lambda s, f, l, S, b, z: max(f, z - 1))),
 ('a day before the window counts', 'C17', day(lambda s, f, l, S, b, z: min(l, s))), ('a day after the window counts', 'C18', day(lambda s, f, l, S, b, z: max(s, f))),
 ('no close in the finding step', 'C14', in_step('none')), ('one close at most in it', 'C20', in_step('one')), ('closes from the first day of the window on', 'F2', in_step('from first')),
 ('a window from 00:00 begins the day before', 'C17', day(lambda s, f, l, S, b, z: min(l, max(s, (b - 1) // DAY_NS if b else 0)))), ('the first window begins on the first day of the range', 'C14', day(lambda s, f, l, S, b, z: min(l, max(s, f, z)))),
 ('a close in the finding step leaves the count of requests', 'R13', in_step('count')), ('the last day is S / DAY_NS', 'C18', day(lambda s, f, l, S, b, z: min(S // DAY_NS, max(s, f)))),
 ('a repeat writes the day of the message anew', 'R12', after_open(lambda m, a, n, was, old: setf(m.auth(a), 'stated_day', n))), ('the earliest of the repeats', 'R12', after_open(lambda m, a, n, was, old: setf(m.auth(a), 'stated_day', min(n, old) if was else n))),
 ('a repeat sets the opening day to 0', 'R3', after_open(lambda m, a, n, was, old: was and setf(m.ledger(a), 'opening_day', 0))),
 ('the finding step sets the stated day to 0', 'C8', after_find(lambda m, a: setf(m.auth(a), 'stated_day', 0))), ('the finding step writes the opening day over it', 'C8', after_find(lambda m, a: setf(m.auth(a), 'stated_day', m.ledger(a).opening_day))),
 ('the day before the range counts as the first day', 'C14', after_open(lambda m, a, n, was, old: was or setf(m.auth(a), 'stated_day', max(2, n)))), ('the day after the timestamp', 'C8', after_open(lambda m, a, n, was, old: was or setf(m.auth(a), 'stated_day', n + 1))),
 ('the stated day in one byte', 'C12', after_open(lambda m, a, n, was, old: was or setf(m.auth(a), 'stated_day', n & 255))), ('the opening day in one byte', 'C12', after_find(lambda m, a: setf(m.ledger(a), 'opening_day', m.ledger(a).opening_day & 255))),
]
ex = {n: b for n, t, b in sv.examples(open(sv.FILE).read())}
for name, e, over in rows:
    for k, v in over.items(): setattr(B, k, v)
    n, bad, m = sv.work(e, ex[e]); real = [b for b in bad if b[1] != 'invariants']
    others = [x for x in ex if x not in ('X1', 'X2') and [b for b in sv.work(x, ex[x])[1] if b[1] != 'invariants']]
    print(f'{"noticed" if real else "NOT NOTICED"} by {e:4} {name}: {len(real)} values; invariants {sorted(m.viol)}; examples that notice it: {len(others)}')
    B._find, B._open, B._close = find0, open0, close0
