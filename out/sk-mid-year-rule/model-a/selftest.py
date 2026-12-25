"""Own cases for rules version 4. Expected values are worked by hand from the lines. Run: python3 selftest.py [SEEDS]"""
import random
import sys
from model import *

T0 = 21184 * DAY_NS
H = 3600 * SEC
CASES = []


def case(f):
    CASES.append(f)
    return f


def P(**k):
    d = dict(A=2, DAYS=60, N=40, I=4, R=4)
    d.update(k)
    return Params(**d)


def eq(got, want):
    assert got == want, "got %r want %r" % (got, want)


def au(m, a=0): return tuple(m.g(AUTH, 1 + a, f) for f in ("request_limit", "cycle_requests", "limit_next"))
def log(m, a=0): return m.g(AUTH, 1 + a, "decision_log")


def base(p, limit=None, credit=100000, day=5):
    s = Stream(p).open(T0 - H, 0, credit, day).tick(T0)
    if limit:
        s.limit(T0 + 1, 0, limit)
    return s


@case
def encoder_wire_158():
    p = P(N=4)
    r = raw(12, 1_833_526_800_000_000_000, DATA, 1, 6, 0xA0, 2)
    eq(ns("2028-02-07T09:00:00Z"), 1_833_526_800_000_000_000)
    eq(r.hex(), ("0c0000000000000000a02800e9fe7119" "01000000060001a00200000000000000"
                 "0000000000000000c9f7d75101000000") + "00" * 80)
    eq(crc(r), 0x51D7F7C9)


@case
def limit_is_reached():
    m = run(P(), base(P(), 2).decide(T0, 0, 0, 10).decide(T0, 0, 1, 10).decide(T0, 0, 2, 10).recs)
    eq((au(m), log(m), len(m.egress)), ((2, 2, 3), 0x511, 256))


@case
def declined_funds_counts():
    m = run(P(), base(P(), 1).decide(T0, 0, 0, 100001).decide(T0, 0, 1, 1).recs)
    eq((au(m), log(m)), ((1, 1, 2), 0x52))


@case
def no_route_counts_and_beats_limit():
    m = run(P(), base(P(), 1).decide(T0, 0, 0, 1, 3).decide(T0, 0, 1, 1, 3).decide(T0, 0, 2, 1).recs)
    eq((au(m), log(m)), ((1, 1, 3), 0x544))


@case
def not_open_counts_and_beats_limit():
    s = Stream(P()).limit(T0, 0, 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).open(T0, 0, 500, 5).decide(T0, 0, 2, 1)
    m = run(P(), s.recs)
    eq((au(m), log(m)), ((1, 1, 3), 0x533))


@case
def limit_beats_funds():
    m = run(P(), base(P(), 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 99999999).recs)
    eq(log(m), 0x51)


@case
def redelivery_not_counted():
    m = run(P(), base(P(), 2).decide(T0, 0, 0, 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).recs)
    eq((au(m), log(m), len(m.egress)), ((2, 2, 2), 0x11, 256))


@case
def late_lower_number_refused_below_the_limit():
    m = run(P(), base(P(), 5).decide(T0, 0, 3, 1).decide(T0, 0, 1, 1).recs)
    eq((au(m), log(m)), ((5, 1, 4), 0x1050))


@case
def pre_limit_request_redelivered_counts():
    s = base(P()).decide(T0, 0, 0, 1).limit(T0, 0, 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1)
    m = run(P(), s.recs)
    eq((au(m), log(m)), ((1, 1, 2), 0x51))


@case
def pre_limit_requests_not_counted():
    s = base(P()).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).limit(T0, 0, 1).decide(T0, 0, 2, 1).decide(T0, 0, 3, 1)
    m = run(P(), s.recs)
    eq((au(m), log(m)), ((1, 1, 4), 0x5111))


@case
def beyond_the_log_counts():
    m = run(P(), base(P(), 1).decide(T0, 0, 16, 1).decide(T0, 0, 17, 1).recs)
    eq((au(m), log(m), m.g(AUTH, 1, "window_next")), ((1, 1, 18), 0, 18))
    m.push(raw(0, T0 + H, TICK))
    eq([m.g(APPROVAL, m.p.approval(0, n), "response") for n in (0, 16, 17, 18)], [15, 15, 15, 0])


@case
def below_window_base_counts():
    s = base(P()).decide(T0, 0, 0, 1).tick(T0 + H).limit(T0, 0, 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1)
    m = run(P(), s.recs)
    eq((au(m), log(m), m.g(AUTH, 1, "window_next")), ((1, 1, 2), 5, 2))


