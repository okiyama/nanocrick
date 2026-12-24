#!/usr/bin/env bash
# Removes a finished lane worktree together with its target directory. The branch is kept.
# usage: remove-worktree.sh lane [lane...]
set -euo pipefail
cd ~/projects/nanocrick-card-year
for lane in "$@"; do
  wt=~/projects/nanocrick-cy-$lane
  [ -d "$wt" ] || { echo "absent: $wt"; continue; }
  if [ -n "$(git -C "$wt" status --porcelain --untracked-files=no)" ]; then echo "DIRTY, kept: $wt"; continue; fi
  rm -rf "$wt/target"
  git worktree remove "$wt"
  echo "removed $wt"
done
