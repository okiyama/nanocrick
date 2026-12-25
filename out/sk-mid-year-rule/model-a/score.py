"""Scores model.py against every example of mid-year-rule-examples.md. Expected values are typed from that file."""
import hashlib
from model import *

H = 3600 * SEC


def P(**k):
    d = dict(A=2, DAYS=60, N=32, I=4, R=4, RUN_TAG=77)
    d.update(k)
    return Params(**d)


def T(day, hm):
    """T('12 Jan', '09:00[:SS]')"""
    d, m = day.split()
    return ns("2028-%02d-%02dT%s" % ({"Jan": 1, "Feb": 2, "Mar": 3}[m], int(d), hm))


class S(Stream):
    def _req(self, *a):                             # merchant 7 (section 1)
        Stream._req(self, *a)
        self.recs[-1][72:76] = (7).to_bytes(4, "little")
        seal(self.recs[-1])
        return self


def stream(p, events, extra_cp=(), quiet=None, opened=True):
    """events: (kind, time, ...); returns the records, ordered as section 1 says."""
    ev = [(p.START_NS + k * H, 0, None) for k in range(24 * p.DAYS + 1)]
    ev = [e for e in ev if not (quiet and quiet[0] < e[0] < quiet[1])]
    ev += [(e[1], 1, e) for e in events] + [(t, 2, "cp") for t in extra_cp]
    ev.sort(key=lambda e: e[:2])
    s = S(p)
    if opened:
        s.open(p.START_NS - H, 0, 1_000_000, 10)
    for t, _, e in ev:
        if e is None:
            s.tick(t)
            if t % DAY_NS == 0:
                s.cp(t)
        elif e == "cp":
            s.cp(t)
        else:
            k, r = e[0], e[2:]
            {"req": s.both, "leg": s.decide, "lim": s.limit, "clr": s.clear, "open": s.open,
             "raw": lambda t, rec: s.recs.append(rec)}[k](t, *r)
    return s.eos().recs


def req(day, hm, n, x=1000, a=0, iss=None): return ("req", T(day, hm), a, n, x, iss)
def leg(day, hm, n, x=1000, a=0): return ("leg", T(day, hm), a, n, x)
def lim(day, hm, v, a=0): return ("lim", T(day, hm), a, v)


def upto(p, recs, t, after=True):
    """The model directly after (or before) the TICK stamped t."""
    m = Model(p)
    for r in recs:
        if r[22] == TICK and u(r, 8, 8) == t:
            if after:
                m.push(r)
            return m
        m.push(r)
    raise AssertionError("no such TICK")


def claimed(m, a=0): return tuple(m.g(AUTH, 1 + a, f) for f in ("request_limit", "cycle_requests", "limit_next"))
def otb(m, a=0): return m.g(AUTH, 1 + a, "open_to_buy")
def resp(m, k, a=0): return [m.g(APPROVAL, m.p.approval(a, n), "response") for n in range(k)]
def L(m, *f): return tuple(m.g(LEDGER, 3, x) for x in f)
def A(m, *f): return tuple(m.g(AUTH, 1, x) for x in f)
def ap(m, n, *f): return tuple(m.g(APPROVAL, m.p.approval(0, n), x) for x in f)
def image(m, e, p=None):
    v = Model(p or m.p)
    v.t = bytearray(next(b[1] for b in m.barriers if b[0] == e))
    return v
def sha(m, e): return hashlib.sha256(next(b[1] for b in m.barriers if b[0] == e)).hexdigest()


RES = {}
def ck(name, what, got, want):
    RES.setdefault(name, []).append((what, got, want, got == want))


