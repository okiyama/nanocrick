#!/usr/bin/env python3
"""`nc-rust savepoint export` (and `verify`) beside a run that commits: counts what the reader is told.

usage: race.py NC_RUST WORKDIR [COMMITS] [SLOTS]
The stream has one data record and one CHECKPOINT per commit, so the run does nothing but commit.
"""
import os, random, shutil, struct, subprocess, sys, time, zlib, collections

NC, WORK = sys.argv[1], sys.argv[2]
COMMITS = int(sys.argv[3]) if len(sys.argv) > 3 else 300
SLOTS = int(sys.argv[4]) if len(sys.argv) > 4 else 131072
shutil.rmtree(WORK, ignore_errors=True)
os.makedirs(WORK)
os.chdir(WORK)


def rec(seq, ts, dom, status, layout, prim=0):
    cat = 5411 if status == 0x01 else 0  # a control record with a category is dead-lettered
    body = struct.pack("<QQIHBBqQIBBH16s64s", seq, ts, dom, cat, status, layout, prim, 7 if status == 0x01 else 0, 0, 1, 0, 0, b"\0" * 16, b"\0" * 64)
    return body[:40] + struct.pack("<I", zlib.crc32(body) & 0xFFFFFFFF) + body[44:]


rng = random.Random(1)
out = []
ts = 10 ** 12
for e in range(1, COMMITS + 1):
    ts += 10 ** 9
    out.append(rec(e, ts, rng.randrange(SLOTS), 0x01, 1, 100))
    out.append(rec(e, ts, 0, 0xFF, 0))
out.append(rec(0, 0, 0, 0xFE, 0))
open("in.bin", "wb").write(b"".join(out))
run = subprocess.Popen([NC, "run", "--in", "in.bin", "--out", "o.bin", "--dlq", "d.bin", "--savepoint", "sp", "--profile", "account",
                        "--layout", "fraud_auth", "--slots", str(SLOTS), "--operators", "fraud.spend,fraud.velocity,fraud.geo",
                        "--partition", "3"], stderr=subprocess.PIPE)
seen = collections.Counter()
examples = {}
t0 = time.time()
n = 0
while run.poll() is None:
    for cmd in (["savepoint", "export", "sp", "--out", "x.bin"], ["savepoint", "verify", "sp.a"], ["savepoint", "verify", "sp.b"]):
        p = subprocess.run([NC] + cmd, capture_output=True)
        first = (p.stderr.decode(errors="replace").strip().splitlines() or [""])[0]
        if cmd[1] == "export":
            n += 1
            key = (cmd[1], p.returncode, first.split(":")[0][:60] if p.returncode else "ok")
        else:
            key = (cmd[1] + " " + cmd[2], p.returncode, "")
        seen[key] += 1
        examples.setdefault(key, first[:200])
err = run.stderr.read().decode(errors="replace").strip().splitlines()
assert '"epochs_committed":0,' not in (err[-1] if err else ""), err[-1:]
print(f"run: exit {run.returncode} in {time.time() - t0:.1f} s: {err[-1][:200] if err else ''}")
print(f"exports while it ran: {n}")
for k in sorted(seen, key=str):
    print(f"  {seen[k]:5d}  {k}  e.g. {examples[k]}")
after = subprocess.run([NC, "savepoint", "export", "sp", "--out", "x.bin"], capture_output=True)
print("export after the run: exit", after.returncode)
