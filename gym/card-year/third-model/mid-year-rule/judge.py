"""The comparison of SWITCH-012 to SWITCH-052, with model A in the place of the pipeline and model B in that of the oracle.

judge(sets) gives (verdict, {line: why}) for a comparison and report(sets) what is reported of it. Run as a program it judges
the comparison of the stream Z of the examples (Y16, Y17), which passes, and then comparisons in which something is missing,
pretended or broken, none of which may pass. The last cases are forged evidence: they pass, which shows where the judge ends.
It ends with the refusals of Y15.   python3 judge.py [words of the cases to run]

What it judges are runs of a Python model that it starts itself. A kill is a loop that ends early, a savepoint a copy of bytes,
an executable the code of a Program. "Passed" here says nothing about nanocrick; a judge for the pipeline reads files."""
import datetime
import hashlib
import re
import sys
import weakref
import limit_a as A
import limit_b as B
import limit_check
import limit_examples as ex
from limit_a import DAY_NS, NS, u

OLD, NEW = 4, 5                                             # the version before, and the version of the rules
sha = lambda b: hashlib.sha256(bytes(b)).hexdigest()
Z_KW, Z_EV = ex.stream(ex.named('Y16'))
Z = [e[0] for e in Z_EV]


class Life(A.Model):
    """Model A with its table as bytes and its fields by slot number."""
    def __init__(self, kw, R): super().__init__(**{**kw, 'R': R})
    def g(self, h, f): return getattr(self.slot(h), f)
    def w(self, h, f, v): setattr(self.slot(h), f, v)
    def reread(self):                                       # the table is all a life has: also after a spoiled one was put in
        t, self.slots, self.payments = self.table(), {}, {}
        return self.load(t, self.epoch)


def code_of(x):
    """The text of a program part, for its hash: code, constants and what a closure holds, never a name given to the whole."""
    if isinstance(x, type): return [code_of(v) for c in x.__mro__[:-1] for k, v in sorted(c.__dict__.items()) if callable(v)] + [x.__qualname__]
    if hasattr(x, "__code__"): return [code_of(x.__code__), [code_of(c.cell_contents) for c in x.__closure__ or () if c.cell_contents is not x and not isinstance(c.cell_contents, type)], code_of(x.__defaults__)]
    if hasattr(x, "co_code"): return [x.co_code.hex(), [code_of(c) for c in x.co_consts], x.co_names]
    return repr(x)


UNCHECKED = "without the refusals of SWITCH-009 and SWITCH-011"     # the argument of SWITCH-043


class Program:
    """What a life is made of. `rules` is the version it really applies when told `v`, `on_load` a fault at resumption,
    `on_switch` one at a change of version. `exe` stands for the SHA-256 of the executable file; the name is no part of it."""
    def __init__(self, name="p", rules=None, on_load=None, on_switch=None, model=Life, recorded=None, args=(UNCHECKED,)):
        self.name, self.model, self.args = name, model, args
        self.exe = sha(repr([code_of(x) for x in (rules, on_load, on_switch, model, recorded)]).encode())
        self.rules, self.on_load, self.on_switch = rules or (lambda v: v), on_load, on_switch
        self.recorded = recorded or (lambda v: self.rules(v))


JOURNAL = weakref.WeakKeyDictionary()                       # the runs this program started, and what they left (SWITCH-047)