@case
def second_limit_changes_nothing():
    m = run(P(), base(P(), 3).limit(T0, 0, 9).limit(T0, 0, 3).recs)
    eq((au(m), len(m.dlq)), ((3, 0, 0), 0))


@case
def limit_on_closed_account_then_open():
    m = run(P(), Stream(P()).limit(T0, 1, 7).open(T0, 1, 500, 9).recs)
    eq((au(m, 1), m.g(AUTH, 2, "open_to_buy"), m.g(AUTH, 2, "status")), ((7, 0, 0), 500, 1))


@case
def limit_bounds():
    s = Stream(P()).limit(T0, 0, 0).limit(T0, 0, -1).limit(T0, 0, 65536).limit(T0, 0, 65535).limit(T0, 1, 1)
    m = run(P(), s.recs)
    eq((au(m), au(m, 1), len(m.dlq)), ((65535, 0, 0), (1, 0, 0), 384))
    eq([m.dlq[128 * i + 45:128 * i + 48].hex() for i in range(3)], ["000b00"] * 3)


@case
def limit_wrong_slot():
    p = P()
    out = [Model(p).push(raw(1, T0, DATA, d, 6, 0xA0, 1)) for d in (0, 1, 2, 3, p.slots - 1, p.slots)]
    eq(out, [("dead", 11, 0), ("data", False), ("data", False), ("dead", 11, 0), ("dead", 11, 0), ("dead", 8, 255)])


@case
def limit_payload_not_zero():
    eq([Model(P()).push(raw(1, T0, DATA, 1, 6, 0xA0, 1, bytes(k) + b"\1"))[0] for k in (0, 63)], ["dead", "dead"])


@case
def limit_without_crc_and_with_secondary():
    r = raw(1, T0, DATA, 1, 6, 0xA0, 1)
    r[32] = 1
    eq([Model(P()).push(raw(1, T0, DATA, 1, 6, 0xA0, 1, with_crc=False)), Model(P()).push(seal(r))], [("dead", 11, 0)] * 2)


@case
def limit_time_range():
    p = P()
    eq([Model(p).push(raw(1, t, DATA, 1, 6, 0xA0, 1))[0] for t in (p.OPEN_NS - 1, p.OPEN_NS, p.END_NS - 1, p.END_NS)],
       ["dead", "data", "data", "dead"])


@case
def kind_6_at_older_versions():
    eq([Model(P(R=r)).push(raw(1, T0, DATA, 1, 6, 0xA0, 1)) for r in (1, 2, 3)], [("dead", 11, 0)] * 3)


@case
def kind_7_and_0():
    eq([Model(P()).push(raw(1, T0, DATA, 1, c, 0xA0, 1)) for c in (0, 7)], [("dead", 11, 0)] * 2)


@case
def version_range():
    for r, f, ok in ((0, 1, 0), (4, 65535, 1), (4, 65536, 0), (5, 1, 0), (3, 65536, 0), (2, 65536, 1)):
        try:
            P(R=r, LATE_FEE_FIRST=f)
            got = 1
        except Refused:
            got = 0
        eq((r, f, got), (r, f, ok))


@case
def settle_code_5():
    p = P()
    s = base(p, 1).both(T0, 0, 0, 10).both(T0, 0, 1, 20).decide(T0, 0, 2, 20).tick(T0 + H)
    m = run(p, s.recs)
    f = lambda n: tuple(m.g(APPROVAL, p.approval(0, n), k) for k in ("response", "state", "hold", "settled_s"))
    eq((f(0), f(1), f(2)), ((1, 1, 10, 90000), (5, 3, 0, 90000), (5, 0, 0, 0)))
    eq((m.g(LEDGER, p.ledger(0), "confirmed_holds"), m.g(AUTH, 1, "open_to_buy"), m.g(WORLD, 0, "recon_breaks")), (10, 99990, 0))


@case
def late_record_leg_of_a_refused_request():
    p = P()
    s = base(p, 1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).tick(T0 + H).record(T0, 0, 1, 1).tick(T0 + 2 * H)
    m = run(p, s.recs)
    eq((m.g(APPROVAL, p.approval(0, 1), "state"), m.g(APPROVAL, p.approval(0, 1), "settled_s")), (3, 93600))


@case
def refused_and_cleared_anyway():
    p = P()
    s = base(p, 1).decide(T0, 0, 0, 1).both(T0, 0, 1, 50).clear(T0, 0, 1, 50).tick(T0 + H)
    m = run(p, s.recs)
    eq([m.g(APPROVAL, p.approval(0, 1), k) for k in ("response", "state", "flags", "posted")], [5, 3, 1, 50])
    eq(m.g(AUTH, 1, "open_to_buy"), 99950)


