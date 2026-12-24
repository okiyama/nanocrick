#!/usr/bin/env bash
# Removes a finished payments lane worktree together with its target directory. The branch is kept.
# usage: remove-pay-worktree.sh lane [lane...]
set -euo pipefail
cd ~/projects/nanocrick-card-year-pay
for lane in "$@"; do
  wt=~/projects/nanocrick-pay-$lane
  [ -d "$wt" ] || { echo "absent: $wt"; continue; }
  if [ -n "$(git -C "$wt" status --porcelain --untracked-files=no)" ]; then echo "DIRTY, kept: $wt"; continue; fi
  rm -rf "$wt/target"
  git worktree remove "$wt"
  echo "removed $wt"
done
