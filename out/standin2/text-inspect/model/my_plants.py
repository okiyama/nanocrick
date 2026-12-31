#!/usr/bin/env python3
"""My own errors in the treatment of the late answer, planted in the author's model B, against the author's examples, the author's judge and the cheap relations X0 to X4."""
import sys, collections
from cheap import *
FULL = '        full = 0 < word % 65_536 == word // 65_536 % 65_536\n'
NOTE = 'self.late, self.wrote = self.v17 and cat == V, struct.unpack_from("<H", rec, 78)[0]'
P = [
 ('L1 the credit left is read unsigned, so a negative one is huge', (c.FIT, 'val + self.g(w, 28, 4) <= self.g(w, 8, 8)')),
 ('L2 it reserves the recorded amount of the request, not the one it names', (c.HOLD, '            self.add(w, 28, 4, self.g(h, 4, 4) or val)\n')),
 ('L3 the sixteenth log entry is out of reach', ('if place not in range(16) or', 'if place not in range(15) or')),
 ('L4 the place in the log is taken modulo 16, so a stale answer hits a newer request', ('        if place not in range(16) or', '        place %= 16\n        if place not in range(16) or')),
 ('L5 a confirmed approval is given back to the network: sum and count fall', (c.HOLD, c.HOLD + '            self.add(w, 32, 4, -min(val, self.g(w, 32, 4)))\n            self.add(w, 38, 1, -1)\n')),
 ('L6 a late yes sets the bit "report received" on the approval', (c.HOLD, c.HOLD + '            self.s(h, 0, 1, self.g(h, 0, 1) | 4)\n')),
 ("L7 the network's sum is taken from the credit as well", (c.FIT, 'val + self.g(w, 28, 4) + self.g(w, 32, 4) <= self.g(w, 8, 8, True)')),
 ('L8 at the request limit the last allowed request still gets its yes', (FULL, FULL + '        full = full and n + 1 != word // 2**32\n')),
 ('L9 an answer_ms in time makes the record no late answer', (NOTE, NOTE + '\n        self.ams = struct.unpack_from("<I", rec, 80)[0]'), ("            return self.answer(h, val)", "            return self.answer(h, val) if self.ams > self.true.standin_timer_ms else None")),
 ('L10 a late answer stamped before the last step is ignored', (NOTE, NOTE + '\n        self.at = ts'), ("            return self.answer(h, val)", "            return self.answer(h, val) if self.at >= self.g(0, 8, 8) else None")),
 ('L11 beyond the log a late yes still reserves', ('        if place not in range(16) or', '        if place > 15 and self.wrote == 1 + a % self.p.issuers and self.g(w, 0, 1) and n < self.g(w, 4, 2) and val + self.g(w, 28, 4) <= self.g(w, 8, 8, True):\n            self.add(w, 28, 4, val)\n        if place not in range(16) or')),
 ('L12 a late yes above the amount of the request is a no', (c.FIT, c.FIT + ' and not 0 < self.g(h, 4, 4) < val')),
 ("L13 a late yes above the network's greatest amount is a no", (c.FIT, c.FIT + ' and val <= self.p.standin_max_amount')),
 ('L14 a late no for an approval counts as a repeat for the request limit: one request is given back', (c.FIT + ':\n', c.FIT + ':\n            pass\n        elif self.g(w, 42, 2):\n            self.add(w, 42, 2, -1)\n            return\n        else:\n            return\n        if True:\n')),
]
if __name__ == '__main__':
    n, part, of = map(int, sys.argv[1:4])
    seeds = [s for k in range(n) for s in (4 * k + 3, st.AIMED + k, 4 * k, 4 * k + 1)]; cases = [st.make(s) for s in seeds]
    right = [c.state(c.played(c.new_a, d, recs)[0]) for d, recs in cases]
    for what, *pairs in P[part::of]:
        mod = c.plant(pairs); make = lambda d: c.new_b(d, mod)
        ex_ = [s.split('.')[0] for s in ex.sections() if c.broken(s, make)]; got, inv, diff = collections.Counter(), collections.Counter(), 0
        for i, (d, recs) in enumerate(cases):
            try:
                if c.state(c.played(make, d, recs)[0]) == right[i]: continue
                diff += 1; inv.update(c.judged(d, recs, onto=make, regular=seeds[i] % 4 == 3 and seeds[i] < st.AIMED)); got.update(cheap(d, recs, make))
            except c.STOPS: got['stops'] += 1
            if diff == 10: break
        print(f"{what} | streams {diff} of {i + 1} | examples: {' '.join(ex_) or 'NONE'} | author's judge: {dict(inv) or 'silent'} | cheap: {dict(sorted(got.items())) or 'silent'}", flush=True)
