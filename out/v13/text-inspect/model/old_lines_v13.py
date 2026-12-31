#!/usr/bin/env python3
"""Lines that version 13 left without a bound, held against the worked examples of version 13 (my model, which gives every stated value).
RULES-SETTLE-049   an effective TICK leaves bytes 0 to 47 of every APPROVAL slot unchanged
RULES-SETTLE-039   posted 0 before, OPEN after the confirm rule, clearing_amount > request_amount: flags become 2
ENGINE-SETTLE-076  first check: an approval that a rule would change (SETTLE-096) outside its account's window and not noted: panic (debug build)"""
import collections
from stated_v13 import *
import cardrules.model as M
from cardrules.model import iso, DAY_NS
hits = collections.defaultdict(dict)
class Watch(M.Model):
    noted = frozenset(); rows = None
    def _settle13(m, a, l, S, closes):
        p = m.p; N = p.N; s = m.auth(a); keep = [bytes(m.table[64 * p.approval(a, n):64 * p.approval(a, n) + 64]) for n in range(N)]
        lh = l.confirmed_holds; full = bytes(m.table)
        super()._settle13(a, l, S, False)                        # the seven rules and no expiry
        seven = [bytes(m.table[64 * p.approval(a, n):64 * p.approval(a, n) + 64]) for n in range(N)]
        m.table[:] = full; ns, ps = len(m.posts), 0
        super()._settle13(a, l, S, closes)
        for n in range(N):
            q = m.approval(a, n); now = q.raw(); b = keep[n]; w = f'slot {p.approval(a, n)} at ' + iso(S // DAY_NS) + f' {S % DAY_NS // H:02}:00'
            if now[:48] != b[:48]: m.rows['RULES-SETTLE-049'].append((w, {f: (U(b, o, k), U(now, o, k)) for f, o, k in (('legs', 0, 1), ('request_amount', 4, 4), ('first_day', 46, 2)) if U(b, o, k) != U(now, o, k)}))
            opened = b[48] == 1 or b[48] == 0 and b[0] & 1 and b[49] == 1
            if b[0] & 2 and U(b, 56, 4) == 0 and opened and U(b, 16, 4) > U(b, 4, 4) and now[50] != 2: m.rows['RULES-SETTLE-039'].append((w, 'clearing', U(b, 16, 4), 'request', U(b, 4, 4), 'flags', now[50]))
            if seven[n] != b and p.approval(a, n) not in m.noted and not m.base[a][0] <= n < m.base[a][1]: m.rows['ENGINE-SETTLE-076'].append((w,))
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def feed(m, recs):
    noted = set()
    for b in recs:
        c = U(b, 20, 2)
        if b[22] == 1 and c in (3, 4, 8): noted.add(U(b, 16, 4))
        if b[22] == TICK: m.noted = noted; m.base = [(m.auth(a).window_base, m.auth(a).window_next) for a in range(m.p.A)]
        o = m.apply(b)
        if b[22] == TICK: noted = set()
if __name__ == '__main__':
    first = {}
    for name, title, body in examples(open(FILE).read()):
        if name in ('X4', 'X5'): continue
        R, p, cyc, lim = params(re.search(r'^Run: (.*)$', body, re.M)[1])
        if R < 13: continue
        m = Watch(R, p); m.rows = collections.defaultdict(list); feed(m, [e[2] for e in stream(p, re.search(r'^Run: (.*)$', body, re.M)[1], body, cyc, lim)])
        for k, v in m.rows.items(): hits[k][name] = v
    for k, v in sorted(hits.items()): print(k, 'is broken by the right table in', len(v), 'examples:', *v); [print('    ', n, *v[n][0]) for n in list(v)[:4]]
