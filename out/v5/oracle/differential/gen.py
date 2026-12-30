#!/usr/bin/env python3
"""gen.py DIR STREAMS SEED: pseudo-random streams of the text inspector's random_v5.make, written for oracle_runner.
Two of three at version 5 with the edges of `make` (requests above 255, limits in the day before the range, repeated epochs, limits after
the end) or without them, one of three at version 4 on the same kind of stream."""
import sys, os, json, struct
from multiprocessing import Pool
sys.path.insert(0, '/home/julian/Projects/nanocrick-notes/out/v5/text-inspect/model')
import random_v5 as v5
def one(job):
    i, seed = job; p, recs, _ = v5.make(seed, edges=i % 3 == 0); R = 4 if i % 3 == 2 else 5
    tag = p.RUN_TAG
    head = struct.pack('<13I', i, p.A, p.START_DAY, p.DAYS, p.N, p.I, R, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, len(recs), tag & 0xFFFFFFFF, tag >> 32, p.HOLD_DAYS)
    return head + b''.join(recs), ('edges' if i % 3 == 0 else 'random') + f' {seed}'
if __name__ == '__main__':
    d, n, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    with Pool(4) as pool, open(d + '/in.bin', 'wb') as f:
        f.write(struct.pack('<I', n)); names = []
        for b, name in pool.imap(one, [(i, seed * 1_000_000 + i) for i in range(n)], chunksize=20): f.write(b); names.append(name)
    json.dump(names, open(d + '/names.json', 'w')); print(n, 'streams')
