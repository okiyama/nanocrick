#!/usr/bin/env bash
# Removes finished morning worktrees with their target directories. Branches are kept. usage: rm-wt.sh NAME [NAME...]
set -euo pipefail
cd ~/projects/nanocrick
for name in "$@"; do
  wt=~/projects/nanocrick-m-$name
  [ -d "$wt" ] || { echo "absent: $wt"; continue; }
  if [ -n "$(git -C "$wt" status --porcelain --untracked-files=no)" ]; then echo "DIRTY, kept: $wt"; continue; fi
  rm -rf "$wt/target"
  git worktree remove --force "$wt"
  echo "removed $wt"
done