J = "12 Jan"
three = [req(J, "10:0%d" % (5 + i), i) for i in range(3)]
table = {
 "L1": ([lim(J, "09:00", 2)] + three, 0x511, (2, 2, 3), [1, 1, 5], 998000, 2),
 "L2": (three, 0x111, (0, 0, 0), [1, 1, 1], 997000, 3),
 "L3": ([lim(J, "09:00", 2), req(J, "10:05", 0, 2000000), req(J, "10:06", 1, iss=2), req(J, "10:07", 2)], 0x542, (2, 2, 3), [2, 4, 5], 1000000, 0),
 "L4": ([lim(J, "09:00", 1), req(J, "10:05", 0), req(J, "10:06", 1, 2000000), req(J, "10:07", 2, iss=2)], 0x451, (1, 1, 3), [1, 5, 4], 999000, 1),
 "L5": ([req(J, "10:01", 0), req(J, "10:02", 1), lim(J, "10:03", 1), req(J, "10:04", 2), req(J, "10:06", 3)], 0x5111, (1, 1, 4), [1, 1, 1, 5], 997000, 3),
 "L6": ([lim(J, "09:00", 1, 1), req(J, "10:05", 0, a=1), req(J, "10:06", 1, a=1), ("open", T(J, "10:07"), 1, 1000000, 20), req(J, "10:08", 2, a=1)], 0x533, (1, 1, 3), [3, 3, 5], 1000000, 0),
 "L7": ([lim(J, "09:00", 2), req(J, "10:05", 0), leg(J, "10:06", 0), req(J, "10:07", 1)], 0x11, (2, 2, 2), [1, 1], 998000, 2),
 "L8": ([lim(J, "09:00", 5), req(J, "10:05", 1), req(J, "10:06", 0)], 0x15, (5, 1, 2), [5, 1], 999000, 1),
 "L9": ([lim(J, "09:00", 5), req(J, "10:05", 3)], 0x1000, (5, 1, 4), [15, 15, 15, 1], 999000, 1),
 "L10": ([req(J, "08:05", 0), lim(J, "08:30", 1), leg(J, "08:40", 0), req(J, "08:50", 1)], 0x51, (1, 1, 2), [1, 5], 999000, 1),
 "L11": ([lim(J, "09:00", 5), req(J, "10:05", 16), req(J, "10:06", 0)], 0x5, (5, 1, 17), [5] + [15] * 16, 1000000, 0),
 "L12": ([lim(J, "09:00", 16)] + [req(J, "10:%02d" % (5 + i), i) for i in range(18)], 0x1111111111111111, (16, 16, 18), [1] * 16 + [15] * 2, 984000, 16),
 "L13": ([lim(J, "09:00", 65535)] + three, 0x111, (65535, 3, 3), [1, 1, 1], 997000, 3),
}
RUNS = []
def full(p, recs):
    m = run(p, recs)
    RUNS.append((m, recs))
    return m

