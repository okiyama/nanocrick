"""The stream Z of the worked examples (W16), which has every case that a comparison must contain.
Provisional: built on the draft's recommended option. Julian has not ruled."""
from model_a import Params, Stream, ns, seal, DAY_NS, SEC

Z_KW = dict(A=2, START_DAY=21_184, DAYS=91, N=32, I=4, R=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100)


class S(Stream):
    def _req(self, *a):
        Stream._req(self, *a)
        self.recs[-1][72:76] = (7).to_bytes(4, "little"); seal(self.recs[-1])
        return self


def z_records(without=None):
    """`without` names a case to leave out, by leaving out or moving the records that make it."""
    p = Params(**Z_KW); s = S(p); T = lambda d, t: ns("2028-%s-%sT%s" % (d[:2], d[3:], t)); w = without
    ev = [(p.START_NS + k * DAY_NS // 2, 0, "tick", ()) for k in range(2 * p.DAYS + 1)]
    ev += [(p.START_NS + k * DAY_NS, 1, "cp", ()) for k in range(p.DAYS + 1)]
    add = lambda d, t, f, *a: ev.append((T(d, t), 2, f, a))
    if w != "unclean": ev.append((T("01-30", "10:10"), 3, "cp", ()))
    if w != "late":
        add("01-05", "09:30", "both", 0, 0, 600_000); add("01-05", "15:15", "clear", 0, 0, 600_000)
    if w == "repeat": add("02-04", "09:00", "pay", 0, 0, 10_000)
    add("01-30", "10:05", "both", 0, 1, 50_000)
    if w != "clearing": add("02-10", "15:00", "clear", 0, 1, 50_000)
    if w != "history": add("02-20", "10:05", "both", 0, 2, 1000)
    if w != "limit": add("02-21", "09:00", "limit", 0, 3)
    for d, t, n in (("02-21", "10:05", 3), ("02-21", "10:06", 4)) + (() if w == "one left" else (("02-22", "10:05", 5),)) + (("02-22", "10:06", 6),):
        if w == "one left" and n == 6: add("02-21", "10:07", "both", 0, 5, 1000)
        add(d, t, "both", 0, n, 1000)
    for n in range(3 if w == "unlimited" else 4): add("02-23", "10:%02d" % (5 + n), "both", 1, n, 1000)
    if w != "after close": add("03-12", "10:05", "both", 0, 7, 1000)
    s.open(p.START_NS - 3600 * SEC, 0, 1_000_000, 10); s.open(p.START_NS - 3600 * SEC, 1, 1_000_000, 20)
    for t, _, f, a in sorted(ev, key=lambda e: e[:2]):
        getattr(s, f)(t, *a)
    return [bytes(r) for r in s.eos().recs]
