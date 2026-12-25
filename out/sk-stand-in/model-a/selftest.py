"""Own cases, written before the examples file was opened. Expected values worked out by hand from the lines."""
import random, sys
from model import *
from invariants import check

H = 3_600_000_000_000
MIN = 60_000_000_000
SD = 21184
res = []


def ok(name, got, want):
    res.append(got == want)
    print("ok  " if got == want else "FAIL", name, "" if got == want else f"got {got} want {want}")


class Run:
    def __init__(s, alt=(), opened=1, limit=1_000_000, **k):
        d = dict(A=2, START_DAY=SD, DAYS=60, N=40, I=4, R=4, STANDIN_TIMER_MS=2000)
        d.update(k)
        s.p = Params(**d)
        s.m = Model(s.p, alt)
        s.bad = []
        s.m.at_barrier = lambda m: s.bad.extend(check(m))
        s.seq = 0
        if opened:
            s(1, x=limit, ts=s.p.START_NS - H)
        s.tick(0)

    def __call__(s, cat, **k):
        k.setdefault("ts", s.p.START_NS + H)
        return s.m.push(record(s.p, cat, **k))

    def tick(s, hours):
        out = s.m.push(control(0xFC, s.p.START_NS + hours * H))
        s.seq += 1
        s.m.push(control(0xFF, seq=s.seq))
        return out

    def req(s, n, x, ms=2001, a=0, rec=True, adv=False, clr=None, **k):
        s(2, n=n, x=x, a=a, answer_ms=ms, **k)
        if rec: s(3, n=n, x=x, a=a, answer_ms=ms)
        if adv: s(6, n=n, x=x, a=a)
        if clr: s(4, n=n, x=clr, a=a)

    def A(s, *f, a=0): return tuple(getattr(s.m.auths[a], k) for k in f)
    def L(s, *f, a=0): return tuple(getattr(s.m.ledgers[a], k) for k in f)
    def P(s, n, *f, a=0): return tuple(getattr(s.m.apprs[a][n], k) for k in f)
    def log(s, a=0): return s.m.auths[a].decision_log
    def ds(s, a=0): return s.A("standin_sum", "standin_count", "network_next", a=a)


def refused(**k):
    try:
        Model(Params(A=1, N=4, **k)); return False
    except Refused:
        return True


# --- versions 1 to 3 (worked examples of rules-specs.md), at R = 3 and again at R = 4
for R in (3, 4):
    r = Run(R=R, N=4, DAYS=91)
    r.req(0, 600000, ms=0, clr=600000)
    for h in range(1, 91 * 24 + 1): r.tick(h)
    st = [(z.new_balance, z.late_fee, z.minimum_due, z.due_day, z.flags) for z in r.m.stmts[0]]
    ok(f"STMT-078 R={R}", (st, r.L("posted_balance", "cycle_late_fee"), r.A("open_to_buy")),
       ([(600000, 0, 6000, 21207, 0), (603000, 3000, 9030, 21238, 1), (607100, 4100, 10171, 21267, 1)], (611200, 4100), (388800,)))
    r = Run(R=R, N=4, DAYS=274, LATE_FEE_REPEAT=0)
    r.req(0, 600000, ms=0, clr=600000)
    for h in range(1, 274 * 24 + 1): r.tick(h)
    ok(f"STMT-100 R={R}", [(z.late_fee, z.new_balance, z.minimum_due) for z in r.m.stmts[0][7:]] + [r.L("posted_balance", "past_due")],
       [(0, 603000, 6030), (3000, 606000, 9060), (606000, 1)])
r = Run(R=2, N=4, limit=50000)
r.req(0, 30000, ms=0); r.req(1, 25000, ms=0)
ok("SETTLE-052", r.A("decision_log", "window_next", "holds_window", "open_to_buy"), (0x21, 2, 30000, 50000))
r.tick(10); r(4, n=0, x=30000); r.tick(16)
ok("SETTLE-055", r.P(0, "state", "response", "flags", "posted", "settled_s") + r.A("open_to_buy"), (2, 1, 0, 30000, 144000, 20000))

