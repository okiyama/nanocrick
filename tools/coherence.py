#!/usr/bin/env python3
"""Structural coherence check for gym/card-year (LID phase 6, deterministic part).

usage: coherence.py <worktree> [--lane-of-file]

Reports:
  - @spec annotations that cite an id no specs file defines
  - spec ids with no test citing them
  - spec ids with no code (non-test) citation
  - counts per leaf and facet
A citation is a test citation when the annotated item is a #[test] function or lives under a tests/ directory.
Exit code: 0 when no unknown id is cited, 1 otherwise. Missing tests are listed, not failed (the caller decides).
"""
import os, re, sys
root = sys.argv[1]
spec_dir = os.path.join(root, "docs/intent/gym/card-year")
code_dirs = [os.path.join(root, "gym/card-year")]
ID = re.compile(r"NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d{3,4}\b")
specs = {}
for dp, _, fns in os.walk(spec_dir):
    for fn in fns:
        if fn.endswith("-specs.md"):
            for line in open(os.path.join(dp, fn), encoding="utf-8"):
                m = re.match(r"^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z0-9-]+)\*\* — ", line)
                if m:
                    specs[m.group(2)] = (m.group(1), fn)
tests, code, unknown = {}, {}, []
for cd in code_dirs:
    for dp, dns, fns in os.walk(cd):
        dns[:] = [d for d in dns if d not in ("target", "runs", "third-party")]
        for fn in fns:
            if not fn.endswith(".rs"):
                continue
            path = os.path.join(dp, fn)
            rel = os.path.relpath(path, root)
            lines = open(path, encoding="utf-8").read().split("\n")
            in_tests_dir = "/tests/" in "/" + rel
            for i, line in enumerate(lines):
                if "@spec" not in line:
                    continue
                ids = ID.findall(line)
                j = i + 1
                # continuation comment lines that only list more ids
                while j < len(lines) and lines[j].strip().startswith("//") and "@spec" not in lines[j] and ID.search(lines[j]) and not re.search(r"[a-z]{4,}", ID.sub("", lines[j])):
                    ids += ID.findall(lines[j]); j += 1
                is_test = in_tests_dir
                k = j
                while k < len(lines) and (lines[k].strip().startswith("#[") or lines[k].strip().startswith("//") or not lines[k].strip()):
                    if re.match(r"\s*#\[(tokio::)?test", lines[k]) or "#[test]" in lines[k]:
                        is_test = True
                    k += 1
                # also look a few lines back for #[test] placed above the comment
                for b in range(max(0, i - 3), i):
                    if "#[test]" in lines[b]:
                        is_test = True
                for s in ids:
                    if s not in specs:
                        unknown.append((s, rel, i + 1))
                    (tests if is_test else code).setdefault(s, []).append(f"{rel}:{i+1}")
def group(s):
    p = s.replace("NC-GYM-CARD-", "").rsplit("-", 1)[0]
    return p
by = {}
for s in specs:
    g = group(s); d = by.setdefault(g, dict(n=0, t=0, c=0))
    d["n"] += 1; d["t"] += s in tests; d["c"] += s in code
print(f"{'group':16s} {'specs':>6s} {'tested':>7s} {'coded':>6s}")
for g in sorted(by):
    d = by[g]; print(f"{g:16s} {d['n']:6d} {d['t']:7d} {d['c']:6d}")
print(f"{'TOTAL':16s} {len(specs):6d} {sum(s in tests for s in specs):7d} {sum(s in code for s in specs):6d}")
if unknown:
    print("\nUNKNOWN ids cited:")
    for s, rel, ln in unknown: print(f"  {s}  {rel}:{ln}")
if "--missing" in sys.argv:
    print("\nSpec ids with no test:")
    for s in sorted(specs):
        if s not in tests: print(" ", s)
    print("\nSpec ids with no code citation:")
    for s in sorted(specs):
        if s not in code: print(" ", s)
sys.exit(1 if unknown else 0)