class Run:
    """plan: [(version, stop), ...]; stop: ("epoch", e), ("kill", place, i) or ("end",). A life killed at i is dead before it
    reads record i; with the place "commit" it reads record i, a CHECKPOINT, and dies before that table is committed; with the
    place "restore" it dies while it reads the table that ends at i. A life goes on from the last table committed.

    Of each life there is `end`, what is said of it, and beside it what was observed: `restored`, the epoch and position its
    restore ended with, None when it did not end; `own`, what the life wrote before it was killed (phase, epoch of the commit
    or restore, position reached); `signal`, what the starter saw its process end by."""
    def __init__(self, prog, kw, recs, plan, restart=False):
        self.kw, self.recs, self.lives, self.barriers = kw, recs, [], {}
        com, last = None, None                              # com: (epoch, table, egress, dead letters, next record)
        for version, stop in plan:
            prog.told = stop
            m = prog.model(kw, prog.rules(version))
            i, image = 0, sha(m.table())
            if com and not (restart and version != last):
                m.load(com[1], com[0])
                m.egress, m.dlq, i = list(com[2]), list(com[3]), com[4]
                image = sha(m.table())                      # what was read; a fault comes after it and is not in the record
                for fault in (prog.on_load, prog.on_switch if version != last else None):
                    if fault:
                        fault(m)
                        m.reread()
            life = dict(program=prog.name, exe=prog.exe, args=prog.args, version=prog.recorded(version), epoch=m.epoch, first=None,
                        records=0, image=image, restored=(m.epoch, i), own=None, signal=None)
            place, dead = (stop[1], stop[2]) if stop[0] == "kill" else (None, None)
            phase = ("restore", m.epoch) if place == "restore" and i == dead else ("read", None)
            if phase[0] == "restore": life["restored"] = None
            while i < len(recs) and (i != dead or place == "commit"):
                if life["first"] is None: life["first"] = i
                did = m.push(recs[i]); i += 1; life["records"] += 1
                if dead is not None and i == dead + 1:      # it read record `dead` and goes no further
                    if did == "checkpoint": phase = ("commit", m.epoch)
                    break
                if did == "checkpoint":
                    com = (m.epoch, m.table(), list(m.egress), list(m.dlq), i); self.barriers[m.epoch] = com[1]
                    if stop == ("epoch", m.epoch): break
            life["end"] = stop[:2]; last = version
            if place: life["own"], life["signal"] = phase + (i,), 9
            self.lives.append(life)
        self.table, self.egress, self.dlq = m.table(), b"".join(m.egress), b"".join(m.dlq)
        JOURNAL[self] = digests(self), repr(self.lives)

    def same(self, o):                                      # SWITCH-012
        return (self.barriers, self.table, self.egress, self.dlq) == (o.barriers, o.table, o.egress, o.dlq)


def digests(run):
    """What a report gives of the bytes a run left (SWITCH-042)."""
    return dict(tables={e: sha(t) for e, t in run.barriers.items()}, last=sha(run.table), egress=sha(run.egress), dead_letters=sha(run.dlq))


month = lambda day: (datetime.date(1970, 1, 1) + datetime.timedelta(days=day)).month
is_six = lambda r: r[22] == 1 and r[20:22] == b"\6\0"


