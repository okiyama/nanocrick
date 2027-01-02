"""The lines of lines43.py (DV8, VR1, VR7, VC10) at every TICK of every example of versions-together-examples.md from version 14 on and of
the joined cases, on model A.  python3 lines_rows.py ; with OLD=1 in the environment the lines as they stood before call 43."""
import collections
import os
import sys
sys.path.insert(0, os.environ['JOINED'])
import joined_a
import joined_cases
import joined_hand
import joined_rows
import lines43

seen = collections.defaultdict(set)
NAME = [None]


class Looked(joined_a.Model):
    def push(self, r):
        super().push(r)
        if r[22] == 0xFC and self.R >= 14:
            for what in lines43.check(self):
                seen[what].add(NAME[0])


n = 0
for name, case in {**joined_cases.CASES, **joined_hand.CASES, **joined_rows.cases()}.items():
    if {**joined_cases.RUN, **case[0]}.get('R', 0) < 14:
        continue
    NAME[0] = name
    n += 1
    try:
        bad = joined_cases.play(lambda par: Looked(**par), case)[1]
    except Exception as e:
        bad = [type(e).__name__]
    if bad:
        print('the example itself differs:', name, bad[:2])
print('lines as before call 43' if lines43.OLD else 'lines as they stand', '|', n, 'examples and cases of version 14 and higher |', {k: sorted(v) for k, v in seen.items()} or 'nothing named')
