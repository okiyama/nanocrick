import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + '/auth4/gym/card-year/third-model/openings'); sys.dont_write_bytecode = True
import openings_check as oc
from openings_check import *
pl = plant(next(w[1:] for w in W if w[0] == MESSAGE)); n = 0; t = collections.Counter()
for name, d, recs in pool(1000, 0):
    if d['R'] < 18: continue
    a, b, st, v = new_a(d), new_b(d, pl), {}, new_b({**d, 'R': 7})
    for r in recs:
        k = u(r, 16, 4); w = u(r, 22, 1) == 1 and u(r, 20, 2) == 1 and 1 <= k <= a.A and not a.auth(k - 1).status
        a.push(r); b.push(r); v.push(r)
        if w and a.auth(k - 1).status: st[k] = u(r, 8, 8) // DAY_NS
    for acc, lo, D, cycle, S in findings(d, recs):
        s, x = closes_after(st[acc], cycle), closes_after(D, cycle)
        if x > s:
            bal = lambda i: b.g(b.stmt(i, 0), 24, 4) == s and abs(b.g(b.stmt(i, 0), 16, 8, True)) > 100
            t['late'] += 1; t['acc-1'] += bal(acc - 1); t['acc'] += bal(acc)
            z = [v.stmt(acc - 1, c) for c in range(v.C)]; w7 = [abs(v.g(i, 16, 8, True)) for i in z if v.g(i, 24, 4) == s]
            t['version 7 cuts it'] += bool(w7); t['version 7 cuts it, more than $1'] += bool(w7) and w7[0] > 100
            t['cycle day is the stored day'] += s == D; t['cycle day closed by the finding step'] += s < S // DAY_NS; t['author counts it, closed by the finding step'] += bal(acc - 1) and s < S // DAY_NS
            t['more than $1, closed by a later step'] += bool(w7) and w7[0] > 100 and s >= S // DAY_NS
            if n < 0: n += 1; print(name, acc, 'A', d['A'], 'closing', s, 'stmt(acc-1)', b.stmt(acc - 1, 0), b.g(b.stmt(acc - 1, 0), 24, 4), 'stmt(acc)', b.stmt(acc, 0), b.g(b.stmt(acc, 0), 24, 4), b.g(b.stmt(acc, 0), 16, 8, True))
print(dict(t))
