#!/usr/bin/env python3
"""Runs vectors.json through the model: vectors_v4.py FILE [--mutants].  Compares table, egress and dead letters, whole and by SHA-256."""
import sys, json, hashlib, struct
from cardrules import *
from mutants_v4 import names
def params(q): return Params(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], q['LATE_FEE_FIRST'], q['LATE_FEE_REPEAT'], q['HOLD_DAYS'])
def run(v, mutate=(), check=True):
    m = Model(v['params']['R'], params(v['params']), mutate); ck = Checker(); bad = set()
    for h in v['records']:
        if m.apply(bytes.fromhex(h).ljust(128, b'\0')) == 'checkpoint' and check: bad |= {x[0] for x in ck.check(m)}
    return m, bad
def diff(v, m):
    d = []; sha = lambda b: hashlib.sha256(b).hexdigest(); n = m.p.slot_count
    for i in range(n):
        want = bytes.fromhex(v['slots'].get(str(i), '')).ljust(64, b'\0')
        if m.slot(i).raw() != want: d.append(('slot', i))
    if [bytes.fromhex(x).ljust(128, b'\0') for x in v['egress']] != m.egress: d.append('egress')
    if [tuple(x) for x in v['dead_letters']] != [(r[45], r[46] | r[47] << 8) for r in m.dead]: d.append('dead letters')
    for k, b in (('table', bytes(m.table)), ('egress', b''.join(m.egress)), ('dead_letters', b''.join(m.dead))):
        if v[k + '_sha256'] != sha(b): d.append(k + ' sha')
    return d
if __name__ == '__main__':
    V = json.load(open(sys.argv[1]))['vectors']; same = rec = 0; viol = set()
    for v in V:
        m, b = run(v); viol |= b; d = diff(v, m); rec += len(v['records']); same += not d
        if d: print(v['name'], d[:6])
    print(f'{same} of {len(V)} vectors agree, {rec} records, invariants violated: {sorted(viol) or "none"}')
    if '--mutants' in sys.argv:
        for x in names: print(f'{x:36} noticed by {sum(bool(diff(v, run(v, (x,), False)[0])) for v in V)} vectors')
