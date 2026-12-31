#!/usr/bin/env python3
"""reach.py AUTHORDIR N: how often the author's streams 0 to N-1 reach the three cases that his seeds ending in 14, 34, .. were made for."""
import sys, collections
sys.path.insert(0, sys.argv[1])
import entry_check as c, entry_a as A, entry_streams as streams
out = collections.Counter(); seen = collections.defaultdict(set)
class M(A.Model):
    sort = seed = None; inside = False
    def window_close(self, a, w):
        self.inside = True; super().window_close(a, w); self.inside = False
    def move(self, a, d):
        s = self.auth(a); was = s.card_left
        super().move(a, d)
        if not A.parts(s.card_word)[0]: k = 'never issued'
        elif was + d < A.LOWEST: k = 'below the lowest value'
        elif was + d > A.MOST: k = 'above the highest value'
        else: k = 'plain'
        out[self.sort, k] += 1; seen[self.sort, k].add(self.seed)
        if self.inside and A.parts(s.card_word)[0]: out[self.sort, 'found its charge posted'] += 1; seen[self.sort, 'found its charge posted'].add(self.seed)
for k in range(int(sys.argv[2])):
    d, recs = streams.make(k)
    M.sort, M.seed = 'stops' if k % 20 == 14 else 'spent' if k % 5 in (2, 4) else 'of version 12', k
    m = M(**d); out[M.sort, 'streams'] += 1
    for r in recs: m.push(r)
for k, v in sorted(out.items()): print(*k, v, 'in', len(seen[k]) or '', 'streams')
