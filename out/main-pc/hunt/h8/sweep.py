#!/usr/bin/env python3
"""Every single-bit flip of a Parquet file (or of its footer only), through `nc-ingest transcode`.

usage: sweep.py NC_INGEST FILE.parquet WORKDIR [all|footer]
A flip is fine when the run names an error, or exits 0 with the undamaged output. Everything else is listed:
 silent  exit 0 and another output than the undamaged file's
 odd     a panic (exit 70), a signal, a timeout, or an exit code that is none of 0, 65, 66, 74
"""
import collections, os, shutil, subprocess, sys

ING, SRC, WORK = sys.argv[1], sys.argv[2], sys.argv[3]
WHAT = sys.argv[4] if len(sys.argv) > 4 else "footer"
shutil.rmtree(WORK, ignore_errors=True); os.makedirs(WORK); os.chdir(WORK)
open("m.yaml", "w").write("layout: 1\nfields:\n  primary_value: { from: k, as: i64 }\n  secondary_value: { from: u, as: u64 }\n")
b = open(SRC, "rb").read()
foot = len(b) - 8 - int.from_bytes(b[-8:-4], "little")


def run(data):
    open("x.parquet", "wb").write(data)
    for f in ("x.bin", "x.rej"):
        if os.path.exists(f):
            os.remove(f)
    try:
        p = subprocess.run(["prlimit", "--core=1:1", "--as=4000000000", ING, "transcode", "--mapping", "m.yaml", "--in", "x.parquet",
                            "--format", "parquet", "--out", "x.bin", "--rejects", "x.rej"], capture_output=True, timeout=30)
    except subprocess.TimeoutExpired:
        return "timeout", None, ""
    out = open("x.bin", "rb").read() if os.path.exists("x.bin") else None
    err = p.stderr.decode(errors="replace")
    first = next((l for l in err.splitlines() if "panicked" in l or "NC-E" in l or "memory allocation" in l), "")
    import re
    first = re.sub(r"thread 'main' \(\d+\) ", "", first).replace("/home/", "~/")
    first = re.sub(r"~/.*/(parquet-[0-9.]+/)", r"\1", first)
    return p.returncode, out, first[:150]


rc, good, _ = run(b)
assert rc == 0, rc
print(f"undamaged: exit 0, {len(good) // 128} records; file {len(b)} bytes, footer at {foot}", flush=True)
lo, hi = (0, len(b)) if WHAT == "all" else (foot, len(b))
tally = collections.Counter(); shown = collections.Counter()
for at in range(lo, hi):
    for bit in range(8):
        d = bytearray(b); d[at] ^= 1 << bit
        rc, out, first = run(bytes(d))
        if rc == 0 and out == good:
            kind = "same output"
        elif rc == 0:
            kind = "silent, same number of records" if len(out) == len(good) else f"silent, {len(out) // 128 - 1} rows"
        elif rc in (65, 66, 74):
            kind = f"named {rc}"
        else:
            kind = f"odd {rc}"
        tally[kind] += 1
        if kind.startswith("silent") or kind.startswith("odd"):
            key = (kind, first[:60])
            shown[key] += 1
            if shown[key] <= 3:
                n = "" if out is None else f", {len(out) // 128} records"
                print(f"{kind}: byte {at} (footer {at - foot}) bit {bit}{n} | {first}", flush=True)
print("flips:", sum(tally.values()), dict(sorted(tally.items())), flush=True)
for (kind, first), n in sorted(shown.items(), key=lambda kv: -kv[1]):
    print(f"  {n:5d}  {kind} | {first}")
