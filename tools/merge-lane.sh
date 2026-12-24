#!/usr/bin/env bash
# Merge one lane into cc/card-year in the integration worktree and stop before the commit, with the checks that catch what a
# union merge of the two proof documents can do wrong. Usage: merge-lane.sh BRANCH   (then look, test, and commit by hand)
set -u; W=~/projects/nanocrick-card-year; cd $W || exit 1
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "worktree not clean"; exit 1; }
git -c core.attributesFile=$HOME/projects/card-year-run/tools/merge.attributes merge --no-ff --no-commit "$1" 2>&1 | tail -4
echo "--- conflicts:"; git diff --name-only --diff-filter=U
echo "--- requirement ids defined twice:"; for f in docs/intent/gym/card-year/*/*-specs.md docs/intent/core/*/*-specs.md; do grep -o '^- \[[x D]\] \*\*NC-[A-Z0-9-]*\*\*' $f | grep -o 'NC-[A-Z0-9-]*' | sort | uniq -d | sed "s#^#  $f #"; done
echo "--- table rows of the proof design that start alike (a union may have kept both versions):"
python3 - <<'P'
import re, collections
seen = collections.defaultdict(list)
sec = ""
for n, l in enumerate(open("docs/intent/gym/card-year/proof/proof-design.md"), 1):
    if l.startswith("#"): sec = l.strip()
    if l.startswith("| ") and not set(l) <= set("|- \n"):
        key = (sec, re.sub(r"[^a-z0-9 ]", "", l.split("|")[1].lower())[:70])
        seen[key].append(n)
for (s, k), v in seen.items():
    if len(v) > 1 and len(k) > 6: print("  ", v, s[:50], "|", k)
P
echo "--- conflict markers left:"; grep -rln '^<<<<<<<\|^>>>>>>>' docs gym/card-year --include=*.md --include=*.rs | head
python3 ~/projects/card-year-run/tools/coherence.py $W 2>&1 | grep -v "^ *[A-Z-]* *[0-9]* *[0-9]* *[0-9]*$" | tail -12
