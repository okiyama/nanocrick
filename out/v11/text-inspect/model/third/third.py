"""third.py N: the author's overlap streams and repeated-claim streams (`again`) through my model and both of theirs: tables, outputs, invariants."""
import sys, collections; from cmp_author import *
import disputes_streams as ds
C = collections.Counter(); bad = []
for f, n0 in ((ds.overlap, 140), (ds.again, 60)):
    for s in range(1000, 1000 + n0):
        d, recs = f(s)[:2]; r = run(d, recs); j = dc.judged(d, recs); C[f.__name__] += 1
        if r or j: bad.append((f.__name__, s, r and r[:4], j and j[:2]))
print(dict(C), 'differ or break', len(bad), bad[:5])
