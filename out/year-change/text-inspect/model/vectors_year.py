"""The author's vectors through my model, value by value.  vectors_year.py VECTORS.json"""
import sys, json, hashlib, collections, inspect
from yearmodel import *
vs = json.load(open(sys.argv[1]))['vectors']; H = lambda b: hashlib.sha256(b).hexdigest(); c = collections.Counter(); bad = []
fields = set(inspect.signature(Params).parameters)
for v in vs:
    d = v['params']; p = Params(**{k: x for k, x in d.items() if k in fields})
    y = Year(d['PRIOR_R'], d['R'], p, d['CHANGE_EPOCH'], d['PRIOR_TAG']); at = None
    for i, h in enumerate(v['records']):
        if y.apply(bytes.fromhex(h).ljust(128, b'\0')) == 'E': at = i + 1, H(bytes(y.m.table))
    t = bytes(y.m.table); eg, dl = b''.join(y.m.egress), b''.join(y.m.dead)
    ok = [H(t) == v['table_sha256'], H(eg) == v['egress_sha256'], H(dl) == v['dead_letters_sha256'], at is not None and at[1] == v['change_table_sha256'], at is not None and at[0] == int(v['change_records'])]
    c[f"{d['PRIOR_R']} to {d['R']}"] += 1; c['records'] += len(v['records'])
    if not all(ok): bad.append((v['name'], ok))
print(dict(c), len(vs), 'vectors;', len(bad), 'differ', bad[:6])
