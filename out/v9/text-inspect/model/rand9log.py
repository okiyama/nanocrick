"""random_v9.one on seeds first, first+step, ...: one line a stream, so that a run can be stopped and still counts."""
import sys, json, time
from random_v9 import one
first, step, secs, author = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
t, s = time.time(), first
while time.time() - t < secs:
    c, m = one((s, author)); print(json.dumps([s, dict(c), [str(x) for x in m]]), flush=True); s += step
