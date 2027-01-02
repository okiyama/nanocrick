#!/usr/bin/env python3
"""Differential runs of the bare engine CLI (nc-rust) over small hostile streams.

For each case (seed): one stream, a reference run (one stage, batch 4096, ring 1024, native),
then the same stream under other partitions, batch sizes, ring sizes, operator implementations
and --verify-ownership, and as chains of restarts cut by --stop-at-epoch under changing
settings. Every exit-0 run and every chain must leave egress, DLQ and `savepoint export`
byte-identical to the reference, and the counters of a chain must add up to the reference's
(NC-CORE-RT-070, NC-CORE-RT-012, NC-CORE-RT-023, NC-CORE-RT-026, NC-CORE-RT-041, NC-CORE-RT-042).

usage: fz.py NC_RUST WORKDIR FIRST_SEED CASES
"""
import json, os, random, shutil, struct, subprocess, sys, zlib

NC, WORK, FIRST, CASES = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])

NORMAL, ALERT, POISON, TICK, EOS, CP = 0x01, 0x02, 0xEE, 0xFC, 0xFE, 0xFF
U64 = (1 << 64) - 1


def rec(seq=0, ts=0, dom=0, cat=0, status=NORMAL, layout=1, prim=0, sec=0, flags=1, dlq_op=0, dlq_reason=0,
        scratch=b"\0" * 16, payload=b"\0" * 64, bad_crc=False):
    body = struct.pack("<QQIHBBqQIBBH16s64s", seq & U64, ts & U64, dom & 0xFFFFFFFF, cat & 0xFFFF, status, layout,
                       prim, sec & U64, 0, flags, dlq_op, dlq_reason, scratch, payload)
    crc = 0
    if flags & 1:
        crc = zlib.crc32(body) & 0xFFFFFFFF
        if bad_crc:
            crc ^= 0x5A5A5A5A
    elif bad_crc:
        crc = 0xDEADBEEF  # ignored without the flag
    return body[:40] + struct.pack("<I", crc) + body[44:]


