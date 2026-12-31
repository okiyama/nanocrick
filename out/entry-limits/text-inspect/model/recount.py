#!/usr/bin/env python3
"""recount.py AUTHORDIR [STREAMS [WORDS ..]]: two cheap checks that the text does not have, on the author's misreadings.
C1 (points exactly): over one decision leg the points rise by 1 + x div 10,000 when the request is claimed, in time, routed, with a good
   token or none, fresh, at most at its ceiling, not overtaken, and fits; otherwise they stay; a step sets them to 0 exactly when it closes a cycle.
C2 (order): 1, 2 and 10 stand only on a claimed request in time that passes the entry test; 11 only on one that fails it, whose account is
   open, whose virtual card is good and whose request limit is not used up.
Both read the account's slot as it was before the record; they work out no answer and no money."""
import sys, collections
sys.path.insert(0, sys.argv[1])
import entry_check as c, entry_a as A, entry_streams as streams
from entry_a import u, result, CLAIMED, CARD
number_class = lambda r: u(r, 32, 8) // 10**14 % 10 if u(r, 32, 8) else 0
def check(d, recs, make):
    m, x, bad = c.new_a(d), make(d), collections.Counter()
    if m.R < 20: return bad
    slot = lambda t, h, i, n: u(t, 64 * h + i, n)
    old = c.table(x)
    for r in recs:
        did = m.push(r); x.push(r)
        kind = r[22]
        if kind == 1 and u(r, 20, 2) == 2 and did not in ('after-end',) and not str(did).startswith('dead'):
            new = c.table(x)
            a, n = divmod(u(r, 68, 4) - m.P0, m.N); h = 1 + a
            i = n - slot(old, h, 2, 2); log = slot(old, h, 16, 8); amount = u(r, 24, 8)
            fresh = i > 15 or i >= 0 and not log >> 4 * i & 15
            code = slot(new, h, 16, 8) >> 4 * i & 15 if fresh and i < 16 else 0
            asks = result(r) == CLAIMED and u(r, 80, 4) <= m.TIMER and u(r, 78, 2) == 1 + a % m.I
            k = number_class(r)
            token = k in (1, 2)
            good = not token or m.token_good(m.auth(a), r)          # the credential words are the same in both programs
            top, used, price = m.CEILING.get(r[84], 0), slot(old, h, 39, 1), 1 + amount // 10_000
            fits = not (top and amount > top) and (not m.POINTS or n >= slot(old, h, 36, 2) and used + price <= m.POINTS)
            want = used + price if fresh and asks and good and fits and m.POINTS else used
            bad['C1'] += slot(new, h, 39, 1) != want
            if code in (1, 2, 10) and result(r) == CLAIMED and u(r, 80, 4) <= m.TIMER: bad['C2'] += not fits
            if code == 11:
                limit = m.auth(a).request_limit
                ok = asks and good and not fits and old[64 * h] == 1
                if k == CARD: ok = ok and A.parts(slot(old, h, 60, 4))[1] == 1
                if limit: ok = ok and slot(old, h, OFF_COUNT[0], OFF_COUNT[1]) < limit
                bad['C2'] += not ok
            old = new
        elif kind in (1, 0xFC):
            new = c.table(x)
            if kind == 0xFC:
                for a in range(m.A):
                    L = 1 + m.A + a
                    closed = u(new, 64 * L + 24, 2) != u(old, 64 * L + 24, 2)
                    bad['C1'] += slot(new, 1 + a, 39, 1) != (0 if closed else slot(old, 1 + a, 39, 1))
            old = new
    return +bad
if __name__ == '__main__':
    s = c.new_a(dict(c.ex.BASE)).auth(0)
    s.cycle_requests = 1                                            # where the count of requests stands
    at = next(i for i, b in enumerate(bytes(s.b)) if b); s.cycle_requests = 0; OFF_COUNT = (at, 2)
    print('count of requests at byte', at)
    secs = [(t.split('.')[0], c.ex.stream(t)) for t in c.ex.sections() if t.split('.')[0] not in c.ex.SPECIAL]
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 20
    more = [('seed %d' % k, streams.make(k)) for k in range(n)]
    print('the right model B:', [(k, dict(check(*v, c.new_b))) for k, v in secs + more if check(*v, c.new_b)] or 'silent on %d examples and %d streams' % (len(secs), n), flush=True)
    only = sys.argv[3:]
    for what, *pairs in c.W:
        if only and not any(o in what for o in only): continue
        mod = c.planted_module(pairs); make = lambda d: c.new_b(d, mod); got = collections.OrderedDict()
        for k, v in secs + more:
            try: b = check(*v, make)
            except c.STOPS: b = {'stops': 1}
            for w in b: got.setdefault(w, k)
        print(what, '|', dict(got) or 'SILENT', flush=True)
