"""compare21.py N SEED [aimed|from12|both]: the author's two models against mine on my streams: every barrier's table, file and committed length; egress and dead letters at the end; restart of each at one barrier with a longer file."""
import sys, collections
sys.path[:0] = ['/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/tree/gym/card-year/third-model/card-numbers']
from gen21 import *
import numbers_check as c
import importlib
def dd(p): return dict(R=21, **{k: getattr(p, k) for k in KEYS})
KEYS = ('A', 'START_DAY', 'DAYS', 'N', 'I', 'RUN_TAG', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', 'STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT')
def go(make, p, src, marks, y):
    m = make(dd(p)); bad = []; mid = None
    for i, b in enumerate(src):
        m.push(b)
        if i in marks:
            f, t = marks[i]
            if m.disk[:m.committed] != f: bad.append((i, 'file'))
            if c.table(m) != t: bad.append((i, 'table'))
            if bad: break
    if b''.join(m.egress) != b''.join(y.m.egress): bad.append('egress')
    if b''.join(m.dlq) != b''.join(y.m.dead): bad.append('dead letters')
    return bad
if __name__ == '__main__':
    n, s0 = int(sys.argv[1]), int(sys.argv[2]); kinds = {'both': ('aimed', 'from12')}.get((sys.argv + ['both'])[3], (sys.argv + ['both'])[3:4]); st = collections.Counter(); bad = []
    for s in range(s0, s0 + n):
        for k in kinds:
            p, src, _ = make(s) if k == 'aimed' else from12(s); y = Year(p); marks = {}
            for i, b in enumerate(src):
                if y.push(b) == 'checkpoint': marks[i] = (y.file, bytes(y.m.table))
            st[k] += 1; st['records'] += len(src); st['barriers'] += len(marks); st['entries'] += len(y.file) // 32
            for nm, mk in (('A', c.new_a), ('B', c.new_b)):
                r = go(mk, p, src, marks, y)
                if r: bad.append((s, k, nm, r))
    print(dict(st)); print(len(bad), 'differ'); [print(' ', b) for b in bad[:20]]
