#!/usr/bin/env python3
"""dirs.py: the run directory itself moved or replaced, or permissions taken away, before every file call of each command.
Changes: away  mv w w.old
         swap  mv w w.old; mv victim w            (victim: a finished run of another stream)
         link  mv w w.old; ln -s victim w
         ro    chmod 555 w ; shut chmod 000 w ; f000 chmod 000 on every file (as uid 65534, not root)
After the case the victim's files must be byte for byte as before (lock files excepted)."""
import sys, os, json, shutil, subprocess, hashlib, time
S = "/dev/shm/rt-meddler"; SO = "/home/claude/nc/scratch/rt-meddler/meddle.so"; OUT = "/home/claude/nc/scratch/rt-meddler"
os.nice(15); B = f"{S}/dirs"; UID = 65534
def clean(p):
    assert p.startswith("/dev/shm/rt-meddler/dirs") and ".." not in p
    if os.path.isdir(p) and not os.path.islink(p):
        os.chmod(p, 0o755); shutil.rmtree(p)
    elif os.path.lexists(p): os.unlink(p)
clean(B); os.mkdir(B); os.chmod(S, 0o755)
CY = f"{B}/card-year"; shutil.copy("/home/claude/nc/target/release/card-year", CY); shutil.copy(SO, f"{B}/m.so")
def cy(args, env=None, t=10):
    e = {"PATH": "/usr/bin:/bin"}; e.update(env or {})
    try:
        r = subprocess.run([CY] + args, env=e, stdin=subprocess.DEVNULL, capture_output=True, timeout=t, user=UID, group=UID, extra_groups=[])
        return r.returncode, r.stdout.decode(errors="replace"), r.stderr.decode(errors="replace")
    except subprocess.TimeoutExpired: return "HANG", "", ""
def dig(o): return next((l.split()[1] for l in o.splitlines() if l.startswith("digest ")), None)
def snap(d):
    r = {}
    for a, ds, fs in os.walk(d):
        for f in fs:
            if f not in ("lock", "command.lock"): r[os.path.relpath(f"{a}/{f}", d)] = hashlib.sha256(open(f"{a}/{f}", "rb").read()).hexdigest()
        for x in ds: r[os.path.relpath(f"{a}/{x}", d) + "/"] = "dir"
    return r
def own(d):
    os.chown(d, UID, UID)
    for a, ds, fs in os.walk(d):
        for x in ds + fs: os.chown(f"{a}/{x}", UID, UID)
os.chown(B, UID, UID)
ref, other, part, inp = (f"{B}/{x}" for x in ("ref", "other", "part", "inp")); w, old, vic = f"{B}/w", f"{B}/w.old", f"{B}/victim"
r = cy(["run", "--fixture", "short", "--dir", ref]); assert r[0] == 0, r; REF = dig(r[1])
OP = "--world slice --accounts 24 --end-date 2028-01-08 --settlement-period-s 14400 --approvals-per-account 64 --burst-permille 100 --cycle-day-min 5 --cycle-day-max 7 --seed 00000000000000aa".split()
r = cy(["run", "--keep-images", "all", "--dir", other] + OP); assert r[0] == 0, r; OREF = dig(r[1])
for d in (part, inp):
    os.mkdir(d)
    for f in ("ingress.bin", "ingress.manifest"): shutil.copy(f"{ref}/{f}", d)
    own(d)
assert cy(["run", "--dir", part], {"LD_PRELOAD": f"{B}/m.so", "MEDDLE_DIR": part, "MEDDLE_KEY": "write:epochs.tsv:7", "MEDDLE_CMD": "kill -9 $PPID"})[0] == -9
os.makedirs(f"{other}/compare.tmp"); open(f"{other}/compare.tmp/theirs", "w").write("x"); own(other); V = snap(other)
CMDS = {"runfresh": (inp, ["run", "--dir", w]), "runresume": (part, ["run", "--dir", w]), "runagain": (ref, ["run", "--dir", w]), "run--fresh": (ref, ["run", "--fresh", "--dir", w]),
        "check": (ref, ["check", w]), "compare": (ref, ["compare", w]), "compareall": (ref, ["compare", w, "--epochs", "all"]), "export": (ref, ["export", w]), "report": (ref, ["report", "summary", w])}
CH = {"swap": f"mv {w} {old}; mv {vic} {w}", "link": f"mv {w} {old}; ln -s {vic} {w}", "away": f"mv {w} {old}", "ro": f"chmod 555 {w}", "shut": f"chmod 000 {w}", "f000": f"chmod 000 {w}/*"}
only = sys.argv[1].split(",") if len(sys.argv) > 1 else list(CMDS)
res = open(f"{OUT}/dirs-{only[0] if len(sys.argv) > 1 else 'all'}.jsonl", "w")
def reset(st):
    for p in (w, old, vic): clean(p)
    for a, b in ((st, w), (other, vic)): shutil.copytree(a, b); own(b)
for name in only:
    st, args = CMDS[name]; reset(st); log = f"{B}/log"; clean(log); t0 = time.time()
    good = cy(args, {"LD_PRELOAD": f"{B}/m.so", "MEDDLE_DIR": w, "MEDDLE_LOG": log}); assert good[0] == 0, good
    calls = [l.split(" ", 2)[1:] for l in open(log).read().splitlines()]; tally = {}
    for at in range(1, len(calls) + 1):
        for k, c in CH.items():
            reset(st); clean(f"{B}/stamp")
            code, out, err = cy(args, {"LD_PRELOAD": f"{B}/m.so", "MEDDLE_DIR": w, "MEDDLE_AT": str(at), "MEDDLE_CMD": c, "MEDDLE_STAMP": f"{B}/stamp"})
            if not os.path.exists(f"{B}/stamp"): v = "notfired"
            elif code == "HANG": v = "HANG"
            elif code not in (0, 1, 2, 64, 65, 66, 70, 74, 75): v = f"DIED{code}"
            elif "panicked" in err: v = "PANIC"
            elif code == 0 and name.startswith("run"): v = "ok0" if dig(out) == REF else "WRONG0"
            elif code == 0: v = "ok0" if out == good[1] else "DIFF0"
            else: v = f"refused{code}"
            hurt = []
            if k in ("swap", "link"):
                d = w if k == "swap" else vic; now = snap(d) if os.path.isdir(d) else {}
                hurt = sorted(x for x in set(V) | set(now) if V.get(x) != now.get(x))
                if hurt: v += "+HURT"
            key = f"{k}:{v}"; tally[key] = tally.get(key, 0) + 1
            res.write(json.dumps(dict(cmd=name, at=at, call=" ".join(calls[at - 1]).replace(B + "/", ""), f="dir", k=k, v=v, hurt=hurt, out=out[-500:] if v[0] in "DWHP" or hurt else "", err=err[-300:])) + "\n")
    print(name, "calls", len(calls), "seconds", round(time.time() - t0), json.dumps(dict(sorted(tally.items()))), flush=True)
clean(B)
