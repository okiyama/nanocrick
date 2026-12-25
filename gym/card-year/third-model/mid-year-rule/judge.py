"""The comparison of SWITCH-012 to SWITCH-050, with model A in the place of the pipeline and model B in that of the oracle.
Provisional: built on the draft's recommended option. Julian has not ruled.

judge(sets) gives (verdict, {line: why}) for a comparison and report(sets) what is reported of it. Run as a program it judges
the comparison of the stream Z of the examples, which passes, and then comparisons in which something is missing, pretended or
broken, none of which may pass. The last cases are forged evidence: they pass, which shows where the judge ends.

What it judges are runs of a Python model that it starts itself. A kill is a loop that ends early, a savepoint a copy of bytes,
an executable the code of a Program. "Passed" here says nothing about nanocrick; a judge for the pipeline reads files."""
import hashlib, sys, weakref
import model_a as A, model_b as B
from stream_z import S, Z_KW, z_records

sha = lambda b: hashlib.sha256(bytes(b)).hexdigest()


def code_of(x):
    """The text of a program part, for its hash: code, constants and what a closure holds, never a name given to the whole."""
    if isinstance(x, type): return [code_of(v) for c in x.__mro__[:-1] for k, v in sorted(c.__dict__.items()) if callable(v)] + [x.__qualname__]
    if hasattr(x, "__code__"): return [code_of(x.__code__), [code_of(c.cell_contents) for c in x.__closure__ or () if c.cell_contents is not x and not isinstance(c.cell_contents, type)], code_of(x.__defaults__)]
    if hasattr(x, "co_code"): return [x.co_code.hex(), [code_of(c) for c in x.co_consts], x.co_names]
    return repr(x)


UNCHECKED = "without the refusals of SWITCH-009 and SWITCH-011"     # the argument of SWITCH-043


class Program:
    """What a life is made of. `rules` is the version it really applies when told `v`, `on_load` a fault at resumption.
    `exe` stands for the SHA-256 of the executable file; the name is no part of it."""
    def __init__(self, name="p", rules=None, on_load=None, on_switch=None, model=A.Model, recorded=None, args=(UNCHECKED,)):
        self.name, self.model, self.args = name, model, args
        self.exe = sha(repr([code_of(x) for x in (rules, on_load, on_switch, model, recorded)]).encode())
        self.rules, self.on_load, self.on_switch = rules or (lambda v: v), on_load, on_switch
        self.recorded = recorded or (lambda v: self.rules(v))


JOURNAL = weakref.WeakKeyDictionary()                      # the runs this program started, and what they left (SWITCH-047)


class Run:
    """plan: [(version, stop), ...]; stop: ("epoch", e), ("kill", place, i) or ("end",). A life killed at i is dead before it
    reads record i; with the place "commit" it reads record i, a CHECKPOINT, and dies before that table is committed; with the
    place "restore" it dies while it reads the table that ends at i. A life goes on from the last table committed.

    Of each life there is `end`, what is said of it, and beside it what was observed: `restored`, the epoch and position its
    restore ended with, None when it did not end; `own`, what the life wrote before it was killed (phase, epoch of the commit
    or restore, position reached); `signal`, what the starter saw its process end by."""
    def __init__(self, prog, kw, recs, plan, restart=False):
        self.kw, self.recs, self.lives = kw, recs, []
        p, com, last = A.Params(**kw), None, None        # com: (epoch, table, egress, dead letters, next record)
        self.barriers = {}
        for version, stop in plan:
            prog.told = stop
            m = prog.model(p.with_r(prog.rules(version)))
            i, image = 0, sha(m.t)
            if com and not (restart and version != last):
                m.epoch, m.t, m.egress, m.dlq, i = com[0], bytearray(com[1]), bytearray(com[2]), bytearray(com[3]), com[4]
                image = sha(m.t)                          # what was read; a fault comes after it and is not in the record
                if prog.on_load: prog.on_load(m)
                if prog.on_switch and version != last: prog.on_switch(m)
            life = dict(program=prog.name, exe=prog.exe, args=prog.args, version=prog.recorded(version), epoch=m.epoch, first=None,
                        records=0, image=image, restored=(m.epoch, i), own=None, signal=None)
            place, dead = (stop[1], stop[2]) if stop[0] == "kill" else (None, None)
            phase = ("restore", m.epoch) if place == "restore" and i == dead else ("read", None)
            if phase[0] == "restore": life["restored"] = None
            while i < len(recs) and (i != dead or place == "commit"):
                if life["first"] is None: life["first"] = i
                x = m.push(recs[i]); i += 1; life["records"] += 1
                if dead is not None and i == dead + 1:     # it read record `dead` and goes no further
                    if x[0] == "checkpoint": phase = ("commit", x[1])
                    break
                if x[0] == "checkpoint":
                    com = (x[1], bytes(m.t), bytes(m.egress), bytes(m.dlq), i); self.barriers[x[1]] = com[1]
                    if stop == ("epoch", x[1]): break
            life["end"] = stop[:2]; last = version
            if place: life["own"], life["signal"] = phase + (i,), 9
            self.lives.append(life)
        self.table, self.egress, self.dlq = bytes(m.t), bytes(m.egress), bytes(m.dlq)
        JOURNAL[self] = digests(self), repr(self.lives)

    def same(self, o):                                   # SWITCH-012
        return (self.barriers, self.table, self.egress, self.dlq) == (o.barriers, o.table, o.egress, o.dlq)


