"""Works the text's vectors.json with my model.  vectors_v15.py FILE"""
import json, sys, hashlib
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.pay import *
def run(path, M=Model15, only=None):
    V = json.load(open(path))['vectors']; bad = []; n = 0
    for v in V:
        q = v['params']; p = Params15(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], q['LATE_FEE_FIRST'], q['LATE_FEE_REPEAT'], q['HOLD_DAYS'], q.get('PLACES'))
        m = M(p); n += len(v['records'])
        for r in v['records']: m.apply(bytes.fromhex(r).ljust(128, b'\0'))
        want = bytearray(len(m.table))
        st = v.get('slots') or v.get('state')
        for k, h in st.items(): want[64 * int(k):64 * int(k) + 64] = bytes.fromhex(h).ljust(64, b'\0')
        e = v.get('egress'); d = v.get('dead_letters')
        if bytes(want) != bytes(m.table): bad.append((v['name'], 'slots'))
        if e is not None and isinstance(e, list) and [bytes.fromhex(x).ljust(128, b'\0') for x in e] != m.egress: bad.append((v['name'], 'egress'))
        if d is not None and [[x[45], int.from_bytes(x[46:48], 'little')] for x in m.dead] != d: bad.append((v['name'], 'dead'))
        for key, data in (('egress_sha256', m.egress), ('dead_letters_sha256', m.dead)):
            if key in v and hashlib.sha256(b''.join(data)).hexdigest() != v[key]: bad.append((v['name'], key))
    return len(V), n, bad
if __name__ == '__main__':
    n, r, b = run(sys.argv[1]); print(n, 'vectors', r, 'records', b or 'no difference')