# --- parameters
ok("refuse R 0 and 5", (refused(R=0), refused(R=5), refused(R=4)), (True, True, False))
ok("timer bounds", (refused(R=4, STANDIN_TIMER_MS=2**32 - 1), refused(R=4, STANDIN_TIMER_MS=2**32 - 2)), (True, False))
ok("limit bounds", tuple(refused(R=4, **{k: x}) for k, x in (("STANDIN_MAX_AMOUNT", 10**8), ("STANDIN_DAY_SUM", 10**8), ("STANDIN_DAY_COUNT", 256))), (True,) * 3)
ok("limits ignored below 4", refused(R=3, STANDIN_TIMER_MS=2**32 - 1, STANDIN_MAX_AMOUNT=10**9, STANDIN_DAY_COUNT=999), False)
ok("late fee range still checked at 4", refused(R=4, LATE_FEE_FIRST=65536), True)

# --- record checks
r = Run()
g = record(r.p, 2, n=0, ts=r.p.START_NS, answer_ms=2**32 - 1)
ok("bytes 84.. must be zero (R 4)", r.m.push(patch(g, 84, b"\1")), ("dlq", 11, 0))
ok("never-answers accepted", r.m.push(g), "data")
ok("clearing byte 80 must be zero", r.m.push(patch(record(r.p, 4, ts=r.p.START_NS), 80, b"\1")), ("dlq", 11, 0))
q = record(r.p, 6, ts=r.p.START_NS)
ok("advice byte 80 must be zero", r.m.push(patch(q, 80, b"\1")), ("dlq", 11, 0))
ok("advice domain != approval_slot", r.m.push(patch(q, 16, struct.pack("<I", r.p.approval(0, 1)))), ("dlq", 11, 0))
ok("advice of other account", r.m.push(patch(q, 64, struct.pack("<I", 2))), ("dlq", 11, 0))
ok("advice wrong issuer, unknown request accepted", r(6, n=39, issuer=9), "data")
ok("category 7", r.m.push(patch(q, 20, b"\7")), ("dlq", 11, 0))
ok("advice amount 0", r(6, x=0), ("dlq", 11, 0))
r = Run(R=3)
ok("R 3: answer_ms and advice dead-lettered", (r(2, answer_ms=1), r(3, answer_ms=1), r(6)), (("dlq", 11, 0),) * 3)

# --- who answers
r = Run()
r.req(0, 100, ms=2000); r.req(1, 100, ms=2001); r.req(2, 20000); r.req(3, 20001); r.req(4, 100, issuer=3)
ok("in time / late / limit / no route", (r.log(), r.ds(), len(r.m.egress), r.A("holds_window")), (0x46551, (20100, 2, 5), 3, (100,)))
ok("egress keeps answer_ms, new crc", (u(r.m.egress[1], 80, 4), r.m.egress[1][22], u(r.m.egress[1], 40, 4) == crc(r.m.egress[1])), (2001, 2, True))
r = Run(STANDIN_DAY_SUM=300)
r.req(0, 200); r.req(1, 101); r.req(2, 100); r.req(3, 1)
ok("day sum equality approves", (r.log(), r.ds()), (0x6565, (300, 2, 4)))
r = Run(STANDIN_DAY_COUNT=2)
for n in range(3): r.req(n, 1)
ok("day count", (r.log(), r.ds()), (0x655, (2, 2, 3)))
r = Run(STANDIN_MAX_AMOUNT=0); r.req(0, 1)
ok("zero limit", r.log(), 6)
r = Run(opened=0); r.req(0, 500, adv=True); r.tick(2)
ok("account not open: stand-in approves, hold", r.P(0, "state", "hold") + r.A("open_to_buy"), (1, 500, -500))
r(1, x=2000)
ok("opened after stand-in", r.A("open_to_buy"), (1500,))
r = Run(limit=100); r.req(0, 9000)
ok("no credit test", r.log(), 5)
r = Run(); r.req(3, 10, ms=0); r.req(2, 10); r.req(1, 10, ms=0)
ok("lower number: late 6, in time 1", (r.log(), r.ds()), (0x1610, (0, 0, 4)))
r = Run(); r.req(3, 10, issuer=9); r.req(2, 10)
ok("unrouted moves network_next", r.log(), 0x4600)
r = Run(); r.req(0, 10); b = r.m.slots(); r(2, n=0, x=99, answer_ms=0); r(2, n=0, x=99, answer_ms=9999)
ok("repeat changes nothing", (r.m.slots() == b, len(r.m.egress)), (True, 1))
r = Run(); r.req(16, 70); 
ok("beyond the log: counted, no egress, no log", (r.log(), r.ds(), r.A("window_next"), len(r.m.egress)), (0, (70, 1, 17), (17,), 0))
r(2, n=16, x=70, answer_ms=5000); ok("beyond the log, repeated", r.ds(), (70, 1, 17))
r.tick(2); ok("beyond the log: 15, declined", r.P(16, "response", "state"), (15, 3))

