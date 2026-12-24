#!/usr/bin/env python3
"""Put a lane's texts of break entries in the place of the entries with the same number.

usage: breaks-put.py BREAKS.md LANE-FILE [B-0NN ...] [--apply]

An entry runs from its line `## B-0NN ...` to the next line that starts with `## ` (deeper headings belong to it).
Entries that BREAKS.md does not have are put at the end, before `## Surviving mutants`. Without --apply only a report.
"""
import re, sys
args = [a for a in sys.argv[1:] if not a.startswith("--")]
target, source, only = args[0], args[1], set(args[2:])
HEAD = re.compile(r"^## (B-\d{3})\b")
def blocks(text):
    out, cur, key = [], [], None
    for line in text.split("\n"):
        if line.startswith("## "):
            if cur: out.append((key, cur))
            m = HEAD.match(line); key, cur = (m.group(1) if m else line), [line]
        else:
            cur.append(line)
    out.append((key, cur))
    return out
def trim(lines):
    while lines and not lines[-1].strip(): lines = lines[:-1]
    return lines
old = blocks(open(target, encoding="utf-8").read())
new = {k: trim(b) for k, b in blocks(open(source, encoding="utf-8").read()) if k and HEAD.match(b[0])}
if only: new = {k: v for k, v in new.items() if k in only}
have = {k for k, _ in old}
res = []
for k, b in old:
    if k == "## Surviving mutants":
        for n in sorted(new):
            if n not in have: res += new[n] + [""]
    if k in new:
        res += new[k] + [""]; print("replaced", k, new[k][0][:110])
    else:
        res += b
for n in sorted(new):
    if n not in have: print("added", n, new[n][0][:110])
if "--apply" in sys.argv: open(target, "w", encoding="utf-8").write("\n".join(res).rstrip("\n") + "\n")
