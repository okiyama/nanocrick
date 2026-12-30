"""The inspector's model of a changed year, from year-change-design.md and SWITCH-054 to -082 alone.
Year(PR, R, params, E, prior_tag): records in, one outcome.  A table is all that a restart keeps, beside the position and the last epoch."""
from dataclasses import replace
from cardrules import *
from cardrules.records import *
import cardrules.model as M
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
PAIRS = ((4, 5), (5, 6))
class Second(Model):
    """The newer version over a table that the older one left.  The levelling is decided by the tag alone (5.1)."""
    levels = False
    def tick(m, S):
        mu = m.mutate; first = m.world.run_tag != m.p.RUN_TAG
        eff = m.START_NS <= S <= m.END_NS and S > m.world.last_settle_ns
        if m.levels and (first or 'y-every tick' in mu) and not ('y-effective only' in mu and not eff) and 'y-never' not in mu:
            for a in range(m.p.A):
                s = m.auth(a)
                if 'y-open only' in mu and s.status == 0: continue
                s.network_next = s.window_base if 'y-to base' in mu else s.window_next
        super().tick(S)
class Year:
    def __init__(y, PR, R, p, E, prior_tag, mutate=(), second=Second):
        if (PR, R) not in PAIRS: raise Refused('pair')
        if not (1 <= E < 1 << 64 and 1 <= prior_tag < 1 << 64 and prior_tag != p.RUN_TAG): raise Refused('change')
        y.PR, y.R, y.p, y.E, y.second, y.mutate = PR, R, p, E, second, tuple(mutate)
        Model(R, p); y.m = Model(PR, replace(p, RUN_TAG=prior_tag), mutate); y.part = 1; y.at_E = None; y.legs = {}
        y.stretch = False; y.stretch_legs = {}
    def begin(y):
        """The second part, from the table at E."""
        o = y.m; q = y.second(y.R, y.p, y.mutate); q.levels = y.PR == 5
        q.table = bytearray(o.table); y._carry(o, q); y.m = q; y.part = 2; y.stretch = y.PR == 5
    def _carry(y, o, q):
        q.last_epoch = o.last_epoch; q.egress, q.dead = list(o.egress), list(o.dead)
        for f in ('payments_seen', 'limit_seen', 'closes_seen', 'clean', 'standin_seen', 'day_steps'): setattr(q, f, getattr(o, f))
    def restart(y, table=None):
        """Another process from the last committed table (which must be the present one)."""
        o = y.m; q = (y.second if y.part == 2 else Model)(o.R, o.p, y.mutate)
        if y.part == 2: q.levels = o.levels
        q.table = bytearray(o.table if table is None else table); y._carry(o, q); y.m = q
    def apply(y, r):
        m = y.m; wb = None
        dec = r[22] == 1 and U(r, 20, 2) == 2
        if dec: a = U(r, 16, 4) - 1; pre = bytes(m.table[64 * m.p.auth(a):64 * m.p.auth(a) + 64]) if 0 <= a < m.p.A else None
        out = m.apply(r)
        if dec and out == 'accepted':
            n = U(r, 68, 4) - m.p.approval(a, 0); y.legs.setdefault((a, n), 0); y.legs[a, n] += 1
            i = n - U(pre, 2, 2); late = U(r, 80, 4) > (m.p.STANDIN_TIMER_MS or 0) if m.R >= 6 else False
            if y.stretch and late and (i < 0 or (i <= 15 and U(pre, 16, 8) >> 4 * i & 15)): y.stretch_legs[a] = m.day_steps
        if out == 'tick' and y.part == 2: y.stretch = False
        if out == 'checkpoint' and y.part == 1 and m.last_epoch == y.E: y.at_E = bytes(m.table); y.eg_E, y.dl_E = len(m.egress), len(m.dead); y.begin(); return 'E'
        return out
class YearChecker(Checker):
    """The invariants with the bounds of SWITCH-072 to -075."""
    def check(c, m, y=None):
        c.y = y; return Checker.check(c, m)
    def standin(c, m, a, s, aps, need, pd):
        y = c.y; box = []
        def n2(v, ok, *w): box.append((v, ok, w))
        Checker.standin(c, m, a, s, aps, n2, pd)
        for v, ok, w in box:
            if v == 'VS1' and y.stretch: ok = s.network_next <= s.window_next
            if v == 'VS5' and y.legs.get((a, w[1]), 0) > 1: continue
            if v == 'VS6' and y.stretch_legs.get(a) == m.day_steps:
                now = [x for x in m.standin_seen.get(a, []) if x[4] == m.day_steps and x[1]]; K = [x[2] for x in now if x[5]]
                ok = s.standin_count >= len(K) and s.standin_sum >= sum(K)
            need(v, ok, *w)
def judge(y, ck, first):
    """Judge the table that stands now: up to E with PRIOR_R, later with R (SWITCH-074)."""
    return ck.check(y.m, y)
