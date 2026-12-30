"""The five misreadings over the example that names each and over all vectors, with my invariants and the ingress; and the timer edge in the author's streams."""
import sys, json; D = sys.argv[1]; sys.path[:0] = [D + '/my', D + '/tree/gym/card-year/third-model/front-of-path']
import plants_v10 as pv, cardrules, cardrules.invariants as I
import front_streams, front_check as fc, front_a
from front_a import u, result
V = json.load(open(D + '/tree/gym/card-year/third-model/front-of-path/vectors.json'))['vectors']
W = {n: (w, a, b) for n, w, a, b in pv.P}
W['version 6 reads the presentation'] = ('m', 'm.R >= 10', 'm.R >= 6')
for name, sec in (('in time: presentation before not open', 'F17'), ('a refused late request is not counted by the limit', 'F19'), ('a refused request is held (author names it)', 'F05'), ('refused beyond the log and late counts (author names it)', 'F23'), ('version 6 reads the presentation', 'F29')):
    w, a, b = W[name]
    if name.startswith('version 6'):
        src = pv.MS.replace(a, b); keep, pv.MS = pv.MS, src; m = pv.build('f', 'KEY = ', 'KEY = '); pv.MS = keep
    else: m = pv.build(w, a, b)
    out = {}
    for v in V:
        q = v['params']; p = cardrules.Params(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], *(q.get(x) for x in ('LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', 'STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT')))
        mm = m.Model(q['R'], p); ck = I.Checker(); viol = set()
        for h in v['records']:
            r = bytes.fromhex(h).ljust(128, b'\0')
            for z in (r, *([front_a.CHECKPOINT(10**9, u(r, 8, 8))] if r[22] == 0xFC else [])):
                try: k = mm.apply(z)
                except Exception as e: k = None; viol.add('stops ' + type(e).__name__)
                if k == 'checkpoint': viol |= {x[0] for x in ck.check(mm)}
        out[v['name']] = (bool(pv.diff(v, mm)), viol)
    print(name, '|', sec, out.get(sec), '| all vectors: differ', sum(d for d, _ in out.values()), 'violations', sorted(set().union(*(x for _, x in out.values()))), flush=True)
n = e = 0
for seed in range(150):
    d, recs = front_streams.make(seed)
    if d['R'] != 10: continue
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 2 and result(r) == 3:
            n += 1; e += u(r, 80, 4) == d['STANDIN_TIMER_MS'] > 0
print('refused decide legs in 150 of the author\'s streams', n, 'with an answer time equal to a timer above 0:', e)