def gen(rng, chain):
    """A stream and its slot count."""
    slots = rng.choice([1, 2, 63, 64, 65, 127, 128, 1023, 1024, 1025, 3000, 4097])
    if os.environ.get("FZ_BIG"):
        # more than 128 chunks: two Merkle trailer pages, and leaves hashed on several threads
        slots = rng.choice([131072, 131073, 140000, 262145])
    layout = 1 if chain == "fraud" else 128
    n = rng.choice([0, 1, 2, 5, 20, 60, 150, 400])
    if os.environ.get("FZ_BIG"):
        n = rng.choice([60, 150, 400, 1500])
    out = []
    cands = []  # epochs of barriers that should commit
    epoch = 0
    tick = 0
    ts = 1_000_000_000_000
    eos_mid = rng.random() < 0.15
    for i in range(n):
        ts += rng.choice([0, 1, 500_000, 59_000_000_000, 61_000_000_000])
        crc = rng.random() < 0.7
        r = rng.random()
        if r < 0.10:
            # CHECKPOINT, mostly increasing
            k = rng.random()
            if k < 0.80:
                epoch += rng.choice([1, 1, 1, 2, 7])
                seq = epoch
            elif k < 0.88:
                seq = rng.choice([0, epoch, max(epoch - 1, 0)])
            elif k < 0.90 and epoch < (1 << 62):
                epoch = rng.choice([1 << 32, (1 << 63) + 5, U64 - 1, U64]) if rng.random() < 0.5 else epoch + 1
                seq = epoch
            else:
                epoch += 1
                seq = epoch
            kw = {}
            m = rng.random()
            if m < 0.06:
                kw = rng.choice([dict(dom=1), dict(cat=1), dict(prim=1), dict(sec=1), dict(layout=1),
                                 dict(payload=b"\x01" + b"\0" * 63), dict(dlq_reason=1), dict(scratch=b"\x01" + b"\0" * 15),
                                 dict(flags=3), dict(flags=(1 if crc else 0) | 0x80)])
            bad = rng.random() < 0.03
            if not kw and not bad and seq == epoch and (k < 0.80 or k >= 0.88):
                cands.append(seq)
            out.append(rec(seq=seq, ts=ts, status=CP, layout=kw.pop("layout", 0), flags=kw.pop("flags", 1 if crc else 0),
                           bad_crc=bad, **kw))
            if rng.random() < 0.15:  # two barriers in a row
                epoch += 1
                cands.append(epoch)
                out.append(rec(seq=epoch, ts=ts, status=CP, layout=0, flags=1 if crc else 0))
            continue
        if r < 0.14:
            tick += 1
            bad = rng.random() < 0.1
            out.append(rec(seq=tick, ts=ts, status=TICK, layout=0, flags=1 if crc else 0, dom=1 if bad else 0))
            continue
        if r < 0.155:
            valid = eos_mid and rng.random() < 0.5
            out.append(rec(seq=0, ts=ts, status=EOS, layout=0, flags=1 if crc else 0, cat=0 if valid else 9))
            continue
        # data
        d = rng.random()
        if d < 0.03:
            dom = slots + rng.choice([0, 1, 1000])
        elif d < 0.05:
            dom = 0xFFFFFFFF
        elif d < 0.25:
            dom = slots - 1
        elif d < 0.45:
            dom = 0
        else:
            dom = rng.randrange(slots)
        st = NORMAL
        s = rng.random()
        if s < 0.02:
            st = rng.choice([0x00, ALERT, POISON, 0x7F, 0xFD, 0x03])
        lay = layout
        if rng.random() < 0.02:
            lay = rng.choice([0, 2, 5, 6, 127, 129, 255])
        flags = 1 if crc else 0
        if rng.random() < 0.01:
            flags |= rng.choice([2, 4, 0x80])
        kw = {}
        if rng.random() < 0.01:
            kw = rng.choice([dict(dlq_op=1), dict(dlq_reason=3), dict(scratch=b"\0" * 15 + b"\x01")])
        prim = rng.choice([0, 1, 100, 9_999, 10_001, 499_999, 500_000, 500_001, -1, -500_001, (1 << 63) - 1, -(1 << 63),
                           rng.randrange(-30_000, 30_000)])
        sec = rng.choice([0, 1, 7, rng.getrandbits(64)])
        if chain == "fraud":
            cat = rng.randrange(5400, 5420)
            t = rng.choice([ts, ts, ts, 0, ts - 120_000_000_000, U64, 1])
            payload = rng.getrandbits(64).to_bytes(8, "little") + b"\0" * 56
        else:
            cat = rng.choice([0, 1, 1, 1, 2, 2, 3, 0xFFFF])
            t = ts
            units = rng.choice([0, 1, 64_999, 65_000, 65_001, 0xFFFFFFFF, rng.randrange(70_000)])
            payload = struct.pack("<IBH", units, 0, rng.getrandbits(16)) + b"\0" * 57
        out.append(rec(seq=rng.choice([i + 1, i + 1, 0, U64]), ts=t, dom=dom, cat=cat, status=st, layout=lay, prim=prim,
                       sec=sec, flags=flags, payload=payload, bad_crc=rng.random() < 0.01, **kw))
    tail = rng.random()
    if tail < 0.55:
        epoch = epoch + 1 if epoch < U64 else epoch
        cands.append(epoch)
        out.append(rec(seq=epoch, ts=ts, status=CP, layout=0))
        out.append(rec(status=EOS, layout=0))
    elif tail < 0.70:
        out.append(rec(status=EOS, layout=0))
    elif tail < 0.80:
        epoch = epoch + 1 if epoch < U64 else epoch
        cands.append(epoch)
        out.append(rec(seq=epoch, ts=ts, status=CP, layout=0))
    data = b"".join(out)
    if rng.random() < 0.12:
        data += os.urandom(rng.choice([1, 64, 127]))
    return data, slots, sorted(set(cands))


CHAINS = {
    "fraud": ("fraud.spend,fraud.velocity,fraud.geo", "account", "fraud_auth", ["3", "2,1", "1,2", "1,1,1"]),
    "tally": ("tally.count,tally.limit", "32768", "128", ["2", "1,1"]),
}


FAULT = os.environ.get("FZ_FAULT_BIN")  # nc-rust built with --features fault-inject
POINTS = ["tmp_written", "tmp_synced", "renamed", "dir_synced", "payload_partial", "header_written", "synced"]


