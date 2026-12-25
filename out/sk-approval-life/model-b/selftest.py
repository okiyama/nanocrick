"""Self-test: hand cases, the known answers of LIFE-028..030, and a fuzz that holds the model
against the requirement lines' own invariants and equivalences."""
import random, struct, sys
from model import *

H = 3600 * NS
fails, total = [], 0


def check(name, got, want):
    global total
    total += 1
    if got != want:
        fails.append(f"{name}: got {got!r} want {want!r}")


class S:
    """one account-0 stream; times are hours from START"""
    def __init__(s, **kw):
        kw.setdefault("days", 60)
        s.p = Params(**kw)
        s.c = Card(s.p)
        s.seq = 100
        s.T0 = s.p.start_day * DAY_NS
        s.send(1, -1, 1, 50_000, bytes([1]))
        s.tick(0)

    def send(s, cat, hour, dom_id, val, payload, **kw):
        s.seq += 1
        r = envelope(s.seq, s.T0 + int(hour * H), dom_id, cat, 1, val, payload, **kw)
        s.c.push(r)
        return r

    def tick(s, hour):
        s.seq += 1
        s.c.push(envelope(s.seq, s.T0 + int(hour * H), 0, 0, 0xFC, layout=0))

    def body(s, n, acct=1, extra=b""):
        return struct.pack("<IIIHH", acct, s.c.approval(acct - 1, n), 77, 5411, 1 + (acct - 1) % 4) + extra

    def dec(s, hour, amt, n=0):
        return s.send(2, hour, 1, amt, s.body(n))

    def rec(s, hour, amt, n=0):
        return s.send(3, hour, s.c.approval(0, n), amt, s.body(n))

    def auth(s, hour, amt, n=0):
        s.dec(hour, amt, n)
        s.rec(hour, amt, n)

    def clr(s, hour, amt, n=0, part=0, more=0):
        return s.send(4, hour, s.c.approval(0, n), amt, s.body(n, extra=bytes([part, more])))

    def rev(s, hour, total_, n=0):
        return s.send(6, hour, s.c.approval(0, n), total_, s.body(n))

    def ap(s, n=0):
        h = s.c.approval(0, n)
        g = s.c.g
        return dict(state=g(h, 48, 1), flags=g(h, 50, 1), hold=g(h, 52, 4), posted=g(h, 56, 4),
                    settled=g(h, 60, 4), legs=g(h, 0, 1), parts=g(h, 24, 4), rev=g(h, 28, 4),
                    clr=g(h, 16, 4), clr_s=g(h, 20, 4))

    def led(s):
        g = s.c.g
        return dict(bal=g(3, 0, 8, True), conf=g(3, 8, 8), otb=g(1, 8, 8, True),
                    purch=g(3, 16, 8), count=g(3, 26, 2))

    def days(s, upto):
        for d in range(1, upto + 1):
            s.tick(24 * d)


def pick(d, keys):
    return tuple(d[k] for k in keys.split())


def sec(hour):
    return 86_400 + int(hour * 3600)


# 1-3 known answers
p = Params(days=31)
body = struct.pack("<IIIHH", 1, 7, 77, 5411, 1)
for name, hexa, args, crc in [
    ("L028", "140000000000000000d0923b7afd6619 07000000060001a01027000000000000 0000000000000000ca3814e401000000 00000000000000000000000000000000 01000000070000004d00000023150100 00000000000000000000000000000000",
     (20, 1_830_429_000_000_000_000, 7, 6, 1, 10_000, body), 0xE41438CA),
    ("L029", "150000000000000000d0305ea39a6719 07000000040001a05046000000000000 000000000000000027424fc601000000 00000000000000000000000000000000 01000000070000004d00000023150100 01000000000000000000000000000000",
     (21, 1_830_601_800_000_000_000, 7, 4, 1, 18_000, body + bytes([1, 0])), 0xC64F4227),
    ("L030", "160000000000000000d0923b7afd6619 07000000040001a0e02e000000000000 00000000000000005d6eb10401000000 00000000000000000000000000000000 01000000070000004d00000023150100 00010000000000000000000000000000",
     (22, 1_830_429_000_000_000_000, 7, 4, 1, 12_000, body + bytes([0, 1])), 0x04B16E5D)]:
    want = bytes.fromhex(hexa.replace(" ", "")) + bytes(32)
    got = envelope(*args)
    check(name + " bytes", got.hex(), want.hex())
    check(name + " crc", crc_of(want), crc)

