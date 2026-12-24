#!/usr/bin/env python3
# Writes report-parts/numbers.md (section 5 of the report) from a RESULTS.md. usage: make-numbers.py RESULTS.md
import re, sys, pathlib, subprocess
root = pathlib.Path(__file__).resolve().parent.parent
src = sys.argv[1]
text = open(src, encoding="utf-8").read()
def section(title):
    m = re.search(r"^## " + re.escape(title) + r"\n(.*?)(?=^## |\Z)", text, re.S | re.M)
    return m.group(1) if m else ""
def facts(body):
    return dict(re.findall(r"^- \*\*(.+?)\*\*: (.*)$", body, re.M))
def rows(body):
    out = {}
    for line in body.splitlines():
        m = re.match(r"^\| (.+?) \| (.+?) \| ([0-9.]+) \| ([0-9.]+) \| ([0-9.]+) \| (\d+) \|$", line)
        if m:
            out[m.group(1)] = (m.group(2), float(m.group(3)), float(m.group(4)), float(m.group(5)), int(m.group(6)))
    return out
def fmt(unit, v):
    if unit == "µs":
        if v >= 1e6: return f"{v/1e6:,.2f} s"
        if v >= 1e3: return f"{v/1e3:,.1f} ms"
        return f"{v:,.1f} µs"
    if unit == "ms": return f"{v:,.0f} ms"
    if unit == "ns": return f"{v:,.0f} ns"
    return f"{v:,.0f}"
jan, year = section("Measurements"), section("Measurements, year")
fj, fy, rj, ry = facts(jan), facts(year), rows(jan), rows(year)
def med(r, k): return r[k][1]
def load(f): return f.get("Highest load seen", "-").split(",")[0]
def bound(f): return re.search(r"at most ([0-9.]+)", f.get("Load bound", "")).group(1)
keep = [
 ("authorizations per second", "Authorizations per second, whole process with files"),
 ("records per second", "Records per second"),
 ("wall time of the process", "Wall time of the run"),
 ("decision p50", "Issuer decision in memory, median"),
 ("decision p99", "Issuer decision in memory, 99th percentile"),
 ("decision p99.9", "Issuer decision in memory, 99.9th percentile"),
 ("answer p50, batch 1", "Request read to answer written, batch of one, median"),
 ("answer p99, batch 1", "The same, 99th percentile"),
 ("answer p99.9, batch 1", "The same, 99.9th percentile"),
 ("answer maximum, batch 1", "The same, slowest"),
 ("answer p50, default batch", "Request read to answer written, default batch, median"),
 ("answer p99, default batch", "The same, 99th percentile"),
 ("commit p50", "Pause for one savepoint, median"),
 ("commit maximum", "Pause for one savepoint, longest"),
 ("settlement call p50, no statement cut", "One settlement step, median"),
 ("settlement call maximum, no statement cut", "One settlement step, longest"),
 ("to the first pull after the restore", "Restart after a kill: to the first record read"),
 ("to the pull at the record of the kill", "Restart after a kill: back at the record of the kill"),
 ("user CPU time per 1,000 authorizations", "CPU time per 1,000 authorizations, user"),
 ("system CPU time per 1,000 authorizations", "CPU time per 1,000 authorizations, system"),
]
nj = max(r[4] for r in rj.values()); ny = max(r[4] for r in ry.values())
out = []
out.append("\n## 5. Numbers\n")
out.append(f"All of it is in `gym/card-year/RESULTS.md`, written by `bash gym/card-year/rerun.sh` (January) and")
out.append(f"`bash gym/card-year/rerun.sh --world year --runs 1`, which rebuild the release binary from the committed tree first.")
out.append(f"Platform: {fj.get('Platform','-')}, {fj.get('CPU','-')}, ext4, release build, revision {fj.get('Revision','-')}.")
out.append(f"Nothing else of mine was running: a timed run starts only when the one-minute load average is at most {bound(fj)}")
out.append(f"(the year: {bound(fy)}); the highest load seen was {load(fj)} for January and {load(fy)} for the year. Every timed run")
out.append(f"reproduced its digest. Durations are read from the one clock of this machine that keeps the host's time (section 7).\n")
out.append(f"| | January 2028, median of {nj} runs (lowest to highest) | The year 2028, {ny} run |")
out.append("|---|---|---|")
for k, label in keep:
    if k not in rj: continue
    u, m, lo, hi, n = rj[k]
    a = fmt(u, m) + (f" ({fmt(u, lo)} to {fmt(u, hi)})" if n > 1 and lo != hi else "")
    b = fmt(ry[k][0], ry[k][1]) if k in ry else "-"
    out.append(f"| {label} | {a} | {b} |")
out.append("")
def share(r, f):
    wall = med(r, "wall time of the process") / 1e6
    c = med(r, "commits measured") * med(r, "commit p50") / 1e6
    s = (med(r, "settlement calls measured, no statement cut") * med(r, "settlement call p50, no statement cut")
         + med(r, "settlement calls measured, statements cut") * med(r, "settlement call p50, statements cut")) / 1e6
    return wall, c, s
wj, cj, sj = share(rj, fj); wy, cy, sy = share(ry, fy)
cpu_j = med(rj, "user CPU time per 1,000 authorizations") + med(rj, "system CPU time per 1,000 authorizations")
cpu_y = med(ry, "user CPU time per 1,000 authorizations") + med(ry, "system CPU time per 1,000 authorizations")
price = 0.05
dj, dy = cpu_j / 1000 * price / 3600, cpu_y / 1000 * price / 3600
out.append("DERIVED (for the prose; delete this block):")
out.append(f"- January: wall {wj:.1f} s; commits x median {cj:.1f} s ({100*cj/wj:.0f} %); settlement steps x median {sj:.1f} s ({100*sj/wj:.0f} %)")
out.append(f"- year: wall {wy:.1f} s; commits x median {cy:.1f} s ({100*cy/wy:.0f} %); settlement steps x median {sy:.1f} s ({100*sy/wy:.0f} %)")
out.append(f"- CPU per 1,000 authorizations: January {cpu_j:.0f} ms, year {cpu_y:.0f} ms")
out.append(f"- at ${price} per vCPU-hour: January ${dj:.9f}, year ${dy:.9f} per 1,000; $2 is {2/dj:,.0f} x and {2/dy:,.0f} x that")
out.append(f"- streams: {fj.get('Stream','-')} | {fy.get('Stream','-')}")
out.append(f"- digests: {fj.get('Digest','-')[:20]} | {fy.get('Digest','-')[:20]}")
(root / "report-parts" / "numbers.auto.md").write_text("\n".join(out) + "\n")
print("\n".join(out))