def run(d, chain, slots, part, batch=4096, ring=1024, impl="native", verify=False, stop=None, kill=None):
    ops, prof, lay, _ = CHAINS[chain]
    env = dict(os.environ)
    env.pop("NC_FAULT_POINT", None)
    env.pop("NC_FAULT_EPOCH", None)
    if kill is not None:
        env["NC_FAULT_POINT"], env["NC_FAULT_EPOCH"] = kill[0], str(kill[1])
    a = [FAULT if kill is not None else NC, "run", "--in", f"{d}/../in.bin", "--out", f"{d}/out.bin", "--dlq", f"{d}/dlq.bin", "--savepoint", f"{d}/sp",
         "--profile", prof, "--layout", lay, "--slots", str(slots), "--operators", ops, "--partition", part,
         "--batch", str(batch), "--ring", str(ring), "--operator-impl", impl]
    if verify:
        a.append("--verify-ownership")
    if stop is not None:
        a += ["--stop-at-epoch", str(stop)]
    p = subprocess.run(a, capture_output=True, timeout=120, env=env)
    line = p.stderr.decode(errors="replace").strip().splitlines()[-1] if p.stderr.strip() else ""
    try:
        j = json.loads(line)
    except Exception:
        j = {"unparsed": p.stderr.decode(errors="replace")[-400:]}
    j.pop("elapsed_ns", None)
    return p.returncode, j, " ".join(a[2:])


def files(d):
    def rd(name):
        try:
            with open(f"{d}/{name}", "rb") as f:
                return f.read()
        except FileNotFoundError:
            return None
    exp = None
    p = subprocess.run([NC, "savepoint", "export", f"{d}/sp", "--out", f"{d}/export.bin"], capture_output=True, timeout=60)
    if p.returncode == 0:
        exp = rd("export.bin")
        os.remove(f"{d}/export.bin")
    else:
        exp = ("no export", p.returncode)
    return rd("out.bin"), rd("dlq.bin"), exp


def rand_cfg(rng, chain):
    return dict(part=rng.choice(CHAINS[chain][3]), batch=rng.choice([1, 2, 3, 7, 64, 4096]), ring=rng.choice([1, 2, 8, 1024]),
                impl=rng.choice(["native", "native", "c-ffi"]), verify=rng.random() < 0.25)


