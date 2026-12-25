#!/usr/bin/env python3
"""sweep.py COMMAND [FIXTURE] [STEP]: one change to one file of a run directory before every numbered file call of a command.
COMMAND: runfresh runresume runagain check compare compareall export report. Results: one JSON line for each case."""
import sys, os, json, shutil, subprocess, hashlib, time
S = "/dev/shm/rt-meddler"
CY = "/home/claude/nc/target/release/card-year"
SO = "/home/claude/nc/scratch/rt-meddler/meddle.so"
OUT = "/home/claude/nc/scratch/rt-meddler"
cmd = sys.argv[1]; fx = sys.argv[2] if len(sys.argv) > 2 else "short"; step = int(sys.argv[3]) if len(sys.argv) > 3 else 1
limit = float(os.environ.get("LIMIT", "480"))
os.nice(15)
base = f"{S}/sw-{cmd}-{fx}"
def clean(p):
    assert p.startswith("/dev/shm/rt-meddler/") and ".." not in p and len(p) > 22
    if os.path.isdir(p) and not os.path.islink(p): shutil.rmtree(p)
    elif os.path.lexists(p): os.unlink(p)
def cy(args, env=None, t=10):
    e = {"PATH": "/usr/bin:/bin"}; e.update(env or {})
    try:
        r = subprocess.run([CY] + args, env=e, stdin=subprocess.DEVNULL, capture_output=True, timeout=t)
        return r.returncode, r.stdout.decode(errors="replace"), r.stderr.decode(errors="replace")
    except subprocess.TimeoutExpired:
        return "HANG", "", ""
def dig(out): return next((l.split()[1] for l in out.splitlines() if l.startswith("digest ")), None)
os.makedirs(base, exist_ok=True)
ref, other, st, w = (f"{base}/{x}" for x in ("ref", "other", "state", "w"))
for p in (ref, other, st, w): clean(p)
r = cy(["run", "--fixture", fx, "--dir", ref]); assert r[0] == 0, r
REF = dig(r[1])
r = cy(["run", "--world", "slice", "--accounts", "24", "--end-date", "2028-01-08", "--settlement-period-s", "14400", "--approvals-per-account", "64", "--burst-permille", "100", "--cycle-day-min", "5", "--cycle-day-max", "7", "--seed", "00000000000000aa", "--dir", other])
assert r[0] == 0, r
fresh = cmd == "runfresh"
if fresh:
    os.mkdir(st)
    for f in ("ingress.bin", "ingress.manifest"): shutil.copy(f"{ref}/{f}", st)
elif cmd == "runresume":
    os.mkdir(st)
    for f in ("ingress.bin", "ingress.manifest"): shutil.copy(f"{ref}/{f}", st)
    # stop in the middle: SIGKILL before the middle write to epochs.tsv
    e = {"LD_PRELOAD": SO, "MEDDLE_DIR": st, "MEDDLE_KEY": "write:epochs.tsv:7", "MEDDLE_CMD": "kill -9 $PPID"}
    assert cy(["run", "--dir", st], e)[0] == -9
else: shutil.copytree(ref, st)
ARGS = {"runfresh": ["run", "--dir", w], "runresume": ["run", "--dir", w], "runagain": ["run", "--dir", w], "check": ["check", w], "compare": ["compare", w],
        "compareall": ["compare", w, "--epochs", "all"], "export": ["export", w], "report": ["report", "summary", w]}[cmd]
def reset():
    clean(w); shutil.copytree(st, w)
