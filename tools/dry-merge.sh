#!/usr/bin/env bash
# Merges the given lane branches one after another in git's object store only (no worktree, no branch moves) and reports conflicts.
# usage: dry-merge.sh BASE BRANCH...
cd ~/projects/nanocrick || exit 1; tip=$(git rev-parse $1); shift
for b in "$@"; do out=$(git -c core.attributesFile=$HOME/projects/card-year-run/tools/merge.attributes merge-tree --write-tree --name-only $tip $b 2>&1); rc=$?
  tree=$(echo "$out" | head -1); conf=$(echo "$out" | sed -n '2,/^$/p' | grep -v '^$' | tr '\n' ' ')
  printf "%-22s rc=%s %s\n" $b $rc "${conf:-clean}"; [ $rc -le 1 ] && tip=$(git commit-tree $tree -p $tip -p $b -m "dry run" </dev/null); done; echo "dry tip $tip"