COUNTERS = ["records_in", "records_out", "records_dlq", "records_dropped", "records_control", "epochs_committed"]
fails = 0
runs = 0
for case in range(FIRST, FIRST + CASES):
    rng = random.Random(case)
    chain = rng.choice(["fraud", "fraud", "tally"])
    data, slots, cands = gen(rng, chain)
    cdir = f"{WORK}/c{case}"
    shutil.rmtree(cdir, ignore_errors=True)
    os.makedirs(f"{cdir}/ref")
    with open(f"{cdir}/in.bin", "wb") as f:
        f.write(data)
    problems = []
    rc0, j0, cmd0 = run(f"{cdir}/ref", chain, slots, CHAINS[chain][3][0])
    runs += 1
    f0 = files(f"{cdir}/ref")
    if rc0 not in (0, 65):
        problems.append(f"reference exit {rc0}: {j0}")
    # a truncated tail without an END_OF_STREAM before it must be exit 65, else 0
    for v in range(4):
        cfg = rand_cfg(rng, chain)
        d = f"{cdir}/v{v}"
        os.makedirs(d)
        rc, j, cmd = run(d, chain, slots, **cfg)
        runs += 1
        if rc != rc0 or (rc0 == 0 and j != j0) or (rc0 != 0 and (j.get("code"), j.get("records_in"), j.get("last_epoch"), j.get("epochs_committed")) != (j0.get("code"), j0.get("records_in"), j0.get("last_epoch"), j0.get("epochs_committed"))):
            problems.append(f"variant {v} {cfg}: exit {rc} {j} vs reference exit {rc0} {j0}")
        fv = files(d)
        if fv != f0:
            which = [n for n, a, b in zip(("egress", "dlq", "export"), fv, f0) if a != b]
            problems.append(f"variant {v} {cfg}: {which} differ from the reference")
    # restart chains
    last = j0.get("last_epoch", 0)
    for c in range(3):
        d = f"{cdir}/r{c}"
        os.makedirs(d)
        sums = dict.fromkeys(COUNTERS, 0)
        restored = 0
        steps = []
        ok = True
        killed = False
        done = False
        for _ in range(rng.choice([1, 2, 3, 5])):
            if last <= restored:
                break
            hi = min(last, restored + 12) if rng.random() < 0.8 else last
            stop = rng.randint(restored + 1, max(hi, restored + 1))
            cfg = rand_cfg(rng, chain)
            nxt = [e for e in cands if e > restored][:4]
            if FAULT and nxt and rng.random() < 0.6:
                k = rng.randrange(len(nxt))
                creation = k == 0 or (k == 1 and restored == 0 and not steps)
                kill = (rng.choice(POINTS[:4] if creation else POINTS[4:]) if rng.random() < 0.9 else rng.choice(POINTS), nxt[k])
                rc, j, cmd = run(d, chain, slots, kill=kill, **cfg)
                runs += 1
                steps.append((kill, cfg, rc, j))
                if rc == -9:
                    killed = True
                    restored = max(restored, kill[1])
                    if rng.random() < 0.5:
                        for name in ("out.bin", "dlq.bin"):
                            if os.path.exists(f"{d}/{name}"):
                                with open(f"{d}/{name}", "ab") as f:
                                    f.write(os.urandom(rng.choice([1, 128, 300, 4096])))
                    continue
                if rc != rc0:
                    problems.append(f"chain {c}: kill step {kill} {cfg} exit {rc} {j} vs reference {rc0}")
                    ok = False
                for k in COUNTERS:
                    sums[k] += j.get(k, 0)
                done = True
                break
            rc, j, cmd = run(d, chain, slots, stop=stop, **cfg)
            runs += 1
            steps.append((stop, cfg, rc, j))
            if rc != 0 and not (rc == rc0 and rc0 != 0):
                problems.append(f"chain {c}: stop {stop} {cfg} exit {rc} {j}")
                ok = False
                break
            for k in COUNTERS:
                sums[k] += j.get(k, 0)
            if j.get("stop") != "stop_at_epoch":
                break
            if j.get("last_epoch", 0) < stop:
                problems.append(f"chain {c}: stopped at epoch {j.get('last_epoch')} below the asked {stop}")
            restored = j.get("last_epoch", restored)
        else:
            pass
        if ok and not done and (not steps or steps[-1][0] is None or steps[-1][2] == -9 or steps[-1][3].get("stop") == "stop_at_epoch"):
            cfg = rand_cfg(rng, chain)
            rc, j, cmd = run(d, chain, slots, **cfg)
            runs += 1
            steps.append((None, cfg, rc, j))
            if rc != rc0:
                problems.append(f"chain {c}: final exit {rc} {j} vs reference {rc0}; steps {steps}")
                ok = False
            for k in COUNTERS:
                sums[k] += j.get(k, 0)
        if ok:
            fc = files(d)
            if fc != f0:
                which = [n for n, a, b in zip(("egress", "dlq", "export"), fc, f0) if a != b]
                problems.append(f"chain {c}: {which} differ from the reference; steps {steps}")
            if rc0 == 0 and not killed and any(sums[k] != j0.get(k) for k in COUNTERS):
                problems.append(f"chain {c}: counters add up to {sums}, reference {j0}; steps {steps}")
    if os.environ.get("FZ_VERBOSE"):
        print(f"case {case} {chain} slots {slots} bytes {len(data)} ref exit {rc0} {j0}")
    if problems:
        fails += 1
        print(f"CASE {case} chain {chain} slots {slots} bytes {len(data)} FAILED ({cmd0})")
        for p in problems[:6]:
            print("   ", p[:1500])
        sys.stdout.flush()
    else:
        shutil.rmtree(cdir, ignore_errors=True)
    if (case - FIRST + 1) % 25 == 0:
        print(f"progress: {case - FIRST + 1} cases, {runs} runs, {fails} failed")
        sys.stdout.flush()
print(f"done: cases {CASES} from seed {FIRST}, runs {runs}, failed cases {fails}")