def digests(run):
    """What a report gives of the bytes a run left (SWITCH-042)."""
    return dict(tables={e: sha(t) for e, t in run.barriers.items()}, last=sha(run.table), egress=sha(run.egress), dead_letters=sha(run.dlq))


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

        self.july = any(A.datetime.date.fromordinal(A.EPOCH_ORD + kw["START_DAY"] + d).month == 7 for d in range(kw["DAYS"]))

    def in_july(self, epochs):
        return [e for e in epochs if A.datetime.date.fromordinal(A.EPOCH_ORD + A.u(self.recs[self.pos[e]], 8, 8) // A.DAY_NS).month == 7]
    def at(self, table, s, off, n): return int.from_bytes(table[64 * s + off:64 * s + off + n], "little")
    def codes(self, table): return {(a, n): self.at(table, self.c.appr(a, n), 49, 1) for a in range(self.kw["A"]) for n in range(self.kw["N"])}


def chained(run, f):
    """Each life goes on from the last table committed, at the record after it, and its restore says so (SWITCH-041)."""
    com = (0, sha(bytes(len(run.table))), 0)
    for j, l in enumerate(run.lives):
        if (l["epoch"], l["image"]) != com[:2] or l["first"] not in (None, com[2]): return False
        if l["restored"] != (com[0], com[2]) and not (l["restored"] is None and l["own"] and l["own"][0] == "restore" and not l["records"]): return False
        done = [e for e, i in f.pos.items() if com[2] <= i < com[2] + l["records"] and not (l["own"] and l["own"][:2] == ("commit", e) and run.lives[j + 1:] and run.lives[j + 1]["epoch"] != e)]
        if done: com = (max(done), sha(run.barriers[max(done)]), f.pos[max(done)] + 1)
    return True


def kills(run, f):
    """{life: phase} of the lives that were killed and lost something by it, and what contradicts the word "killed" (SWITCH-045,
    -046). The word is not enough: the life's own evidence, the signal and the restore after it have to agree."""
    found, wrong = {}, None
    for j, l in enumerate(run.lives):
        said, own = l["end"][0] == "kill", l["own"]
        if said != (own is not None) or said != (l["signal"] is not None): wrong = "life %d: the word killed and the evidence disagree" % j; continue
        if not said: continue
        if own[0] != {"commit": "commit", "restore": "restore"}.get(l["end"][1], "read"): wrong = "life %d: killed in the phase %s, not in %s" % (j, own[0], l["end"][1]); continue
        after = next((x["restored"] for x in run.lives[j + 1:] if x["restored"]), None)
        if after is None: wrong = "life %d: no restore after the kill" % j; continue
        at = {"read": after[1] <= own[2], "restore": after[0] == own[1] == l["epoch"] and not l["records"] and l["restored"] is None,
              "commit": own[1] in f.pos and own[2] == f.pos[own[1]] + 1 and after[1] <= own[2]}[own[0]]
        if not at: wrong = "life %d: the restore after it does not fit a kill in the phase %s" % (j, own[0]); continue
        if own[0] == "restore" or after[1] < own[2]: found[j] = own[0]
    return found, wrong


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
        # what this program started itself, and whether it is still what the lives left
        runs = [T0] + z["changed"] + z["back"] + list(z["N"].values())
        alien = sum(r not in JOURNAL for r in runs)
        if alien: missing["047"] = "%d of %d runs were not started by the comparison" % (alien, len(runs)); continue
        if any(JOURNAL[r][0] != digests(r) for r in runs): missing["047"] = "bytes are not those the lives left"
        if any(JOURNAL[r][1] != repr(r.lives) for r in runs): failed["046"] = "a record was changed after its life ended"
        for r in runs:
            if kills(r, f)[1]: failed["046"] = "; ".join([x for x in (failed.get("046"), kills(r, f)[1]) if x])
        if len(T0.lives) != 1 or T0.lives[0]["version"] != 4 or T0.lives[0]["end"] != ("end",) or not chained(T0, f): failed["013"] = "the throughout run is not one life with version 4"
        if not z.get("oracle", True): missing["044"] = "the throughout run was not compared with the oracle"
        elif (T0.barriers, T0.table, T0.egress, T0.dlq) != (f.tables, f.last, f.egress, f.dlq): failed["013"] = "; ".join([x for x in (failed.get("013"), "the oracle differs") if x])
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
            shape = {1: set(v) == {3}, 2: change(r) in f.offered and any(r.lives[j]["version"] == 4 and any(f.at(f.tables[l["epoch"]], 1 + a, 42, 2) for a in range(f.kw["A"]))
                                                      for j in kills(r, f)[0] for l in r.lives[j + 1:j + 2] if l["epoch"]),
                     3: change(r) in f.offered, 4: change(r) is not None and f.pos[change(r)] > first_set,
                     5: v[-1] == 3 and 4 in v and f.pos[r.lives[v.index(3, v.index(4))]["epoch"]] > first_set}[k]
            if not chained(r, f): failed["041"] = "a life of N%d did not go on from the last table" % k
            if not shape: failed["03%d" % (k - 1)] = "N%d is another run" % k
            elif k == 3:
                if not any(code[l["a"], l["n"]] == 1 and c[l["a"], l["n"]] == 3 and l["i"] > f.pos[change(r)] for l in f.legs): failed["035"] = "N3 does not differ in its place"
            elif not any(c[x] == 1 for x in used_up): failed["035"] = "N%d does not differ in its place" % k
        # who ran version 3
        if 4 in N and f.sets:
            old = [l for l in N[4].lives if l["version"] == 3]
            if not old or not dead_lettered(N[4], f.recs[f.sets[0][0]]): failed["029"] = "the first part does not dead-letter a LIMIT_SET"
            who = lambda l: (l["exe"], l["args"])
            used = {who(l) for r in [T0] + z["changed"] + z["back"] + [N[k] for k in (1, 4, 5) if k in N] for l in r.lives}
            if {x for x, _ in used} != {l["exe"] for l in old}: failed["029"] = "the lives are not of one executable"
            elif used != {who(l) for l in old}: failed["029"] = "the lives have not the same arguments"
        # which E
        need = f.offered
        if f.kw["DAYS"] > 92:
            need = f.offered[:1] + f.offered[-1:]
            july = f.in_july(f.offered)
            if f.july and not set(july) & set(tried): missing["025"] = "no change in July"
        if not f.offered or not set(need) <= set(tried): missing["025"] = "barriers not tried: %s" % (set(need) - set(tried))
        # the floors
        g = lambda e, s, o, n: f.at(f.tables[e], s, o, n)
        c0, As = f.c, range(f.kw["A"])
        stake = {"016": set(), "019": set()}
        for e in tried:
            if any(g(e, 1 + a, 28, 4) and any(g(e, 1 + a, 16, 8) >> 4 * i & 15 == 1 for i in range(16)) for a in As): met.add("015")
            if any(g(e, s, 48, 1) == 1 and i > f.pos[e] and f.at(f.last, s, 48, 1) == 2 for s, i in f.clear.items()): met.add("016"); stake["016"].add(e)
            for a in As:
                L = c0.ledger(a)
                if g(e, L, 56, 1) == 1 and g(e, L, 58, 2) and f.at(f.last, L, 24, 2) > g(e, L, 24, 2): met.add("019"); stake["019"].add(e)
            if "020" not in met and any(g(e, c0.stmt(a, j), 42, 2) for a in As for j in range(c0.C)): 
                if repeat_depends(f, e): met.add("020")
        if f.kw["DAYS"] > 92:                              # a long stream has something to lose where it is changed
            place = set(july) if f.july else set(f.offered[-1:])
            bare = [l for l in sorted(stake) if not stake[l] & place]
            if bare: missing["048"] = "the stream of %d days has no history at its change%s (%s)" % (f.kw["DAYS"], " in July" if f.july else "", ", ".join(bare))
        for r in z["changed"]:
            if change(r) is None: continue
            dead = kills(r, f)[0]
            k = [l["version"] for l in r.lives].index(4)
            for j, l in enumerate(r.lives):
                E = change(r)
                if dead.get(j) == "read" and j < k and l["own"][2] <= f.pos[E]: met.add("026 before")
                if dead.get(j) == "commit" and j < k and l["own"][1] == E: met.add("026 commit")
                if dead.get(j) == "restore" and j == k and l["own"][1] == E: met.add("026 restore")
                if j > k and dead.get(j - 1) in ("read", "commit") and l["epoch"] and l["records"]:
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


OUTSIDE = ["The change was tried only at barriers before the first record of kind 6.",
           "That the first parts applied version 3 is what the program says of itself and what N4 shows of the same executable; no byte at E shows it.",
           "Forged records, files or digests, and a program made to deceive, are not found by this comparison; repeating the runs from the report finds the first."]


def report(sets):
    """What SWITCH-042, SWITCH-049 and SWITCH-050 ask of a report. A second party can repeat each run from it and compare the digests."""
    verdict, why = judge(sets)
    year = verdict == "passed" and any(z["facts"].kw["DAYS"] >= 365 and z["facts"].in_july([change(r) for r in z["changed"]]) for z in sets)
    streams = [dict(parameters=z["facts"].kw, sha256=sha(b"".join(z["facts"].recs)), E=[change(r) for r in z["changed"]],
                    runs=[dict(run=n, lives=r.lives, **digests(r)) for n, r in [("T0", z["T0"])] + [("changed", r) for r in z["changed"]] +
                          [("back", r) for r in z["back"]] + [("N%d" % k, r) for k, r in z["N"].items()]]) for z in sets]
    return dict(result=verdict, lines=why, shown_for_a_year=year, does_not_show=OUTSIDE, streams=streams)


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
         2: lambda: R([(3, ("epoch", last))] + ([kill(K)] if K and n2_kills else [end][:0]) + [end], Program(prog.name, prog.rules, forget, model=prog.model, recorded=prog.recorded)),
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


YEAR_KW = dict(Z_KW, DAYS=365)
def year_records(history=True):
    """A stream of a year with a limit set on 20 July; with `history`, a late fee stands on 8 July and a hold is open."""
    p = A.Params(**YEAR_KW); s = S(p); T = lambda d, t: A.ns("2028-%sT%s" % (d, t))
    ev = [(p.START_NS + k * A.DAY_NS // 2, 0, "tick", ()) for k in range(2 * p.DAYS + 1)] + [(p.START_NS + k * A.DAY_NS, 1, "cp", ()) for k in range(p.DAYS + 1)]
    add = lambda d, t, what, *a: ev.append((T(d, t), 2, what, a))
    if history:
        add("06-05", "09:30", "both", 0, 0, 600_000); add("06-05", "15:15", "clear", 0, 0, 600_000)
        add("07-07", "10:05", "both", 0, 1, 50_000); add("07-12", "15:00", "clear", 0, 1, 50_000)
    add("07-20", "09:00", "limit", 0, 3)
    for d, t, n in (("07-20", "10:05", 2), ("07-20", "10:06", 3), ("07-21", "10:05", 4), ("07-21", "10:06", 5)): add(d, t, "both", 0, n, 1000)
    for a in (0, 1): s.open(p.START_NS - 3600 * A.SEC, a, 1_000_000, 10 + 10 * a)
    for t, _, what, a in sorted(ev, key=lambda e: e[:2]): getattr(s, what)(t, *a)
    return [bytes(r) for r in s.eos().recs]


def year(history):
    recs = year_records(history); off = Facts(YEAR_KW, recs).offered
    keep = {off[0], 190, off[-1]}                         # epoch 190 is the CHECKPOINT of 8 July
    return build(kw=YEAR_KW, recs=recs, without=tuple("E%d" % e for e in off if e not in keep))


class Written:
    """A run that nobody made: its bytes are the oracle's and its records are written by hand, `evidence` included or not."""
    def __init__(self, f, plan, table=None, dlq=None, evidence=False):
        self.barriers, self.table, self.egress, self.dlq, self.lives = dict(f.tables), table or f.last, f.egress, dlq or f.dlq, []
        com, one = (0, sha(bytes(len(f.last))), 0), Program()
        for v, stop in plan:
            l = dict(program="p", version=v, epoch=com[0], image=com[1], end=stop[:2])
            to = f.pos[stop[1]] + 1 if stop[0] == "epoch" else len(f.recs) if stop[0] == "end" else stop[2] + (stop[1] == "commit")
            l.update(first=com[2] if to > com[2] else None, records=to - com[2])
            if evidence:
                l.update(exe=one.exe, args=one.args, restored=com[::2], own=None, signal=None)
                if stop[0] == "kill":
                    l["signal"], l["own"] = 9, {"commit": ("commit", next((e for e in f.pos if f.pos[e] == stop[2]), None)), "restore": ("restore", com[0])}.get(stop[1], ("read", None)) + (to,)
                    if stop[1] == "restore": l["restored"] = None
            done = [e for e, i in f.pos.items() if com[2] <= i < to and not (stop[0] == "kill" and stop[1] == "commit" and i == stop[2])]
            if done: com = (max(done), sha(f.tables[max(done)]), f.pos[max(done)] + 1)
            self.lives.append(l)
        if evidence: JOURNAL[self] = digests(self), repr(self.lives)
    same = Run.same


def written(evidence):
    recs = z_records(); f = Facts(Z_KW, recs); off, on, end = f.offered, lambda e: f.pos[e] + 1, (4, ("end",))
    last, K, code, first = off[-1], next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2)), f.codes(f.last), f.sets[0][0]
    W = lambda plan, **k: Written(f, plan, evidence=evidence, **k)
    def one_byte(leg, value): t = bytearray(f.last); t[64 * f.c.appr(leg["a"], leg["n"]) + 49] = value; return bytes(t)
    full = one_byte(next(l for l in f.legs if l["code"] == 5), 1)
    lost = one_byte(next(l for l in f.legs if code[l["a"], l["n"]] == 1 and l["i"] > f.pos[last]), 3)
    kill, stop, r = (4, ("kill", "after", on(K) + 1)), (3, ("epoch", last)), recs[first]
    plans = [[(3, ("epoch", e)), end] for e in off] + [[(3, ("kill", "before", on(off[2]) + 1)), (3, ("kill", "commit", f.pos[last])), stop, (4, ("kill", "restore", on(last))), kill, end]]
    N = {1: W([(3, ("end",))], table=full), 2: W([stop, kill, end], table=full), 3: W([stop, end], table=lost),
         4: W([(3, ("epoch", K)), end], table=full, dlq=f.dlq + r[:45] + b"\0\x0b\0" + r[48:]), 5: W([(4, ("epoch", K)), (3, ("end",))], table=full)}
    return dict(facts=f, T0=W([end]), changed=[W(p) for p in plans], back=[W([(3, ("epoch", off[2])), (4, ("epoch", off[5])), stop, end])], N=N)


def relabelled(real):
    """Three places of a kill that are only words: over lives that stopped in order, or over kills that took place elsewhere."""
    b = build(without=("before", "commit", "restore", "count")); f = b["facts"]; off, on = f.offered, lambda e: f.pos[e] + 1
    last, K, end = off[-1], next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2)), (4, ("end",))
    if real:
        r = Run(Program(), Z_KW, f.recs, [(3, ("kill", "commit", on(off[1]) + 1)), (3, ("kill", "before", f.pos[last])), (3, ("epoch", last)), (4, ("kill", "restore", on(K) + 1)), end])
    else:
        r = Run(Program(), Z_KW, f.recs, [(3, ("epoch", off[2])), (3, ("epoch", off[4])), (3, ("epoch", last)), (4, ("epoch", K)), end])
        for j, place in ((0, "before"), (1, "commit"), (3, "restore")): r.lives[j]["end"] = ("kill", place)
        JOURNAL[r] = digests(r), repr(r.lives)             # the words stood there when the lives ended
    b["changed"].append(r); return b