@case
def tick_leaves_the_count():
    m = run(P(), base(P(), 2).decide(T0, 0, 0, 1).tick(T0 + H).tick(T0 + H).tick(1).recs)
    eq((au(m), m.g(WORLD, 0, "ticks_ignored")), ((2, 1, 1), 2))


@case
def cycle_close_resets_count_only():
    s = base(P(), 1, day=1).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).tick(T0 + DAY_NS)
    m = run(P(), s.recs)
    eq(au(m), (1, 0, 2))
    for r in Stream(P()).decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).decide(T0, 0, 2, 1).decide(T0, 0, 3, 1).recs:
        m.push(r)
    eq((au(m), log(m)), ((1, 1, 4), 0x51))


@case
def cycle_goes_by_position_not_timestamp():
    # stamped on 2 January, but before the TICK that closes 1 January: counted for the closed cycle
    s = base(P(), 1, day=1).decide(T0 + DAY_NS + 5, 0, 0, 1).tick(T0 + DAY_NS).decide(T0, 0, 1, 1)
    m = run(P(), s.recs)
    eq((au(m), log(m)), ((1, 1, 2), 1))


@case
def two_closes_in_one_step():
    s = base(P(), 1, day=1).decide(T0, 0, 0, 1).tick(T0 + 32 * DAY_NS)
    m = run(P(), s.recs)
    eq((au(m), m.g(LEDGER, 3, "cycles_closed")), ((1, 0, 1), 2))


@case
def never_opened_account_never_resets():
    s = Stream(P()).tick(T0).limit(T0, 0, 1).decide(T0, 0, 0, 1).tick(P().END_NS)
    eq(au(run(P(), s.recs)), (1, 1, 1))


@case
def largest_request_number():
    p = P(A=1, N=65535, DAYS=31)
    s = Stream(p).open(T0, 0, 10, 28).limit(T0, 0, 1).decide(T0, 0, 65534, 1).decide(T0, 0, 65534, 1)
    m = run(p, s.recs)
    eq((au(m), m.g(AUTH, 1, "window_next")), ((1, 1, 65535), 65535))


@case
def accounts_are_independent():
    s = base(P(), 1).limit(T0, 1, 2).decide(T0, 0, 0, 1).decide(T0, 1, 0, 1).decide(T0, 1, 1, 1)
    m = run(P(), s.recs)
    eq((au(m), au(m, 1)), ((1, 1, 1), (2, 2, 2)))


@case
def limit_not_taken_when_record_is_dead():
    p = P()
    s = base(p, 1).decide(T0, 0, 0, 0).decide(T0, 0, 0, 100000000)
    eq(au(run(p, s.recs)), (1, 0, 0))


@case
def refusals_of_a_change():
    p = P()
    s = base(p).cp().decide(T0, 0, 0, 1).cp()
    s.recs.append(raw(9, T0, DATA, 1, 6, 0xA0, 0))      # never accepted
    s.cp().eos().cp()
    out = []
    for e in (None, 0, 1, 2, 3, 4):
        try:
            changed_run(p, s.recs, e)
            out.append(1)
        except Refused as x:
            out.append(str(x)[-3:])
    eq(out, ["009", "010", 1, 1, "011", "010"])


@case
def change_at_an_unclean_barrier():
    p = P()
    s = base(p).both(T0, 0, 0, 100).cp().limit(T0, 0, 1).both(T0, 0, 1, 10).both(T0, 0, 2, 10).tick(T0 + H).cp()
    t, c = run(p, s.recs), changed_run(p, s.recs, 1)
    eq((c.barriers, c.egress, c.dlq), (t.barriers, t.egress, t.dlq))
    eq(m_resp(t, 3), [1, 1, 5])


def m_resp(m, k): return [m.g(APPROVAL, m.p.approval(0, n), "response") for n in range(k)]


@case
def change_after_the_limit_differs():
    p = P()
    s = base(p, 1).cp().decide(T0, 0, 0, 1).decide(T0, 0, 1, 1).cp()
    c = switched(p, s.recs, [(4, 3), (len(s.recs), 4)])
    eq((au(c), log(c), len(c.dlq)), ((0, 0, 0), 0x11, 128))


