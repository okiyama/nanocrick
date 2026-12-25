"""`run --kill-seed` with delays and a false clock in every process. usage: killcampaign.py WORLD COUNT FIRST DEADLINE"""
import os, random, shutil, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); B = "/home/claude/nc/target/release/card-year"
world, count, first, deadline = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
WANT = {"payments": "9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962", "slice": "fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c"}[world]
d = f"/dev/shm/rt-clock/kill-{world}"; n = bad = 0
for i in range(count):
    if time.strftime("%H%M", time.gmtime()) >= deadline: print("deadline"); break
    s = first + i; rng = random.Random(s); dl = rng.choice([(50, 1000), (300, 200), (10, 20000)])
    # A monotonic clock that goes back or jumps does not exist, and the parent times its lives by it: only clocks that keep it steady.
    clk = ["off", "epoch0", "frozen", "y2099"][i % 4]
    env = {**os.environ, "LD_PRELOAD": HERE + "/shim.so", "CLK": clk, "DLY": str(dl[0]), "DLYUS": str(dl[1]), "SHSEED": str(s)}
    shutil.rmtree(d, ignore_errors=True)
    try:
        r = subprocess.run(["nice", "-n", "15", B, "run", "--world", world, "--dir", d, "--kill-seed", str(s), "--kills", "10"], capture_output=True, text=True, timeout=400, env=env)
        ok, why = r.returncode == 0 and r.stdout.rstrip().endswith(WANT), f"exit {r.returncode} {r.stderr[-300:]}"
    except subprocess.TimeoutExpired: ok, why = False, "hang: 400 s"
    n += 1
    if not ok: bad += 1; print("BAD", s, clk, dl, why, flush=True)
print(world, "kill runs", n, "of 10 kills each, bad", bad); shutil.rmtree(d, ignore_errors=True)