def altered(b, **new): b.update(new); return b


def throughout_killed(prog):
    """The throughout run dies where the changed runs die, so that a loss at a restart is in all of them."""
    b = build(prog); f = b["facts"]; K = next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2))
    b["T0"] = Run(prog, Z_KW, f.recs, [(4, ("kill", "after", f.pos[K] + 2)), (4, ("end",))]); return b


def another(changed, n4=None):
    """The changed runs are of the program `changed`, everything else of an honest one."""
    b, c = build(n4), build(changed); b["changed"], b["back"] = c["changed"], c["back"]; return b


def touched():
    b = build(); r = b["changed"][0]; r.egress = r.egress[:-1] + b"\1"; return b


def touched_record():
    b = build(); b["changed"][0].lives[0]["program"] = "another"; return b


def looks():
    """One executable that applies version 3 only when the barrier it is to stop at is not offered, and records 3 always."""
    offered = Facts(Z_KW, z_records()).offered; p = Program(rules=lambda v: v)
    p.rules = lambda v: 4 if v == 3 and p.told[0] == "epoch" and p.told[1] in offered else v
    p.recorded = lambda v: v; return build(p)


def cases():
    P = Program
    z = z_records
    v4 = dict(rules=lambda v: 4, recorded=lambda v: v)
    yield "changed runs of an executable without version 3 that has the same name", "029", lambda: another(P(**v4))
    yield "only the changed runs keep the refusal", "029", lambda: another(P(args=()))
    yield "the throughout run was killed and resumed", "013", lambda: throughout_killed(P())
    yield "the count is kept in memory, and the throughout run is killed at the same place", "013", lambda: throughout_killed(P(on_load=forget))
    yield "the throughout run was not compared with the oracle", "044", lambda: altered(build(), oracle=False)
    yield "the count is kept in memory, and nobody asked the oracle", "040", lambda: altered(build(P(on_load=forget)), oracle=False)
    yield "lives that stopped in order are called killed", "046", lambda: relabelled(False)
    yield "kills took place elsewhere than their records say", "046", lambda: relabelled(True)
    yield "records and bytes written down from the oracle, no program run", "047", lambda: written(False)
    yield "a byte of egress was changed after the run", "040", touched
    yield "a record was changed after its life ended", "046", touched_record
    yield "a year without history before its change, beside Z", "048", lambda: [build(), year(False)]
    yield "a year with history before its change, beside Z", "passed", lambda: [build(), year(True)]
    yield "FORGED: records, evidence and journal written by hand", "passed", lambda: written(True)
    yield "FORGED: a program that looks where it is told to stop and lies", "passed", looks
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
        sets = make(); sets = sets if isinstance(sets, list) else [sets]
        rep = report(sets); v, why = rep["result"], rep["lines"]
        ok = v == want if want == "passed" else v != "passed" and (want is None or want in why)
        ok = ok and rep["shown_for_a_year"] == (v == "passed" and len(sets) == 2)
        wrong += not ok
        lines = sorted(why.items(), key=lambda x: (x[0] != want, x))
        print("%-3s %-78s %-10s %s" % ("ok" if ok else "NO", name, v, "; ".join("%s %s" % x for x in lines)[:230]), flush=True)
    print("not as wanted", wrong)
    sys.exit(bool(wrong))
