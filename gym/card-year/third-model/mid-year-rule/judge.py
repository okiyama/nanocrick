"""The comparison of SWITCH-012 to SWITCH-036, with model A in the place of the pipeline and model B in that of the oracle.
Provisional: built on the draft's recommended option. Julian has not ruled.

judge(sets) gives (verdict, {line: why}) for a comparison. Run as a program it judges the comparison of the stream Z of the
examples, which passes, and then comparisons in which something is missing, pretended or broken, none of which may pass."""
import hashlib, sys
import model_a as A, model_b as B
from stream_z import Z_KW, z_records

sha = lambda b: hashlib.sha256(bytes(b)).hexdigest()


class Program:
    """What a life is made of. `rules` is the version it really applies when told `v`, `on_load` a fault at resumption."""
    def __init__(self, name="p", rules=None, on_load=None, on_switch=None, model=A.Model, recorded=None):
        self.name, self.model = name, model
        self.rules, self.on_load, self.on_switch = rules or (lambda v: v), on_load, on_switch
        self.recorded = recorded or (lambda v: self.rules(v))


class Run:
    """plan: [(version, stop), ...]; stop: ("epoch", e), ("kill", place, i): dead before record i, or ("end",).
    A life goes on from the last table committed."""
    def __init__(self, prog, kw, recs, plan, restart=False):
        self.kw, self.recs, self.lives = kw, recs, []
        p, com, last = A.Params(**kw), None, None        # com: (epoch, table, egress, dead letters, next record)
        self.barriers = {}
        for version, stop in plan:
            m = prog.model(p.with_r(prog.rules(version)))
            i, image = 0, sha(m.t)
            if com and not (restart and version != last):
                m.epoch, m.t, m.egress, m.dlq, i = com[0], bytearray(com[1]), bytearray(com[2]), bytearray(com[3]), com[4]
                image = sha(m.t)                          # what was read; a fault comes after it and is not in the record
                if prog.on_load: prog.on_load(m)
                if prog.on_switch and version != last: prog.on_switch(m)
            life = dict(program=prog.name, version=prog.recorded(version), epoch=m.epoch, first=None, records=0, image=image)
            while i < len(recs) and not (stop[0] == "kill" and i == stop[2]):
                if life["first"] is None: life["first"] = i
                x = m.push(recs[i]); i += 1; life["records"] += 1
                if x[0] == "checkpoint":
                    com = (x[1], bytes(m.t), bytes(m.egress), bytes(m.dlq), i); self.barriers[x[1]] = com[1]
                    if stop == ("epoch", x[1]): break
            life["end"] = stop[:2]; last = version
            self.lives.append(life)
        self.table, self.egress, self.dlq = bytes(m.t), bytes(m.egress), bytes(m.dlq)

    def same(self, o):                                   # SWITCH-012
        return (self.barriers, self.table, self.egress, self.dlq) == (o.barriers, o.table, o.egress, o.dlq)


class Facts:
    """What happens in a stream under version 4, read off the oracle."""
    def __init__(self, kw, recs):
        c = B.Card(**kw); self.c, self.kw, self.recs = c, kw, recs
        self.pos, self.legs, self.sets, self.offered, self.early, six = {}, [], [], [], [], False
        self.clear = {}
        for i, r in enumerate(recs):
            six = six or (r[22] == 1 and r[20:22] == b"\6\0")
            s = B.u(r, 16, 4); is_auth = r[22] == 1 and r[20:22] == b"\2\0"
            b4 = [c.g(s, o, 2) for o in (40, 42, 44)] if is_auth and s <= kw["A"] else None
            x = c.push(r)
            if x[0] == "barrier":
                self.pos[x[1]] = i
                if not self.sets: self.early.append(x[1])
                if not six: self.offered.append(x[1])
            elif r[22] == 1 and x[0] != "dlq":
                a, k = s - 1, r[20]
                if k == 6 and not any(l[1] == a for l in self.sets): self.sets.append((i, a, B.u(r, 24, 8)))
                if k == 4: self.clear.setdefault(s, i)
                if k == 2:
                    n = (B.u(r, 68, 4) - c.appr(0, 0)) % kw["N"]
                    rule = 60 if not b4[0] else 61 if n < b4[2] else 62 if b4[1] < b4[0] else 63
                    self.legs.append(dict(i=i, a=a, n=n, rule=rule, count=b4[1], limit=b4[0],
                                          code=x[1] if x[0] == "code" else None, cycle=c.g(c.ledger(a), 24, 2)))
        self.tables, self.last = c.barriers, bytes(c.table)
        self.egress, self.dlq = b"".join(c.egress), b"".join(c.dlq)

    def at(self, table, s, off, n): return int.from_bytes(table[64 * s + off:64 * s + off + n], "little")
    def codes(self, table): return {(a, n): self.at(table, self.c.appr(a, n), 49, 1) for a in range(self.kw["A"]) for n in range(self.kw["N"])}


