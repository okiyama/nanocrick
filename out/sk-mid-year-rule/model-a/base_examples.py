"""The worked examples of rules-specs.md (R 1 to 3) that state slot fields, parsed from the text and run."""
import re
import sys
from model import *

PATH = "/home/claude/nc/wt/sk-mid-year-rule/docs/intent/gym/card-year/rules/rules-specs.md"
H = 3600 * SEC


def num(s): return int(s.replace(",", "").replace("−", "-"))


def build(text, force_r=None):
    par = {k: num(v) for k, v in re.findall(r"`(A|START_DAY|DAYS|N|I|R|LATE_FEE_FIRST|LATE_FEE_REPEAT) = ([\d,]+)`", text.split("when the stream")[0])}
    par.setdefault("R", 1)
    if force_r:
        par["R"] = force_r
    p = Params(**par)
    s = Stream(p)
    head = text.split("the card year shall")[0]
    ev = []
    lim, day, ts = re.search(r"credit limit ([\d,]+), cycle day (\d+), stamped (\S+?)\)", head).groups()
    s.open(ns(ts), 0, num(lim), int(day))
    if "`ACCOUNT_OPEN` for slot 2 with the values" in head:
        s.open(ns(ts), 1, num(lim), int(day))
    for part in re.split(r", (?=on 2\d{3}-\d\d-\d\d at 09)", head):
        dm = re.match(r"on (2\d{3}-\d\d-\d\d) at", part)
        base = ns(dm.group(1) + "T00:00") if dm else p.START_NS
        for hh, mm, ap, amt in re.findall(r"at (\d\d):(\d\d) an `AUTH_DECIDE` and an `AUTH_RECORD` for approval slot (\d+) \(([\d,]+) cents", part):
            t = base + int(hh) * H + int(mm) * 60 * SEC
            ev.append((t, lambda t=t, h=int(ap) - p.ap0, x=num(amt): s.both(t, h // p.N, h % p.N, x)))
        for hh, mm, ap, amt in re.findall(r"at (\d\d):(\d\d) a `CLEARING` for approval slot (\d+) \(([\d,]+) cents", part):
            t = base + int(hh) * H + int(mm) * 60 * SEC
            ev.append((t, lambda t=t, h=int(ap) - p.ap0, x=num(amt): s.clear(t, h // p.N, h % p.N, x)))
    pays = [(num(a), ns(t)) for a, t in re.findall(r"([\d,]+) cents (?:\(`payment_number` \d+\) )?at (2\d{3}-\d\d-\d\dT[\d:]+Z)", head)]
    if "24 January at 18:30" in head:
        t0 = ns("2028-01-24T18:30Z")
        pays = [(10000, t0, 0)] + ([(10000, t0 + 2 * H, 0)] if "again at 20:30" in head else [])
    for k, q in enumerate(pays):
        ev.append((q[1], lambda t=q[1], x=q[0], k=(q[2] if len(q) > 2 else k): s.pay(t, 1 if "`PAYMENT` to slot 4" in head else 0, k, x)))
    gaps = [(ns(x), ns(y)) for x, y in re.findall(r"those after (\S+?Z) and before (\S+?Z)", head)]
    if not gaps and "2028-01-24T23:00Z" in head and "2028-02-02T00:00Z" in head:
        gaps = [(ns("2028-01-24T23:00Z"), ns("2028-02-02T00:00Z"))]
    for t in range(p.START_NS, p.END_NS + 1, H):
        if not any(lo < t < hi for lo, hi in gaps):
            ev.append((t, lambda t=t: (s.tick(t), s.cp(t) if t % DAY_NS == 0 else 0), "tick"))
    ev.sort(key=lambda e: (e[0], len(e) == 2))      # a TICK stands before the records of its own second
    return p, s, ev


def main(force=None):
    ok = bad = skipped = 0
    for line in open(PATH, encoding="utf-8"):
        m = re.match(r"- \[.\] \*\*NC-GYM-CARD-RULES-(\S+?)\*\* — (Where the run parameters are.*)", line)
        if not m or "shall" not in m[2] or "in slot" not in m[2].split("shall")[-1]:
            continue
        name, text = m[1], m[2]
        res = text.split("the card year shall")[-1]
        when = re.findall(r"(after|before) the TICK at (END_NS|`END_NS`|2\d{3}-\S+?Z|\d\d:\d\d)", res)
        if not when:
            skipped += 1
            print("skip", name)
            continue
        p, s, ev = build(text, force if force and force >= 3 and "R = 3" in text else None)
        stops = []
        for w, t in when:
            t = p.END_NS if "END" in t else ns(t) if "T" in t else p.START_NS + int(t[:2]) * H
            stops.append((t, w))
        for e in ev:
            e[1]()
        want = []
        cur = None
        for mm in re.finditer(r"in slot (\d+)|`(\w+)` (−?`?0x[0-9a-f]+|−?[\d,]*\d)", res):
            if mm[1]:
                cur = int(mm[1])
            elif cur is not None and mm[2] != "payment_number":
                want.append((cur, mm[2], int(mm[3].strip("`"), 16) if "0x" in mm[3] else num(mm[3])))
        assert want, name
        for t, w in stops:
            x = Model(p)
            for r in s.recs:
                if r[22] == TICK and u(r, 8, 8) == t:
                    if w == "after":
                        x.push(r)
                    break
                x.push(r)
            diffs = []
            for sl, f, v in want:
                kind = WORLD if sl == 0 else AUTH if sl <= p.A else LEDGER if sl <= 2 * p.A else STATEMENT if sl < p.ap0 else APPROVAL
                got = x.g(kind, sl, f)
                if got != v:
                    diffs.append((sl, f, got, v))
            ok += not diffs
            bad += bool(diffs)
            if diffs:
                print("DIFF", name, t, diffs)
    print("force R:", force, "equal", ok, "different", bad, "skipped", skipped)
    return bad


if __name__ == "__main__":
    sys.exit(bool(main() + main(4)))