# --- settlement
r = Run(); r.req(0, 700, clr=700); r.tick(2)
ok("not advised + clearing", r.P(0, "state", "flags", "posted", "hold") + r.L("confirmed_holds"), (2, 1, 700, 0, 0))
b = r.P(0, "state", "flags", "settled_s"); r(6, n=0, x=700); r.tick(3)
ok("late advice repairs nothing", (r.P(0, "state", "flags", "settled_s") == b, r.P(0, "legs")), (True, (7,)))
r = Run(); r.req(0, 700, adv=True, clr=701); r.tick(2)
ok("advised + over-clearing", r.P(0, "state", "flags", "posted"), (2, 2, 701))
r = Run(); r.req(0, 700); r.tick(2)
ok("not advised: pending", r.P(0, "state", "hold", "settled_s", "response"), (0, 0, 0, 5))
r(6, n=0, x=5); r.tick(3)
ok("advised later: whole request held", r.P(0, "state", "hold", "settled_s") + r.L("confirmed_holds") + r.A("open_to_buy"), (1, 700, 97200, 700, 999300))
r = Run(); r.req(0, 700, rec=False, adv=True, clr=700); r.tick(2)
ok("advised without record leg + clearing", r.P(0, "state", "flags"), (2, 1))
r = Run(); r.req(0, 30000, adv=True, clr=5); r.tick(2)
ok("stand-in decline, advised, cleared", r.P(0, "state", "response", "flags", "posted"), (3, 6, 1, 5))
r = Run(); r.req(0, 50, ms=0, adv=True); r.tick(2)
ok("advice on an issuer approval", r.P(0, "state", "response", "legs", "hold"), (1, 1, 5, 50))
r = Run(); r.req(0, 100); r(2, n=1, x=100); r(3, n=1, x=90); r.tick(2)
ok("recon counts entries of 1 only", r.m.world.recon_breaks, 1)

# --- reset
r = Run(); r.req(0, 100); r.tick(23)
ok("no reset within the day", r.ds(), (100, 1, 1))
r.tick(24); ok("reset at midnight", r.ds(), (0, 0, 1))
r.req(1, 40); r.tick(24); ok("ignored tick does not reset", r.ds(), (40, 1, 2))
r.tick(100); ok("several days", (r.ds(), r.m.world.days_closed), ((0, 0, 2), 4))
r = Run(opened=0, START_DAY=SD); r2 = Model(Params(A=1, N=4, R=4, START_DAY=SD, DAYS=31))
r2.push(record(r2.p, 2, x=50, answer_ms=9999, ts=r2.p.OPEN_NS)); r2.push(control(0xFC, r2.p.START_NS))
ok("TICK at START_NS keeps the counts", (r2.auths[0].standin_sum, r2.auths[0].standin_count), (50, 1))

# --- forks: the chosen reading and the rejected one give different tables on the input of FORKS.md
def fork(alt, f):
    a, b = Run(), Run(alt=(alt,))
    f(a); f(b)
    ok("fork input separates " + alt, a.m.slots() != b.m.slots(), True)
