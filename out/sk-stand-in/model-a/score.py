"""Scores the model against every example of stand-in-examples.md: each row's outcome, each state field, each egress list.
usage: score.py EXAMPLES.md [REJECTED_READING...]"""
import re, sys
from model import *
from invariants import check

text = open(sys.argv[1], encoding="utf-8").read()
SD, NEVER = 21184, 2**32 - 1
ALT = tuple(sys.argv[2:])          # names of rejected readings to switch on
KIND = {"WORLD", "AUTH", "LEDGER", "STATEMENT", "APPROVAL"}
num = lambda s: int(s.replace(",", "").replace("−", "-"))
tot = eq = bad_ex = 0
notes = []


def when(s):
    m = re.match(r"(\d+) (Dec|Jan) (\d+):(\d+)(?::(\d+))?$", s)
    d, mo, h, mi, sec = m.groups()
    day = SD - 1 if mo == "Dec" else SD + int(d) - 1
    return day * DAY_NS + (int(h) * 3600 + int(mi) * 60 + int(sec or 0)) * 10**9


class Ex:
    def __init__(s, name, **k):
        s.name, s.n, s.miss = name, 0, []
        d = dict(A=2, START_DAY=SD, DAYS=31, N=20, I=4, R=4, RUN_TAG=1)
        d.update(k)
        s.p = Params(**d); s.m = Model(s.p, ALT); s.seq = 0
        s.next = s.p.START_NS; s.auto = True

    def eq(s, what, got, want):
        s.n += 1
        if got != want:
            s.miss.append(f"{s.name} {what}: model {got}, example {want}")

    def ticks(s, t):
        while s.auto and s.next <= t:
            s.m.push(control(0xFC, s.next)); s.next += 3600 * 10**9

    def out(s, rec):
        e = len(s.m.egress)
        r = s.m.push(rec)
        return f"dead letter, reason {r[1]}" if isinstance(r, tuple) else "**emitted**" if len(s.m.egress) > e else "dropped"

    def state(s, what, txt):
        g = re.search(r"egress so far: ?(.*)$", txt)
        if g:
            txt, want = txt[:g.start()], []
            if g[1] != "nothing":
                for q in re.findall(r"(\d+)(?: to (\d+))?( of account 1)?", re.sub(r"^requests? |( of account 0)", "", g[1])):
                    want += [(1 if q[2] else 0, n) for n in range(int(q[0]), int(q[1] or q[0]) + 1)]
            s.eq(what + " egress", [divmod(u(r, 68, 4) - s.p.approval(0, 0), s.p.N) for r in s.m.egress], want)
        used = 0
        for part in re.split(r";\s*", txt.strip().rstrip(";")):
            h = re.match(r"(\w+) (\d+): (.*)", part)
            if not h:
                assert not part, part
                continue
            assert h[1] in KIND
            for f, v in re.findall(r"`(\w+)` `?(0x[0-9A-Fa-f]+|[−\d,]*\d)`?", h[3]):
                sl = s.m.slot(int(h[2]))
                assert type(sl).__name__.upper() == h[1]
                s.eq(f"{what} {h[1]} {h[2]} {f}", getattr(sl, f), int(v, 16) if v.startswith("0x") else num(v))
                used += 1
            assert used and h[3].count("`") // 2 >= 1
            names = [x for x in re.findall(r"`([a-z]\w+)`", h[3])]
            assert len(names) == len(re.findall(r"`(\w+)` `?(?:0x[0-9A-Fa-f]+|[−\d,]*\d)`?", h[3])), h[3]


def finish(x):
    global tot, eq, bad_ex
    inv = check(x.m)
    if inv: notes.append(f"{x.name}: invariants {inv}")
    tot += x.n; eq += x.n - len(x.miss); bad_ex += bool(x.miss)
    print(x.name, f"{x.n - len(x.miss)}/{x.n}", *x.miss, sep="\n   " if x.miss else " ")


