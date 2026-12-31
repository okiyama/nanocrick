#!/usr/bin/env python3
"""The author's vectors.json through my model: whole table, slots named, egress, dead letters.  vectors_v17.py FILE"""
import sys, json, hashlib, collections
from cardrules import *
H = lambda b: hashlib.sha256(b).hexdigest()
def one(v):
    d = dict(v['params']); R = d.pop('R'); m = Model(R, Params(**d)); recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]
    for r in recs: m.apply(r)
    t = bytes(m.table); eg, dl = b''.join(m.egress), b''.join(m.dead)
    named = all(t[64 * int(k):64 * int(k) + 64] == bytes.fromhex(s).ljust(64, b'\0') for k, s in v['slots'].items())
    return len(recs), R, [n for n, ok in (('table', H(t) == v['table_sha256']), ('slots', named), ('egress', H(eg) == v['egress_sha256']), ('dead letters', H(dl) == v['dead_letters_sha256'])) if not ok]
if __name__ == '__main__':
    vs = json.load(open(sys.argv[1]))['vectors']; got = [one(v) for v in vs]
    print(len(vs), 'vectors,', sum(g[0] for g in got), 'records,', dict(collections.Counter('R %d' % g[1] for g in got)), sum(bool(g[2]) for g in got), 'differ', [(v['name'], g[2]) for v, g in zip(vs, got) if g[2]][:5])
