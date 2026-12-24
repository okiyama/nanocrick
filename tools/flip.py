#!/usr/bin/env python3
"""Set the marker of every requirement line of gym/card-year that a test holds which is not ignored.

usage: flip.py <worktree> [--apply] [--list]

A line `- [ ] **ID** — …` becomes `- [x] **ID** — …` when at least one test cites ID in an `@spec` comment and that
test carries no #[ignore]. Lines cited only by ignored tests, or by no test, keep `[ ]` and are listed. `[D]` lines
are left alone. Without --apply nothing is written. The caller runs this only on a head whose tests all pass.
"""
import os, re, sys
root = sys.argv[1]
apply = "--apply" in sys.argv
spec_dir = os.path.join(root, "docs/intent/gym/card-year")
ID = re.compile(r"NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d{3,4}\b")
LINE = re.compile(r"^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z0-9-]+)\*\* — ")
held, ignored_only = set(), set()
for dp, dns, fns in os.walk(os.path.join(root, "gym/card-year")):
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
            while j < len(lines) and lines[j].strip().startswith("//") and "@spec" not in lines[j] and ID.search(lines[j]) and not re.search(r"[a-z]{4,}", ID.sub("", lines[j])):
                ids += ID.findall(lines[j]); j += 1
            is_test, ign = in_tests_dir, False
            k = j
            while k < len(lines) and (lines[k].strip().startswith("#[") or lines[k].strip().startswith("//") or not lines[k].strip()):
                if "#[test]" in lines[k] or re.match(r"\s*#\[(tokio::)?test", lines[k]):
                    is_test = True
                if "#[ignore" in lines[k]:
                    ign = True
                k += 1
            for b in range(max(0, i - 3), i):
                if "#[test]" in lines[b]:
                    is_test = True
                if "#[ignore" in lines[b]:
                    ign = True
            if not is_test:
                continue
            for s in ids:
                (ignored_only if ign else held).add(s)
ignored_only -= held
flip, stay, done, deferred = [], [], 0, 0
for dp, _, fns in os.walk(spec_dir):
    for fn in sorted(fns):
        if not fn.endswith("-specs.md"):
            continue
        p = os.path.join(dp, fn)
        out, changed = [], False
        for line in open(p, encoding="utf-8").read().split("\n"):
            m = LINE.match(line)
            if m:
                mark, sid = m.group(1), m.group(2)
                if mark == "x": done += 1
                elif mark == "D": deferred += 1
                elif mark == " ":
                    if sid in held:
                        flip.append(sid); line = "- [x]" + line[5:]; changed = True
                    else:
                        stay.append((sid, "cited only by ignored tests" if sid in ignored_only else "no test"))
            out.append(line)
        if apply and changed:
            open(p, "w", encoding="utf-8").write("\n".join(out))
print(f"{'set to [x]' if apply else 'would be set to [x]'}: {len(flip)}; already [x]: {done}; [D]: {deferred}; stay [ ]: {len(stay)}")
for sid, why in stay:
    print(f"  stays [ ]  {sid}  ({why})")
if "--list" in sys.argv:
    for s in flip: print("  ", s)