# 4 expiry at the first day-closing tick at or after the term
x = S(); x.auth(9, 30_000); x.tick(10); x.days(7)
check("not yet expired", pick(x.ap(), "state hold"), (1, 30_000))
x.tick(24 * 8)
check("expired", pick(x.ap(), "state hold settled"), (4, 0, sec(192)))
check("expired ledger", pick(x.led(), "conf otb"), (0, 50_000))
# 5 no day closed: no expiry however old
x = S(hold_days=1); x.auth(9, 30_000); x.tick(10); x.tick(23); x.tick(33.9)
check("term not reached", x.ap()["state"], 1)
x.tick(48); check("1 day term", x.ap()["state"], 4)
# 6 clearing at the expiry tick wins (v4)
x = S(rules_version=4, hold_days=1); x.auth(9, 30_000); x.tick(10); x.clr(20, 20_000); x.tick(72)
check("clear wins", pick(x.ap(), "state posted flags"), (2, 20_000, 0))
# 7 late clearing v4, over
x = S(rules_version=4, hold_days=1); x.auth(9, 30_000); x.tick(10); x.tick(72); x.clr(73, 40_000); x.tick(74)
check("v4 late", pick(x.ap(), "state posted flags hold settled"), (4, 40_000, 6, 0, sec(74)))
check("v4 late ledger", pick(x.led(), "bal conf count"), (40_000, 0, 1))
# 8 late clearing v4 at amount
x = S(rules_version=4, hold_days=1); x.auth(9, 30_000); x.tick(10); x.tick(72); x.clr(73, 30_000); x.tick(74)
check("v4 late eq", x.ap()["flags"], 4)
# 9 partial part keeps open
x = S(); x.auth(9, 30_000); x.tick(10); x.clr(11, 12_000, more=1); x.tick(12)
check("partial", pick(x.ap(), "state hold posted settled legs"), (1, 18_000, 12_000, sec(10), 3))
# 10 final releases
x.clr(13, 10_000, part=1); x.tick(14)
check("final", pick(x.ap(), "state hold posted settled legs parts flags"), (2, 0, 22_000, sec(14), 7, 3, 0))
check("final ledger", pick(x.led(), "bal conf count purch"), (22_000, 0, 2, 22_000))
# 11 part after final: AFTER_END, over
x.clr(15, 9_000, part=2); x.tick(16)
check("after end", pick(x.ap(), "state posted flags settled"), (2, 31_000, 6, sec(16)))
# 12 duplicate part ignored
x = S(); x.auth(9, 30_000); x.clr(9, 5_000, more=1); x.clr(9, 7_000, more=0); x.tick(10)
check("dup", pick(x.ap(), "clr legs state hold"), (5_000, 3, 1, 25_000))
# 13 two finals
x = S(); x.clr(9, 5_000); x.clr(9, 5_000, part=1)
check("bit3", x.ap()["legs"], 14)
# 14 more=1 parts covering amount end it
x = S(); x.auth(9, 30_000); x.clr(9, 30_000, more=1); x.tick(10)
check("covered", pick(x.ap(), "state legs flags"), (2, 3, 0))
# 15 full reversal
x = S(); x.auth(9, 30_000); x.tick(10); x.rev(11, 30_000)
check("reversal waits", x.led()["conf"], 30_000)
x.tick(12)
check("reversed", pick(x.ap(), "state hold settled flags legs"), (5, 0, sec(12), 0, 17))
check("reversed otb", x.led()["otb"], 50_000)
# 16 partial reversal, max, term not renewed
x = S(hold_days=1); x.auth(9, 30_000); x.tick(10); x.rev(11, 10_000); x.rev(11, 4_000); x.tick(12)
check("partial rev", pick(x.ap(), "state hold rev settled"), (1, 20_000, 10_000, sec(10)))
x.tick(48); check("expires at old term", pick(x.ap(), "state hold"), (4, 0))
# 17 reversal before record: confirm and release in one step
x = S(); x.rev(8, 99_999); x.auth(9, 30_000); x.tick(10)
check("rev first", pick(x.ap(), "state hold rev"), (5, 0, 99_999))
# 18 reversal then clearing: AFTER_END and OVER
x.clr(11, 1_000); x.tick(12)
check("clear after reversed", pick(x.ap(), "state posted flags"), (5, 1_000, 6))
# 19 reversal after clearing flags over-clear, posting nothing back
x = S(); x.auth(9, 30_000); x.clr(9, 30_000); x.tick(10); x.rev(11, 1); x.tick(12)
check("rev after clear", pick(x.ap(), "state flags posted settled"), (2, 2, 30_000, sec(10)))
check("rev no credit", x.led()["bal"], 30_000)
# 20 clearing before approval, second part
x = S(); x.clr(9, 5_000, more=1); x.tick(10); x.auth(11, 30_000, 0); x.clr(11, 5_000, part=1); x.tick(12)
check("no approval parts", pick(x.ap(), "state posted flags hold"), (2, 10_000, 5, 0))
# 21 declined posts twice
x = S(); x.auth(9, 60_000); x.clr(9, 100, more=1); x.tick(10); x.clr(11, 100, part=1); x.tick(12)
check("declined", pick(x.ap(), "state posted flags settled"), (3, 200, 1, sec(12)))
# 22 reversed + declined: nothing
x = S(); x.auth(9, 60_000); x.rev(9, 60_000); x.tick(10)
check("declined rev", pick(x.ap(), "state flags hold"), (3, 0, 0))
# 23 PENDING never expires
x = S(hold_days=1); x.dec(9, 100); x.days(5)
check("pending", x.ap()["state"], 0)
# 24 v3 never expires
x = S(rules_version=3, hold_days=1); x.auth(9, 100); x.days(9)
check("v3 no expiry", x.ap()["state"], 1)
# 25-29 intake checks
for R, part, more, extra, cat, want in [(5, 32, 0, b"", 4, 11), (5, 0, 2, b"", 4, 11), (5, 31, 1, b"", 4, None),
                                        (5, 0, 0, b"\x01", 4, 11), (4, 1, 0, b"", 4, 11), (4, 0, 0, b"", 6, 11),
                                        (5, 0, 0, b"", 6, None), (5, 1, 0, b"", 6, 11), (3, 0, 0, b"", 6, 11)]:
    x = S(rules_version=R)
    x.send(cat, 1, x.c.approval(0, 0), 5, x.body(0, extra=bytes([part, more]) + extra))
    got = x.c.dlq[0][46] if x.c.dlq else None
    check(f"check R{R} cat{cat} {part} {more} {extra}", got, want)
