#!/bin/sh
# runl.sh STEP LANE CMD... : a model script on the line's worktree; output to out/L-STEP-…, one summary line; 1 GB, nice
T=$1; L=$2; shift 2; cd /home/julian/Projects/nanocrick-line/gym/card-year/third-model/$L || exit 1; ulimit -v 1500000
O=/tmp/claude-1000/s/932045526554/scratchpad/join/out/L-$T-$(echo "$*" | tr ' /' '__').txt; s=$(date +%s)
nice -n 15 python3 -B "$@" > $O 2>&1; c=$?; echo "[$c] $(( $(date +%s)-s ))s $* :: $(tail -3 $O | tr '\n' '~' | cut -c1-420)"
