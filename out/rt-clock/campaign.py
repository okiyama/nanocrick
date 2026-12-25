"""Runs of card-year under false clocks and random delays; every file of the run directory is compared with that of a plain run.
usage: campaign.py WORLD(payments|slice) COUNT FIRST_SEED DEADLINE_HHMM"""
import hashlib, os, random, shutil, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); BIN = "/home/claude/nc/target/release/card-year"
world, count, first, deadline = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
WANT = {"payments": "9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962", "slice": "fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c"}[world]
CLOCKS = ["off", "y2099", "epoch0", "neg", "frozen", "back", "jump", "max"]
DELAYS = [(0, 1), (50, 1000), (300, 200), (10, 20000)]
TOPO = [[], ["--partition", "3"], ["--partition", "2,1"], ["--partition", "1,1,1"], ["--partition", "1,2", "--batch", "7", "--ring", "2"],
        ["--partition", "1,1,1", "--batch", "3", "--ring", "4"], ["--partition", "1,1,1", "--batch", "333", "--ring", "2", "--verify-ownership"]]
base = f"/dev/shm/rt-clock/{world}"; ref, d = base + "-ref", base + "-run"; log = f"/home/claude/nc/scratch/rt-clock/counts-{world}-{first}"
def run(dir, topo, env):
    return subprocess.run(["nice", "-n", "15", BIN, "run", "--world", world, "--dir", dir, *topo], capture_output=True, text=True, timeout=300, env={**os.environ, **env})
def files(dir): return {f: hashlib.sha256(open(f"{dir}/{f}", "rb").read()).hexdigest() for f in sorted(os.listdir(dir))}
shutil.rmtree(ref, ignore_errors=True); r = run(ref, [], {}); assert r.returncode == 0; want, out = files(ref), r.stdout
done, bad, t0 = {}, 0, time.time()
for i in range(count):
    if time.strftime("%H%M", time.gmtime()) >= deadline: print("deadline"); break
    rng = random.Random(first + i); c = CLOCKS[i % 8]; dl = rng.choice(DELAYS); tp = rng.choice(TOPO)
    env = {"LD_PRELOAD": HERE + "/shim.so", "CLK": c, "DLY": str(dl[0]), "DLYUS": str(dl[1]), "SHSEED": str(first + i), "SHLOG": log}
    shutil.rmtree(d, ignore_errors=True)
    try:
        r = run(d, tp, env); got = files(d); why = []
        if r.returncode or not r.stdout.rstrip().endswith(WANT): why.append(f"exit {r.returncode} {r.stderr[-300:]}")
        if "".join(l for l in r.stdout.splitlines(True) if not l.startswith("topology ")) != out: why.append("stdout differs")
        why += [f"file {f}" for f in sorted(set(got) | set(want)) if got.get(f) != want.get(f)]
    except subprocess.TimeoutExpired: why = ["hang: 300 s"]
    done[c] = done.get(c, 0) + 1
    if why: bad += 1; print("BAD", first + i, c, dl, tp, why, flush=True)
print(world, "runs", sum(done.values()), done, "bad", bad, f"{time.time()-t0:.0f} s")
shutil.rmtree(d, ignore_errors=True); shutil.rmtree(ref, ignore_errors=True)