reset(); log = f"{base}/log"; clean(log)
r = cy(ARGS, {"LD_PRELOAD": SO, "MEDDLE_DIR": w, "MEDDLE_LOG": log}); assert r[0] == 0, r
good = r[1]; calls = [l.split(" ", 2)[1:] for l in open(log).read().splitlines()]
files = ["ingress.bin", "ingress.manifest", "sp.a", "sp.b", "egress.bin", "dlq.bin", "epochs.tsv"]
if cmd.startswith("run") or cmd == "export": files += ["export.bin", "export.bin.tmp"]
if cmd.startswith("run"): files += ["sp.a.tmp", "sp.b.tmp", "digest.txt"]
if cmd == "compareall": files += ["compare.tmp/" + f for f in ("ingress.bin", "ingress.manifest", "sp.a", "sp.b", "sp.a.tmp", "egress.bin", "dlq.bin")]
def changes(f):
    p = f"{w}/{f}"; o = f"{other}/{os.path.basename(f)}"; g = f"[ -e {p} ] || exit 0; "
    c = {"cut0": g + f"truncate -s 0 {p}", "cuthalf": g + f"truncate -s $(($(stat -c %s {p})/2)) {p}", "cut1": g + f"[ -s {p} ] && truncate -s -1 {p}",
         "cut128": g + f"[ -s {p} ] && truncate -s -128 {p}", "add1": g + f"printf x >>{p}", "add128": g + f"head -c 128 /dev/zero >>{p}",
         "flip": g + f"[ -s {p} ] && printf Z | dd of={p} bs=1 seek=$(($(stat -c %s {p})/2)) conv=notrunc status=none",
         "unlink": g + f"unlink {p}", "zero": g + f"head -c $(stat -c %s {p}) /dev/zero >{p}.m; mv -f {p}.m {p}", "copy": g + f"cp {p} {p}.m; mv -f {p}.m {p}",
         "isdir": g + f"unlink {p}; mkdir {p}"}
    if os.path.exists(o): c["foreign"] = g + f"cp {o} {p}.m; mv -f {p}.m {p}"
    return c
todo = [(f, k, c) for f in files for k, c in changes(f).items()]
# the same moments for every change, one moment after the other, moments spread so that a time limit still samples all of the command
order = [i for s in range(step) for i in range(1 + s, len(calls) + 1, step)]
res = open(f"{OUT}/{cmd}-{fx}.jsonl", "w"); t0 = time.time(); n = 0; tally = {}
def note(**k): res.write(json.dumps(k) + "\n")
for at in order:
    if time.time() - t0 > limit: print("time limit at moment", at, "of", len(calls), "done", n); break
    for f, k, c in todo:
        reset(); clean(f"{base}/stamp")
        code, out, err = cy(ARGS, {"LD_PRELOAD": SO, "MEDDLE_DIR": w, "MEDDLE_AT": str(at), "MEDDLE_CMD": c, "MEDDLE_STAMP": f"{base}/stamp"})
        if not os.path.exists(f"{base}/stamp"): note(at=at, f=f, k=k, v="notfired"); tally["notfired"] = tally.get("notfired", 0) + 1; continue
        n += 1; v = "ok"
        if code == "HANG": v = "HANG"
        elif code not in (0, 1, 2, 64, 65, 66, 70, 74, 75): v = f"DIED{code}"
        elif "panicked" in err: v = "PANIC"
        elif code == 0 and cmd.startswith("run"): v = "ok0" if dig(out) == REF else "WRONG0"
        elif code == 0 and cmd == "export":
            a = open(f"{w}/export.bin", "rb").read() if os.path.isfile(f"{w}/export.bin") else None
            v = "ok0" if a == open(f"{ref}/export.bin", "rb").read() else "WRONG0"
        elif code == 0: v = "ok0" if out == good else "DIFF0"
        else: v = f"refused{code}"
        tally[v] = tally.get(v, 0) + 1
        note(at=at, call=" ".join(calls[at - 1]).replace(w, "w"), f=f, k=k, v=v, code=code, out=out[-600:] if v[0] in "DWHP" else "", err=err[-300:])
res.close(); clean(w)
print(cmd, fx, "calls", len(calls), "cases", n, "seconds", round(time.time() - t0), json.dumps(tally))
