"""The late fees against the law's own question: python3 world_without.py FIRST_SEED COUNT.
Provisional: built on the draft's recommended option. Julian has not ruled.

Every stream is run a second time in a world in which the credited amounts were never charged and nothing was disputed.
A kept fee may not exceed the fee of that world (12 CFR 1026.13(e)(1)): not asked where LATE_FEE_FIRST > LATE_FEE_REPEAT,
where fewer earlier fees can make a fee larger. Where no dispute counts for a statement and nothing is paid between a
due day and the next cut, the two are equal. An account whose posted items were all credited in full keeps no fee."""
import collections, sys
import model_a, streams
from compare import encode

def world(st, cut):
    p = model_a.Params(**st["params"]); m = model_a.Model(p); out = []
    for r in st["records"]:
        if r[0] in ("claim", "verdict") and cut is not None: continue
        if r[0] == "clear" and cut and (r[2], r[3]) in cut:
            x = r[4] - cut[r[2], r[3]]
            if x == 0: continue
            r = r[:4] + [x]
        out.append(r)
    for raw in encode(p, out): m.push(raw)
    return m

def judge(st, c):
    q = st["params"]; a = world(st, None); p = a.p
    cut = {(x, (d.approval_slot - p.P0) % p.N): d.credited for x in range(p.A) for d in a.disputes(x) if d.credited}
    if not cut: return
    b = world(st, cut); bad = []
    for x in range(p.A):
        m = a.led(x).cycles_closed; memo = {}; D = a.opened(x)
        kept = [a.K(x, i, m, memo) for i in range(m)]; there = [b.FP(x, i)[0] for i in range(m)]
        if q["LATE_FEE_FIRST"] <= q["LATE_FEE_REPEAT"]:
            c["accounts"] += 1; c["fees there"] += sum(f > 0 for f in there)
            if any(k > f for k, f in zip(kept, there)): bad.append(("kept above", x, kept, there))
            late = any(r[0] == "pay" and r[2] == x and any(a.st(x, i).due_day < (r[1] - 1) // model_a.DAY + 1 and (i + 1 == m or r[1] // model_a.DAY <= a.st(x, i + 1).cut_day) for i in range(m)) for r in st["records"])
            if not late and not any(a.counts(x, d, i) for d in D for i in range(m)):
                c["accounts where they must be equal"] += 1; c["fees there that must be equal"] += sum(f > 0 for f in there)
                if kept != there: bad.append(("not equal", x, kept, there))
        posted = [v for v in (a.ap(x, n) for n in range(p.N)) if v.posted]
        if posted and sum(d.credited for d in D) == sum(v.posted for v in posted):
            c["accounts credited in full"] += 1; c["of them with a fee"] += any(a.FP(x, i)[0] for i in range(m))
            if any(kept): bad.append(("kept after full credit", x, kept))
    return bad

if __name__ == "__main__":
    c, n = collections.Counter(), 0
    for seed in range(int(sys.argv[1]), int(sys.argv[1]) + int(sys.argv[2])):
        bad = judge(streams.make(seed), c)
        if bad: n += 1; print("seed", seed, bad)
    print(dict(c)); print("streams against the law:", n); sys.exit(bool(n))
