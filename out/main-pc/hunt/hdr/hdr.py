#!/usr/bin/env python3
"""Savepoint headers with a valid CRC and hostile fields, given to verify, inspect, export and run.

usage: hdr.py NC_RUST NC_DATAGEN WORKDIR
Prints every command that ends with a panic, a signal, a timeout, or exit 0 on a changed header.
"""
import json, os, shutil, struct, subprocess, sys, zlib

NC, GEN, WORK = sys.argv[1:4]
shutil.rmtree(WORK, ignore_errors=True)
os.makedirs(WORK)
os.chdir(WORK)
subprocess.run([GEN, "emit", "g1", "--out", "g1.bin"], check=True)
RUN = ["--profile", "account", "--layout", "fraud_auth", "--slots", "3000", "--operators", "fraud.spend,fraud.velocity,fraud.geo",
       "--partition", "3"]
subprocess.run([NC, "run", "--in", "g1.bin", "--out", "o.bin", "--dlq", "d.bin", "--savepoint", "sp"] + RUN, check=True,
               capture_output=True)
FIELDS = {  # name: (offset, format)
    "magic": (0, "<Q"), "layout_version": (8, "<H"), "header_size": (10, "<H"), "slot_size": (12, "<H"), "profile_id": (14, "<H"),
    "chunk_size": (16, "<I"), "chunk_count": (20, "<I"), "slot_count": (24, "<Q"), "epoch_id": (32, "<Q"),
    "ingress_record_offset": (40, "<Q"), "egress_record_offset": (48, "<Q"), "dlq_record_offset": (56, "<Q"),
    "barrier_timestamp_ns": (96, "<Q"), "slab_write_offset": (104, "<Q"), "reserved": (112, "<I"),
}
EDGE = {2: [0, 1, 63, 64, 65, 128, 4095, 4096, 0x7FFF, 0x8000, 0xFFFF],
        4: [0, 1, 2, 3, 4, 47, 65535, 65536, 65537, 1 << 20, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFF],
        8: [0, 1, 2, 2999, 3001, 3072, 4096, 1 << 26, 1 << 32, (1 << 32) + 3000, 1 << 57, (1 << 58) + 3000, 1 << 58, 1 << 63,
            (1 << 64) - 1, (1 << 64) - 4096]}


def limits():
    import resource
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    resource.setrlimit(resource.RLIMIT_AS, (6 << 30, 6 << 30))


def call(args):
    try:
        p = subprocess.run([NC] + args, capture_output=True, timeout=60, preexec_fn=limits)
    except subprocess.TimeoutExpired:
        return "timeout", ""
    return p.returncode, p.stderr.decode(errors="replace")


def image(base, which, name, value):
    off, fmt = FIELDS[name]
    b = bytearray(open(f"sp.{which}", "rb").read())
    struct.pack_into(fmt, b, off, value & ((1 << (8 * struct.calcsize(fmt))) - 1))
    struct.pack_into("<I", b, 124, zlib.crc32(bytes(b[:124])) & 0xFFFFFFFF)
    with open(f"{base}.{which}", "wb") as f:
        f.write(b)


orig = {w: open(f"sp.{w}", "rb").read() for w in "ab"}
hdr = {w: {n: struct.unpack_from(f, orig[w], o)[0] for n, (o, f) in FIELDS.items()} for w in "ab"}
print("images:", {w: (hdr[w]["epoch_id"], len(orig[w])) for w in "ab"})
newer = max("ab", key=lambda w: hdr[w]["epoch_id"])
older = "a" if newer == "b" else "b"
n = bad = 0
seen = {}
for name, (off, fmt) in FIELDS.items():
    for v in EDGE[struct.calcsize(fmt)]:
        if v == hdr[newer][name]:
            continue
        for setup in ("newer", "older", "alone"):
            for f in ("m.a", "m.b", "m.a.tmp", "m.b.tmp", "mo.bin", "md.bin", "x.bin", "x.bin.tmp"):
                if os.path.exists(f):
                    os.remove(f)
            which = newer if setup in ("newer", "alone") else older
            image("m", which, name, v)
            if setup != "alone":
                other = older if which == newer else newer
                shutil.copy(f"sp.{other}", f"m.{other}")
            shutil.copy("o.bin", "mo.bin")
            shutil.copy("d.bin", "md.bin")
            cmds = [["savepoint", "verify", f"m.{which}"], ["savepoint", "inspect", f"m.{which}"],
                    ["savepoint", "export", "m", "--out", "x.bin"],
                    ["run", "--in", "g1.bin", "--out", "mo.bin", "--dlq", "md.bin", "--savepoint", "m"] + RUN]
            for c in cmds:
                rc, err = call(c)
                n += 1
                line = err.strip().splitlines()
                code = ""
                for l in line:
                    if l.startswith("{"):
                        try:
                            code = json.loads(l).get("code", "")
                        except Exception:
                            pass
                key = (c[0] + " " + (c[1] if c[0] == "savepoint" else ""), name, setup, rc, code)
                odd = rc == "timeout" or (isinstance(rc, int) and (rc < 0 or rc in (101, 134))) or "panicked" in err or "overflow" in err or "memory allocation" in err
                # exit 0 of verify/inspect on a changed image is only right when the field is not checked there
                accepted = rc == 0 and c[1] in ("verify",) and name not in ("epoch_id", "ingress_record_offset", "egress_record_offset", "dlq_record_offset", "barrier_timestamp_ns", "slab_write_offset", "profile_id")
                if odd or accepted:
                    bad += 1
                    print(f"ODD {name}={v:#x} setup={setup} cmd={' '.join(c[:3])} -> exit {rc} {code}: {' | '.join(line)[:400]}")
                seen.setdefault((key[0], name, setup), set()).add((rc, code))
print(f"commands {n}, odd {bad}")
for k in sorted(seen):
    print(k, sorted(seen[k], key=str))
