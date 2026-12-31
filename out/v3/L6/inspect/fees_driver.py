"""fees_driver.py model DIR | plans DIR | plant DIR OUTDIR
model: my model over DIR/ingress.bin against DIR/export.bin and DIR/statements.txt (report statements).
plans: five kills chosen from my model's fee events. plant: tables with one planted violation each."""
import sys, struct, zlib, hashlib, datetime, collections, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from latefee_model import Run, compare_table, DAY
def manifest(d):
    m = {}
    for line in open(d + "/ingress.manifest"):
        if " = " in line:
            k, v = line.rstrip("\n").split(" = ", 1); m.setdefault(k, v)
    return m
def day(s): return (datetime.date.fromisoformat(s) - datetime.date(1970, 1, 1)).days if "-" in s else int(s)
def model(d):
    m = manifest(d); g = lambda k: int(m[k]); s, e = day(m["start_date"]), day(m["end_date"])
    r = Run(g("accounts"), s, e - s + 1, g("approvals_per_account"), g("issuers"), g("rules_version"), int(m.get("late_fee_first", 0)), int(m.get("late_fee_repeat", 0)))
    data = open(d + "/ingress.bin", "rb").read(); pos = []
    for i in range(0, len(data), 128): pos.append(r.feed(data[i:i+128]))
    return r, pos, data
def slots_of(path):
    b = open(path, "rb").read(); n = struct.unpack_from("<Q", b, 24)[0]; return b, b[4096:4096 + 64 * n]
mode, d = sys.argv[1:3]
r, pos, data = model(d)
if mode == "model":
    _, t = slots_of(d + "/export.bin"); assert len(t) == r.slots * 64, (len(t), r.slots)
    n, bad = compare_table(r, t); print(f"table: {n} LEDGER and STATEMENT slots, {bad} differ")
    have = open(d + "/statements.txt").read().splitlines(); want = [x for a in range(r.A) for x in r.text(a)]
    print(f"statements: {len(want)} lines by the model, {len(have)} printed, {sum(a != b for a, b in zip(have, want)) + abs(len(have) - len(want))} differ")
    k = collections.Counter(w for *_, w, _, _ in r.events); cap = sum(f == mn for a, dd, f, w, mn, c in r.events); part = sum(c > 0 for *_, c in r.events)
    print(f"records {len(pos)}, fees {len(r.events)} {dict(k)} sum {sum(e[2] for e in r.events)}, capped {cap}, after a part payment {part}, accounts charged {len({e[0] for e in r.events})}")
    print(f"payments out of turn credited {len(r.ooo)}, lost {len(r.lost)}, rejected records {r.dead}")
elif mode == "plans":
    days = collections.Counter(e[1] for e in r.events)
    best = [x for x, _ in sorted(days.items(), key=lambda q: (-q[1], q[0]))]
    def tick_at(dd): return next(i for i, p in enumerate(pos) if p == ("tick", (dd + 1) * DAY))
    def epoch_after(i): return next(p[1] for p in pos[i:] if p and p[0] == "cp")
    dd = sorted(best[:3]); top = "@3/b4096/r1024/v0+0,0,0x0000000000000000"
    print("# days", dd, "with fees", [days[x] for x in dd], file=sys.stderr)
    i0, i1, i2 = (tick_at(x) for x in dd)
    pay = next(i for i, p in enumerate(pos) if p == ("data", 5) and i > i1)
    eg = [l.split("\t") for l in open(d + "/epochs.tsv") if l.startswith("epoch\t")]
    # fields: epoch, how, life, id, ingress, egress, dlq, root, header; the record index in the middle of an interval after i2
    e2 = epoch_after(i2); k = next(j for j, x in enumerate(eg) if int(x[3]) > e2 and int(x[5]) > int(eg[j - 1][5]))
    g, first, last = int(eg[k][3]), int(eg[k - 1][5]), int(eg[k][5])
    print(f"tick:{epoch_after(i0)}:{i0}:-{top}")
    print(f"commit:{epoch_after(i1)}:5:~201@1,2/b7/r4/v0+100,45,0x00000000000000a5")
    print(f"source:{epoch_after(pay)}:{pay}:-@2,1/b64/r16/v0+0,300,0x000000000000beef")
    print(f"tick:{e2}:{i2}:-{top}")
    print(f"egress:{g}:{(first + last) // 2}:77@1,1,1/b16/r8/v1+0,0,0x0000000000000000")
elif mode == "plant":
    out = sys.argv[3]; os.makedirs(out, exist_ok=True); b, t = slots_of(d + "/export.bin")
    led = lambda a: 4096 + 64 * (1 + r.A + a); st = lambda a, c: 4096 + 64 * (1 + 2 * r.A + a * r.C + c)
    def write(name, edits):
        x = bytearray(b)
        for off, fmt, val in edits: struct.pack_into(fmt, x, off, val)
        region = bytes(x[4096:4096 + len(t)]); leaves = [hashlib.sha256(b"\0" + region[i:i+65536]).digest() for i in range(0, len(region), 65536)]
        tr = 4096 + -(-len(t) // 4096) * 4096
        assert bytes(b[tr:tr+32]) == hashlib.sha256(b"\0" + t[:65536]).digest(), "trailer"
        x[tr:tr + 32 * len(leaves)] = b"".join(leaves); x[64:96] = hashlib.sha256(b"\1" + b"".join(leaves)).digest()
        struct.pack_into("<I", x, 124, zlib.crc32(bytes(x[:124]))); open(f"{out}/{name}.bin", "wb").write(x)
    a = next(a for a in range(r.A) if r.L[a]["fee"]); L = r.L[a]
    write("0-unchanged", [])
    write("1-open-fee-one-cent-less", [(led(a) + 58, "<H", L["fee"] - 1), (led(a), "<q", L["bal"] - 1)])
    q, z = next((q, z) for q in range(r.A) for z in r.ST[q][-1:] if z["fee"] == r.F2)
    # the last statement charged at the first amount instead of the repeat amount, with its balance, its minimum and the ledger balance in step
    df = r.F2 - r.F1; new = z["new"] - df
    write("2-first-amount-for-a-repeat", [(st(q, z["c"]) + 42, "<H", r.F1), (st(q, z["c"]) + 16, "<q", new), (st(q, z["c"]) + 44, "<I", r.minimum(new, r.F1)), (led(q), "<q", r.L[q]["bal"] - df)])
    w, y = next((w, y) for w in range(r.A) for y in r.ST[w] if y["fee"] and y["min"] > 2500 and y["c"] < len(r.ST[w]) - 1)
    write("3-minimum-without-the-fee", [(st(w, y["c"]) + 44, "<I", r.minimum(y["new"], 0))])
    write("4-reserved-byte-57", [(led(a) + 57, "<B", 1)])
    print("accounts", a, (q, z["c"]), (w, y["c"]), "ledger slots", 1 + r.A + a, "statement slots", 1 + 2 * r.A + q * r.C + z["c"], 1 + 2 * r.A + w * r.C + y["c"])
