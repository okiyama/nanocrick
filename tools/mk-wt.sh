#!/usr/bin/env bash
# Morning lanes. usage: mk-wt.sh NAME [BASE]   -> worktree ~/projects/nanocrick-m-NAME on branch cc/m-NAME from BASE (default cc/card-year)
set -euo pipefail
name="$1"; base="${2:-cc/card-year}"
wt=~/projects/nanocrick-m-$name
cd ~/projects/nanocrick
if [ -e "$wt" ]; then echo "exists: $wt"; exit 0; fi
git worktree add -q -b "cc/m-$name" "$wt" "$base"
echo "created $wt on cc/m-$name at $(git -C "$wt" rev-parse --short HEAD)"
