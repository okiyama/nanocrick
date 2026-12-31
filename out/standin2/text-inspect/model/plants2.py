#!/usr/bin/env python3
"""Second look: five of the thirteen misreadings that the author calls silent, and my seven of the first look, planted in MY model.  plants2.py TREE NRANDOM NAIMED
Shown by: which worked examples break; on how many streams (mine, and the author's new aimed ones) something differs; which invariants report, judged by second.py and invariants.py."""
import sys, collections, os
T = sys.argv[1]; os.environ['AUTH_DIR'] = AUTH = os.path.join(T, 'gym/card-year/third-model/stand-in-complete')
import stated_v17 as s17, stated_v6 as v6, second
from random_v17 import *
from multiprocessing import Pool
WHAT = {'L1': 'credit read unsigned', 'L3': 'entry 15 out of reach', 'L4': 'place modulo 16', 'L9': 'answer_ms in time is no late answer', 'L10': 'stamped before the last step is ignored', 'L12': 'more than the request is a no', 'L13': 'more than the network may approve is a no',
        'A1': 'no trace at all', 'A2': 'exactly what is left is a no', 'A3': 'request limit not looked at', 'A4': 'the mark overwrites the flags', 'A5': 'a report takes the mark back', 'B1': 'reserves nothing (control: must be reported)'}
MU = {'L1': ('l-negative credit is unsigned',), 'A1': ('l-entry not written', 'l-nothing reserved'), 'A2': ('l-exact is too much',), 'A3': ('l-limit ignored',), 'A4': ('l-mark overwrites',), 'A5': ('l-report clears mark',), 'B1': ('l-nothing reserved',)}
KEY = None
class M2(Model):
    def __init__(m, R, p, mutate=()): Model.__init__(m, R, p, MU.get(KEY, ()))
    def apply(m, r): m.raw = r; return Model.apply(m, r)
    def _late_answer(m, a, n, y, issuer):
        s = m.auth(a); i = n - s.window_base; q = m.approval(a, n)
        if KEY == 'L3' and i == 15 or KEY == 'L9' and U(m.raw, 80, 4) <= m.p.STANDIN_TIMER_MS or KEY == 'L10' and U(m.raw, 8, 8) < m.world.last_settle_ns: return
        if KEY == 'L12' and q.legs & 1 and y > q.request_amount or KEY == 'L13' and y > m.p.STANDIN_MAX_AMOUNT: return
        if KEY == 'L4': n = s.window_base + i % 16
        return Model._late_answer(m, a, n, y, issuer)
def run(p, recs, cls):
    m = cls(17, p); g = second.Ingress(); ck = Checker(); ctl = []; bad = set()
    for r in recs:
        e, d = len(m.egress), len(m.dead); o = m.apply(r); g.feed(p, r, len(m.dead) == d and o != 'ignored', len(m.egress) > e)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint': bad |= second.judge(p, bytes(m.table), g) | {x[0] for x in ck.check(m)}
    return (ctl, out(m)), bad
def aimed(k):
    sys.path[:0] = [AUTH, os.path.join(AUTH, '../stand-in'), os.path.join(AUTH, '../mid-year-rule'), os.path.join(AUTH, '../approval-life')]
    import complete_streams as st
    d, recs = st.make(st.AIMED + k); return Params(**{x: v for x, v in d.items() if x != 'R'}), recs
def job(key):
    global KEY
    KEY = key; ns, na = int(sys.argv[2]), int(sys.argv[3]); res = []
    for kind, n, f in (('mine', ns, lambda k: make(20000 + k)[:2]), ('aimed', na, aimed)):
        diff = 0; seen = collections.Counter()
        for k in range(n):
            p, recs = f(k); a, x = run(p, recs, Model); b, y = run(p, recs, M2)
            if x: seen['RIGHT MODEL ' + ' '.join(sorted(x))] += 1
            if a != b: diff += 1; seen.update(y)
        res.append(f'{kind}: differs on {diff} of {n}, reported by {dict(seen) or "nothing"}')
    text = open(os.path.join(T, 'docs/intent/gym/card-year/rules/stand-in-complete-examples.md')).read().split('## The examples of version 6 at version 17')[0]
    hit = [e[0] for e in s17.load17(text) if v6.work(e, make=M2)[1]]
    return f'{key} {WHAT[key]} | examples {" ".join(hit) or "NONE"} | ' + ' | '.join(res)
if __name__ == '__main__':
    with Pool(2) as pool:
        for s in pool.imap(job, WHAT): print(s, flush=True)
    print('done')
