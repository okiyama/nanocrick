import random, collections, sys
from model import *
from inv import check

def gen(seed, mode):
    r = random.Random(seed); A = 4; events = []
    start = ns(2028,1,1); end = start + 240*DAY_NS
    for a in range(A):
        events.append(OPEN(start - 3600*10**9, a, 10**7, r.choice([1,3,5,6,15,28]), r.choice([0,1,2499,10000])))
        n = 0; pn = 0
        for d in range(235):
            t = start + d*DAY_NS
            if n < 30 and r.random() < .08:
                x = r.choice([1,100,5000,100000,r.randrange(1,10**6)]); s = t + r.randrange(1, 86000)*10**9
                events += [DECIDE(s,a,n,x), RECORD(s,a,n,x), CLEAR(s + 10**9,a,n,x)]; n += 1
            if r.random() < .06:
                events.append(PAY(t + r.randrange(1,86000)*10**9, a, pn, r.choice([1,2500,100000,10**6,r.randrange(1,10**6)]))); pn += 1
    if mode == "daily": ts = [start + i*DAY_NS for i in range(236)]
    elif mode == "6h": ts = [start + i*DAY_NS//4 for i in range(4*235+1)]
    elif mode == "gaps": ts = sorted({start + i*DAY_NS for i in range(236) if r.random() < .7})
    elif mode == "offmid": ts = [start] + [start + i*DAY_NS + 3600*10**9 for i in range(1,235)]
    items = [(t,0,j,TICK(t)) for j,t in enumerate(ts)] + [(e["ts"],1,j,e) for j,e in enumerate(events) if e["ts"] <= ts[-1]]
    return [x[3] for x in sorted(items, key=lambda x: x[:3])]

for mode in ("daily","6h","gaps","offmid"):
    cnt = collections.Counter(); ex = {}; checks = 0
    for seed in range(int(sys.argv[1])):
        m = Card(A=4, N=32, DAYS=300)
        for i, rec in enumerate(gen(seed, mode)):
            m.push(rec)
            if rec["k"] == "tick" and rec["ts"] % DAY_NS == 0 or (rec["k"] == "tick" and mode == "offmid"):
                checks += 1
                for b in check(m):
                    cnt[b[0]] += 1; ex.setdefault(b[0], (seed, rec["ts"]//DAY_NS - 21184, b))
    print(mode, checks, dict(cnt), ex)