# --- random streams ----------------------------------------------------------
def stream(rng, p, limits=True):
    s = Stream(p)
    t, nx = p.START_NS, [0] * p.A
    for a in range(p.A):
        if rng.random() < .8:
            s.open(p.OPEN_NS, a, rng.choice((300, 5000, 900000)), rng.randint(1, 28))
    s.tick(t)
    late = rng.randint(0, 120) if limits else 10 ** 9
    for k in range(rng.randint(60, 260)):
        a, q = rng.randrange(p.A), rng.random()
        if q < .06 and k >= late:
            s.limit(t, a, rng.choice((1, 2, 3, 5, 65535)))
        elif q < .08 and k >= late:
            s.limit(t, a, rng.choice((0, 65536)))
        elif q < .55:
            j = rng.random()
            n = nx[a] if j < .75 else max(0, nx[a] - rng.randint(1, 4)) if j < .92 else nx[a] + rng.randint(1, 18)
            if n < p.N:
                nx[a] = max(nx[a], n + 1)
                x = rng.randint(1, 400)
                s.decide(t, a, n, x, None if rng.random() < .9 else 9)
                if rng.random() < .8:
                    s.record(t, a, n, x if rng.random() < .95 else x + 1)
        elif q < .65 and nx[a]:
            s.clear(t, a, rng.randrange(nx[a]), rng.randint(1, 450))
        elif q < .7:
            s.pay(t, a, rng.randint(0, 40), rng.randint(1, 900))
        elif q < .72:
            s.open(t, a, 1000, rng.randint(1, 28))
        elif q < .9:
            t = min(p.END_NS - 1, t + rng.choice((1, H, DAY_NS, 6 * DAY_NS, 40 * DAY_NS if rng.random() < .2 else H)))
            s.tick(t)
        else:
            s.cp()
    return s.cp().tick(p.END_NS).cp()


def randoms(seeds):
    five = early = noted = 0
    for seed in range(seeds):
        rng = random.Random(seed)
        p = Params(A=3, DAYS=rng.choice((60, 120)), N=60, I=2, R=4, RUN_TAG=seed + 1)
        s = stream(rng, p)
        m = run(p, s.recs)
        for k in range(len(m.barriers)):
            bad = check(m, k, s.recs)
            assert not bad, (seed, k, bad)
        no5 = not any(m.g(APPROVAL, h, "response") == 5 for h in range(p.ap0, p.slots))
        five += not no5
        # WIRE-150: the same stream without its accepted LIMIT_SETs, when nothing was refused
        if no5:
            kept = [r for r in s.recs if not (u(r, 20, 2) == 6 and probe_kind(p, r) == "data")]
            o = run(p, kept)
            blank = lambda t: b"".join(t[i:i + 40] + bytes(6) + t[i + 46:i + 64] if 64 <= i < 64 * (1 + p.A) else t[i:i + 64]
                                       for i in range(0, len(t), 64))
            eq((o.egress, o.dlq, [blank(b[1]) for b in o.barriers]), (m.egress, m.dlq, [blank(b[1]) for b in m.barriers]))
            noted += 1
        # WIRE-149
        q = stream(random.Random(seed), p, limits=False)
        x, y = run(p, q.recs), run(p.with_r(3), q.recs)
        eq((x.egress, x.dlq, x.barriers), (y.egress, y.dlq, y.barriers))
        # SWITCH-001 to -007 at every barrier that the program allows, and a kill in the second part
        r3 = run(p.with_r(3), s.recs)
        for k, (ep, table, ne, nd, cnt) in enumerate(m.barriers):
            try:
                c = changed_run(p, s.recs, ep)
            except Refused:
                break
            early += 1
            eq(r3.barriers[k], m.barriers[k])
            eq(any(any(table[64 * z + 40:64 * z + 48]) for z in range(1, 1 + p.A)), False)
            eq((c.barriers, c.egress, c.dlq, c.t), (m.barriers, m.egress, m.dlq, m.t))
            j = rng.randrange(k, len(m.barriers))
            z = resume(p, c, j)
            for r in s.recs[c.barriers[j][4]:]:
                z.push(r)
            eq((z.barriers, z.egress, z.dlq, z.t), (m.barriers, m.egress, m.dlq, m.t))
            if k >= 2:          # SWITCH-006: 3, 4, 3, 4
                at = [m.barriers[i][4] for i in (k - 2, k - 1, k)]
                c = switched(p, s.recs, [(at[0], 3), (at[1], 4), (at[2], 3), (len(s.recs), 4)])
                eq((c.barriers, c.egress, c.dlq), (m.barriers, m.egress, m.dlq))
    print("random streams", seeds, "with code 5:", five, "without (WIRE-150 applied):", noted, "changed runs equal:", early)


if __name__ == "__main__":
    fail = 0
    for f in CASES:
        try:
            f()
        except Exception as x:
            fail += 1
            print("FAIL", f.__name__, type(x).__name__, x)
    print("cases", len(CASES), "failed", fail)
    randoms(int(sys.argv[1]) if len(sys.argv) > 1 else 40)
    sys.exit(bool(fail))
