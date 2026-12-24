#!/usr/bin/env bash
# Creates one worktree per payments lane from the current head of cc/card-year-pay.
# usage: make-pay-worktrees.sh lane [lane...]     (worktree ~/projects/nanocrick-pay-<lane>, branch cc/pay-<lane>)
set -euo pipefail
cd ~/projects/nanocrick-card-year-pay
for lane in "$@"; do
  wt=~/projects/nanocrick-pay-$lane
  if [ -e "$wt" ]; then echo "exists: $wt"; continue; fi
  git worktree add -q -b "cc/pay-$lane" "$wt" cc/card-year-pay
  echo "created $wt on cc/pay-$lane at $(git -C "$wt" rev-parse --short HEAD)"
done
