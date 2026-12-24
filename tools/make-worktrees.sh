#!/usr/bin/env bash
# Creates one worktree per lane from the current head of cc/card-year.
# usage: make-worktrees.sh lane [lane...]
set -euo pipefail
cd ~/projects/nanocrick-card-year
for lane in "$@"; do
  wt=~/projects/nanocrick-cy-$lane
  if [ -e "$wt" ]; then echo "exists: $wt"; continue; fi
  git worktree add -q -b "cc/cy-$lane" "$wt" cc/card-year
  echo "created $wt on cc/cy-$lane at $(git -C "$wt" rev-parse --short HEAD)"
done
