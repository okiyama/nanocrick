"""The author's vectors with my model: vectors_rv.py FILE"""
import sys, json, hashlib, struct
from cardrules import *
from cardrules import va
from random_rv import play
vs = json.load(open(sys.argv[1]))['vectors']; bad = []; n = 0; print({k: (v if not isinstance(v, (list, dict)) or k == 'params' else type(v).__name__) for k, v in vs[0].items()})
fields = Params.__dataclass_fields__
for v in vs:
    q = v['params']; p = Params(**{k: x for k, x in q.items() if k in fields}); recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]; n += len(recs)
    if q['R'] < 16: p.OFFERS = None
    m, at, inv, _ = play(p, recs, R=q['R'], judge=q['R'] >= 8)
    slots = {str(i): bytes(m.table[64 * i:64 * i + 64]).rstrip(b'\0').hex() for i in range(len(m.table) // 64) if any(m.table[64 * i:64 * i + 64])}
    want = v.get('slots') or v.get('state') or {}; want = {str(k): x.rstrip('0') if False else bytes.fromhex(x).rstrip(b'\0').hex() for k, x in (want.items() if isinstance(want, dict) else want)}
    d = [k for k in set(slots) | set(want) if slots.get(k) != want.get(k)]
    eg = [bytes.fromhex(x).ljust(128, b'\0') for x in v['egress']] if isinstance(v.get('egress'), list) else None
    dl = [list(x) for x in v['dead_letters']]; mine = [[struct.unpack_from('<B', r, 45)[0], struct.unpack_from('<B', r, 46)[0]] for r in m.dead]
    h = {k: v[k] for k in v if 'sha' in k or 'hash' in k}
    ok = not d and (eg is None or eg == list(m.egress)) and dl == mine and not inv
    for k, x in h.items(): ok &= x in (hashlib.sha256(b''.join(m.egress)).hexdigest(), hashlib.sha256(b''.join(m.dead)).hexdigest(), hashlib.sha256(bytes(m.table)).hexdigest(), hashlib.sha256(b''.join(recs)).hexdigest())
    if not ok: bad.append((v['name'], d[:4], len(dl), len(mine), dl[:2], mine[:2], list(inv)[:2]))
print(len(vs), 'vectors,', n, 'records,', len(bad), 'differences', bad[:4])
