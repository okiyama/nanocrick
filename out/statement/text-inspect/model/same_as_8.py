"""Streams without a fee credit at versions 8 and 22: which bytes are the same. same_as_8.py N"""
import sys; sys.dont_write_bytecode = True
from collections import Counter
from gen import *
from against_author import mine
def run(n):
    c = Counter(); bad = []
    for s in range(5000, 5000 + n):
        d, recs = make(s, 22, credits=False); e = {k: v for k, v in d.items() if not k.endswith('_MAX')}; e['R'] = 8; a, b = mine(d), mine(e); c['streams'] += 1
        for r in recs:
            x, y = a.apply(r), b.apply(r); c['records'] += 1
            if x != y: bad.append((s, 'answer', x, y)); break
            if r[22] in (0xFF, 0xFC):
                c['tables'] += 1
                if a.table[:len(b.table)] != b.table: bad.append((s, 'table')); break
        if a.egress != b.egress or a.dead != b.dead: bad.append((s, 'outputs'))
        used = Counter()
        for q in range(a.p.A):
            for j in range(a.C):
                for f, v in a.page(q, j).fields().items():
                    if v: used[f] += 1
        c.update({'PAGE.' + k: v for k, v in used.items()}); c['fees'] += sum(a.statement(q, j).late_fee > 0 for q in range(a.p.A) for j in range(a.C)); c['interest'] += sum(a.interest(q, j) > 0 for q in range(a.p.A) for j in range(a.C)); c['lost grace'] += sum(a.statement(q, j).flags >> 1 for q in range(a.p.A) for j in range(a.C))
    print(dict(c), len(bad), 'differences', bad[:4])
run(int(sys.argv[1]))
