"""Prints and checks the examples L26 to L30, W14 and W16 on both models; score_a.py and score_b.py cover L1 to L25 and W1 to W15.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import hashlib, sys
import model_a as A, model_b as B
from compare import run_a, run_b, state_a, state_b
from stream_z import S, Z_KW, z_records

KW = dict(A=2, START_DAY=21_184, DAYS=60, N=32, I=4, R=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100)
T = lambda d, t: A.ns("2028-%s-%sT%s" % (d[:2], d[3:], t))
P = A.Params(**KW)
WRONG = 0


def stream(events, extra=()):
    """events: (day, time, method, args...), in stream order; "early" stamps a request later than its place in the stream."""
    s = S(P); s.open(P.START_NS - 3600 * A.SEC, 0, 1_000_000, 10)
    ev = [(P.START_NS + k * 3600 * A.SEC, 0, "tick", ()) for k in range(24 * P.DAYS + 1)] + [(P.START_NS + k * A.DAY_NS, 1, "cp", ()) for k in range(P.DAYS + 1)]
    ev += [(T(*e[:2]), 2, e[2], e[3:]) for e in events]
    for t, _, f, a in sorted(ev, key=lambda e: e[:2]):
        if f == "early": s.both(t + a[0] * A.SEC, *a[1:])          # stamped a[0] seconds after its place
        else: getattr(s, f)(t, *a)
    return [bytes(r) for r in s.eos().recs]


def show(name, events, day, time, count, want):
    global WRONG
    recs = stream(events); a, oa = run_a(KW, recs); b, ob = run_b(KW, recs)
    assert oa == ob and state_a(a) == state_b(b), name
    cut = next(i for i, r in enumerate(recs) if r[22] == A.TICK and A.u(r, 8, 8) == T(day, time))
    x, _ = run_a(KW, recs[:cut]); y, _ = run_a(KW, recs[:cut + 1])
    cl = tuple(y.g(A.AUTH, 1, f) for f in ("request_limit", "cycle_requests", "limit_next"))
    got = (hex(x.g(A.AUTH, 1, "decision_log")), cl, [y.g(A.APPROVAL, P.approval(0, n), "response") for n in range(count)], y.g(A.AUTH, 1, "open_to_buy"), len(a.egress) // 128)
    print(name, got, "" if got == want else "NOT AS IN THE EXAMPLES: %s" % (want,)); WRONG += got != want


J = "01-12"
show("L26", [(J, "09:05", "both", 0, 0, 1000), (J, "10:10", "limit", 0, 1), (J, "10:20", "decide", 0, 0, 1000), (J, "10:30", "both", 0, 1, 1000)],
     J, "11:00", 2, ("0x5", (1, 1, 2), [1, 5], 999000, 1))
show("L27", [(J, "08:0%d" % (5 + n), "both", 0, n, 1000) for n in range(4)] + [(J, "09:00", "limit", 0, 3)]
     + [(J, "10:0%d" % (4 + n), "decide", 0, n, 1000) for n in (1, 2, 3)] + [(J, "10:08", "both", 0, 4, 1000)],
     J, "11:00", 5, ("0x5", (3, 3, 5), [1, 1, 1, 1, 5], 996000, 4))
show("L28", [("01-05", "09:00", "limit", 0, 1), ("01-10", "23:59", "early", 65, 0, 0, 1000), ("01-11", "00:10", "both", 0, 1, 1000)],
     "01-11", "01:00", 2, ("0x1", (1, 1, 2), [1, 1], 998000, 2))
show("L29", [(J, "09:00", "limit", 0, 5), (J, "10:05", "both", 0, 1, 1000), (J, "11:05", "both", 0, 0, 1000)],
     J, "12:00", 2, ("0x0", (5, 1, 2), [15, 1], 999000, 1))
show("L30", [(J, "09:00", "limit", 0, 1), (J, "10:05", "decide", 0, 16, 1000), (J, "10:06", "both", 0, 17, 1000), (J, "11:05", "both", 0, 18, 1000)],
     J, "12:00", 19, ("0x5", (1, 1, 19), [15] * 18 + [5], 1000000, 0))

recs = z_records(); a, oa = run_a(Z_KW, recs); b, ob = run_b(Z_KW, recs)
assert oa == ob and state_a(a) == state_b(b)
p = a.p; print("Z: records", len(recs), "epochs", len(a.barriers), "slots", p.slots, "egress", len(a.egress) // 128)
for e, t, *_ in a.barriers:
    if e in (31, 38, 43, 53, 54, 55, 72, 73, 74, 93):
        m = A.Model(p); m.t = bytearray(t); g = m.g
        print(e, "claimed", [g(A.AUTH, 1, f) for f in ("request_limit", "cycle_requests", "limit_next")], "otb", g(A.AUTH, 1, "open_to_buy"), "holds_window", g(A.AUTH, 1, "holds_window"),
              "ledger", [g(A.LEDGER, 3, f) for f in ("posted_balance", "confirmed_holds", "past_due", "cycle_late_fee", "cycles_closed")], "stmts late_fee", [g(A.STATEMENT, 5 + c, "late_fee") for c in range(3)], "a1 otb", g(A.AUTH, 2, "open_to_buy"), hashlib.sha256(t).hexdigest())
print("responses", [[a.g(A.APPROVAL, p.approval(x, n), "response") for n in range(8)] for x in (0, 1)])

def claimed(m): return tuple(m.g(A.AUTH, 1, f) for f in ("request_limit", "cycle_requests", "limit_next"))
def after(events, day, time):
    m = A.Model(P)
    for r in stream(events):
        if r[22] == A.TICK and A.u(r, 8, 8) == T(day, time): return m
        m.push(r)
notes = [("L26 after the leg", claimed(after([(J, "09:05", "both", 0, 0, 1000), (J, "10:10", "limit", 0, 1), (J, "10:20", "decide", 0, 0, 1000)], J, "11:00")), (1, 1, 1))]
m = after([(J, "08:0%d" % (5 + n), "both", 0, n, 1000) for n in range(4)] + [(J, "09:00", "limit", 0, 3)]
          + [(J, "10:0%d" % (8 - n), "decide", 0, n, 1000) for n in (3, 2, 1)], J, "11:00")
notes += [("L27 in descending order", claimed(m), (3, 1, 4))]
m.push(bytes(S(P).decide(T(J, "10:08"), 0, 4, 1000).recs[0])); notes += [("L27, request 4 then", m.g(A.AUTH, 1, "decision_log"), 1)]
for name, got, want in notes:
    WRONG += got != want; print(name, got, "" if got == want else "NOT %s" % (want,))

y = stream([("01-05", "09:30", "both", 0, 0, 600_000), ("01-05", "15:15", "clear", 0, 0, 600_000), ("01-30", "10:05", "both", 0, 1, 50_000),
            ("02-07", "09:00", "limit", 0, 2), ("02-08", "10:05", "both", 0, 2, 1000), ("02-08", "10:06", "both", 0, 3, 1000),
            ("02-09", "10:05", "both", 0, 4, 1000), ("02-10", "12:00", "clear", 0, 1, 50_000), ("02-12", "10:05", "both", 0, 5, 1000)])
bad = A.raw(1, T("01-20", "09:00"), A.DATA, 1, 6, 0xA0, 2); bad[41] ^= 1
WRONG += hashlib.sha256(state_a(run_a(KW, y)[0])[1]).hexdigest() != "969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9"
at = next(i for i, r in enumerate(y) if A.u(r, 8, 8) == T("01-20", "10:00"))
damaged = y[:at] + [bytes(bad)] + y[at:]; ended = y + [bytes(A.raw(62, 0, A.CHECKPOINT))]
for name, r, ver, stop, done, line in (("a kind 6 record that fails its CRC", damaged, 3, 38, 0, "SWITCH-011"), ("the CHECKPOINT before it", damaged, 3, 20, 0, None),
        ("a CHECKPOINT after END_OF_STREAM", ended, 3, 62, 0, "SWITCH-010"), ("no barrier", y, 3, None, 0, "SWITCH-009"),
        ("up to 39", y, 3, 39, 0, "SWITCH-011"), ("up to 62", y, 3, 62, 0, "SWITCH-010"), ("a run committed beyond it", y, 3, 37, 38, "SWITCH-038"), ("a run committed at it", y, 3, 38, 38, None), ("version 2", y, 2, 38, 0, "SWITCH-037")):
    got = A.offer(P, r, ver, stop, done); ok = got == line and B.may_apply(KW, r, ver, stop, done) == (line is None)
    WRONG += not ok; print("refusal:", name, got, "" if ok else "NOT AS EXPECTED")
print("not equal", WRONG); sys.exit(bool(WRONG))
