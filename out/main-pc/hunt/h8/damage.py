#!/usr/bin/env python3
"""Changes the row count in the footer of rows100.parquet and gives each file to nc-ingest.

usage: damage.py NC_INGEST rows100.parquet WORKDIR
The file has one row group of 100 rows. zigzag(100) is the two bytes C8 01; each place where they
stand in the footer is changed in turn (and all row-count places together) to another count.
"""
import os, subprocess, sys, json, itertools
ING, SRC, WORK = sys.argv[1:4]
os.makedirs(WORK, exist_ok=True)
os.chdir(WORK)
b = open(SRC, "rb").read()
flen = int.from_bytes(b[-8:-4], "little")
foot = len(b) - 8 - flen
places = [i for i in range(foot, len(b) - 8) if b[i:i + 2] == b"\xc8\x01"]
print("footer at", foot, "of", len(b), "places of C8 01:", [p - foot for p in places])
MAPS = {
    "unsigned": "layout: 1\nfields:\n  category_code: { from: u, as: u16 }\n",
    "signed": "layout: 1\nfields:\n  primary_value: { from: k, as: i64 }\n",
    "both": "layout: 1\nfields:\n  category_code: { from: u, as: u16 }\n  primary_value: { from: k, as: i64 }\n",
}
for n, m in MAPS.items():
    open(f"{n}.yaml", "w").write(m)


def zz(n):
    v = n << 1
    out = bytearray()
    while True:
        if v < 0x80:
            out.append(v)
            return bytes(out)
        out.append((v & 0x7F) | 0x80)
        v >>= 7


def limits():
    import resource
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    resource.setrlimit(resource.RLIMIT_AS, (6 << 30, 6 << 30))


def run(name, data, mapping):
    open(name, "wb").write(data)
    for f in ("o.bin", "o.bin.tmp", "r.jsonl", "r.jsonl.tmp"):
        if os.path.exists(f):
            os.remove(f)
    try:
        p = subprocess.run([ING, "transcode", "--mapping", f"{mapping}.yaml", "--in", name, "--format", "parquet", "--out", "o.bin", "--rejects", "r.jsonl"],
                           capture_output=True, timeout=60, preexec_fn=limits)
    except subprocess.TimeoutExpired:
        return "timeout"
    err = p.stderr.decode(errors="replace").strip().splitlines()
    left = [f for f in ("o.bin.tmp", "r.jsonl.tmp") if os.path.exists(f)]
    return f"exit {p.returncode} | {' | '.join(err)[:330]}" + (f" | left {left}" if left else "")


print("intact:", run("ok.parquet", b, "both"))
for count in (120, 101, 8191):
    new = zz(count)
    if len(new) != 2:
        continue
    sets = [[p] for p in places] + [places[:1] + places[-1:], places]
    for s in sets:
        d = bytearray(b)
        for p in s:
            d[p:p + 2] = new
        for m in MAPS:
            print(f"rows {count} at {[p - foot for p in s]} mapping {m}: {run('x.parquet', bytes(d), m)}")
