#!/usr/bin/env python3
"""shrink.py DIR RUNNER N: leaves out records of stream N as long as program and model still differ, and prints what is left."""
import sys, os, struct, tempfile, subprocess
from compare import *
d, runner, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
b, heads = index(d); h, o = heads[n]; recs = [b[o + 128 * i:o + 128 * i + 128] for i in range(h[9])]; t = tempfile.mkdtemp(dir=d)
def diff(r):
    g = (0,) + h[1:9] + (len(r),) + h[10:]
    open(t + '/in.bin', 'wb').write(struct.pack('<I13I', 1, *g) + b''.join(r)); subprocess.run([runner, t + '/in.bin', t + '/out.bin'], check=True)
    return one(g, b''.join(r), open(t + '/out.bin', 'rb').read(), 0)
x = diff(recs)
if not x[0]: sys.exit('no difference in stream %d' % n)
recs = recs[:x[1] + 1]; k = len(recs) // 2
while k:
    i = 0
    while i < len(recs):
        c = recs[:i] + recs[i + k:]
        if c and diff(c)[0]: recs = c
        else: i += k
    k //= 2
print('parameters (id, A, START_DAY, DAYS, N, I, R, FIRST, REPEAT; HOLD_DAYS):', h[:9], h[12]); print(diff(recs)[0])
for r in recs:
    q, ts, dm, cat, st = struct.unpack_from('<QQIHB', r); kind = {0xFC: 'TICK', 0xFF: f'CHECKPOINT {q}', 0xFE: 'END_OF_STREAM'}.get(st) or {1: 'ACCOUNT_OPEN', 2: 'AUTH_DECIDE', 3: 'AUTH_RECORD', 4: 'CLEARING', 5: f'PAYMENT number {struct.unpack_from("<H", r, 68)[0]}'}.get(cat, f'category {cat}')
    s = ts // 10 ** 9; print('  ', iso(s // 86400), '%02d:%02d:%02d' % (s % 86400 // 3600, s % 3600 // 60, s % 60), kind, f'slot {dm} amount {struct.unpack_from("<q", r, 24)[0]}' if st == 1 else '')