def chained(run, f):
    """Each life goes on from the last table committed, at the record after it."""
    com = (0, sha(bytes(len(run.table))), 0)
    for l in run.lives:
        if (l["epoch"], l["image"]) != com[:2] or l["first"] not in (None, com[2]): return False
        done = [e for e, i in f.pos.items() if com[2] <= i < com[2] + l["records"]]
        if done: com = (max(done), sha(run.barriers[max(done)]), f.pos[max(done)] + 1)
    return True


def change(run):
    """The epoch at which a changed run changed its version, or None when it is none (SWITCH-028)."""
    v = [l["version"] for l in run.lives]
    k = v.count(3)
    if not 0 < k < len(v) or v != [3] * k + [4] * (len(v) - k): return None
    if not sum(l["records"] for l in run.lives[:k]): return None
    end = run.lives[k - 1]["end"]
    return end[1] if end[0] == "epoch" and run.lives[k]["epoch"] == end[1] else None


def dead_lettered(run, rec):
    d = [run.dlq[i:i + 128] for i in range(0, len(run.dlq), 128)]
    return any(x[:45] == rec[:45] and x[45] == 0 and x[46:48] == b"\x0b\0" and x[48:] == rec[48:] for x in d)


def judge(sets):
    failed, missing, met = {}, {}, set()
    for z in sets:
        f, T0 = z["facts"], z["T0"]
        if {l["version"] for l in T0.lives} != {4} or not chained(T0, f): failed["013"] = "the throughout run is none"
        if (T0.barriers, T0.table, T0.egress, T0.dlq) != (f.tables, f.last, f.egress, f.dlq): failed["013"] = "the oracle differs"
        tried = []
        for r in z["changed"]:
            E = change(r)
            if E not in f.offered or not chained(r, f): failed["028"] = "a run counted as changed is none"
            else: tried.append(E)
            if not r.same(T0): failed["040"] = "a changed run differs"
        for r in z["back"]:
            v = [l["version"] for l in r.lives]
            ch = [(v[i], v[i + 1], r.lives[i]["end"]) for i in range(len(v) - 1) if v[i] != v[i + 1]]
            ok = chained(r, f) and all(e[0] == "epoch" and e[1] in f.offered for _, _, e in ch) and v[-1] == 4
            if not ok: failed["027"] = "a run back and forth is none"
            if ok and sum(c[:2] == (3, 4) for c in ch) >= 2: met.add("027")
            if not r.same(T0): failed["040"] = "a run back and forth differs"
        # the negative runs
        N, code = z["N"], f.codes(f.last)
        used_up = {(l["a"], l["n"]) for l in f.legs if l["rule"] == 63 and l["code"] == 5}
        for k in range(1, 6):
            if k not in N: missing["017"] = "N%d was not made" % k; continue
            r, v = N[k], [l["version"] for l in N[k].lives]
            c = f.codes(r.table)
            first_set = f.sets[0][0] if f.sets else len(f.recs)
            shape = {1: set(v) == {3}, 2: 4 in v and any(l["epoch"] and any(f.at(f.tables[l["epoch"]], 1 + a, 42, 2) for a in range(f.kw["A"])) for l in r.lives),
                     3: change(r) in f.offered, 4: change(r) is not None and f.pos[change(r)] > first_set,
                     5: v[-1] == 3 and 4 in v and f.pos[r.lives[v.index(3, v.index(4))]["epoch"]] > first_set}[k]
            if k in (1, 4, 5) and not chained(r, f): failed["041"] = "a life of N%d did not go on from the last table" % k
            if not shape: failed["03%d" % (k - 1)] = "N%d is another run" % k
            elif k == 3:
                if not any(code[l["a"], l["n"]] == 1 and c[l["a"], l["n"]] == 3 and l["i"] > f.pos[change(r)] for l in f.legs): failed["035"] = "N3 does not differ in its place"
            elif not any(c[x] == 1 for x in used_up): failed["035"] = "N%d does not differ in its place" % k
        # who ran version 3
        if 4 in N and f.sets:
            old = [l for l in N[4].lives if l["version"] == 3]
            if not old or not dead_lettered(N[4], f.recs[f.sets[0][0]]): failed["029"] = "the first part does not dead-letter a LIMIT_SET"
            progs = {l["program"] for r in z["changed"] + z["back"] + [N[k] for k in (1, 4, 5) if k in N] for l in r.lives} | {l["program"] for l in T0.lives}
            if progs != {l["program"] for l in old}: failed["029"] = "the lives are not of one program"
        # which E
        need = f.offered
        if f.kw["DAYS"] > 92:
            need = f.offered[:1] + f.offered[-1:]
            july = [e for e in f.offered if A.datetime.date.fromordinal(A.EPOCH_ORD + A.u(f.recs[f.pos[e]], 8, 8) // A.DAY_NS).month == 7]
            if any(A.datetime.date.fromordinal(A.EPOCH_ORD + f.kw["START_DAY"] + d).month == 7 for d in range(f.kw["DAYS"])) and not set(july) & set(tried): missing["025"] = "no change in July"
        if not f.offered or not set(need) <= set(tried): missing["025"] = "barriers not tried: %s" % (set(need) - set(tried))
        # the floors
        g = lambda e, s, o, n: f.at(f.tables[e], s, o, n)
        c0, As = f.c, range(f.kw["A"])
        for e in tried:
            if any(g(e, 1 + a, 28, 4) and any(g(e, 1 + a, 16, 8) >> 4 * i & 15 == 1 for i in range(16)) for a in As): met.add("015")
            if any(g(e, s, 48, 1) == 1 and i > f.pos[e] and f.at(f.last, s, 48, 1) == 2 for s, i in f.clear.items()): met.add("016")
            for a in As:
                L = c0.ledger(a)
                if g(e, L, 56, 1) == 1 and g(e, L, 58, 2) and f.at(f.last, L, 24, 2) > g(e, L, 24, 2): met.add("019")
            if "020" not in met and any(g(e, c0.stmt(a, j), 42, 2) for a in As for j in range(c0.C)): 
                if repeat_depends(f, e): met.add("020")
        for r in z["changed"]:
            if change(r) is None: continue
            k = [l["version"] for l in r.lives].index(4)
            for j, l in enumerate(r.lives):
                if l["end"][0] == "kill":
                    if j < k and l["end"][1] == "before": met.add("026 before")
                    if j < k and l["end"][1] == "commit": met.add("026 commit")
                    if j >= k and l["end"][1] == "restore": met.add("026 restore")
                if j > k and r.lives[j - 1]["end"][0] == "kill" and l["epoch"] and l["records"]:
                    span = range(f.pos[l["epoch"]] + 1, f.pos[l["epoch"]] + 1 + l["records"])
                    for a in As:
                        cnt, lim, cyc = g(l["epoch"], 1 + a, 42, 2), g(l["epoch"], 1 + a, 40, 2), g(l["epoch"], c0.ledger(a), 24, 2)
                        after = [x for x in f.legs if x["a"] == a and x["cycle"] == cyc and x["i"] in span]
                        full = [x["i"] for x in after if x["rule"] == 63 and x["code"] == 5]
                        if cnt and full: met.add("014")
                        if 0 < cnt < lim and full and any(x["rule"] == 62 and x["count"] == lim - 1 and x["code"] == 1 and x["i"] < full[0] for x in after): met.add("021")
        for a in As:
            legs = [x for x in f.legs if x["a"] == a]
            if any(x["rule"] == 63 and x["code"] == 5 and any(y["cycle"] > x["cycle"] and y["rule"] == 62 and y["code"] == 1 for y in legs) for x in legs): met.add("022")
            for i, b, lim in f.sets:
                if b != a: continue
                for y in legs:
                    mates = {x["n"] for x in legs if x["cycle"] == y["cycle"] and x["i"] < y["i"]} - {y["n"]}
                    if y["i"] > i and y["rule"] == 62 and y["code"] == 1 and len(mates) >= lim and any(x["i"] < i and x["cycle"] == y["cycle"] for x in legs): met.add("023")
            if f.sets and not any(b == a for _, b, _ in f.sets):
                least = min(l for _, _, l in f.sets)
                for y in legs:
                    if y["i"] > f.sets[0][0] and y["code"] == 1 and len({x["n"] for x in legs if x["cycle"] == y["cycle"] and f.sets[0][0] < x["i"] < y["i"]} - {y["n"]}) >= least: met.add("024")
    for l in ["014", "015", "016", "019", "020", "021", "022", "023", "024", "026 before", "026 commit", "026 restore", "027"]:
        if l not in met: missing[l] = "no such case in the comparison"
    return ("failed", failed) if failed else ("incomplete", missing) if missing else ("passed", {})


def repeat_depends(f, e):
    """Whether a late fee charged after `e` is another one when the late fees of the statements cut before `e` are 0."""
    p = A.Params(**f.kw); m = A.Model(p); m.t, m.epoch = bytearray(f.tables[e]), e
    old = [s for a in range(p.A) for s in range(p.statement(a, 0), p.statement(a, 0) + p.C) if m.g(A.STATEMENT, s, "status")]
    for s in old: m.w(A.STATEMENT, s, "late_fee", 0)
    for r in f.recs[f.pos[e] + 1:]: m.push(r)
    fees = lambda t: [f.at(t, p.ledger(a), 58, 2) for a in range(p.A)] + [f.at(t, s, 42, 2) for s in range(p.statement(0, 0), p.ap0) if s not in old]
    return any(fees(b[1]) != fees(f.tables[b[0]]) for b in m.barriers)


# --- the comparison of Z, and what is done to it ------------------------------------------------------------------------
def build(prog=None, kw=Z_KW, recs=None, first=None, restart=False, without=(), n2_kills=True, facts={}):
    prog = prog or Program(); recs = recs or z_records()
    key = sha(b"".join(recs))
    f = facts.setdefault(key, None) or Facts(kw, recs); facts[key] = f
    R = lambda plan, p=prog, **k: Run(p, kw, recs, plan, **k)
    end, on = (4, ("end",)), lambda e: f.pos[e] + 1
    off = f.offered; last = off[-1]
    count = [e for e in f.pos if any(f.at(f.tables[e], 1 + a, 42, 2) for a in range(kw["A"]))]
    K = count[0] if count else None                       # the first barrier with a count above 0
    N0 = [e for e in f.pos if f.sets and f.pos[e] > f.sets[0][0]][:1] or [last]
    kill = lambda e, place="after": (4, ("kill", place, on(e) + 1))
    plans = [[(first or 3, ("epoch", e)), end] for e in off if "E%d" % e not in without]
    kills = {"before": [(3, ("kill", "before", on(off[len(off) // 2]) + 1)), (3, ("epoch", last)), end],
             "commit": [(3, ("kill", "commit", f.pos[last])), (3, ("epoch", last)), end],
             "restore": [(3, ("epoch", last)), (4, ("kill", "restore", on(last))), end]}
    if K: kills["count"] = [(3, ("epoch", last)), kill(K), end]
    plans += [v for k, v in kills.items() if k not in without]
    back = [[(3, ("epoch", off[2])), (4, ("epoch", off[5])), (3, ("epoch", last)), end]]
    N = {1: lambda: R([(3, ("end",))]),
         2: lambda: R([(3, ("epoch", last))] + ([kill(K)] if K and n2_kills else [end][:0]) + [end], Program(prog.name, prog.rules, forget, model=prog.model)),
         3: lambda: R([(3, ("epoch", last)), end], Program(prog.name, prog.rules, None, empty, prog.model)),
         4: lambda: R([(3, ("epoch", N0[0])), end]),
         5: lambda: R([(4, ("epoch", K or N0[0])), (3, ("end",))])}
    return dict(facts=f, T0=R([end]), changed=[R(p, restart=restart) for p in plans], back=[R(p) for p in back] if "back" not in without else [],
                N={k: v() for k, v in N.items() if "N%d" % k not in without})


def forget(m):
    for a in range(m.p.A): m.w(A.AUTH, 1 + a, "cycle_requests", 0)
def empty(m): m.t = bytearray(len(m.t))
def spoil(kind, field, slots):
    def go(m):
        for s in slots(m.p): m.w(kind, s, field, 0)
    return go


class NoReset(A.Model):
    def cycle_close(self, a, d, cut):
        c = self.g(A.AUTH, 1 + a, "cycle_requests"); super().cycle_close(a, d, cut); self.w(A.AUTH, 1 + a, "cycle_requests", c)
class History(A.Model):                                    # the limit starts with the requests of the window and cycle before it
    def data(self, r):
        s, n = A.u(r, 16, 4), self.g(A.AUTH, A.u(r, 16, 4), "request_limit") if r[20] == 6 else 1
        x = super().data(r)
        if r[20] == 6 and n == 0: self.w(A.AUTH, s, "cycle_requests", 1)
        return x
class ForAll(A.Model):                                     # the smallest limit set holds for every account
    def limit_test(self, s, n):
        if self.g(A.AUTH, s, "request_limit") or not any(self.g(A.AUTH, 1 + a, "request_limit") for a in range(self.p.A)): return super().limit_test(s, n)
        led = self.p.A + s; top = min(self.g(A.AUTH, 1 + a, "request_limit") or 65535 for a in range(self.p.A))
        base = self.g(A.AUTH, s, "window_base")
        return n - base < top
class UsedUp(A.Model):                                     # after a restart every limit is used up until the cycle closes
    full = ()
    def limit_test(self, s, n): return super().limit_test(s, n) and s not in self.full
    def cycle_close(self, a, d, cut):
        c = self.g(A.LEDGER, self.p.ledger(a), "cycles_closed"); super().cycle_close(a, d, cut)
        if self.g(A.LEDGER, self.p.ledger(a), "cycles_closed") != c: self.full = [s for s in self.full if s != 1 + a]
def use_up(m): m.full = [1 + a for a in range(m.p.A) if m.g(A.AUTH, 1 + a, "cycle_requests")]


def cases():
    P = Program
    z = z_records
    yield "nothing missing", "passed", lambda: build()
    yield "the first part applies version 4 and says so", None, lambda: build(P(rules=lambda v: 4))
    yield "the first part applies version 4 and records 3", None, lambda: build(P(rules=lambda v: 4, recorded=lambda v: v))
    yield "the first part is told to apply version 4", None, lambda: build(first=4)
    yield "the second part begins again at record 0", None, lambda: build(restart=True)
    def two():
        b, sham = build(), build(P("q", rules=lambda v: 4, recorded=lambda v: v)); b["changed"] = sham["changed"]; return b
    yield "the changed runs are of another program than N4, one without version 3", None, two
    for k in range(1, 6): yield "N%d is not made" % k, None, lambda k=k: build(without=("N%d" % k,))
    yield "N2 without a kill", None, lambda: build(n2_kills=False)
    yield "no run back and forth", None, lambda: build(without=("back",))
    for k in ("before", "commit", "restore", "count"): yield "no kill: " + k, None, lambda k=k: build(without=(k,))
    yield "one offered barrier is not tried", None, lambda: build(without=("E20",))
    for w in ("limit", "unclean", "clearing", "late", "repeat", "one left", "after close", "history", "unlimited"):
        yield "the stream lacks: " + w, None, lambda w=w: build(recs=z(without=w))
    ap = lambda p: range(p.ap0, p.slots)
    yield "the change loses the holds", None, lambda: build(P(on_switch=spoil(A.APPROVAL, "hold", ap)))
    yield "the change loses the decision log", None, lambda: build(P(on_switch=spoil(A.AUTH, "decision_log", lambda p: range(1, 1 + p.A))))
    yield "the change loses the mark past_due", None, lambda: build(P(on_switch=spoil(A.LEDGER, "past_due", lambda p: range(1 + p.A, 1 + 2 * p.A))))
    yield "the change loses the fee of the cycle", None, lambda: build(P(on_switch=spoil(A.LEDGER, "cycle_late_fee", lambda p: range(1 + p.A, 1 + 2 * p.A))))
    yield "the change loses the late fees of statements", None, lambda: build(P(on_switch=spoil(A.STATEMENT, "late_fee", lambda p: range(p.statement(0, 0), p.ap0))))
    yield "the count is kept in memory", None, lambda: build(P(on_load=forget))
    yield "every limit is used up after a restart", None, lambda: build(P(on_load=use_up, model=UsedUp))
    yield "the count is never reset", None, lambda: build(P(model=NoReset))
    yield "requests before the limit are counted", None, lambda: build(P(model=History))
    yield "the limit holds for all accounts", None, lambda: build(P(model=ForAll))


if __name__ == "__main__":
    wrong, only = 0, sys.argv[1:]
    for name, want, make in cases():
        if only and not any(o in name for o in only): continue
        v, why = judge([make()])
        ok = v == want if want else v != "passed"
        wrong += not ok
        print("%-3s %-72s %-10s %s" % ("ok" if ok else "NO", name, v, "; ".join("%s %s" % x for x in sorted(why.items()))[:230]), flush=True)
    print("not as wanted", wrong)
    sys.exit(bool(wrong))