for k, (ev, lg, cl, rs, ob, eg) in table.items():
    p, a = P(), 1 if k == "L6" else 0
    recs = stream(p, ev)
    end = T(J, "09:00" if k == "L10" else "11:00")
    b, m = upto(p, recs, end, False), upto(p, recs, end)
    ck(k, "log", b.g(AUTH, 1 + a, "decision_log"), lg)
    ck(k, "claimed", claimed(m, a), cl)
    ck(k, "responses", resp(m, len(rs), a), rs)
    ck(k, "otb", otb(m, a), ob)
    f = full(p, recs)
    ck(k, "egress", len(f.egress) // 128, eg)
    if k == "L1":
        ck(k, "approvals", [ap(m, n, "state", "hold") for n in range(3)], [(1, 1000), (1, 1000), (3, 0)])
        ck(k, "ledger", L(m, "confirmed_holds"), (2000,))
        l1 = recs
    if k == "L11":
        ck(k, "approval 16", ap(m, 16, "legs", "state", "response"), (1, 3, 15))
        ck(k, "approvals 1-15", {ap(m, n, "state") for n in range(1, 16)}, {(0,)})
    if k == "L6":
        ck(k, "states", [m.g(APPROVAL, p.approval(1, n), "state") for n in (0, 1)], [3, 3])

p = P()
recs = stream(p, [lim(J, "09:00", 2), req(J, "10:05", 0), leg(J, "12:05", 0), leg("15 Jan", "12:05", 0), req("16 Jan", "10:07", 1)])
m = upto(p, recs, T("16 Jan", "11:00"))
ck("L14", "all", (claimed(m), otb(m), resp(m, 2), len(full(p, recs).egress) // 128), ((2, 2, 2), 998000, [1, 1], 2))

recs = stream(p, [lim(J, "09:00", 2), lim(J, "09:30", 9), lim("13 Jan", "09:30", 1)] + three)
m = upto(p, recs, T("13 Jan", "10:00"))
f = full(p, recs)
ck("L15", "all", (claimed(m), otb(m), resp(m, 3), len(f.egress), len(f.dlq)), ((2, 2, 3), 998000, [1, 1, 5], 256, 0))
ck("L15", "table as L1", f.t, run(p, l1).t)

recs = stream(p, [lim(J, "09:00", 1), req(J, "10:05", 0), req(J, "10:06", 1, 2500), ("clr", T(J, "12:00:01"), 0, 1, 2500)])
m = upto(p, recs, T(J, "13:00"))
full(p, recs)
ck("L16", "approval 1", (p.approval(0, 1), ap(m, 1, "state", "response", "flags", "hold", "posted", "settled_s")), (10, (3, 5, 1, 0, 2500, 1083600)))
ck("L16", "ledger", L(m, "posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count"), (2500, 1000, 2500, 1))
ck("L16", "auth", (otb(m), claimed(m)), (996500, (1, 1, 2)))


def steps(name, recs, rows, a=0, k=0):
    full(p, recs)
    for (d, t), cl, ob, rs in rows:
        m = upto(p, recs, T(d, t))
        ck(name, "claimed " + d + t, claimed(m, a), cl)
        if ob is not None:
            ck(name, "otb " + d + t, otb(m, a), ob)
        if rs is not None:
            ck(name, "responses " + d + t, resp(m, len(rs), a), rs)


steps("L17", stream(p, [lim("5 Jan", "09:00", 2), req("10 Jan", "10:05", 0), req("10 Jan", "10:06", 1), req("10 Jan", "23:59:59", 2), req("11 Jan", "00:00", 3)]),
      [(("10 Jan", "11:00"), (2, 2, 2), 998000, [1, 1]), (("11 Jan", "00:00"), (2, 0, 3), 998000, [1, 1, 5]), (("11 Jan", "01:00"), (2, 1, 4), 997000, [1, 1, 5, 1])])
steps("L18", stream(p, [lim("5 Jan", "09:00", 1), req("10 Jan", "23:59:59", 0), req("11 Jan", "00:00:01", 1)]),
      [(("11 Jan", "00:00"), (1, 0, 1), None, [1]), (("11 Jan", "01:00"), (1, 1, 2), 998000, [1, 1])])
recs = stream(p, [lim("5 Jan", "09:00", 2), req("10 Jan", "21:05", 0), req("11 Feb", "21:05", 1), req("12 Feb", "00:10", 2)], quiet=(T("10 Jan", "21:00"), T("12 Feb", "00:00")))
b = upto(p, recs, T("12 Feb", "00:00"), False)
ck("L19", "before", (b.g(AUTH, 1, "decision_log"), claimed(b)), (0x11, (2, 2, 2)))
m = upto(p, recs, T("12 Feb", "00:00"))
ck("L19", "statements", [tuple(m.g(STATEMENT, z, f) for f in ("cut_day", "due_day", "closing_day")) for z in (5, 6)], [(21226, 21248, 21193), (21226, 21248, 21224)])
steps("L19", recs, [(("12 Feb", "00:00"), (2, 0, 2), None, None), (("12 Feb", "01:00"), (2, 1, 3), 997000, [1, 1, 1])])
recs = stream(p, [("open", p.START_NS - H, 1, 1000000, 20)] + [lim("5 Jan", "09:00", 3, a) for a in (0, 1)] + [req("10 Jan", "10:05", 0, a=a) for a in (0, 1)])
full(p, recs)
for d, w in (("11 Jan", ((3, 0, 1), (3, 1, 1))), ("21 Jan", ((3, 0, 1), (3, 0, 1)))):
    m = upto(p, recs, T(d, "00:00"))
    ck("L20", d, (claimed(m), claimed(m, 1)), w)
steps("L21", stream(p, [lim("5 Jan", "09:00", 1, 1), req("6 Jan", "10:05", 0, a=1), ("open", T(J, "09:00"), 1, 1000000, 10), req(J, "10:08", 1, a=1), req("11 Feb", "00:10", 2, a=1)]),
      [((J, "11:00"), (1, 1, 2), None, None), (("11 Feb", "00:00"), (1, 0, 2), None, None), (("11 Feb", "01:00"), (1, 1, 3), 999000, [3, 5, 1])], a=1)
recs = stream(p, [lim("15 Feb", "09:00", 1), req("15 Feb", "10:05", 0), req("29 Feb", "10:05", 1)])
m = image(full(p, recs), 61)
ck("L22", "epoch 61", (claimed(m), otb(m), resp(m, 2)), ((1, 1, 2), 999000, [1, 5]))

for i, (d, v, pl, sec, ts) in enumerate([(1, 0, b"", 0, 0), (1, 65536, b"", 0, 0), (1, -1, b"", 0, 0), (1, 2, b"\1", 0, 0), (1, 2, b"", 1, 0), (3, 2, b"", 0, 0), (0, 2, b"", 0, 0), (1, 2, b"", 0, 1)]):
    r = raw(1, p.END_NS if ts else T(J, "09:00"), DATA, d, 6, 0xA0, v, pl)
    r[32] = sec
    seal(r)
    m = upto(p, stream(p, []), T(J, "09:00"))
    t = bytes(m.t)
    ck("L23", "row %d" % (i + 1), (m.push(r), bytes(m.t) == t), (("dead", 11, 0), True))

q = p.with_r(3)
f = run(q, l1)
b, m = upto(q, l1, T(J, "11:00"), False), upto(q, l1, T(J, "11:00"))
ck("L24", "all", (f.dlq[45:48].hex(), len(f.dlq), b.g(AUTH, 1, "decision_log"), m.slot(1)[40:48], len(f.egress) // 128, otb(m)), ("000b00", 128, 0x111, bytes(8), 3, 997000))
r = raw(12, T("7 Feb", "09:00"), DATA, 1, 6, 0xA0, 2)
ck("L25", "bytes", (r.hex(), crc(r)), ("0c0000000000000000a02800e9fe711901000000060001a002000000000000000000000000000000c9f7d75101000000" + "00" * 80, 0x51D7F7C9))

# --- section 5 ---------------------------------------------------------------
def Y(limit=2, extra=()):
    return ([req("5 Jan", "09:30", 0, 600000), ("clr", T("5 Jan", "15:15"), 0, 0, 600000), req("30 Jan", "10:05", 1, 50000)]
            + ([lim("7 Feb", "09:00", limit)] if limit else [])
            + [req("8 Feb", "10:05", 2), req("8 Feb", "10:06", 3), req("9 Feb", "10:05", 4), ("clr", T("10 Feb", "12:00"), 0, 1, 50000), req("12 Feb", "10:05", 5)] + list(extra))


y = stream(p, Y())
w1 = full(p, y)
def same(m, w=None):
    w = w or w1
    return (m.barriers == w.barriers, m.egress == w.egress, m.dlq == w.dlq)
OK = (True, True, True)
slots = lambda m: [(u(m.egress, 128 * i + 68, 4) - 9) for i in range(len(m.egress) // 128)]
at = lambda m, e: next(b[4] for b in m.barriers if b[0] == e)
ck("W1", "records", len(y), 1519)
ck("W1", "egress", (slots(w1), len(w1.dlq)), ([0, 1, 2, 3, 5], 0))
x = image(w1, 38)
ck("W1", "statement 5", tuple(x.g(STATEMENT, 5, f) for f in ("new_balance", "minimum_due", "due_day")), (600000, 6000, 21219))
F = ("posted_balance", "confirmed_holds", "past_due", "cycle_late_fee", "cycles_closed")
for e, wn, ob, cl, led, h in (
    (38, 2, 347000, (0, 0, 0), (603000, 50000, 1, 3000, 1), "914c85af92c93ffdedb4188263c37ae5d45ff1e057f75ad51e78b0721afaad03"),
    (39, 2, 347000, (2, 0, 0), (603000, 50000, 1, 3000, 1), "c28ad5e6b6703d4c40dbea53933d3a5427bfd16ceb781fddd61d60bcb6b68054"),
    (40, 4, 345000, (2, 2, 4), (603000, 52000, 1, 3000, 1), "ad42d8b60cee51e4de947b8815dd304a08ae059f3e43a6f7500ec42b1d68f785"),
    (41, 5, 345000, (2, 2, 5), (603000, 52000, 1, 3000, 1), "24a445c2f6a2b61bb866bef314d520504f539a4bd9574d8b4bcbb06479325a60"),
    (42, 5, 345000, (2, 0, 5), (653000, 2000, 0, 0, 2), "4df694514c38b6d3dd4d1dc5be0be946b3decc2ef9f675e1e201ef040e9bf225"),
    (61, 6, 344000, (2, 1, 6), (653000, 3000, None, None, 2), "969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9")):
    x = image(w1, e)
    g = L(x, *F)
    if led[2] is None:
        g = g[:2] + (None, None) + g[4:]
    ck("W1", "epoch %d fields" % e, (A(x, "window_next")[0], otb(x), claimed(x), g), (wn, ob, cl, led))
    ck("W1", "epoch %d sha" % e, sha(w1, e), h)
x = image(w1, 42)
ck("W1", "statement 6", tuple(x.g(STATEMENT, 6, f) for f in ("previous_balance", "purchases", "late_fee", "new_balance", "minimum_due", "flags", "due_day")), (600000, 50000, 3000, 653000, 9530, 1, 21248))
x = image(w1, 61)
ck("W1", "approvals", [ap(x, n, "state", "response") for n in (4, 2, 3, 5)], [(3, 5), (1, 1), (1, 1), (1, 1)])
ck("W1", "late fee on 6 Feb", [L(upto(p, y, T("6 Feb", h)), "cycle_late_fee")[0] for h in ("00:00",)] + [L(upto(p, y, T("5 Feb", "23:00")), "cycle_late_fee")[0]], [3000, 0])

w2 = changed_run(p, y, 38)
ck("W2", "as W1", same(w2), OK)
b, c = image(w2, 38), image(w2, 40)
ck("W2", "before and after", [(A(z, "window_base", "window_next", "open_to_buy", "credit_limit"), z.slot(1)[40:48].hex()) for z in (b, c)],
   [((2, 2, 347000, 1000000), "00" * 8), ((4, 4, 345000, 1000000), "0200020004000000")])
ck("W3", "epochs 1 to 37", [same(changed_run(p, y, e)) for e in range(1, 38)], [OK] * 37)
ck("W4", "as W1", same(switched(p, y, [(at(w1, 10), 3), (at(w1, 20), 4), (at(w1, 30), 3), (at(w1, 35), 4), (at(w1, 38), 3), (len(y), 4)])), OK)

y5 = stream(p, Y(), extra_cp=[T("30 Jan", "10:10")])
t5, c5 = full(p, y5), changed_run(p, y5, 31)
ck("W5", "as its throughout run", same(c5, t5), OK)
b, c = image(c5, 31), image(c5, 32)
ck("W5", "auth", [A(z, "window_base", "window_next", "decision_log", "holds_window", "open_to_buy") for z in (b, c)], [(1, 2, 1, 50000, 400000), (2, 2, 0, 0, 350000)])
ck("W5", "approval 10", [ap(b, 1, "legs", "response", "state"), ap(c, 1, "response", "state", "hold")], [(1, 0, 0), (1, 1, 50000)])
ck("W5", "ledger", [L(z, "confirmed_holds")[0] for z in (b, c)], [0, 50000])
ck("W5", "sha", [sha(c5, 31), sha(c5, 32), sha(c5, 62)], ["0b8aa10949d83ead58b0bd7bc51fbb94730f412160da2c3e3c90baf53212ebbf", "88ecc0644f82a594da204f338b1badc3b75d99da6f6f12457311f181f04ab522", "969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9"])


def killed(whole, recs, e, r=4, spoil=None):
    k = [b[0] for b in whole.barriers].index(e)
    m = resume(p.with_r(r), whole, k)
    if spoil:
        spoil(m)
    for rec in recs[whole.barriers[k][4]:]:
        m.push(rec)
    return m


k6 = killed(w2, y, 40)
ck("W6", "as W1", (same(k6), claimed(image(k6, 40)), ap(image(k6, 41), 4, "response")), (OK, (2, 2, 4), (5,)))
# The repeated leg keeps the other records' sequence_ids; with ids renumbered, egress record 5 differs (DISAGREEMENTS.md D1).
twin = S(p).decide(T("9 Feb", "09:10"), 0, 3, 1000).recs[0]
y6 = stream(p, Y(extra=[("raw", T("9 Feb", "09:10"), twin)]))
z = killed(changed_run(p, y6, 38), y6, 40)
ck("W6", "leg 3 repeated", ([b[:2] for b in z.barriers] == [b[:2] for b in w1.barriers], z.egress == w1.egress, claimed(image(z, 41))), (True, True, (2, 2, 5)))

y7 = stream(p, [lim("7 Feb", "09:00", 3), req("8 Feb", "10:05", 0), req("8 Feb", "10:06", 1), req("9 Feb", "10:05", 2), req("9 Feb", "10:06", 3)])
t7 = full(p, y7)
k7 = killed(changed_run(p, y7, 38), y7, 40)
ck("W7", "all", (same(k7, t7), [(claimed(image(k7, e)), otb(image(k7, e))) for e in (40, 41)], resp(k7, 4), len(k7.egress) // 128),
   (OK, [((3, 2, 2), 998000), ((3, 3, 4), 997000)], [1, 1, 1, 5], 3))
ck("W7", "sha", sha(k7, 61), "cd6650c3bdf1b4c01b66c1d1970a19a4d7de875f8d7f8ed8a85f24437823c769")


def refused(recs, e):
    try:
        changed_run(p, recs, e)
        return "done"
    except Refused as x:
        return str(x)


y8 = stream(p, Y(extra=[("raw", T("20 Jan", "09:00"), raw(1, T("20 Jan", "09:00"), DATA, 1, 6, 0xA0, 0))]))
t8 = full(p, y8)
c8 = switched(p, y8, [(at(t8, 38), 3), (len(y8), 4)])
ck("W8", "all", (same(c8, t8), [b[1] for b in t8.barriers] == [b[1] for b in w1.barriers], t8.egress == w1.egress, len(t8.dlq), t8.dlq[45:48].hex(), refused(y8, 38)),
   (OK, True, True, 128, "000b00", "SWITCH-011"))


def differs(name, m, first, eg, r4, h):
    d = next((b[0] for b, w in zip(m.barriers, w1.barriers) if b[1] != w[1]), None)
    ck(name, "first, egress, request 4", (d, len(m.egress) // 128, resp(m, 5)[4]), (first, eg, r4))
    if h:
        ck(name, "sha", sha(m, 61), h)


HW9 = "b89fda8982f4d57bcb7c4cd17e430716fac15d3340bcee6a5eac98afb8c959d6"
w9 = run(q, y)
differs("W9", w9, 39, 6, 1, HW9)
ck("W9", "39", (claimed(image(w9, 39)), len(w9.dlq)), ((0, 0, 0), 128))
w10 = switched(p, y, [(at(w1, 39), 3), (len(y), 4)])
differs("W10", w10, 39, 6, 1, HW9)
zero = lambda m: m.w(AUTH, 1, "cycle_requests", 0)
ck("W10", "dead letters, 39", (len(w10.dlq), image(w10, 39).t == image(w9, 39).t), (128, True))
w11 = killed(w1, y, 40, spoil=zero)
differs("W11", w11, 41, 6, 1, "a12bad2fb1cf2db130e5cc6ef29149b3c09f68271759c131ac05845f36bf91aa")
ck("W11", "41", (claimed(image(w11, 41)), otb(image(w11, 41))), ((2, 1, 5), 344000))
ck("W11", "kill at 42", same(killed(w1, y, 42, spoil=zero)), OK)
w12 = killed(w1, y, 40, r=3)
differs("W12", w12, 41, 6, 1, "f86fd94b83cb664df98f041f594ef36a1e287bb594d716597148cc63995cd6c5")
ck("W12", "41", (claimed(image(w12, 41)), A(image(w12, 41), "window_next")), ((2, 2, 4), (5,)))
w13 = killed(changed_run(p, y, 38), y, 38, spoil=lambda m: m.t.__setitem__(slice(None), bytes(len(m.t))))
differs("W13", w13, 39, 2, 3, None)
s39 = image(w13, 39).slot(1)
ck("W13", "39", (s39.hex(), resp(w13, 6)[2:]), ((bytes(40) + b"\2" + bytes(23)).hex(), [3, 3, 3, 3]))
ck("W14", "refusals", [refused(y, e) for e in (39, 62, None)], ["SWITCH-011", "SWITCH-010", "SWITCH-009"])

y6n = stream(p, Y(extra=[leg("9 Feb", "09:10", 3)]))
z6 = run(p, y6n)
print("D1: W6 with the repeated leg numbered in order: tables equal", [b[1] for b in z6.barriers] == [b[1] for b in w1.barriers],
      "egress equal", z6.egress == w1.egress, "| differing", [i for i in range(5) if z6.egress[128 * i:128 * i + 128] != w1.egress[128 * i:128 * i + 128]])
s15 = stream(p, Y(65535))
a15, y15 = full(p, s15), [r for r in s15 if not (r[22] == DATA and u(r, 20, 2) == 6)]
n15 = run(q, stream(p, Y(None)))        # the same with the later records numbered anew
print("D1: W15 with renumbered sequence_ids: egress equal", n15.egress == a15.egress, "| differing egress records",
      [i for i in range(6) if n15.egress[128 * i:128 * i + 128] != a15.egress[128 * i:128 * i + 128]])
b15 = run(q, y15)
x, z = image(a15, 61), image(b15, 61)
diff = [i for i in range(len(x.t)) if x.t[i] != z.t[i]]
ck("W15", "all", (a15.egress == b15.egress, a15.dlq == b15.dlq, len(a15.egress) // 128, set(diff) <= set(range(104, 110)), claimed(x), claimed(z), otb(x), otb(z), L(x, "confirmed_holds"), L(z, "confirmed_holds")),
   (True, True, 6, True, (65535, 1, 6), (0, 0, 0), 343000, 343000, (4000,), (4000,)))

good = 0
for n, items in RES.items():
    bad = [i for i in items if not i[3]]
    good += not bad
    for w, g, e, _ in bad:
        print("NOT EQUAL", n, w, "\n   model  ", g, "\n   example", e)
print("examples", len(RES), "equal", good, "not equal", len(RES) - good, "| values compared", sum(map(len, RES.values())))
viol = 0
for i, (m, recs) in enumerate(RUNS):
    ks = [k for k, b in enumerate(m.barriers) if b[0] in (13, 40, 42, 61)]
    for k in ks:
        bad = check(m, k, recs)
        if bad:
            viol += 1
            print("INVARIANT", i, m.barriers[k][0], bad)
print("runs checked for invariants", len(RUNS), "violations", viol)