fork("BEYOND_FREE", lambda r: r.req(16, 70))
fork("NEXT_ONLY_LATE", lambda r: (r.req(1, 10, ms=0), r.req(0, 10)))
fork("NEXT_ROUTED", lambda r: (r.req(1, 10, issuer=9), r.req(0, 10)))
fork("GAP_OK", lambda r: (r.req(1, 10), r.req(0, 10)))
fork("HOLD_ADVICE", lambda r: (r.req(0, 10), r(6, n=0, x=5), r.tick(2)))
fork("ADVICE_REPAIRS", lambda r: (r.req(0, 10, clr=10), r.tick(2), r(6, n=0, x=10), r.tick(3)))
fork("ADVICE_IS_RECORD", lambda r: (r.req(0, 10, rec=False, adv=True, clr=10), r.tick(2)))
fork("RESET_BY_STAMP", lambda r: (r.req(0, 10), r(2, n=1, x=10, answer_ms=9999, ts=r.p.START_NS + 25 * H)))
fork("LATE_BEFORE_ROUTE", lambda r: r.req(0, 10, issuer=9))
x = Model(r2.p, ("RESET_AT_START",)); x.push(record(x.p, 2, x=50, answer_ms=9999, ts=x.p.OPEN_NS)); x.push(control(0xFC, x.p.START_NS))
ok("fork input separates RESET_AT_START", x.slots() != r2.slots(), True)

# --- random streams: invariants at every barrier; R 3 equals R 4 where STANDIN-011 says so
viol, diff, codes = [], 0, {}
for seed in range(int(sys.argv[1]) if len(sys.argv) > 1 else 300):
    g = random.Random(seed)
    pr = dict(A=2, START_DAY=SD, DAYS=40, N=60, I=3, RUN_TAG=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=g.choice((0, 300, 20000)),
              STANDIN_DAY_SUM=g.choice((0, 500, 50000)), STANDIN_DAY_COUNT=g.choice((0, 2, 5)))
    plain = seed % 3 == 0
    ms = [Model(Params(R=v, **pr)) for v in ((4, 3) if plain else (4,))]
    for m in ms: m.at_barrier = lambda m: viol.extend((seed, b) for b in check(m))
    t, nx, seq = 0, [0, 0], 0
    P0 = ms[0].p
    for _ in range(250):
        k, a = g.random(), g.randrange(2)
        if k < .2:
            t += g.choice((1, 1, 5, 24, 60, 0))
            seq += 1
            rs = [control(0xFC, P0.START_NS + t * H), control(0xFF, seq=seq)]
        else:
            n = min(59, max(0, nx[a] + g.choice((0, 0, 0, 0, -1, -2, 1, -9, 17 if g.random() < .1 else 0))))
            cat = g.choice((1, 2, 2, 2, 2, 3, 3, 3, 4, 5) + (() if plain else (6, 6)))
            if cat == 2: nx[a] = min(59, max(nx[a], n + 1))
            if cat in (4, 6): n = max(0, n - 1)
            rs = [record(P0, cat, a=a, n=n, x=g.choice((1, 50, 299, 300, 301, 5000)) * (99 if cat == 1 else 1), ts=P0.START_NS + min(t, 900) * H,
                         answer_ms=0 if plain or cat not in (2, 3) else g.choice((0, 2000, 2001, 2**32 - 1)), issuer=1 + a % 3 if g.random() < .93 else 9)]
        for m in ms:
            for q in rs: m.push(q)
    for A in ms[0].apprs:
        for q in A: codes[q.response] = codes.get(q.response, 0) + 1
    if plain:
        for A in ms[0].auths: A.network_next = 0
        diff += ms[0].slots() != ms[1].slots() or ms[0].egress != ms[1].egress or ms[0].dlq != ms[1].dlq
ok("random streams: invariants", viol[:5], [])
ok("random streams: R 3 = R 4 (STANDIN-011)", diff, 0)
print("responses reached", dict(sorted(codes.items())))
print(sum(res), "of", len(res), "passed")
sys.exit(sum(res) != len(res))
