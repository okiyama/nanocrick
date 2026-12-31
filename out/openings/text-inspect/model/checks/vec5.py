import sys, json, hashlib
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model5'); sys.dont_write_bytecode = True
from cardrules import *
v = json.load(open('auth5/gym/card-year/third-model/openings/vectors.json'))['vectors']; h = lambda b: hashlib.sha256(b).hexdigest(); bad = []; n = 0; by = {}
for x in v:
    d = dict(x['params']); R = d.pop('R'); m = Model(R, Params(**d)); by[R] = by.get(R, 0) + 1
    for r in x['records']: m.apply(bytes.fromhex(r).ljust(128, b'\0')); n += 1
    got = (h(bytes(m.table)), h(b''.join(m.egress)), h(b''.join(m.dead)))
    if got != (x['table_sha256'], x['egress_sha256'], x['dead_letters_sha256']): bad.append(x['name'])
print(len(v), 'vectors', n, 'records', len(bad), 'differences', bad[:5], by)