# 30 reversal wrong account slot / domain
x = S(); x.send(6, 1, x.c.approval(0, 1), 5, x.body(0))
check("rev domain", len(x.c.dlq), 1)
# 31 refusals
for kw in [dict(rules_version=5, n=2048), dict(rules_version=4, hold_days=0), dict(rules_version=6),
           dict(rules_version=5, hold_days=3661)]:
    try:
        Card(Params(**kw)); r = "ok"
    except Refused:
        r = "refused"
    check(f"refuse {kw}", r, "refused")
Card(Params(rules_version=3, hold_days=0)); Card(Params(rules_version=4, n=2048))

# ---- fuzz against the text's own invariants ----
def gen(seed, R, kinds, clean_parts=False):
    rng = random.Random(seed)
    recs, t = [], -1.0
    hold = rng.choice([1, 2, 7])
    s = S(days=45, hold_days=hold, rules_version=R)
    log = []
    def keep(r):
        log.append(r)
    s.c.push = (lambda orig: lambda r: (keep(r), orig(r)))(s.c.push)
    barriers = []
    hour, ck = 1.0, 0
    for step in range(220):
        k = rng.choice(kinds)
        n = rng.randrange(4)
        amt = rng.choice([1, 100, 5_000, 12_000, 30_000, 60_000])
        hour += rng.choice([0, 0, 1, 5]) 
        if hour > 1000:
            break
        if k == "dec": s.dec(hour, amt, n)
        elif k == "rec": s.rec(hour, amt, n)
        elif k == "auth": s.auth(hour, amt, n)
        elif k == "clr":
            part = rng.randrange(3) if R == 5 else 0
            more = rng.randrange(2) if R == 5 else 0
            s.clr(hour, amt if R < 5 else (part + 1) * amt // 3 + 1, n, part, more)
        elif k == "rev": s.rev(hour, amt, n)
        elif k == "tick":
            s.tick(hour)
        elif k == "day":
            hour += 24 * rng.choice([1, 2, 8]); s.tick(hour)
        elif k == "ck":
            ck += 1
            barriers.append((bytes(s.c.t), clean(s, log)))
    s.tick(min(hour + 1, 45 * 24))
    barriers.append((bytes(s.c.t), True))
    return s, log, barriers


def clean(s, log):
    """no accepted data record since the last effective TICK"""
    probe, dirty = Card(s.p), False
    probe.push(envelope(1, s.p.start_day * DAY_NS - H, 1, 1, 1, 50_000, bytes([1])))
    dirty = True
    for r in [envelope(2, s.p.start_day * DAY_NS, 0, 0, 0xFC, layout=0)] + log:
        before, bad = probe.g(0, 16, 4), len(probe.dlq)
        probe.push(r)
        if probe.g(0, 16, 4) != before: dirty = False
        elif r[22] == 1 and len(probe.dlq) == bad: dirty = True
    return not dirty


def invariants(s, barriers):
    c, R = s.c, s.p.rules_version
    g = lambda t, h, o, n: int.from_bytes(t[h * 64 + o:h * 64 + o + n], "little")
    bad = []
    seen = []
    for t, cl in barriers:
        last = g(t, 0, 8, 8) or c.start_ns
        D = last // DAY_NS * DAY_NS
        for a in range(2):
            holds = posted = 0
            for n in range(s.p.n):
                h = c.approval(a, n)
                f = lambda o, w=4: g(t, h, o, w)
                legs, st, resp, fl, hd, po, sa = f(0, 1), f(48, 1), f(49, 1), f(50, 1), f(52), f(56), f(60)
                req, clr, parts, rv = f(4), f(16), f(24), f(28)
                st_ = max(0, req - rv)
                holds += hd; posted += po
                def need(id_, cond):
                    if not cond: bad.append(id_)
                if st == 1: need("L100", (D - c.open_ns) // NS - sa < s.p.hold_days * 86400)
                if st in (4, 5): need("L104", legs & 1 and resp == 1 and hd == 0 and not fl & 1)
                for t0 in seen:
                    s0 = g(t0, h, 48, 1)
                    if s0 == 1 and st == 4: need("L101", sa - g(t0, h, 60, 4) >= s.p.hold_days * 86400)
                    need("L102", st == s0 or s0 == 0 or (s0 == 1 and st in (2, 4, 5)))
                if R == 4:
                    need("L103", bool(fl & 4) == (st == 4 and po != 0))
                    if fl & 2: need("L105", st in (2, 4) and resp == 1 and po > req and not fl & 1)
                if R == 5:
                    need("L106", (hd != 0) == (st == 1) and (st != 1 or (legs & 1 and resp == 1 and fl == 0 and hd + po <= req)))
                    if cl and st == 1: need("L107", not legs & 4 and hd == req - rv - po)
                    need("L108", po <= clr and (st != 0 or po == 0) and (st != 2 or po != 0))
                    if cl: need("L109", po == clr and not (st == 0 and legs & 1 and resp))
                    k = bin(parts).count("1")
                    need("L110", k <= clr <= k * MAX and bool(legs & 2) == (k > 0) and (not legs & 4 or legs & 2)
                         and (not legs & 8 or (legs & 4 and k >= 2)) and bool(legs & 16) == (rv != 0))
                    if fl & 2: need("L111", st in (2, 4, 5) and resp == 1 and not fl & 1 and po > st_)
                    if cl and st in (2, 4, 5) and not fl & 1 and po > st_: need("L112", fl & 2)
                    if fl & 4: need("L113", st in (2, 4, 5) and po != 0)
                    if st == 5: need("L114", rv >= req and fl == (6 if po else 0))
            L = c.ledger(a)
            if holds != g(t, L, 8, 8): bad.append("INV-001")
        seen.append(t)
    return set(bad)


n_fuzz = 0
for R in (4, 5):
    kinds = ["dec", "rec", "auth", "auth", "clr", "clr", "tick", "tick", "day", "ck"] + (["rev", "rev"] if R == 5 else [])
    agg = set()
    for seed in range(600):
        s, log, barriers = gen(seed, R, kinds)
        agg |= invariants(s, barriers); n_fuzz += 1
    check(f"invariants R{R}", sorted(agg), [])

# L008 (3 v 4) and L009 (4 v 5): replay one stream under another version
def replay(s, log, R):
    q = Params(**{**s.p.__dict__, "rules_version": R})
    return run(q, [envelope(1, s.p.start_day * DAY_NS - H, 1, 1, 1, 50_000, bytes([1]))] + log)

d8 = d9 = n8 = 0
for seed in range(600):
    s, log, _ = gen(seed, 4, ["dec", "rec", "auth", "auth", "clr", "clr", "tick", "tick", "day"])
    a4, a5, a3 = replay(s, log, 4), replay(s, log, 5), replay(s, log, 3)
    m = bytearray(a5.t)
    for a in range(2):
        for n in range(4):
            h = a5.approval(a, n)
            m[h * 64] &= ~4 & 255
            m[h * 64 + 24:h * 64 + 28] = bytes(4)
    d9 += not (bytes(m) == bytes(a4.t) and a4.egress == a5.egress and a4.dlq == a5.dlq)
    if not any(a4.g(a4.approval(a, n), 48, 1) == 4 for a in range(2) for n in range(4)):
        # "after any TICK" is only approximated here: state 4 is final, so the last table shows it
        n8 += 1
        d8 += not (a3.t == a4.t and a3.egress == a4.egress and a3.dlq == a4.dlq)
check("L009 equivalence", d9, 0)
check("L008 equivalence", d8, 0)

print(f"{total} checks, {len(fails)} failed; fuzz streams {n_fuzz}, L008 applicable {n8}")
for f in fails:
    print("FAIL", f)
sys.exit(bool(fails))
