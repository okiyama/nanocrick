"""The rows of proof-design 17.7 that are marked 'The invariant checker misses it', judged by the AUTHOR's invariants with the barriers that PROOF-1398 asks for: after each TICK, at each row of state, after the last record."""
import sys, re, collections
D = sys.argv[1]; sys.path[:0] = [D + '/my2', D + '/t2/gym/card-year/third-model/front-of-path']
import stated_v10 as st, front_check as fc, front_a
from cardrules.records import *
from cardrules import *
text = open(D + '/t2/docs/intent/gym/card-year/rules/front-of-path-examples.md').read()
table = open(D + '/t2/docs/intent/gym/card-year/proof/proof-design.md').read().split('### 17.7 Mutants and allocations')[1]
rows = {k: n for k, n in re.findall(r'^\| (.*?) \| (F\d+)\. The invariant checker misses it \|$', table, re.M)}
P = lambda p, R: dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=R, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
exs = {e[0]: e for e in st.load(text)}
print(len(rows), 'rows marked')
for what, *pairs in fc.W:
    n = rows.get(fc.titled(what))
    if not n: continue
    name, _, p, R, ev = exs[n]; d = P(p, R)
    for at_state in (False, True):
        recs = []; seq = 90000; last = 0
        for t, _, _, k, x, o in ev:
            if k == 'kill': continue
            if k == 'state':
                if at_state: recs.append(checkpoint(last, seq)); seq += 1
                continue
            for b in x:
                b = bytes(b); last = int.from_bytes(b[8:16], 'little')
                if b[22] == 0xFF: continue
                recs.append(b)
                if b[22] == 0xFC: recs.append(checkpoint(last, seq)); seq += 1
        recs.append(checkpoint(last, seq)); assert all(len(r) == 128 for r in recs)
        clean = [r for i, r in enumerate(recs) if not (i and r[22] == 0xFF and recs[i - 1][22] == 0xFF)]
        make = lambda d, mod=fc.planted_module(pairs): fc.new_b(d, mod)
        print(n, what, '| barriers', 'after TICKs, at rows of state and at the end:' if at_state else 'after TICKs and at the end:', sorted(fc.judged(d, clean, onto=make)), '| right model:', sorted(fc.judged(d, clean)), '| barriers', sum(r[22] == 0xFF for r in clean), flush=True)
