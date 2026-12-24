#!/usr/bin/env python3
# Reads a RESULTS.md and prints (1) the header facts of both measurement sections and (2) one table with the medians
# of January and the year side by side, in readable units. usage: results-table.py RESULTS.md
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
def section(title):
    m = re.search(r"^## " + re.escape(title) + r"\n(.*?)(?=^## |\Z)", text, re.S | re.M)
    return m.group(1) if m else ""
def facts(body):
    return dict(re.findall(r"^- \*\*(.+?)\*\*: (.*)$", body, re.M))
def rows(body):
    out, part = {}, None
    for line in body.splitlines():
        if line.startswith("### "):
            part = line[4:]
        m = re.match(r"^\| (.+?) \| (.+?) \| ([0-9.]+) \| ([0-9.]+) \| ([0-9.]+) \| (\d+) \|$", line)
        if m and part:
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
fj, fy = facts(jan), facts(year)
for name, f in (("January", fj), ("year", fy)):
    print(f"## {name}")
    for k in ("Platform", "CPU", "Memory", "Revision", "Build", "Load bound", "Highest load seen", "Stream", "Digest"):
        print(f"  {k}: {f.get(k, '-')}")
rj, ry = rows(jan), rows(year)
print()
print("| Number | January, median (lowest to highest of %s runs) | The year (%s run) |" % (max((r[4] for r in rj.values()), default=0), max((r[4] for r in ry.values()), default=0)))
print("|---|---|---|")
for k in list(rj):
    u, med, lo, hi, n = rj[k]
    y = ry.get(k)
    a = fmt(u, med) + (f" ({fmt(u, lo)} to {fmt(u, hi)})" if n > 1 and lo != hi else "")
    b = fmt(y[0], y[1]) if y else "-"
    print(f"| {k} | {a} | {b} |")
for k in ry:
    if k not in rj:
        print(f"| {k} | - | {fmt(ry[k][0], ry[k][1])} |")