secs = re.split(r"^### (S\d\d)\. ", text, flags=re.M)[1:]
for name, body in zip(secs[::2], secs[1::2]):
    pm = re.search(r"Parameters that differ: (.*)", body)
    k = {a: num(b) for a, b in re.findall(r"`(\w+) = ([\d,]+)`", pm[1])} if pm else {}
    x = Ex(name, **k)
    if "Only the TICKs listed" in body: x.auto = False
    if name == "S44":
        for row, verdict in re.findall(r"^\| (`.*?) \| (.*?) \|$", body, flags=re.M):
            kw = {a: num(b) for a, b in re.findall(r"`(\w+) = ([\d,]+)`", row)}
            d = dict(A=2, START_DAY=SD, DAYS=31, N=20, I=4, R=4, RUN_TAG=1); d.update(kw)
            try: Model(Params(**d)); r = "accepted"
            except Refused: r = "refused"
            x.eq(row, r, verdict.split(";")[0])
        finish(x); continue
    if name == "S45":
        x.p = p = x.p
        want = []
        for b in re.findall(r"```\n(.*?)```", body, flags=re.S):
            w = b""
            for l in b.splitlines():
                w += bytes.fromhex(l[:32]) * (2 if "twice" in l else 1)
            want.append(w)
        T = SD * DAY_NS + 34200 * 10**9
        r1 = record(p, 2, seq=1008, ts=T, x=15000, answer_ms=2001); r2 = record(p, 6, seq=1009, ts=T + 900 * 10**9, x=15000)
        x.eq("AUTH_DECIDE bytes", r1.hex(), want[0].hex()); x.eq("ADVICE bytes", r2.hex(), want[1].hex())
        x.eq("crc 1", crc(r1), 0x25A5DED4); x.eq("crc 2", crc(r2), 0x2D389B1F)
        x.m.push(r1); e = x.m.egress[0]
        x.eq("egress crc", u(e, 40, 4), 0xB4791A25); x.eq("egress byte 22", e[22], 2)
        x.eq("egress else", [i for i in range(128) if e[i] != r1[i] and not 40 <= i < 44], [22])
        x.eq("timestamps in text", (T, T + 900 * 10**9), (1830331800000000000, 1830332700000000000))
        finish(x); continue
    for row in re.findall(r"^\| (.*) \|$", body, flags=re.M):
        w, rec, outc = [c.strip() for c in row.split(" | ")]
        if w in ("When",) or set(w) == {"-"}: continue
        if w == "—":                                # kill and resume from the committed bytes
            b = image
            for h in range(x.p.slot_count):
                cur, new = x.m.slot(h), type(x.m.slot(h)).parse(b[64 * h:64 * h + 64])
                cur.__dict__.update(new.__dict__)
            continue
        t = when(w.strip("*"))
        if name != "S13" or "TICK" not in rec: x.ticks(t)
        what = f"[{w} {rec[:40]}]"
        if rec == "**state**":
            x.state(what, outc); continue
        if rec == "TICK":
            x.eq(what, {"tick": "effective", "tick_ignored": "ignored"}[x.m.push(control(0xFC, t))], outc); continue
        if rec.startswith("CHECKPOINT"):
            x.eq(what, x.m.push(control(0xFF, t, 1)), "checkpoint"); image = x.m.slots(); continue
        kw = dict(ts=t); x.seq += 1; kw["seq"] = x.seq
        m = re.match(r"`ACCOUNT_OPEN` account (\d), limit ([\d,]+), cycle day (\d+)$", rec)
        if m:
            x.eq(what, x.out(record(x.p, 1, a=int(m[1]), x=num(m[2]), cycle_day=int(m[3]), **kw)), outc); continue
        if name == "S42":
            z = dict(merchant=0, mcc=0, issuer=0, x=100, **kw)
            g = record(x.p, 6, **z)
            i32 = lambda v: v.to_bytes(4, "little")
            case = [("`ADVICE`,", g), ("`domain_id` 1,", patch(g, 16, i32(1))), ("`account_slot` 2", patch(g, 64, i32(2))),
                    ("`account_slot` 3", patch(g, 64, i32(3))), ("`domain_id` 8", patch(g, 16, i32(8))), ("`approval_slot` 6", patch(g, 68, i32(6))),
                    ("amount 0", patch(g, 24, bytes(8))), ("amount 100,000,000", patch(g, 24, i32(10**8))), ("record byte 80", patch(g, 80, b"\1")),
                    ("without", patch(g, 44, b"\0")), ("stamped", patch(g, 8, x.p.END_NS.to_bytes(8, "little"))),
                    ("`domain_id` and", patch(patch(g, 16, i32(47)), 68, i32(47))), ("`category_code` 7", patch(g, 20, b"\7")),
                    ("an `AUTH_DECIDE`", patch(record(x.p, 2, **z), 84, b"\1")), ("a `CLEARING`", patch(record(x.p, 4, **z), 80, b"\1"))]
            r = [r for a, r in case if rec.startswith(a)]
            assert len(r) == 1, rec
            x.eq(what, x.out(r[0]), outc); continue
        m = re.match(r"sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0$", rec)
        if m:
            for n in range(16):
                x.eq(f"{what} {n}", (x.out(record(x.p, 2, n=n, x=100, **kw)), x.out(record(x.p, 3, n=n, x=100, **kw))), ("**emitted**", "dropped"))
            continue
        m = re.match(r"(request:|`AUTH_DECIDE`|`AUTH_RECORD`|`CLEARING`|`ADVICE`) account (\d), request (\d+), ([\d,]+)(?:, `answer_ms` (never|[\d,]+))?(?:, issuer (\d))?$", rec)
        assert m, rec
        kw.update(a=int(m[2]), n=int(m[3]), x=num(m[4]), answer_ms=NEVER if m[5] == "never" else num(m[5] or "0"))
        if m[6]: kw["issuer"] = int(m[6])
        if m[1] == "request:":
            x.eq(what, x.out(record(x.p, 2, **kw)), outc); x.eq(what + " record leg", x.out(record(x.p, 3, **kw)), "dropped")
        else:
            x.eq(what, x.out(record(x.p, {"`AUTH_DECIDE`": 2, "`AUTH_RECORD`": 3, "`CLEARING`": 4, "`ADVICE`": 6}[m[1]], **kw)), outc)
    finish(x)
print(f"{len(secs) // 2} examples, {bad_ex} with a mismatch; {eq} of {tot} single values equal")
print("notes:", notes)
