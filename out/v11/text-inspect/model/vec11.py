"""My model against the author's vectors.json: slots at the end, egress, dead letters; and, on the same streams, the bytes of version 11:
which bytes of each kind of slot are ever not 0, and whether 32..40 of a DISPUTE slot stay 0."""
import json, hashlib, collections, sys
sys.dont_write_bytecode = True
from cmp_author import mine, AD
v = json.load(open(AD + '/vectors.json')); bad = []; used = collections.defaultdict(set); n = 0; print({k: (x if len(str(x)) < 80 else type(x).__name__) for k, x in v['vectors'][0].items()})
for w in v['vectors']:
    m = mine(w['params'])
    for r in w['records']:
        m.apply(bytes.fromhex(r).ljust(128, b'\0')); 
    t = bytes(m.table); got = {}
    for k in range(len(t) // 64):
        b = t[64 * k:64 * k + 64]
        if any(b): got[k] = b; used[m.kind(k)] |= {i for i in range(64) if b[i]}
    st = {int(k): bytes.fromhex(x).ljust(64, b'\0') for k, x in w['slots'].items()}
    n += 1
    if got != st: bad.append((w['name'], [k for k in set(got) | set(st) if got.get(k) != st.get(k)][:3]))
    if 'egress' in w and isinstance(w['egress'], list) and [bytes(x) for x in m.egress] != [bytes.fromhex(x).ljust(128, b'\0') for x in w['egress']]: bad.append((w['name'], 'egress'))
print(n, 'vectors', len(bad), 'differ', bad[:5])
for k, s in used.items():
    free = [i for i in range(64) if i not in s]; print(k, 'never not 0:', free)