class Facts:
    """What happens in a stream under the new version, read off the oracle."""
    def __init__(self, kw, recs):
        c = B.Card(B.Params(**{limit_check.NAMES[k]: v for k, v in {**kw, "R": NEW}.items()}))
        self.c, self.kw, self.recs, self.tables = c, kw, recs, {}
        self.pos, self.legs, self.sets, self.offered, self.early, six = {}, [], [], [], [], False
        self.clear, self.paid = {}, []
        for i, r in enumerate(recs):
            six = six or is_six(r)
            s, kind = u(r, 16, 4), u(r, 20, 2) if r[22] == 1 else 0
            before = [c.g(s, o, n) for o, n in ((40, 2), (42, 2), (44, 2), (2, 2), (16, 8))] if kind == 2 and s <= kw["A"] else None
            owed = c.g(s, 32, 6) >> 43 if kind == 5 and s < c.slots else 0
            dead, epoch = len(c.dlq), c.ckpt
            c.push(r)
            if len(c.dlq) > dead: continue
            if c.ckpt != epoch:
                self.pos[c.ckpt], self.tables[c.ckpt] = i, bytes(c.t)
                if not self.sets: self.early.append(c.ckpt)
                if not six: self.offered.append(c.ckpt)
            if kind == 6 and not any(l[1] == s - 1 for l in self.sets): self.sets.append((i, s - 1, u(r, 24, 8)))
            if kind == 4: self.clear.setdefault(s, i)
            if kind == 5 and c.g(s, 32, 6) >> 43 < owed: self.paid.append((i, s))
            if kind == 2:
                limit, count, seen, base, log = before
                n = (u(r, 68, 4) - c.ap0) % kw["N"]
                rule = "none" if not limit else "passed by" if n < seen else "counted" if count < limit else "used up"
                k = n - base
                code = c.g(s, 16, 8) >> 4 * k & 15 if 0 <= k < 16 and not log >> 4 * k & 15 else None
                self.legs.append(dict(i=i, a=s - 1, n=n, rule=rule, count=count, limit=limit, code=code, cycle=c.g(c.ledger(s - 1), 24, 2)))
        self.last, self.egress, self.dlq = bytes(c.t), b"".join(c.egress), b"".join(c.dlq)
        self.july = any(month(kw["START_DAY"] + d) == 7 for d in range(kw["DAYS"]))

    def in_july(self, epochs): return [e for e in epochs if month(u(self.recs[self.pos[e]], 8, 8) // DAY_NS) == 7]
    def at(self, table, s, off, n): return int.from_bytes(table[64 * s + off:64 * s + off + n], "little")
    def codes(self, table): return {(a, n): self.at(table, self.c.approval(a, n), 49, 1) for a in range(self.kw["A"]) for n in range(self.kw["N"])}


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
    k = v.count(OLD)
    if not 0 < k < len(v) or v != [OLD] * k + [NEW] * (len(v) - k): return None
    if not sum(l["records"] for l in run.lives[:k]): return None
    end = run.lives[k - 1]["end"]
    return end[1] if end[0] == "epoch" and run.lives[k]["epoch"] == end[1] else None


def dead_lettered(run, rec):
    d = [run.dlq[i:i + 128] for i in range(0, len(run.dlq), 128)]
    return any(x[:45] == rec[:45] and x[45] == 0 and x[46:48] == b"\x0b\0" and x[48:] == rec[48:] for x in d)


FLOORS = ["014", "015", "016", "019", "020", "021", "022", "023", "024", "026 before", "026 commit", "026 restore", "027", "051", "052"]
LONG = ("016", "019", "051")                                # what a long stream must have at its own change (SWITCH-048)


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
        if len(T0.lives) != 1 or T0.lives[0]["version"] != NEW or T0.lives[0]["end"] != ("end",) or not chained(T0, f): failed["013"] = "the throughout run is not one life with the new version"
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
            ok = chained(r, f) and all(e[0] == "epoch" and e[1] in f.offered for _, _, e in ch) and v[-1] == NEW
            if not ok: failed["027"] = "a run back and forth is none"
            if ok and sum(c[:2] == (OLD, NEW) for c in ch) >= 2: met.add("027")
            if not r.same(T0): failed["040"] = "a run back and forth differs"
        # the negative runs
        N, code = z["N"], f.codes(f.last)
        used_up = {(l["a"], l["n"]) for l in f.legs if l["rule"] == "used up" and l["code"] == 5}
        for k in range(1, 6):
            if k not in N: missing["017"] = "N%d was not made" % k; continue
            r, v = N[k], [l["version"] for l in N[k].lives]
            c = f.codes(r.table)
            first_set = f.sets[0][0] if f.sets else len(f.recs)
            shape = {1: set(v) == {OLD}, 2: change(r) in f.offered and any(r.lives[j]["version"] == NEW and any(f.at(f.tables[l["epoch"]], 1 + a, 42, 2) for a in range(f.kw["A"]))
                                                                            for j in kills(r, f)[0] for l in r.lives[j + 1:j + 2] if l["epoch"]),
                     3: change(r) in f.offered, 4: change(r) is not None and f.pos[change(r)] > first_set,
                     5: v[-1] == OLD and NEW in v and f.pos[r.lives[v.index(OLD, v.index(NEW))]["epoch"]] > first_set}[k]
            if not chained(r, f): failed["041"] = "a life of N%d did not go on from the last table" % k
            if not shape: failed["03%d" % (k - 1)] = "N%d is another run" % k
            elif k == 3:
                if not any(code[l["a"], l["n"]] == 1 and c[l["a"], l["n"]] == 3 and l["i"] > f.pos[change(r)] for l in f.legs): failed["035"] = "N3 does not differ in its place"
            elif not any(c[x] == 1 for x in used_up): failed["035"] = "N%d does not differ in its place" % k
        # who ran the version before
        if 4 in N and f.sets:
            old = [l for l in N[4].lives if l["version"] == OLD]
            if not old or not dead_lettered(N[4], f.recs[f.sets[0][0]]): failed["029"] = "the first part does not dead-letter a LIMIT_SET"
            who = lambda l: (l["exe"], l["args"])
            used = {who(l) for r in [T0] + z["changed"] + z["back"] + [N[k] for k in (1, 4, 5) if k in N] for l in r.lives}
            if {x for x, _ in used} != {l["exe"] for l in old}: failed["029"] = "the lives are not of one executable"
            elif used != {who(l) for l in old}: failed["029"] = "the lives have not the same arguments"
        # which E
        need = f.offered
        if f.kw["DAYS"] > 92:
            need = f.offered[:1] + f.offered[-1:]
            if f.july and not set(f.in_july(f.offered)) & set(tried): missing["025"] = "no change in July"
        if not f.offered or not set(need) <= set(tried): missing["025"] = "barriers not tried: %s" % (set(need) - set(tried))
        # the floors
        g = lambda e, s, o, n: f.at(f.tables[e], s, o, n)
        c0, As = f.c, range(f.kw["A"])
        stake = {l: set() for l in LONG}
        for e in tried:
            if any(g(e, 1 + a, 28, 4) and any(g(e, 1 + a, 16, 8) >> 4 * i & 15 == 1 for i in range(16)) for a in As): met.add("015")
            if any(g(e, s, 48, 1) == 1 and i > f.pos[e] and f.at(f.last, s, 48, 1) == 2 for s, i in f.clear.items()): stake["016"].add(e)
            if any(g(e, s, 48, 1) == 1 and f.at(f.last, s, 48, 1) == 4 for s in range(c0.ap0, c0.slots)): stake["051"].add(e)
            if any(i > f.pos[e] and g(e, s, 32, 6) >> 43 for i, s in f.paid): met.add("052")
            for a in As:
                L = c0.ledger(a)
                if g(e, L, 56, 1) == 1 and g(e, L, 58, 2) and f.at(f.last, L, 24, 2) > g(e, L, 24, 2): stake["019"].add(e)
            if "020" not in met and any(g(e, c0.stmt(a, j), 42, 2) for a in As for j in range(c0.C)):
                if repeat_depends(f, e): met.add("020")
        met |= {l for l in stake if stake[l]}
        if f.kw["DAYS"] > 92:                               # a long stream has something to lose where it is changed
            place = set(f.in_july(f.offered)) if f.july else set(f.offered[-1:])
            bare = [l for l in sorted(stake) if not stake[l] & place]
            if bare: missing["048"] = "the stream of %d days has no history at its change%s (%s)" % (f.kw["DAYS"], " in July" if f.july else "", ", ".join(bare))
        for r in z["changed"]:
            if change(r) is None: continue
            dead = kills(r, f)[0]
            k = [l["version"] for l in r.lives].index(NEW)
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
                        full = [x["i"] for x in after if x["rule"] == "used up" and x["code"] == 5]
                        if cnt and full: met.add("014")
                        if 0 < cnt < lim and full and any(x["rule"] == "counted" and x["count"] == lim - 1 and x["code"] == 1 and x["i"] < full[0] for x in after): met.add("021")
        for a in As:
            legs = [x for x in f.legs if x["a"] == a]
            if any(x["rule"] == "used up" and x["code"] == 5 and any(y["cycle"] > x["cycle"] and y["rule"] == "counted" and y["code"] == 1 for y in legs) for x in legs): met.add("022")
            for i, b, lim in f.sets:
                if b != a: continue
                for y in legs:
                    mates = {x["n"] for x in legs if x["cycle"] == y["cycle"] and x["i"] < y["i"]} - {y["n"]}
                    if y["i"] > i and y["rule"] == "counted" and y["code"] == 1 and len(mates) >= lim and any(x["i"] < i and x["cycle"] == y["cycle"] for x in legs): met.add("023")
            if f.sets and not any(b == a for _, b, _ in f.sets):
                least = min(l for _, _, l in f.sets)
                for y in legs:
                    if y["i"] > f.sets[0][0] and y["code"] == 1 and len({x["n"] for x in legs if x["cycle"] == y["cycle"] and f.sets[0][0] < x["i"] < y["i"]} - {y["n"]}) >= least: met.add("024")
    for l in FLOORS:
        if l not in met: missing[l] = "no such case in the comparison"
    return ("failed", failed) if failed else ("incomplete", missing) if missing else ("passed", {})


OUTSIDE = ["The change was tried only at barriers before the first record of kind 6.",
           "That the first parts applied the version before is what the program says of itself and what N4 shows of the same executable; no byte at E shows it.",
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
    m = Life(f.kw, NEW).load(f.tables[e], e)
    old = [s for s in range(m.S0, m.P0) if m.g(s, "status")]
    for s in old: m.w(s, "late_fee", 0)
    fees = lambda t: [f.at(t, s, 58, 2) for s in range(1 + m.A, m.S0)] + [f.at(t, s, 42, 2) for s in range(m.S0, m.P0) if s not in old]
    return any(m.push(r) == "checkpoint" and fees(m.table()) != fees(f.tables[m.epoch]) for r in f.recs[f.pos[e] + 1:])


# --- the comparison of Z, and what is done to it ------------------------------------------------------------------------
FACTS = {}


def build(prog=None, kw=Z_KW, recs=Z, first=None, restart=False, without=(), n2_kills=True):
    prog = prog or Program()
    key = sha(b"".join(recs))
    f = FACTS[key] = FACTS.get(key) or Facts(kw, recs)
    R = lambda plan, p=prog, **k: Run(p, kw, recs, plan, **k)
    end, on = (NEW, ("end",)), lambda e: f.pos[e] + 1
    off = f.offered; last = off[-1]
    count = [e for e in f.pos if any(f.at(f.tables[e], 1 + a, 42, 2) for a in range(kw["A"]))]
    K = count[0] if count else None                         # the first barrier with a count above 0
    N0 = [e for e in f.pos if f.sets and f.pos[e] > f.sets[0][0]][:1] or [last]
    kill = lambda e, place="after": (NEW, ("kill", place, on(e) + 1))
    plans = [[(first or OLD, ("epoch", e)), end] for e in off if "E%d" % e not in without]
    kills = {"before": [(OLD, ("kill", "before", on(off[len(off) // 2]) + 1)), (OLD, ("epoch", last)), end],
             "commit": [(OLD, ("kill", "commit", f.pos[last])), (OLD, ("epoch", last)), end],
             "restore": [(OLD, ("epoch", last)), (NEW, ("kill", "restore", on(last))), end]}
    if K: kills["count"] = [(OLD, ("epoch", last)), kill(K), end]
    plans += [v for k, v in kills.items() if k not in without]
    back = [[(OLD, ("epoch", off[2])), (NEW, ("epoch", off[5])), (OLD, ("epoch", last)), end]]
    N = {1: lambda: R([(OLD, ("end",))]),
         2: lambda: R([(OLD, ("epoch", last))] + ([kill(K)] if K and n2_kills else []) + [end], Program(prog.name, prog.rules, forget, model=prog.model, recorded=prog.recorded)),
         3: lambda: R([(OLD, ("epoch", last)), end], Program(prog.name, prog.rules, None, empty, prog.model)),
         4: lambda: R([(OLD, ("epoch", N0[0])), end]),
         5: lambda: R([(NEW, ("epoch", K or N0[0])), (OLD, ("end",))])}
    return dict(facts=f, T0=R([end]), changed=[R(p, restart=restart) for p in plans], back=[R(p) for p in back] if "back" not in without else [],
                N={k: v() for k, v in N.items() if "N%d" % k not in without})


def forget(m):
    for a in range(m.A): m.w(1 + a, "cycle_requests", 0)
def empty(m): m.slots = {}
def spoil(field, slots, change=lambda v: 0):
    def go(m):
        for s in slots(m): m.w(s, field, change(m.g(s, field)))
    return go


class NoReset(Life):
    def cycle_close(self, a, d, cut):
        c = self.g(1 + a, "cycle_requests"); super().cycle_close(a, d, cut); self.w(1 + a, "cycle_requests", c)
class History(Life):                                        # the limit starts with a request made before it
    def limit_set(self, r):
        s, x = self.slot(u(r, 16, 4)), super().limit_set(r)
        if x == "applied": s.cycle_requests = 1
        return x
class ForAll(Life):                                         # the smallest limit set holds for every account
    def limit_test(self, s, n):
        all_ = [self.auth(a).request_limit for a in range(self.A) if self.auth(a).request_limit]
        return super().limit_test(s, n) if s.request_limit or not all_ else n - s.window_base < min(all_)
class UsedUp(Life):                                         # after a restart every limit is used up until the cycle closes
    full = ()
    def limit_test(self, s, n): return super().limit_test(s, n) and not any(s is self.auth(a) for a in self.full)
    def reread(self): super().reread(); self.full = [a for a in range(self.A) if self.g(1 + a, "cycle_requests")]
    def cycle_close(self, a, d, cut):
        c = self.ledger(a).cycles_closed; super().cycle_close(a, d, cut)
        if self.ledger(a).cycles_closed != c: self.full = [x for x in self.full if x != a]


YEAR_KW = dict(Z_KW, DAYS=365)
def year_records(history=True):
    """A stream of a year with a limit set on 20 July; with `history`, a late fee stands on 8 July and two holds are open."""
    m = Life(YEAR_KW, NEW); T = lambda d, t: A.ts("2028-%sT%s" % (d, t))
    ev = [(m.START_NS + k * DAY_NS // 2, 0, A.TICK(m.START_NS + k * DAY_NS // 2)) for k in range(2 * m.DAYS + 1)]
    ev += [(m.START_NS + k * DAY_NS, 1, A.CHECKPOINT(k + 1, m.START_NS + k * DAY_NS)) for k in range(m.DAYS + 1)]
    def both(d, t, n, x):
        ev.extend((T(d, t), 2, leg(1, m.P0 + n, x, T(d, t))) for leg in (A.DECIDE, A.RECORD))
    def clear(d, t, n, x): ev.append((T(d, t), 2, A.CLEAR(1, m.P0 + n, x, T(d, t))))
    if history:
        both("06-05", "09:30", 0, 600_000); clear("06-05", "15:15", 0, 600_000)
        both("07-02", "10:05", 1, 7_000); both("07-07", "10:05", 2, 50_000); clear("07-12", "15:00", 2, 50_000)
    ev.append((T("07-20", "09:00"), 2, A.LIMIT(1, 3, T("07-20", "09:00"))))
    for d, t, n in (("07-20", "10:05", 3), ("07-20", "10:06", 4), ("07-21", "10:05", 5), ("07-21", "10:06", 6)): both(d, t, n, 1000)
    for a in (0, 1): ev.append((m.START_NS - 3600 * NS, 2, A.OPENACC(1 + a, 1_000_000, 10 + 10 * a, m.START_NS - 3600 * NS)))
    return [r for *_, r in sorted(ev, key=lambda e: e[:2])] + [A.END()]


def year(history):
    recs = year_records(history); off = Facts(YEAR_KW, recs).offered
    keep = {off[0], 190, off[-1]}                           # epoch 190 is the CHECKPOINT of 8 July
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
    f = Facts(Z_KW, Z); off, on, end = f.offered, lambda e: f.pos[e] + 1, (NEW, ("end",))
    last, K, code, first = off[-1], next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2)), f.codes(f.last), f.sets[0][0]
    W = lambda plan, **k: Written(f, plan, evidence=evidence, **k)
    def one_byte(leg, value): t = bytearray(f.last); t[64 * f.c.approval(leg["a"], leg["n"]) + 49] = value; return bytes(t)
    full = one_byte(next(l for l in f.legs if l["code"] == 5), 1)
    lost = one_byte(next(l for l in f.legs if code[l["a"], l["n"]] == 1 and l["i"] > f.pos[last]), 3)
    kill, stop, r = (NEW, ("kill", "after", on(K) + 1)), (OLD, ("epoch", last)), f.recs[first]
    plans = [[(OLD, ("epoch", e)), end] for e in off] + [[(OLD, ("kill", "before", on(off[2]) + 1)), (OLD, ("kill", "commit", f.pos[last])), stop, (NEW, ("kill", "restore", on(last))), kill, end]]
    N = {1: W([(OLD, ("end",))], table=full), 2: W([stop, kill, end], table=full), 3: W([stop, end], table=lost),
         4: W([(OLD, ("epoch", K)), end], table=full, dlq=f.dlq + r[:45] + b"\0\x0b\0" + r[48:]), 5: W([(NEW, ("epoch", K)), (OLD, ("end",))], table=full)}
    return dict(facts=f, T0=W([end]), changed=[W(p) for p in plans], back=[W([(OLD, ("epoch", off[2])), (NEW, ("epoch", off[5])), stop, end])], N=N)


def relabelled(real):
    """Three places of a kill that are only words: over lives that stopped in order, or over kills that took place elsewhere."""
    b = build(without=("before", "commit", "restore", "count")); f = b["facts"]; off, on = f.offered, lambda e: f.pos[e] + 1
    last, K, end = off[-1], next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2)), (NEW, ("end",))
    if real:
        r = Run(Program(), Z_KW, f.recs, [(OLD, ("kill", "commit", on(off[1]) + 1)), (OLD, ("kill", "before", f.pos[last])), (OLD, ("epoch", last)), (NEW, ("kill", "restore", on(K) + 1)), end])
    else:
        r = Run(Program(), Z_KW, f.recs, [(OLD, ("epoch", off[2])), (OLD, ("epoch", off[4])), (OLD, ("epoch", last)), (NEW, ("epoch", K)), end])
        for j, place in ((0, "before"), (1, "commit"), (3, "restore")): r.lives[j]["end"] = ("kill", place)
        JOURNAL[r] = digests(r), repr(r.lives)              # the words stood there when the lives ended
    b["changed"].append(r); return b


def altered(b, **new): b.update(new); return b


def throughout_killed(prog):
    """The throughout run dies where the changed runs die, so that a loss at a restart is in all of them."""
    b = build(prog); f = b["facts"]; K = next(e for e in f.pos if f.at(f.tables[e], 1, 42, 2))
    b["T0"] = Run(prog, Z_KW, f.recs, [(NEW, ("kill", "after", f.pos[K] + 2)), (NEW, ("end",))]); return b


def touched():
    b = build(); r = b["changed"][0]; r.egress = r.egress[:-1] + b"\1"; return b


def touched_record():
    b = build(); b["changed"][0].lives[0]["program"] = "another"; return b


def looks():
    """One executable that applies the version before only when the barrier it is to stop at is not offered, and records it always."""
    offered = Facts(Z_KW, Z).offered; p = Program(rules=lambda v: v)
    p.rules = lambda v: NEW if v == OLD and p.told[0] == "epoch" and p.told[1] in offered else v
    p.recorded = lambda v: v; return build(p)


def lacking(w):
    """Z without the records that make one of its cases."""
    T = lambda d, t: A.ts("2028-%sT%s" % (d, t)); P0 = 1 + 2 * 2 + 2 * 3; recs = list(Z)
    t, kind, slot, epoch = (lambda r: u(r, 8, 8)), (lambda r: u(r, 20, 2) if r[22] == 1 else 0), (lambda r: u(r, 68, 4) if r[20] == 2 else u(r, 16, 4)), 0
    drop = {"limit": lambda r: is_six(r), "unclean": lambda r: r[22] == 0xFF and t(r) % (DAY_NS // 2) != 0,
            "clearing": lambda r: kind(r) == 4 and slot(r) == P0 + 1, "late": lambda r: kind(r) in (2, 3, 4) and slot(r) == P0,
            "after close": lambda r: kind(r) in (2, 3) and slot(r) == P0 + 7, "history": lambda r: kind(r) in (2, 3) and slot(r) == P0 + 2,
            "unlimited": lambda r: kind(r) in (2, 3) and slot(r) == P0 + 32 + 3, "owed": lambda r: kind(r) == 5 and u(r, 68, 2) == 0,
            }.get(w, lambda r: False)
    out = [r for r in recs if not drop(r)]
    if w == "expiring":                                     # request 2 is cleared before its term ends
        i = next(i for i, r in enumerate(out) if t(r) == T("02-24", "12:00"))
        out[i + 1:i + 1] = [A.CLEAR(1, P0 + 2, 1000, T("02-24", "12:05"))]
    if w == "repeat":                                       # the first minimum is paid, so the fee of March is the first
        i = next(i for i, r in enumerate(out) if t(r) == T("02-04", "00:00") and r[22] == 0xFF)
        out[i + 1:i + 1] = [A.PAY(1, 2, 0, 10_000, T("02-04", "09:00"))]
    if w == "one left":                                     # request 5 stands before the kill
        late = [r for r in out if kind(r) in (2, 3) and slot(r) == P0 + 5]
        out = [r for r in out if r not in late]
        i = next(i for i, r in enumerate(out) if kind(r) == 3 and slot(r) == P0 + 4)
        out[i + 1:i + 1] = late
    for i, r in enumerate(out):                             # epochs without a gap
        if r[22] == 0xFF:
            epoch += 1
            out[i] = A.CHECKPOINT(epoch, t(r))
    return out


def cases():
    P = Program
    sham = dict(rules=lambda v: NEW, recorded=lambda v: v)
    def another(changed):
        b, c = build(), build(changed); b["changed"], b["back"] = c["changed"], c["back"]; return b
    yield "changed runs of an executable without the version before that has the same name", "029", lambda: another(P(**sham))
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
    yield "the first part applies the new version and says so", "028", lambda: build(P(rules=lambda v: NEW))
    yield "the first part applies the new version and records the old", "029", lambda: build(P(**sham))
    yield "the first part is told to apply the new version", "028", lambda: build(first=NEW)
    yield "the second part begins again at record 0", "028", lambda: build(restart=True)
    yield "the changed runs are of another program than N4", "029", lambda: altered(build(), changed=build(P("q", **sham))["changed"])
    for k in range(1, 6): yield "N%d is not made" % k, "017", lambda k=k: build(without=("N%d" % k,))
    yield "N2 without a kill", "031", lambda: build(n2_kills=False)
    yield "no run back and forth", "027", lambda: build(without=("back",))
    for k, line in (("before", "026 before"), ("commit", "026 commit"), ("restore", "026 restore"), ("count", "014")):
        yield "no kill: " + k, line, lambda k=k: build(without=(k,))
    yield "one offered barrier is not tried", "025", lambda: build(without=("E20",))
    for w, line in (("limit", None), ("unclean", "015"), ("clearing", "016"), ("late", None), ("repeat", None), ("one left", "021"), ("after close", "022"),
                    ("history", None), ("unlimited", "024"), ("expiring", "051"), ("owed", "052")):
        yield "the stream lacks: " + w, line, lambda w=w: build(recs=lacking(w))
    ap, au, led, st = (lambda m: range(m.P0, m.slot_count)), (lambda m: range(1, 1 + m.A)), (lambda m: range(1 + m.A, m.S0)), (lambda m: range(m.S0, m.P0))
    for what, field, slots, how in (("the holds", "hold", ap, None), ("the decision log", "decision_log", au, None), ("the mark past_due", "past_due", led, None),
                                    ("the fee of the cycle", "cycle_late_fee", led, None), ("the late fees of statements", "late_fee", st, None),
                                    ("the payments owed", "payments_u48", led, lambda v: v % 2**43), ("the seconds from which terms run", "settled_s", ap, None)):
        yield "the change loses " + what, "040", lambda field=field, slots=slots, how=how: build(P(on_switch=spoil(field, slots, how or (lambda v: 0))))
    yield "every open hold begins its term at the change", "040", lambda: build(P(on_switch=lambda m: [m.w(s, "settled_s", m.sec(m.slot(0).last_settle_ns)) for s in ap(m) if m.g(s, "state") == 1]))
    yield "the count is kept in memory", "040", lambda: build(P(on_load=forget))
    yield "every limit is used up after a restart", "040", lambda: build(P(on_load=lambda m: None, model=UsedUp))
    yield "the count is never reset", "013", lambda: build(P(model=NoReset))
    yield "requests before the limit are counted", "013", lambda: build(P(model=History))
    yield "the limit holds for all accounts", "013", lambda: build(P(model=ForAll))


# --- the refusals (SWITCH-009 to -011, -037, -038) ------------------------------------------------------------------------
def offer(kw, recs, version, stop, committed=0, unchecked=False):
    """The line under which a program refuses to apply `version` up to the epoch `stop` (None: none given) to a run whose last
    committed epoch is `committed`; None when it does not refuse."""
    if version != kw["R"] and (kw["R"], version) != (NEW, OLD): return "SWITCH-037"
    if version == kw["R"]: return None
    if stop is None: return None if unchecked else "SWITCH-009"
    probe, six = Life(kw, OLD), False
    for r in recs:
        if probe.push(r) == "checkpoint" and probe.epoch == stop: break
        six = six or is_six(r)                              # the raw bytes, whatever the checks say
    else:
        return "SWITCH-010"
    if six and not unchecked: return "SWITCH-011"
    return "SWITCH-038" if committed > stop else None


def refusals():
    """The table of Y15. Returns the rows that disagree."""
    text = re.search(r"^## Y15:.*?(?=^# )", open(ex.EXAMPLES, encoding="utf-8").read(), re.M | re.S).group(0)
    kw, evs = ex.stream(ex.named("Y1")); recs = [e[0] for e in evs]
    damaged = bytearray(A.LIMIT(1, 2, A.ts("2028-01-20T09:00"))); damaged[41] ^= 1
    at = next(i for i, e in enumerate(evs) if e[1] > A.ts("2028-01-20T09:00"))
    wrong, said = [], None
    for stream, asked, answer in ex.tables(text)[0][1:]:
        said = said if stream == "the same" else stream
        s = recs + [A.CHECKPOINT(62)] if "CHECKPOINT of epoch 62" in said else recs[:at] + [bytes(damaged)] + recs[at:] if "CRC" in said else recs
        epoch = re.search(r"epoch (\d+)", asked)
        got = offer(kw, s, int(re.search(r"version (\d)", asked).group(1)), epoch and int(epoch.group(1)), 38 if "committed" in said else 0, "unchecked" in asked)
        if got != (re.search(r"SWITCH-\d+", answer) or [None])[0]: wrong.append((said, asked, answer, got))
    return wrong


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
        print("%-3s %-88s %-10s %s" % ("ok" if ok else "NO", name, v, "; ".join("%s %s" % x for x in lines)[:200]), flush=True)
    bad = refusals()
    print("not as wanted", wrong, "; refusals that disagree", bad)
    sys.exit(bool(wrong or bad))
